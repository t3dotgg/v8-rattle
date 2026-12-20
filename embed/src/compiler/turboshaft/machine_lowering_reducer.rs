// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/machine-lowering-reducer-inl.h
// What libv8.so has in another form than src/compiler/turboshaft/machine_lowering_reducer.rs, or alone.

use super::*;
use crate::lib::functional::Construct_2;
use crate::src::base::logging::unreachable;
use crate::src::compiler::turboshaft::assembler::{
    BitcastWord32ToSmi, Comment, ReduceProjection, ShiftRightLogical, StoreFieldImpl, Word32ShiftLeft,
};
use crate::src::compiler::turboshaft::dataview_lowering_reducer::Word32ShiftRightLogical;
use crate::test_::cctest::test_api;

impl<Next: Copy> MachineLoweringReducer<Next> {
    #[inline]
    pub unsafe fn js_any_is_not_primitive_heap_object<T: Copy, U: Copy>(
        this: *mut Self,
        value: V<Object>,
        mut value_map: V<Map>,
    ) -> V<Word32>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: LoadExternalPointer<(), (), (), (), (), ()>
            + ShiftRightLogical
            + ReduceIfReachableComparison<V<Word32>, WordRepresentation>
            + Resolve<Word32, u32>
            + ReduceIfReachableChange<Word64, WordRepresentation, WordRepresentation, V<Word64>>
            + Resolve<Word64, usize>
            + BitcastHeapObjectToWordPtr
            + Load,
        Self: Asm_3<T>,
    {
        if !value_map.base.valid() {
            value_map = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::load_map_field(
                rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                value,
                SharedFlag::new(false),
            );
        }
        // Assumes only primitive objects and JS_RECEIVER's are passed here. All
        // primitive object's maps are in RO space and are allocated before all
        // JS_RECEIVER maps. Thus primitive object maps have smaller (compressed)
        // addresses.
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::uint32_less_than(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
            ConstOrV::<Word32, u32>::new(crate::static_roots::NonJsReceiverMapLimit),
            ConstOrV::<Word32, u32>::from_v(
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::truncate_word_ptr_to_word32(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                    ConstOrV::<Word64, usize>::from_v(<AssemblerOpInterface<
                        ReducerBase<GraphEmitter<StackBottom<T, U>>>,
                    > as BitcastHeapObjectToWordPtr>::bitcast_heap_object_to_word_ptr(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                        V::<HeapObject>::from_v::<Map>(value_map),
                    )),
                ),
            ),
        )
    }

    #[inline]
    pub unsafe fn create_substring<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        string: index::V<String>,
        start: index::V<Word32>,
        end: index::V<Word32>,
    ) -> index::V<String>
    where
        ScopedVar<Word64, T>: rt::Destroy,
        T: NewBlock
            + GeneratingUnreachableOperations
            + CurrentBlock
            + Bind
            + NewLoopHeader
            + FinalizeLoop
            + Data
            + OutputGraph,
        Self: Asm_3<T>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: LoadExternalPointer<(), (), (), (), (), ()>
            + ShiftRightLogical
            + ReduceIfReachableComparison<index::V<Word32>, WordRepresentation>
            + Resolve<Word32, u32>
            + Goto
            + ReduceIfReachableWordBinop<Word32, index::V<Word32>>
            + ReduceIfReachableChange<Word32, WordRepresentation, WordRepresentation, index::V<Word32>>
            + BranchAndBind
            + ReduceIfReachableComparison<index::V<Word64>, WordRepresentation>
            + Resolve<Word64, usize>
            + WordConstant<(), (), (), ()>
            + ReduceIfReachableWordBinop<Word64, index::V<Word64>>
            + Allocate<SeqOneByteString, (), ()>
            + StoreFieldImpl<SeqOneByteString>
            + SeqOneByteStringMapConstant
            + Word32Constant
            + Load
            + StoreElement<SeqOneByteString>
            + Branch
            + LoadRootRegister
            + Comment
            + Allocate<SeqTwoByteString, (), ()>
            + Store
            + StoreFieldImpl<SeqTwoByteString>
            + SeqTwoByteStringMapConstant
            + StoreElement<SeqTwoByteString>
            + PhiOpIndex<(), (), ()>
            + Call<AnyOrNone>
            + HeapConstant<Code>,
        __policy_func<unsafe fn(*const __policy_storage) -> index::V<Word32>>: Construct_2<MachineLoweringReducerCreateSubstringClosure<Next, T>>
            + Construct_2<MachineLoweringReducerCreateSubstringClosure_2<Next, T>>,
        Next: AllocateSeqTwoByteStringValue,
    {
        rt::object!(
            Label<LabelBase<false, String>>,
            done = Label::<LabelBase<false, String>>::construct::<MachineLoweringReducer<Next>, T>(
                this,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            right_type = Label::<LabelBase_2<false>>::construct::<MachineLoweringReducer<Next>, T>(
                this,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            single_char = Label::<LabelBase_2<false>>::construct::<MachineLoweringReducer<Next>, T>(
                this,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            slow = Label::<LabelBase_2<false>>::construct::<MachineLoweringReducer<Next>, T>(
                this,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        let map = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::load_map_field(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
            index::V::<Object>::from_v::<String>(string),
            SharedFlag::new(false),
        );
        let instance_type =
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::load_instance_type_field(
                rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                map,
            );
        // Fast path for INTERNALIZED_ONE_BYTE_STRING_TYPE /
        // SEQ_ONE_BYTE_STRING_TYPE and length < Substring::MIN_LENGTH.
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_goto_if::<
            LabelBase_2<false>,
            tuple_0,
            tuple_0,
            tuple_0,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(instance_type),
                    ConstOrV::<Word32, u32>::new(instance_types::INTERNALIZED_ONE_BYTE_STRING_TYPE as u32),
                ),
                BranchHint::None,
            ),
            right_type,
            rt::zeroed!(tuple_0),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_goto_if::<
            LabelBase_2<false>,
            tuple_0,
            tuple_0,
            tuple_0,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(instance_type),
                    ConstOrV::<Word32, u32>::new(instance_types::SEQ_ONE_BYTE_STRING_TYPE as u32),
                ),
                BranchHint::None,
            ),
            right_type,
            rt::zeroed!(tuple_0),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_goto::<
            LabelBase_2<false>,
            tuple_0,
            tuple_0,
            tuple_0,
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), slow, rt::zeroed!(tuple_0));
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
            right_type,
            SourceLocation::current_if_debug(),
        )
        .parts();
        {
            let length = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word32_sub(
                rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                ConstOrV::<Word32, u32>::from_v(end),
                ConstOrV::<Word32, u32>::from_v(start),
            );
            let mut length_ptr =
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::change_int32_to_int_ptr(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(length),
                );
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_goto_if_not::<
                LabelBase_2<false>,
                tuple_0,
                tuple_0,
                tuple_0,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                ConditionWithHint::new(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::int_ptr_less_than(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                        ConstOrV::<Word64, usize>::from_v(length_ptr),
                        ConstOrV::<Word64, usize>::new(SlicedString::MIN_LENGTH as usize),
                    ),
                    BranchHint::None,
                ),
                slow,
                rt::zeroed!(tuple_0),
            );
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_goto_if::<
                LabelBase_2<false>,
                tuple_0,
                tuple_0,
                tuple_0,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                ConditionWithHint::new(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word_ptr_equal(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                        ConstOrV::<Word64, usize>::from_v(length_ptr),
                        ConstOrV::<Word64, usize>::new(1),
                    ),
                    BranchHint::None,
                ),
                single_char,
                rt::zeroed!(tuple_0),
            );
            // Calculate the allocation size: Header + Length * 1 (ONE_BYTE_SIZE),
            // aligned to OBJECT_ALIGNMENT.
            let mut size = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word_ptr_add(
                rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                ConstOrV::<Word64, usize>::from_v(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::int_ptr_constant(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                        ObjectTraitsSeqOneByteString::HEADER_SIZE as isize,
                    ),
                ),
                ConstOrV::<Word64, usize>::from_v(length_ptr),
            );
            // Align: (size + OBJECT_ALIGNMENT_MASK) & ~OBJECT_ALIGNMENT_MASK
            size = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word_ptr_bitwise_and(
                rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                ConstOrV::<Word64, usize>::from_v(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word_ptr_add(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                        ConstOrV::<Word64, usize>::from_v(size),
                        ConstOrV::<Word64, usize>::from_v(AssemblerOpInterface::<
                            ReducerBase<GraphEmitter<StackBottom<T, U>>>,
                        >::int_ptr_constant(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                            OBJECT_ALIGNMENT - 1,
                        )),
                    ),
                ),
                ConstOrV::<Word64, usize>::from_v(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::int_ptr_constant(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                        !(OBJECT_ALIGNMENT - 1),
                    ),
                ),
            );
            let mut new_string = <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Allocate<
                SeqOneByteString,
                (),
                (),
            >>::allocate(
                rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                ConstOrV::<Word64, usize>::from_v(size),
                AllocationType::Young,
                AllocationAlignment::TaggedAligned,
            );
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::initialize_field_object::<SeqOneByteString>(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), &raw mut new_string, &AccessBuilderTS::for_map(WriteBarrierKind::MapWriteBarrier), <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as SeqOneByteStringMapConstant>::seq_one_byte_string_map_constant(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this))));
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::initialize_field::<SeqOneByteString, Name>(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), &raw mut new_string, &AccessBuilderTS::for_name_raw_hash_field(), ConstOrV::<Word32, u32>::from_v(<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Word32Constant>::word32_constant(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), Name::EMPTY_HASH_FIELD)));
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::initialize_field::<
                SeqOneByteString,
                String,
            >(
                rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                &raw mut new_string,
                &AccessBuilderTS::for_string_length(),
                ConstOrV::<Word32, u32>::from_v(length),
            );
            let access = AccessBuilderTS::for_seq_one_byte_string_character();
            let start_ptr =
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::change_int32_to_int_ptr(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(start),
                );
            rt::object!(ScopedVar<Word64, T>, index = ScopedVar::<Word64, T>::construct::<MachineLoweringReducer<Next>, ConstOrV<Word64, usize>, V, U>(this, ConstOrV::<Word64, usize>::new(0)));
            // TODO(marja): Loop 4 bytes at once.
            {
                rt::local!(parts, TupleBoolLoopLabel);
                {
                    rt::temp!(t, function_2<index::V<Word32>>);
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_while(
                        parts,
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                        {
                            function_2::<index::V<Word32>>::construct::<
                                MachineLoweringReducerCreateSubstringClosure<Next, T>,
                            >(
                                t.p(),
                                MachineLoweringReducerCreateSubstringClosure::<Next, T> {
                                    this_: this,
                                    index,
                                    length_ptr: &raw mut length_ptr,
                                },
                            );
                            t.live()
                        },
                    );
                }
                let _parts = rt::guard(parts);
                let run_loop_2904 = &raw mut (*parts).__base.base___tuple_leaf.__value;
                let loop_header_xx = &raw mut (*parts).__base.base___tuple_leaf_.__value;
                let loop_exit_xx = &raw mut (*parts).__base.base___tuple_leaf__.__value;
                while *run_loop_2904 {
                    let char_code = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::load_non_array_buffer_element::<String, Word32>(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), string, &AccessBuilder::for_seq_one_byte_string_character(), AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word_ptr_add(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), Var::<Word64, T>::to_word64_const_or_v::<V>(index as *const Var<Word64, T>), ConstOrV::<Word64, usize>::from_v(start_ptr)));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::initialize_element::<
                        SeqOneByteString,
                    >(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                        &raw mut new_string,
                        &raw const access,
                        Var::<Word64, T>::to_word64_const_or_v::<V>(index as *const Var<Word64, T>),
                        char_code,
                    );
                    Var::<Word64, T>::assign::<ConstOrV<Word64, usize>, V, U>(
                        index as *mut Var<Word64, T>,
                        ConstOrV::<Word64, usize>::from_v(AssemblerOpInterface::<
                            ReducerBase<GraphEmitter<StackBottom<T, U>>>,
                        >::word_ptr_add(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                            Var::<Word64, T>::to_word64_const_or_v::<V>(index as *const Var<Word64, T>),
                            ConstOrV::<Word64, usize>::new(1),
                        )),
                    );
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_end_while_loop(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), loop_header_xx, loop_exit_xx);
                    *run_loop_2904 = false;
                }
            }
            // Padding must be zeroed.
            let mut payload_size = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word_ptr_sub(
                rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                ConstOrV::<Word64, usize>::from_v(size),
                ConstOrV::<Word64, usize>::from_v(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::int_ptr_constant(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                        access.header_size as isize,
                    ),
                ),
            );
            {
                rt::local!(parts, TupleBoolLoopLabel);
                {
                    rt::temp!(t, function_2<index::V<Word32>>);
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_while(
                        parts,
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                        {
                            function_2::<index::V<Word32>>::construct::<
                                MachineLoweringReducerCreateSubstringClosure_2<Next, T>,
                            >(
                                t.p(),
                                MachineLoweringReducerCreateSubstringClosure_2::<Next, T> {
                                    this_: this,
                                    index,
                                    payload_size: &raw mut payload_size,
                                },
                            );
                            t.live()
                        },
                    );
                }
                let _parts = rt::guard(parts);
                let run_loop_2915 = &raw mut (*parts).__base.base___tuple_leaf.__value;
                let loop_header_xx = &raw mut (*parts).__base.base___tuple_leaf_.__value;
                let loop_exit_xx = &raw mut (*parts).__base.base___tuple_leaf__.__value;
                while *run_loop_2915 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::initialize_element::<SeqOneByteString>(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), &raw mut new_string, &raw const access, Var::<Word64, T>::to_word64_const_or_v::<V>(index as *const Var<Word64, T>), <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Word32Constant>::word32_constant(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), 0));
                    Var::<Word64, T>::assign::<ConstOrV<Word64, usize>, V, U>(
                        index as *mut Var<Word64, T>,
                        ConstOrV::<Word64, usize>::from_v(AssemblerOpInterface::<
                            ReducerBase<GraphEmitter<StackBottom<T, U>>>,
                        >::word_ptr_add(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                            Var::<Word64, T>::to_word64_const_or_v::<V>(index as *const Var<Word64, T>),
                            ConstOrV::<Word64, usize>::new(1),
                        )),
                    );
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_end_while_loop(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), loop_header_xx, loop_exit_xx);
                    *run_loop_2915 = false;
                }
            }
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_goto::<
                LabelBase<false, String>,
                *const TupleV<index::V<String>>,
                TupleV<index::V<String>>,
                TupleV<index::V<String>>,
                (),
                U,
            >(
                rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                done,
                &TupleV::<index::V<String>>::from_u_2::<index::V<SeqOneByteString>, SeqOneByteString>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::finish_initialization::<
                        SeqOneByteString,
                    >(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), &raw mut new_string
                    ),
                ),
            );
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
            single_char,
            SourceLocation::current_if_debug(),
        )
        .parts();
        let start_ptr = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::change_int32_to_int_ptr(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
            ConstOrV::<Word32, u32>::from_v(start),
        );
        let char_code =
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::load_non_array_buffer_element::<
                String,
                Word32,
            >(
                rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                string,
                &AccessBuilder::for_seq_one_byte_string_character(),
                start_ptr,
            );
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_goto::<
            LabelBase<false, String>,
            *const TupleV<index::V<String>>,
            TupleV<index::V<String>>,
            TupleV<index::V<String>>,
            (),
            U,
        >(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
            done,
            &TupleV::<index::V<String>>::from_u(Self::string_from_single_char_code::<T, U, ()>(this, char_code)),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
            slow,
            SourceLocation::current_if_debug(),
        )
        .parts();
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_goto::<LabelBase<false, String>, *const TupleV<index::V<String>>, TupleV<index::V<String>>, TupleV<index::V<String>>, (), U>(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), done, &TupleV::<index::V<String>>::from_u(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::call_builtin_string_substring(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), &StringSubstringArguments { string, from: AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::change_int32_to_int_ptr(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), ConstOrV::<Word32, u32>::from_v(start)), to: AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::change_int32_to_int_ptr(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), ConstOrV::<Word32, u32>::from_v(end)) })));
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_bind::<
            LabelBase<false, String>,
            TupleBoolV<index::V<String>>,
            U,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
            done,
            SourceLocation::current_if_debug(),
        )
        .parts()
        .1;
        result
    }

    #[inline]
    pub unsafe fn try_generate_short_constant_string_equal<T: Copy, U: Copy>(
        this: *mut Self,
        mut left: V<String>,
        mut right: V<String>,
        done: *mut Label<LabelBase<false, Boolean>>,
    ) where
        T: Get + Bind + NewBlock + GeneratingUnreachableOperations + CurrentBlock,
        Self: Asm_3<T>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: Goto
            + Branch
            + ReduceIfReachableChange<Word64, WordRepresentation, WordRepresentation, V<Word64>>
            + Resolve<Word64, usize>
            + BitcastTaggedToWordPtr<(), (), (), (), (), ()>
            + ReduceIfReachableWordBinop<Word32, V<Word32>>
            + Resolve<Word32, u32>
            + ReduceIfReachableComparison<V<Word32>, WordRepresentation>
            + LoadExternalPointer<(), (), (), (), (), ()>
            + ShiftRightLogical
            + Load
            + WordConstant<(), (), (), ()>
            + ReduceIfReachableWordBinop<Word, V<Word>>
            + ReduceIfReachableComparison<OpIndex, RegisterRepresentation>
            + HeapConstant<True>
            + HeapConstant<False>,
    {
        let max_inline_length = V8_FLAGS.turboshaft_max_inline_string_equal_length.to_u32();
        if max_inline_length == 0 {
            return;
        }
        let left_cst = Operation::try_cast_op_mask_t::<
            ConstantOp,
            { OP_MASK_T_MASK_1095216660735 },
            { OpMaskT::<ConstantOp, 0xff000000ff, 34359738450>::VALUE },
        >(<T as Get>::get(<Self as Asm_3<T>>::asm(this), left.base));
        let right_cst = Operation::try_cast_op_mask_t::<
            ConstantOp,
            { OP_MASK_T_MASK_1095216660735 },
            { OpMaskT::<ConstantOp, 0xff000000ff, 34359738450>::VALUE },
        >(<T as Get>::get(<Self as Asm_3<T>>::asm(this), right.base));
        if !left_cst.is_null() == !right_cst.is_null() {
            return;
        }
        let cst: *const ConstantOp = if !left_cst.is_null() { left_cst } else { right_cst };
        let other = *if !left_cst.is_null() { &raw mut right } else { &raw mut left };
        rt::object!(unpark = UnparkedScopeIfNeeded::construct((*this).broker, true));
        let ref_ = make_ref_handle_heap_object((*this).broker, ConstantOp::handle(cst));
        // Only InternalizedStrings are safe to read on a background thread:
        // non-internalized strings can be converted in-place to ThinStrings or
        // externalized on the main thread without holding
        // internalized_string_access.
        if !ObjectRef::is_internalized_string(&raw const ref_.base) {
            return;
        }
        let str_ = ObjectRef::as_string(&raw const ref_.base);
        if !StringRef::is_one_byte_representation(&raw const str_) {
            return;
        }
        let length = StringRef::length(&raw const str_);
        if length == 0 || length > max_inline_length {
            return;
        }
        // If {other} is not a SeqOneByteString, fall through to the StringEqual
        // builtin call in the caller.
        {
            let mut state = rt::room::<ControlFlowHelperIfState<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>();
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                        &raw mut state,
                    );
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), ConditionWithHint::new(Self::is_seq_one_byte_string_map::<T, U>(this, AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::load_map_field(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), V::<Object>::from_v::<String>(other), SharedFlag::new(false))), BranchHint::True), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    let chunk_size = (SYSTEM_POINTER_SIZE as u32).min(bit_floor(length));
                    let mem_rep: MemoryRepresentation = match chunk_size {
                        1 => MemoryRepresentation::uint8(),
                        2 => MemoryRepresentation::uint16(),
                        4 => MemoryRepresentation::uint32(),
                        8 => MemoryRepresentation::uint64(),
                        _ => unreachable!(),
                    };
                    let word_rep = WordRepresentation::with_rep(mem_rep.to_register_representation());
                    let header_size: i32 = 12;
                    let no_gc = DisallowGarbageCollection::new();
                    rt::object!(
                        access_guard = SharedStringAccessGuardIfNeeded::construct_with_str(
                            StringRef::object(&raw const str_).deref(),
                            JSHeapBroker::local_isolate((*this).broker)
                        )
                    );
                    let chars: ConstVector<u8> = {
                        let mut t = rt::room!(FlatContent);
                        String::get_flat_content_with_access_guard(
                            &raw mut t,
                            StringRef::object(&raw const str_).arrow().arrow(),
                            &raw const no_gc,
                            access_guard,
                        );
                        FlatContent::to_one_byte_vector(&raw mut t)
                    };
                    let mem_rep = &raw const mem_rep;
                    let load_chunk = move |offset: u32| {
                        V::<Word>::from_op_index(
                            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::load(
                                rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                                other.base,
                                LoadOpKind::tagged_base(),
                                *mem_rep,
                                header_size.wrapping_add(offset as i32),
                            ),
                        )
                    };
                    let expected_chunk = move |offset: u32| -> V<Word> {
                        let val: usize = match chunk_size {
                            1 => *chars.index(offset as usize) as usize,
                            2 => read_unaligned_value_str::<u16>(chars.index(offset as usize)) as usize,
                            4 => read_unaligned_value_str::<u32>(chars.index(offset as usize)) as usize,
                            8 => read_unaligned_value_str::<usize>(chars.index(offset as usize)),
                            _ => unreachable!(),
                        };
                        <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as WordConstant<
                            (),
                            (),
                            (),
                            (),
                        >>::word_constant(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                            val,
                            word_rep,
                        )
                    };
                    let difference = move |offset: u32| {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word_bitwise_xor(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                            load_chunk(offset),
                            expected_chunk(offset),
                            word_rep,
                        )
                    };
                    let is_equal: V<Word32> = if length == chunk_size {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::equal(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                            V::<Any>::from_v::<Word>(load_chunk(0)),
                            V::<Any>::from_v::<Word>(expected_chunk(0)),
                            word_rep.base,
                        )
                    } else {
                        // The final load overlaps the previous one when length is not a
                        // multiple of chunk_size.
                        let mut diff: V<Word> = difference(0);
                        let mut offset = chunk_size;
                        while offset.wrapping_add(chunk_size) < length {
                            diff =
                                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word_bitwise_or(
                                    rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                                    diff,
                                    difference(offset),
                                    word_rep,
                                );
                            offset = offset.wrapping_add(chunk_size);
                        }
                        diff = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word_bitwise_or(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                            diff,
                            difference(length.wrapping_sub(chunk_size)),
                            word_rep,
                        );
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::equal(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                            V::<Any>::from_v::<Word>(diff),
                            V::<Any>::from_v::<Word>(<AssemblerOpInterface<
                                ReducerBase<GraphEmitter<StackBottom<T, U>>>,
                            > as WordConstant<(), (), (), ()>>::word_constant(
                                rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                                0,
                                word_rep,
                            )),
                            word_rep.base,
                        )
                    };
                    {
                        let mut state =
                            rt::room::<ControlFlowHelperIfState<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>();
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), &raw mut state);
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), ConditionWithHint::new(is_equal, BranchHint::None), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_goto::<LabelBase<false, Boolean>, *const TupleV<V<Boolean>>, TupleV<V<Boolean>>, TupleV<V<Boolean>>, (), U>(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), done, &TupleV::<V<Boolean>>::from_u_2::<V<True>, True>(<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as HeapConstant<True>>::heap_constant(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), FactoryBase::<Factory>::true_value((*this).factory as *mut FactoryBase<Factory>))));
                            } else if iteration == 1
                                && {
                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_goto::<LabelBase<false, Boolean>, *const TupleV<V<Boolean>>, TupleV<V<Boolean>>, TupleV<V<Boolean>>, (), U>(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), done, &TupleV::<V<Boolean>>::from_u_2::<V<False>, False>(<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as HeapConstant<False>>::heap_constant(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), FactoryBase::<Factory>::false_value((*this).factory as *mut FactoryBase<Factory>))));
                            }
                            if bound != 0 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), &raw mut state);
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
    }

    #[inline]
    pub unsafe fn generate_string_equal_builtin_call<T: Copy, U: Copy>(
        this: *mut Self,
        left: V<String>,
        right: V<String>,
        done: *mut Label<LabelBase<false, Boolean>>,
    ) where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: LoadExternalPointer<(), (), (), (), (), ()>
            + ShiftRightLogical
            + Load
            + Goto
            + Branch
            + ReduceIfReachableComparison<V<Word32>, WordRepresentation>
            + Resolve<Word32, u32>
            + ReduceIfReachableChange<Word64, WordRepresentation, WordRepresentation, V<Word64>>
            + Resolve<Word64, usize>
            + BitcastTaggedToWordPtr<(), (), (), (), (), ()>
            + ReduceIfReachableWordBinop<Word32, V<Word32>>
            + WordConstant<(), (), (), ()>
            + ReduceIfReachableWordBinop<Word, V<Word>>
            + ReduceIfReachableComparison<OpIndex, RegisterRepresentation>
            + HeapConstant<True>
            + HeapConstant<False>
            + ReduceIfReachableChange<Word32, WordRepresentation, WordRepresentation, V<Word32>>
            + Call<AnyOrNone>
            + HeapConstant<Code>,
        Self: Asm_3<T>,
        T: Bind + NewBlock + Get + GeneratingUnreachableOperations + CurrentBlock + Data + OutputGraph,
    {
        let left_length = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::load_field::<
            Word32,
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
            V::<Object>::from_v::<String>(left),
            &AccessBuilder::for_string_length(),
        );
        let right_length = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::load_field::<
            Word32,
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
            V::<Object>::from_v::<String>(right),
            &AccessBuilder::for_string_length(),
        );
        {
            let mut state = rt::room::<ControlFlowHelperIfState<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>();
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                        &raw mut state,
                    );
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word32_equal(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), ConstOrV::<Word32, u32>::from_v(left_length), ConstOrV::<Word32, u32>::from_v(right_length)), BranchHint::None), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    Self::try_generate_short_constant_string_equal::<T, U>(this, left, right, done);
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_goto::<LabelBase<false, Boolean>, *const TupleV<V<Boolean>>, TupleV<V<Boolean>>, TupleV<V<Boolean>>, (), U>(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), done, &TupleV::<V<Boolean>>::from_u(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::call_builtin_string_equal(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), &StringEqualArguments { left, right, length: AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::change_int32_to_int_ptr(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), ConstOrV::<Word32, u32>::from_v(left_length)) })));
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_goto::<
                        LabelBase<false, Boolean>,
                        *const TupleV<V<Boolean>>,
                        TupleV<V<Boolean>>,
                        TupleV<V<Boolean>>,
                        (),
                        U,
                    >(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                        done,
                        &TupleV::<V<Boolean>>::from_u_2::<V<False>, False>(<AssemblerOpInterface<
                            ReducerBase<GraphEmitter<StackBottom<T, U>>>,
                        > as HeapConstant<False>>::heap_constant(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                            FactoryBase::<Factory>::false_value((*this).factory as *mut FactoryBase<Factory>),
                        )),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
    }

    /// Loads a surrogate pair from {string} starting at {index} and returns the
    /// result encode in {encoding}. Note that UTF32 encoding is identical to the
    /// code point. If the string's {length} is already available, it can be
    /// passed, otherwise it will be loaded when required.
    #[inline]
    pub unsafe fn load_surrogate_pair_at<T: Copy, U: Copy>(
        this: *mut Self,
        string: V<String>,
        mut length: OptionalV<Word64>,
        index: V<Word64>,
        encoding: UnicodeEncoding,
    ) -> V<Word32>
    where
        T: NewBlock + GeneratingUnreachableOperations + CurrentBlock + Bind,
        Self: Asm_3<T>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: StringCharCodeAt
            + BranchAndBind
            + ReduceIfReachableComparison<V<Word32>, WordRepresentation>
            + Resolve<Word32, u32>
            + ReduceIfReachableWordBinop<Word32, V<Word32>>
            + ReduceIfReachableChange<Word32, WordRepresentation, WordRepresentation, V<Word32>>
            + LoadExternalPointer<(), (), (), (), (), ()>
            + ShiftRightLogical
            + Load
            + ReduceIfReachableWordBinop<Word64, V<Word64>>
            + Resolve<Word64, usize>
            + ReduceIfReachableComparison<V<Word64>, WordRepresentation>
            + Word32ShiftLeft
            + Goto
            + PhiOpIndex<(), (), ()>,
    {
        rt::object!(
            Label<LabelBase<false, Word32>>,
            done = Label::<LabelBase<false, Word32>>::construct::<MachineLoweringReducer<Next>, T>(
                this,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        let first_code_unit = <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as StringCharCodeAt>::string_char_code_at(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), string, index);
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_goto_if_not::<
            LabelBase<false, Word32>,
            *const TupleConstOrV<ConstOrV<Word32, u32>>,
            TupleV<V<Word32>>,
            TupleConstOrV<ConstOrV<Word32, u32>>,
            (),
            U,
        >(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word32_bitwise_and(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(first_code_unit),
                            ConstOrV::<Word32, u32>::new(0xFC00),
                        ),
                    ),
                    ConstOrV::<Word32, u32>::new(0xD800),
                ),
                BranchHint::False,
            ),
            done,
            &TupleConstOrV::<ConstOrV<Word32, u32>>::new(first_code_unit),
        );
        if !length.base.has_value() {
            length = OptionalV::<Word64>::from_v(
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::change_uint32_to_uint_ptr(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::load_field::<
                        Word32,
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                        V::<Object>::from_v::<String>(string),
                        &AccessBuilder::for_string_length(),
                    ),
                ),
            );
        }
        let next_index = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word_ptr_add(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
            ConstOrV::<Word64, usize>::from_v(index),
            ConstOrV::<Word64, usize>::new(1),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_goto_if_not::<
            LabelBase<false, Word32>,
            *const TupleConstOrV<ConstOrV<Word32, u32>>,
            TupleV<V<Word32>>,
            TupleConstOrV<ConstOrV<Word32, u32>>,
            (),
            U,
        >(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::int_ptr_less_than(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                    ConstOrV::<Word64, usize>::from_v(next_index),
                    ConstOrV::<Word64, usize>::from_v(length.value()),
                ),
                BranchHint::None,
            ),
            done,
            &TupleConstOrV::<ConstOrV<Word32, u32>>::new(first_code_unit),
        );
        let second_code_unit = <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as StringCharCodeAt>::string_char_code_at(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), string, next_index);
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_goto_if_not::<
            LabelBase<false, Word32>,
            *const TupleConstOrV<ConstOrV<Word32, u32>>,
            TupleV<V<Word32>>,
            TupleConstOrV<ConstOrV<Word32, u32>>,
            (),
            U,
        >(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word32_bitwise_and(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(second_code_unit),
                            ConstOrV::<Word32, u32>::new(0xFC00),
                        ),
                    ),
                    ConstOrV::<Word32, u32>::new(0xDC00),
                ),
                BranchHint::None,
            ),
            done,
            &TupleConstOrV::<ConstOrV<Word32, u32>>::new(first_code_unit),
        );
        match encoding {
            UnicodeEncoding::UTF16 => {
                let value =
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word32_bitwise_or(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(<AssemblerOpInterface<
                            ReducerBase<GraphEmitter<StackBottom<T, U>>>,
                        > as Word32ShiftLeft>::word32_shift_left(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(second_code_unit),
                            ConstOrV::<Word32, u32>::new(16),
                        )),
                        ConstOrV::<Word32, u32>::from_v(first_code_unit),
                    );
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_goto::<
                    LabelBase<false, Word32>,
                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                    TupleV<V<Word32>>,
                    TupleConstOrV<ConstOrV<Word32, u32>>,
                    (),
                    U,
                >(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                    done,
                    &TupleConstOrV::<ConstOrV<Word32, u32>>::new(value),
                );
            }
            UnicodeEncoding::UTF32 => {
                let surrogate_offset: i32 = 0x10000 - (0xD800 << 10) - 0xDC00;
                let value =
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word32_add(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(<AssemblerOpInterface<
                            ReducerBase<GraphEmitter<StackBottom<T, U>>>,
                        > as Word32ShiftLeft>::word32_shift_left(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(first_code_unit),
                            ConstOrV::<Word32, u32>::new(10),
                        )),
                        ConstOrV::<Word32, u32>::from_v(AssemblerOpInterface::<
                            ReducerBase<GraphEmitter<StackBottom<T, U>>>,
                        >::word32_add(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(second_code_unit),
                            ConstOrV::<Word32, u32>::new(surrogate_offset as u32),
                        )),
                    );
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_goto::<
                    LabelBase<false, Word32>,
                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                    TupleV<V<Word32>>,
                    TupleConstOrV<ConstOrV<Word32, u32>>,
                    (),
                    U,
                >(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                    done,
                    &TupleConstOrV::<ConstOrV<Word32, u32>>::new(value),
                );
            }
        }
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_bind::<
            LabelBase<false, Word32>,
            TupleBoolV<V<Word32>>,
            U,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
            done,
            SourceLocation::current_if_debug(),
        )
        .parts()
        .1;
        result
    }

    #[inline]
    pub unsafe fn string_from_single_char_code<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        code: index::V<Word32>,
    ) -> index::V<String>
    where
        T: NewBlock + Bind + GeneratingUnreachableOperations + CurrentBlock,
        Self: Asm_3<T>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: Goto
            + Branch
            + ReduceIfReachableComparison<index::V<Word32>, WordRepresentation>
            + Resolve<Word32, u32>
            + ReduceIfReachableChange<Word32, WordRepresentation, WordRepresentation, index::V<Word32>>
            + Load
            + LoadRootRegister
            + Comment
            + Allocate<SeqTwoByteString, (), ()>
            + Store
            + Word32Constant
            + StoreFieldImpl<SeqTwoByteString>
            + SeqTwoByteStringMapConstant
            + StoreElement<SeqTwoByteString>
            + PhiOpIndex<V, (), ()>,
        Next: AllocateSeqTwoByteStringValue,
    {
        rt::object!(
            Label<LabelBase<false, String>>,
            done = Label::<LabelBase<false, String>>::construct::<MachineLoweringReducer<Next>, T>(
                this,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        // Check if the {code} is a one byte character.
        {
            let mut state = rt::room::<ControlFlowHelperIfState<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>();
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                        &raw mut state,
                    );
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::uint32_less_than_or_equal(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), ConstOrV::<Word32, u32>::from_v(code), ConstOrV::<Word32, u32>::new(String::MAX_ONE_BYTE_CHAR_CODE as u32)), BranchHint::True), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    // Load the string for the {code} directly from the roots table.
                    let index =
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::change_uint32_to_uint_ptr(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                            code,
                        );
                    let entry = index::V::<String>::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::load_off_heap_optional_op_index(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as LoadRootRegister>::load_root_register(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this))), OptionalOpIndex::from_op_index(index.base), IsolateData::root_slot_offset(RootIndex::FIRST_SINGLE_CHARACTER_STRING), MemoryRepresentation::uncompressed_tagged_pointer()));
                    // Use the {entry} from the {table}.
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_goto::<
                        LabelBase<false, String>,
                        *const TupleV<index::V<String>>,
                        TupleV<index::V<String>>,
                        TupleV<index::V<String>>,
                        (),
                        U,
                    >(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                        done,
                        &TupleV::<index::V<String>>::from_u(entry),
                    );
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    let mut string = Self::allocate_seq_two_byte_string::<T, U>(this, 1, AllocationType::Young);
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::initialize_element::<
                        SeqTwoByteString,
                    >(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                        &raw mut string,
                        &AccessBuilderTS::for_seq_two_byte_string_character(),
                        ConstOrV::<Word64, usize>::new(0),
                        code,
                    );
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_goto::<
                        LabelBase<false, String>,
                        *const TupleV<index::V<String>>,
                        TupleV<index::V<String>>,
                        TupleV<index::V<String>>,
                        (),
                        U,
                    >(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                        done,
                        &TupleV::<index::V<String>>::from_u_2::<index::V<SeqTwoByteString>, SeqTwoByteString>(
                            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::finish_initialization::<
                                SeqTwoByteString,
                            >(
                                rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), &raw mut string
                            ),
                        ),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_bind::<
            LabelBase<false, String>,
            TupleBoolV<index::V<String>>,
            U,
            (),
            V,
        >(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
            done,
            SourceLocation::current_if_debug(),
        )
        .parts()
        .1;
        result
    }

    #[inline]
    pub unsafe fn string_from_single_code_point<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        codepoint: index::V<Word32>,
        encoding: UnicodeEncoding,
    ) -> index::V<String>
    where
        T: NewBlock + Bind + GeneratingUnreachableOperations + CurrentBlock,
        Self: Asm_3<T>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableComparison<index::V<Word32>, WordRepresentation>
            + Resolve<Word32, u32>
            + Goto
            + Branch
            + ReduceIfReachableChange<Word32, WordRepresentation, WordRepresentation, index::V<Word32>>
            + Load
            + LoadRootRegister
            + Comment
            + Allocate<SeqTwoByteString, (), ()>
            + Store
            + Word32Constant
            + StoreFieldImpl<SeqTwoByteString>
            + SeqTwoByteStringMapConstant
            + StoreElement<SeqTwoByteString>
            + PhiOpIndex<V, (), ()>
            + ReduceIfReachableWordBinop<Word32, index::V<Word32>>
            + Word32ShiftRightLogical
            + Word32ShiftLeft
            + BranchAndBind,
        Next: AllocateSeqTwoByteStringValue,
    {
        rt::object!(
            Label<LabelBase<false, String>>,
            done = Label::<LabelBase<false, String>>::construct::<MachineLoweringReducer<Next>, T>(
                this,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        // Check if the input is a single code unit.
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_goto_if::<
            LabelBase<false, String>,
            *const TupleV<index::V<String>>,
            TupleV<index::V<String>>,
            TupleV<index::V<String>>,
            (),
            U,
        >(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::uint32_less_than(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(codepoint),
                    ConstOrV::<Word32, u32>::new(0x10000),
                ),
                BranchHint::True,
            ),
            done,
            &TupleV::<index::V<String>>::from_u(Self::string_from_single_char_code::<T, U, V>(this, codepoint)),
        );
        let code: index::V<Word32> = match encoding {
            UnicodeEncoding::UTF16 => codepoint,
            UnicodeEncoding::UTF32 => {
                // Convert UTF32 to UTF16 code units and store as a 32 bit word.
                let lead_offset = <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Word32Constant>::word32_constant(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), 0xD800 - (0x10000 >> 10));
                // lead = (codepoint >> 10) + LEAD_OFFSET
                let lead =
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word32_add(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(<AssemblerOpInterface<
                            ReducerBase<GraphEmitter<StackBottom<T, U>>>,
                        > as Word32ShiftRightLogical>::word32_shift_right_logical(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(codepoint),
                            ConstOrV::<Word32, u32>::new(10),
                        )),
                        ConstOrV::<Word32, u32>::from_v(lead_offset),
                    );
                // trail = (codepoint & 0x3FF) + 0xDC00
                let trail = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word32_add(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word32_bitwise_and(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(codepoint),
                            ConstOrV::<Word32, u32>::new(0x3FF),
                        ),
                    ),
                    ConstOrV::<Word32, u32>::new(0xDC00),
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word32_bitwise_or(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), ConstOrV::<Word32, u32>::from_v(<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Word32ShiftLeft>::word32_shift_left(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), ConstOrV::<Word32, u32>::from_v(trail), ConstOrV::<Word32, u32>::new(16))), ConstOrV::<Word32, u32>::from_v(lead))
            }
        };
        let mut string = Self::allocate_seq_two_byte_string::<T, U>(this, 2, AllocationType::Young);
        // Write the code as a single 32-bit value by adapting the elements
        // access to SeqTwoByteString characters.
        let mut access = AccessBuilderTS::for_seq_two_byte_string_character();
        access.machine_type = MachineType::Uint32();
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::initialize_element::<SeqTwoByteString>(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
            &raw mut string,
            &raw const access,
            ConstOrV::<Word64, usize>::new(0),
            code,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_goto::<
            LabelBase<false, String>,
            *const TupleV<index::V<String>>,
            TupleV<index::V<String>>,
            TupleV<index::V<String>>,
            (),
            U,
        >(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
            done,
            &TupleV::<index::V<String>>::from_u_2::<index::V<SeqTwoByteString>, SeqTwoByteString>(
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::finish_initialization::<
                    SeqTwoByteString,
                >(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), &raw mut string),
            ),
        );
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_bind::<
            LabelBase<false, String>,
            TupleBoolV<index::V<String>>,
            U,
            (),
            V,
        >(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
            done,
            SourceLocation::current_if_debug(),
        )
        .parts()
        .1;
        result
    }

    #[inline]
    pub unsafe fn allocate_seq_two_byte_string<T: Copy, U: Copy>(
        this: *mut Self,
        length: u32,
        type_: AllocationType,
    ) -> Uninitialized<SeqTwoByteString>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: Comment
            + Allocate<SeqTwoByteString, (), ()>
            + Store
            + Word32Constant
            + StoreFieldImpl<SeqTwoByteString>
            + SeqTwoByteStringMapConstant
            + Resolve<Word32, u32>,
        Self: Asm_3<T>,
        Next: AllocateSeqTwoByteStringValue,
    {
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::code_comment(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
            MessageWithSourceLocation::new(
                c"AllocateSeqTwoByteString".as_ptr(),
                SourceLocation::current(source_location {
                    __ptr: <Next as AllocateSeqTwoByteStringValue>::value().p(),
                }),
            ),
        );
        // Allocate a new string object.
        let mut string = <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Allocate<
            SeqTwoByteString,
            (),
            (),
        >>::allocate(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
            ConstOrV::<Word64, usize>::new(SeqTwoByteString::size_for(length as i32) as usize),
            type_,
            AllocationAlignment::TaggedAligned,
        );
        // Set padding to 0.
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::initialize(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
            &raw mut string,
            <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Word32Constant>::word32_constant(
                rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                0,
            )
            .base,
            MemoryRepresentation::uint32(),
            WriteBarrierKind::NoWriteBarrier,
            SeqTwoByteString::size_for(length as i32).wrapping_sub(OBJECT_ALIGNMENT as i32),
        );
        // Initialize remaining fields.
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::initialize_field_object::<SeqTwoByteString>(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), &raw mut string, &AccessBuilderTS::for_map(WriteBarrierKind::MapWriteBarrier), <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as SeqTwoByteStringMapConstant>::seq_two_byte_string_map_constant(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this))));
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::initialize_field::<
            SeqTwoByteString,
            String,
        >(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
            &raw mut string,
            &AccessBuilderTS::for_string_length(),
            ConstOrV::<Word32, u32>::new(length),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::initialize_field::<SeqTwoByteString, Name>(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
            &raw mut string,
            &AccessBuilderTS::for_name_raw_hash_field(),
            ConstOrV::<Word32, u32>::new(Name::EMPTY_HASH_FIELD as u32),
        );
        // Do not finish allocation here, because the caller has to initialize
        // characters.
        string
    }

    #[inline]
    pub unsafe fn build_uint32_mod<T: Copy, U: Copy>(this: *mut Self, left: V<Word32>, right: V<Word32>) -> V<Word32>
    where
        T: NewBlock + Bind + GeneratingUnreachableOperations + CurrentBlock,
        Self: Asm_3<T>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableWordBinop<Word32, V<Word32>>
            + Resolve<Word32, u32>
            + Goto
            + Branch
            + ReduceIfReachableComparison<V<Word32>, WordRepresentation>
            + PhiOpIndex<(), (), ()>,
    {
        rt::object!(
            Label<LabelBase<false, Word32>>,
            done = Label::<LabelBase<false, Word32>>::construct::<MachineLoweringReducer<Next>, T>(
                this,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        // Compute the mask for the {rhs}.
        let msk = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word32_sub(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
            ConstOrV::<Word32, u32>::from_v(right),
            ConstOrV::<Word32, u32>::new(1),
        );
        // Check if the {rhs} is a power of two.
        {
            let mut state = rt::room::<ControlFlowHelperIfState<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>();
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                        &raw mut state,
                    );
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word32_equal(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word32_bitwise_and(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), ConstOrV::<Word32, u32>::from_v(right), ConstOrV::<Word32, u32>::from_v(msk))), ConstOrV::<Word32, u32>::new(0)), BranchHint::None), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    // The {rhs} is a power of two, just do a fast bit masking.
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_goto::<
                        LabelBase<false, Word32>,
                        *const TupleConstOrV<ConstOrV<Word32, u32>>,
                        TupleV<V<Word32>>,
                        TupleConstOrV<ConstOrV<Word32, u32>>,
                        (),
                        U,
                    >(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                        done,
                        &TupleConstOrV::<ConstOrV<Word32, u32>>::new(AssemblerOpInterface::<
                            ReducerBase<GraphEmitter<StackBottom<T, U>>>,
                        >::word32_bitwise_and(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(left),
                            ConstOrV::<Word32, u32>::from_v(msk),
                        )),
                    );
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    // The {rhs} is not a power of two, do a generic Uint32Mod.
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_goto::<
                        LabelBase<false, Word32>,
                        *const TupleConstOrV<ConstOrV<Word32, u32>>,
                        TupleV<V<Word32>>,
                        TupleConstOrV<ConstOrV<Word32, u32>>,
                        (),
                        U,
                    >(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                        done,
                        &TupleConstOrV::<ConstOrV<Word32, u32>>::new(AssemblerOpInterface::<
                            ReducerBase<GraphEmitter<StackBottom<T, U>>>,
                        >::uint32_mod(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(left),
                            ConstOrV::<Word32, u32>::from_v(right),
                        )),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_bind::<
            LabelBase<false, Word32>,
            TupleBoolV<V<Word32>>,
            U,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
            done,
            SourceLocation::current_if_debug(),
        )
        .parts()
        .1;
        result
    }

    #[inline]
    pub unsafe fn tag_smi_or_overflow_2<T: Copy, U: Copy>(
        this: *mut Self,
        input: V<Word32>,
        overflow: *mut Label<LabelBase_2<false>>,
        done: *mut Label<LabelBase<false, Number>>,
    ) where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>:
            Int32AddCheckOverflow<(), (), (), ()> + Goto + BitcastWord32ToSmi<(), (), (), (), (), ()> + BranchAndBind,
        Self: Asm_3<T>,
        T: GeneratingUnreachableOperations + ReduceProjection + CurrentBlock + NewBlock,
    {
        // Check for overflow at the same time that we are smi tagging.
        // Since smi tagging shifts left by one, it's the same as adding value
        // twice.
        let add = <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Int32AddCheckOverflow<
            (),
            (),
            (),
            (),
        >>::int32_add_check_overflow(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
            ConstOrV::<Word32, u32>::from_v(input),
            ConstOrV::<Word32, u32>::from_v(input),
        );
        let check = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::projection::<Word32Pair, 1>(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
            add,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_goto_if::<
            LabelBase_2<false>,
            tuple_0,
            tuple_0,
            tuple_0,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
            ConditionWithHint::new(check, BranchHint::False),
            overflow,
            rt::zeroed!(tuple_0),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_goto::<
            LabelBase<false, Number>,
            *const TupleV<V<Number>>,
            TupleV<V<Number>>,
            TupleV<V<Number>>,
            (),
            U,
        >(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
            done,
            &TupleV::<V<Number>>::from_u_2::<V<Smi>, Smi>(<AssemblerOpInterface<
                ReducerBase<GraphEmitter<StackBottom<T, U>>>,
            > as BitcastWord32ToSmi<(), (), (), (), (), ()>>::bitcast_word32_to_smi(
                rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::projection::<Word32Pair, 0>(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                    add,
                ),
            )),
        );
    }

    #[inline]
    pub unsafe fn allocate_heap_number<T: Copy, U: Copy>(this: *mut Self, value: V<Float64>) -> V<HeapNumber>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: Allocate<HeapNumber, (), ()>
            + WordConstant<(), (), (), ()>
            + StoreFieldImpl<HeapNumber>
            + HeapConstant<Map>,
        Self: Asm_3<T>,
    {
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::allocate_heap_number_with_value(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
            value,
            (*this).factory,
        )
    }

    #[inline]
    pub unsafe fn convert_heap_object_to_float64_or_deopt<T: Copy, U: Copy>(
        this: *mut Self,
        heap_object: V<Object>,
        frame_state: V<EagerFrameState>,
        input_kind: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        feedback: *const FeedbackSource,
        loaded_map: OptionalV<Map>,
    ) -> V<Float64>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: LoadExternalPointer<(), (), (), (), (), ()>
            + ShiftRightLogical
            + ReduceIfReachableComparison<OpIndex, RegisterRepresentation>
            + HeapConstant<Map>
            + ReduceIfReachableDeoptimizeIf<(), (), (), (), (), ()>
            + ReduceIfReachableChangeOrDeopt
            + Goto
            + Branch
            + ReduceIfReachableChange<Word64, WordRepresentation, WordRepresentation, V<Word64>>
            + Resolve<Word64, usize>
            + BitcastHeapObjectToWordPtr
            + ReduceIfReachableComparison<V<Word32>, WordRepresentation>
            + Resolve<Word32, u32>
            + ReduceIfReachableWordBinop<Word32, V<Word32>>
            + Load,
        Self: Asm_3<T>,
        T: GeneratingUnreachableOperations + OutputGraph + Bind + NewBlock + CurrentBlock,
    {
        let mut map = loaded_map.value_or_invalid();
        if !map.base.valid() {
            map = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::load_map_field(
                rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                heap_object,
                SharedFlag::new(false),
            );
        }
        match input_kind {
            ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::Smi
            | ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::NumberOrString => {
                unreachable!();
            }
            ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::AdditiveSafeInteger => {
                let is_number =
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::tagged_equal(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                        V::<MaybeObject>::from_v::<Map>(map),
                        V::<MaybeObject>::from_v::<Map>(<AssemblerOpInterface<
                            ReducerBase<GraphEmitter<StackBottom<T, U>>>,
                        > as HeapConstant<Map>>::heap_constant(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                            FactoryBase::<Factory>::heap_number_map((*this).factory as *mut FactoryBase<Factory>),
                        )),
                    );
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), is_number, frame_state, DeoptimizeReason::NotAHeapNumber, feedback);
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::change_float64_to_additive_safe_integer_or_deopt(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::load_heap_number_value(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), V::<HeapNumber>::cast::<Object>(heap_object)), frame_state, CheckForMinusZeroMode::CheckForMinusZero, *feedback);
            }
            ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::Number => {
                let is_number =
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::tagged_equal(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                        V::<MaybeObject>::from_v::<Map>(map),
                        V::<MaybeObject>::from_v::<Map>(<AssemblerOpInterface<
                            ReducerBase<GraphEmitter<StackBottom<T, U>>>,
                        > as HeapConstant<Map>>::heap_constant(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                            FactoryBase::<Factory>::heap_number_map((*this).factory as *mut FactoryBase<Factory>),
                        )),
                    );
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), is_number, frame_state, DeoptimizeReason::NotAHeapNumber, feedback);
            }
            ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::NumberOrUndefined => {
                {
                    let mut state =
                        rt::room::<ControlFlowHelperIfState<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>();
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_bind_if_not(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::tagged_equal(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), V::<MaybeObject>::from_v::<Map>(map), V::<MaybeObject>::from_v::<Map>(<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as HeapConstant<Map>>::heap_constant(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), FactoryBase::<Factory>::heap_number_map((*this).factory as *mut FactoryBase<Factory>)))), BranchHint::None), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            // TODO(nicohartmann@): Consider a separate DeoptimizeReason.
                            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::tagged_equal(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), V::<MaybeObject>::from_v::<Map>(map), V::<MaybeObject>::from_v::<Map>(<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as HeapConstant<Map>>::heap_constant(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), FactoryBase::<Factory>::undefined_map::<Isolate>((*this).factory as *mut FactoryBase<Factory>)))), frame_state, DeoptimizeReason::NotANumberOrOddball, feedback);
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
            }
            ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::NumberOrBoolean => {
                // TODO(leszeks): Consider checking the boolean oddballs by value,
                // before loading the map.
                let map_int32 =
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::truncate_word_ptr_to_word32(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                        ConstOrV::<Word64, usize>::from_v(<AssemblerOpInterface<
                            ReducerBase<GraphEmitter<StackBottom<T, U>>>,
                        > as BitcastHeapObjectToWordPtr>::bitcast_heap_object_to_word_ptr(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                            V::<HeapObject>::from_v::<Map>(map),
                        )),
                    );
                let is_in_range =
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::uint32_less_than_or_equal(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(AssemblerOpInterface::<
                            ReducerBase<GraphEmitter<StackBottom<T, U>>>,
                        >::word32_sub(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(map_int32),
                            ConstOrV::<Word32, u32>::new(crate::static_roots::BooleanMap),
                        )),
                        ConstOrV::<Word32, u32>::new(
                            crate::static_roots::HeapNumberMap - crate::static_roots::BooleanMap,
                        ),
                    );
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), is_in_range, frame_state, DeoptimizeReason::NotANumberOrBoolean, feedback);
            }
            ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::NumberOrOddball => {
                let number_or_oddball_range = pair::<u32, u32> { first: 1181, second: 1301 };
                let map_int32 =
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::truncate_word_ptr_to_word32(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                        ConstOrV::<Word64, usize>::from_v(<AssemblerOpInterface<
                            ReducerBase<GraphEmitter<StackBottom<T, U>>>,
                        > as BitcastHeapObjectToWordPtr>::bitcast_heap_object_to_word_ptr(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                            V::<HeapObject>::from_v::<Map>(map),
                        )),
                    );
                let is_in_range =
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::uint32_less_than_or_equal(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(AssemblerOpInterface::<
                            ReducerBase<GraphEmitter<StackBottom<T, U>>>,
                        >::word32_sub(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(map_int32),
                            ConstOrV::<Word32, u32>::new(number_or_oddball_range.first),
                        )),
                        ConstOrV::<Word32, u32>::new(
                            number_or_oddball_range.second.wrapping_sub(number_or_oddball_range.first),
                        ),
                    );
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), is_in_range, frame_state, DeoptimizeReason::NotANumberOrOddball, feedback);
            }
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::load_field::<
            Float64,
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
            heap_object,
            &AccessBuilder::for_heap_number_or_oddball_value(),
        )
    }

    #[inline]
    pub unsafe fn load_from_seq_string<T: Copy, U: Copy>(
        this: *mut Self,
        receiver: V<Object>,
        position: V<Word64>,
        onebyte: V<Word32>,
    ) -> V<Word32>
    where
        T: NewBlock + Bind + GeneratingUnreachableOperations + CurrentBlock,
        Self: Asm_3<T>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>:
            Goto + Branch + Load + PhiOpIndex<(), (), ()> + Resolve<Word32, u32>,
    {
        rt::object!(
            Label<LabelBase<false, Word32>>,
            done = Label::<LabelBase<false, Word32>>::construct::<MachineLoweringReducer<Next>, T>(
                this,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        {
            let mut state = rt::room::<ControlFlowHelperIfState<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>();
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                        &raw mut state,
                    );
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), ConditionWithHint::new(onebyte, BranchHint::None), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_goto::<
                        LabelBase<false, Word32>,
                        *const TupleConstOrV<ConstOrV<Word32, u32>>,
                        TupleV<V<Word32>>,
                        TupleConstOrV<ConstOrV<Word32, u32>>,
                        (),
                        U,
                    >(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                        done,
                        &TupleConstOrV::<ConstOrV<Word32, u32>>::new(Self::load_from_seq_one_byte_string::<T, U>(
                            this, receiver, position,
                        )),
                    );
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_goto::<
                        LabelBase<false, Word32>,
                        *const TupleConstOrV<ConstOrV<Word32, u32>>,
                        TupleV<V<Word32>>,
                        TupleConstOrV<ConstOrV<Word32, u32>>,
                        (),
                        U,
                    >(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                        done,
                        &TupleConstOrV::<ConstOrV<Word32, u32>>::new(AssemblerOpInterface::<
                            ReducerBase<GraphEmitter<StackBottom<T, U>>>,
                        >::load_non_array_buffer_element::<Object, Word32>(
                            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                            receiver,
                            &AccessBuilder::for_seq_two_byte_string_character(),
                            position,
                        )),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::control_flow_helper_bind::<
            LabelBase<false, Word32>,
            TupleBoolV<V<Word32>>,
            U,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
            done,
            SourceLocation::current_if_debug(),
        )
        .parts()
        .1;
        result
    }

    #[inline]
    pub unsafe fn migrate_instance_or_deopt<T: Copy, U: Copy>(
        this: *mut Self,
        heap_object: V<HeapObject>,
        heap_object_map: V<Map>,
        frame_state: V<EagerFrameState>,
        feedback: *const FeedbackSource,
    ) where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: LoadExternalPointer<(), (), (), (), (), ()>
            + ShiftRightLogical
            + ReduceIfReachableWordBinop<Word32, V<Word32>>
            + Resolve<Word32, u32>
            + ReduceIfReachableDeoptimizeIf<(), (), (), (), (), ()>
            + ExternalConstant<(), (), (), ()>
            + Word32Constant
            + Call<AnyOrNone>
            + HeapConstant<Code>
            + NoContextConstant
            + ObjectIsSmi
            + Load,
        Self: Asm_3<T>,
        T: GeneratingUnreachableOperations + OutputGraph + Data,
    {
        // If {heap_object_map} is not deprecated, the migration attempt does not
        // make sense.
        let bitfield3 = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::load_field::<
            Word32,
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
            V::<Object>::from_v::<Map>(heap_object_map),
            &AccessBuilder::for_map_bit_field3(),
        );
        let deprecated = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word32_bitwise_and(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
            ConstOrV::<Word32, u32>::from_v(bitfield3),
            ConstOrV::<Word32, u32>::new(<BitField<bool, 24, 1>>::MASK_BOOL),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::deoptimize_if_not_deoptimize_reason::<
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
            deprecated,
            frame_state,
            DeoptimizeReason::WrongMap,
            feedback,
        );
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::call_runtime::<TryMigrateInstanceArguments, Object, { TryMigrateInstance::FUNCTION as i32 }, TryMigrateInstance>(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as NoContextConstant>::no_context_constant(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this))), &TryMigrateInstanceArguments { heap_object });
        // TryMigrateInstance returns a Smi value to signal failure.
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::deoptimize_if_deoptimize_reason::<(), ()>(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
            <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as ObjectIsSmi>::object_is_smi(
                rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
                result,
            ),
            frame_state,
            DeoptimizeReason::InstanceMigrationFailed,
            feedback,
        );
    }

    #[inline]
    pub unsafe fn try_migrate_instance_and_mark_map_as_migration_target<T: Copy, U: Copy>(
        this: *mut Self,
        heap_object: V<HeapObject>,
        heap_object_map: V<Map>,
        frame_state: V<EagerFrameState>,
        feedback: *const FeedbackSource,
    ) where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: LoadExternalPointer<(), (), (), (), (), ()>
            + ShiftRightLogical
            + ReduceIfReachableWordBinop<Word32, V<Word32>>
            + Resolve<Word32, u32>
            + ReduceIfReachableDeoptimizeIf<(), (), (), (), (), ()>
            + ExternalConstant<(), (), (), ()>
            + Word32Constant
            + Call<AnyOrNone>
            + HeapConstant<Code>
            + NoContextConstant
            + Load,
        Self: Asm_3<T>,
        T: GeneratingUnreachableOperations + OutputGraph + Data,
    {
        // If {heap_object_map} is not deprecated, the migration attempt does not
        // make sense.
        let bitfield3 = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::load_field::<
            Word32,
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
            V::<Object>::from_v::<Map>(heap_object_map),
            &AccessBuilder::for_map_bit_field3(),
        );
        let deprecated = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word32_bitwise_and(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
            ConstOrV::<Word32, u32>::from_v(bitfield3),
            ConstOrV::<Word32, u32>::new(<BitField<bool, 24, 1>>::MASK_BOOL),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::deoptimize_if_not_deoptimize_reason::<
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)),
            deprecated,
            frame_state,
            DeoptimizeReason::WrongMap,
            feedback,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::call_runtime::<TryMigrateInstanceAndMarkMapAsMigrationTargetArguments, Object, { TryMigrateInstanceAndMarkMapAsMigrationTarget::FUNCTION as i32 }, TryMigrateInstanceAndMarkMapAsMigrationTarget>(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as NoContextConstant>::no_context_constant(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this))), &TryMigrateInstanceAndMarkMapAsMigrationTargetArguments { heap_object });
    }

    #[inline]
    pub unsafe fn transition_elements_to<T: Copy, U: Copy>(
        this: *mut Self,
        array: V<JSArray>,
        from: ElementsKind,
        to: ElementsKind,
        target_map: Handle<Map>,
    ) where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: StoreFieldImpl<JSArray>
            + HeapConstant<Map>
            + ExternalConstant<(), (), (), ()>
            + Word32Constant
            + Call<AnyOrNone>
            + HeapConstant<Code>
            + NoContextConstant,
        Self: Asm_3<T>,
        T: GeneratingUnreachableOperations + Data + OutputGraph,
    {
        if is_simple_map_change_transition(from, to) {
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::store_field::<JSArray>(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), array, &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)), V::<Any>::from_v::<Map>(<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as HeapConstant<Map>>::heap_constant(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), target_map)));
        } else {
            // Instance migration, call out to the runtime for {array}.
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::call_runtime::<TransitionElementsKindArguments, Object, { RuntimeTransitionElementsKind::FUNCTION as i32 }, RuntimeTransitionElementsKind>(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as NoContextConstant>::no_context_constant(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this))), &TransitionElementsKindArguments { object: V::<HeapObject>::from_v::<JSArray>(array), target_map: <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as HeapConstant<Map>>::heap_constant(rt::base_after::<AssemblerData, _, _>(<Self as Asm_3<T>>::asm(this)), target_map) });
        }
    }
}

impl
    MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>
{
    #[inline]
    pub unsafe fn reduce_change_or_deopt(
        this: *mut Self,
        input: V<Untagged>,
        frame_state: V<EagerFrameState>,
        kind: ChangeOrDeoptOpKind,
        minus_zero_mode: CheckForMinusZeroMode,
        feedback: *const FeedbackSource,
    ) -> V<Untagged> {
        match kind {
            ChangeOrDeoptOpKind::Uint32ToInt32 => {
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(V::<Word32>::cast::<Untagged>(input)),
                        ConstOrV::<Word32, u32>::new(0),
                    ),
                    frame_state,
                    DeoptimizeReason::LostPrecision,
                    feedback,
                );
                input
            }
            ChangeOrDeoptOpKind::Int64ToInt32 => {
                let i64_input = V::<Word64>::cast::<Untagged>(input);
                let i32_ =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_word64_to_word32(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word64, usize>::from_v(i64_input),
                    );
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word64, usize>::from_v(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int64(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_v(i32_),
                            ),
                        ),
                        ConstOrV::<Word64, usize>::from_v(i64_input),
                    ),
                    frame_state,
                    DeoptimizeReason::LostPrecision,
                    feedback,
                );
                V::<Untagged>::from_v::<Word32>(i32_)
            }
            ChangeOrDeoptOpKind::Int64ToAdditiveSafeInteger => {
                let i64_input = V::<Word64>::cast::<Untagged>(input);
                // Check the value actually fits in AdditiveSafeIntegerFeedback.
                // (value - MIN_ADDITIVE_SAFE_INTEGER_FEEDBACK) >> 51 == 0.
                let check_is_zero = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_shift_right_arithmetic_2(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_sub(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(i64_input), ConstOrV::<Word64, usize>::new(MIN_ADDITIVE_SAFE_INTEGER_FEEDBACK as usize))), ConstOrV::<Word32, u32>::new(ADDITIVE_SAFE_INTEGER_FEEDBACK_BIT_LENGTH as u32))), ConstOrV::<Word64, usize>::new(0));
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    check_is_zero,
                    frame_state,
                    DeoptimizeReason::NotAdditiveSafeInteger,
                    feedback,
                );
                V::<Untagged>::from_v::<Word64>(i64_input)
            }
            ChangeOrDeoptOpKind::Uint64ToInt32 => {
                let i64_input = V::<Word64>::cast::<Untagged>(input);
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint64_less_than_or_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word64, usize>::from_v(i64_input),
                        ConstOrV::<Word64, usize>::new(MAX_INT as usize),
                    ),
                    frame_state,
                    DeoptimizeReason::LostPrecision,
                    feedback,
                );
                V::<Untagged>::from_v::<Word32>(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_word64_to_word32(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word64, usize>::from_v(i64_input),
                    ),
                )
            }
            ChangeOrDeoptOpKind::Uint64ToInt64 => {
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint64_less_than_or_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word64, usize>::from_v(V::<Word64>::cast::<Untagged>(input)),
                        ConstOrV::<Word64, usize>::new(isize::MAX as usize),
                    ),
                    frame_state,
                    DeoptimizeReason::LostPrecision,
                    feedback,
                );
                input
            }
            ChangeOrDeoptOpKind::Float64ToInt32 => {
                let f64_input = V::<Float64>::cast::<Untagged>(input);
                let i32_ = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_float64_to_int32_overflow_undefined_2(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(f64_input));
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float64, f64>::from_v(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_float64(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_v(i32_),
                            ),
                        ),
                        ConstOrV::<Float64, f64>::from_v(f64_input),
                    ),
                    frame_state,
                    DeoptimizeReason::LostPrecisionOrNaN,
                    feedback,
                );
                if matches!(minus_zero_mode, CheckForMinusZeroMode::CheckForMinusZero) {
                    // Check if {value} is -0.
                    {
                        let mut state =
                            rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(i32_), ConstOrV::<Word32, u32>::new(0)), BranchHint::False), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                // In case of 0, we need to check the high bits for the IEEE -0
                                // pattern.
                                let check_negative = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_extract_high_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(f64_input))), ConstOrV::<Word32, u32>::new(0));
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<(), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), check_negative, frame_state, DeoptimizeReason::MinusZero, feedback);
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                }
                V::<Untagged>::from_v::<Word32>(i32_)
            }
            ChangeOrDeoptOpKind::Float64ToUint32 => {
                let f64_input = V::<Float64>::cast::<Untagged>(input);
                let ui32 = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_float64_to_uint32_overflow_undefined::<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(f64_input));
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_uint32_to_float64(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(ui32))), ConstOrV::<Float64, f64>::from_v(f64_input)), frame_state, DeoptimizeReason::LostPrecisionOrNaN, feedback);
                if matches!(minus_zero_mode, CheckForMinusZeroMode::CheckForMinusZero) {
                    // Check if {value} is -0.
                    {
                        let mut state =
                            rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(ui32), ConstOrV::<Word32, u32>::new(0)), BranchHint::False), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                // In case of 0, we need to check the high bits for the IEEE -0
                                // pattern.
                                let check_negative = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_extract_high_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(f64_input))), ConstOrV::<Word32, u32>::new(0));
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<(), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), check_negative, frame_state, DeoptimizeReason::MinusZero, feedback);
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                }
                V::<Untagged>::from_v::<Word32>(ui32)
            }
            ChangeOrDeoptOpKind::Float64ToAdditiveSafeInteger => {
                let f64_input = V::<Float64>::cast::<Untagged>(input);
                let i64_ = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_float64_to_int64_overflow_to_min(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(f64_input));
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float64, f64>::from_v(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int64_to_float64(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word64, usize>::from_v(i64_),
                            ),
                        ),
                        ConstOrV::<Float64, f64>::from_v(f64_input),
                    ),
                    frame_state,
                    DeoptimizeReason::LostPrecisionOrNaN,
                    feedback,
                );
                if matches!(minus_zero_mode, CheckForMinusZeroMode::CheckForMinusZero) {
                    // Check if {value} is -0.
                    {
                        let mut state =
                            rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(i64_), ConstOrV::<Word64, usize>::new(0)), BranchHint::False), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                // In case of 0, we need to check the high bits for the IEEE -0
                                // pattern.
                                let check_negative = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_extract_high_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(f64_input))), ConstOrV::<Word32, u32>::new(0));
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<(), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), check_negative, frame_state, DeoptimizeReason::MinusZero, feedback);
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                }
                // Check the value actually fits in AdditiveSafeIntegerFeedback.
                // (value - MIN_ADDITIVE_SAFE_INTEGER_FEEDBACK) >> 51 == 0.
                let check_is_zero = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_shift_right_arithmetic_2(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_sub(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(i64_), ConstOrV::<Word64, usize>::new(MIN_ADDITIVE_SAFE_INTEGER_FEEDBACK as usize))), ConstOrV::<Word32, u32>::new(ADDITIVE_SAFE_INTEGER_FEEDBACK_BIT_LENGTH as u32))), ConstOrV::<Word64, usize>::new(0));
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    check_is_zero,
                    frame_state,
                    DeoptimizeReason::NotAdditiveSafeInteger,
                    feedback,
                );
                V::<Untagged>::from_v::<Word64>(i64_)
            }
            ChangeOrDeoptOpKind::Float64ToInt64 => {
                let f64_input = V::<Float64>::cast::<Untagged>(input);
                let i64_ = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_float64_to_int64_overflow_to_min(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(f64_input));
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float64, f64>::from_v(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int64_to_float64(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word64, usize>::from_v(i64_),
                            ),
                        ),
                        ConstOrV::<Float64, f64>::from_v(f64_input),
                    ),
                    frame_state,
                    DeoptimizeReason::LostPrecisionOrNaN,
                    feedback,
                );
                if matches!(minus_zero_mode, CheckForMinusZeroMode::CheckForMinusZero) {
                    // Check if {value} is -0.
                    {
                        let mut state =
                            rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(i64_), ConstOrV::<Word64, usize>::new(0)), BranchHint::False), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                // In case of 0, we need to check the high bits for the IEEE -0
                                // pattern.
                                let check_negative = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_extract_high_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(f64_input))), ConstOrV::<Word32, u32>::new(0));
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<(), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), check_negative, frame_state, DeoptimizeReason::MinusZero, feedback);
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                }
                V::<Untagged>::from_v::<Word64>(i64_)
            }
            ChangeOrDeoptOpKind::Float64ToUint64 => {
                let f64_input = V::<Float64>::cast::<Untagged>(input);
                let ui64 = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_float64_to_uint64_overflow_to_min(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(f64_input));
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_uint64_to_float64(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(ui64))), ConstOrV::<Float64, f64>::from_v(f64_input)), frame_state, DeoptimizeReason::LostPrecisionOrNaN, feedback);
                if matches!(minus_zero_mode, CheckForMinusZeroMode::CheckForMinusZero) {
                    // Check if {value} is -0.
                    {
                        let mut state =
                            rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(ui64), ConstOrV::<Word64, usize>::new(0)), BranchHint::False), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                // In case of 0, we need to check the high bits for the IEEE -0
                                // pattern.
                                let check_negative = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_extract_high_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(f64_input))), ConstOrV::<Word32, u32>::new(0));
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<(), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), check_negative, frame_state, DeoptimizeReason::MinusZero, feedback);
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                }
                V::<Untagged>::from_v::<Word64>(ui64)
            }
            ChangeOrDeoptOpKind::Int32ToUint64 => {
                let v32 = V::<Word32>::cast::<Untagged>(input);
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(v32),
                        ConstOrV::<Word32, u32>::new(0),
                    ),
                    frame_state,
                    DeoptimizeReason::OutOfBounds,
                    feedback,
                );
                V::<Untagged>::from_v::<Word64>(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_uint32_to_uint64(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(v32),
                    ),
                )
            }
            ChangeOrDeoptOpKind::Int64ToUint64 => {
                let v64 = V::<Word64>::cast::<Untagged>(input);
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int64_less_than(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word64, usize>::from_v(v64),
                        ConstOrV::<Word64, usize>::new(0),
                    ),
                    frame_state,
                    DeoptimizeReason::OutOfBounds,
                    feedback,
                );
                V::<Untagged>::from_v::<Word64>(v64)
            }
            ChangeOrDeoptOpKind::Float64NotHole => {
                let f64_input = V::<Float64>::cast::<Untagged>(input);
                // First check whether {value} is a NaN at all...
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if_not(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(f64_input), ConstOrV::<Float64, f64>::from_v(f64_input)), BranchHint::True), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            // ...and only if {value} is a NaN, perform the expensive bit
                            // check. See http://crbug.com/v8/8264 for details.
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<(), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_extract_high_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(f64_input))), ConstOrV::<Word32, u32>::new(HOLE_NAN_UPPER32)), frame_state, DeoptimizeReason::Hole, feedback);
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<(), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_extract_high_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(f64_input))), ConstOrV::<Word32, u32>::new(UNDEFINED_NAN_UPPER32)), frame_state, DeoptimizeReason::Hole, feedback);
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                input
            }
        }
    }

    #[inline]
    pub unsafe fn reduce_object_is(
        this: *mut Self,
        input: V<Object>,
        kind: ObjectIsOpKind,
        input_assumptions: ObjectIsOpInputAssumptions,
    ) -> V<Word32> {
        match kind {
            ObjectIsOpKind::BigInt | ObjectIsOpKind::BigInt64 => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                if !matches!(input_assumptions, ObjectIsOpInputAssumptions::BigInt) {
                    if Self::needs_heap_object_check(this, input_assumptions) {
                        // Check for Smi.
                        goto_if_2!(
                            this,
                            ConditionWithHint::new(
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_smi(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    input
                                ),
                                BranchHint::None
                            ),
                            done,
                            0
                        );
                    }
                    // Check for BigInt.
                    let map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        input,
                        SharedFlag::new(false),
                    );
                    let is_bigint_map =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::<MaybeObject>::from_v::<Map>(map),
                            V::<MaybeObject>::from_v::<Map>(
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<
                                    Map,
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
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    FactoryBase::<Factory>::bigint_map::<Isolate>(
                                        (*this).factory as *mut FactoryBase<Factory>,
                                    ),
                                ),
                            ),
                        );
                    goto_if_not_2!(this, ConditionWithHint::new(is_bigint_map, BranchHint::None), done, 0);
                }
                if matches!(kind, ObjectIsOpKind::BigInt) {
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                        LabelBase<false, Word32>,
                        *const TupleConstOrV<ConstOrV<Word32, u32>>,
                        TupleV<V<Word32>>,
                        TupleConstOrV<ConstOrV<Word32, u32>>,
                        (),
                        List1MachineLoweringReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        done,
                        &TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(1),
                    );
                } else {
                    // We have to perform check for BigInt64 range.
                    let bitfield = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                        Word32,
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        input,
                        &AccessBuilder::for_bigint_bitfield(),
                    );
                    goto_if_2!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_v(bitfield),
                                ConstOrV::<Word32, u32>::new(0)
                            ),
                            BranchHint::None
                        ),
                        done,
                        1
                    );
                    // Length must be 1.
                    let length_field =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(bitfield),
                            ConstOrV::<Word32, u32>::new(BIT_FIELD_MASK_8),
                        );
                    goto_if_not_2!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_v(length_field),
                                ConstOrV::<Word32, u32>::new(1 << BIT_FIELD_SHIFT_8)
                            ),
                            BranchHint::None
                        ),
                        done,
                        0
                    );
                    // Check if it fits in 64 bit signed int.
                    let lsd = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                        Word64,
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        input,
                        &AccessBuilder::for_bigint_least_significant_digit64(),
                    );
                    let magnitude_check =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint64_less_than_or_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word64, usize>::from_v(lsd),
                            ConstOrV::<Word64, usize>::new(isize::MAX as usize),
                        );
                    goto_if_2!(this, ConditionWithHint::new(magnitude_check, BranchHint::None), done, 1);
                    // The BigInt probably doesn't fit into signed int64. The only
                    // exception is int64_t::min. We check for this.
                    let sign = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(bitfield),
                        ConstOrV::<Word32, u32>::new(<BitField<bool, 0, 1>>::MASK_BOOL),
                    );
                    let sign_check = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(sign),
                        ConstOrV::<Word32, u32>::new(<BitField<bool, 0, 1>>::MASK_BOOL),
                    );
                    goto_if_not_2!(this, ConditionWithHint::new(sign_check, BranchHint::None), done, 0);
                    let min_check = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word64, usize>::from_v(lsd),
                        ConstOrV::<Word64, usize>::new(isize::MIN as usize),
                    );
                    goto_if_2!(this, ConditionWithHint::new(min_check, BranchHint::None), done, 1);
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                        LabelBase<false, Word32>,
                        *const TupleConstOrV<ConstOrV<Word32, u32>>,
                        TupleV<V<Word32>>,
                        TupleConstOrV<ConstOrV<Word32, u32>>,
                        (),
                        List1MachineLoweringReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        done,
                        &TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(0),
                    );
                }
                let result =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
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
            ObjectIsOpKind::Undetectable
            | ObjectIsOpKind::Callable
            | ObjectIsOpKind::Constructor
            | ObjectIsOpKind::DetectableCallable
            | ObjectIsOpKind::NonCallable
            | ObjectIsOpKind::Receiver
            | ObjectIsOpKind::ReceiverOrNullOrUndefined => {
                if kind == ObjectIsOpKind::Undetectable {
                    if Self::depend_on_no_undetectable_objects_protector(this) {
                        let is_undefined =
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::<MaybeObject>::from_v::<Object>(input),
                                V::<MaybeObject>::from_v::<Undefined>(
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<
                                        Undefined,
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
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        FactoryBase::<Factory>::undefined_value(
                                            (*this).factory as *mut FactoryBase<Factory>,
                                        ),
                                    ),
                                ),
                            );
                        let is_null = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::<MaybeObject>::from_v::<Object>(input),
                            V::<MaybeObject>::from_v::<Null>(
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<
                                    Null,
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
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    FactoryBase::<Factory>::null_value((*this).factory as *mut FactoryBase<Factory>),
                                ),
                            ),
                        );
                        return AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_or(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(is_undefined),
                            ConstOrV::<Word32, u32>::from_v(is_null),
                        );
                    }
                }
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // Check for Smi if necessary.
                if Self::needs_heap_object_check(this, input_assumptions) {
                    goto_if_2!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                input
                            ),
                            BranchHint::False
                        ),
                        done,
                        0
                    );
                }
                // Fast check for null_or_undefined before loading the map, if helpful.
                if matches!(kind, ObjectIsOpKind::ReceiverOrNullOrUndefined) {
                    goto_if_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint32_less_than_or_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_word_ptr_to_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::bitcast_heap_object_to_word_ptr::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<HeapObject>::cast::<Object>(input))))), ConstOrV::<Word32, u32>::new(crate::static_roots::NullValue)), BranchHint::None), done, 1);
                }
                // Load bitfield from map.
                let map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    input,
                    SharedFlag::new(false),
                );
                let bitfield = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                    Word32,
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_v::<Map>(map),
                    &AccessBuilder::for_map_bit_field(),
                );
                let mut check = V::<Word32>::new();
                match kind {
                    ObjectIsOpKind::Callable => {
                        check = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::new(BitField::<bool, 0, 1, u8>::MASK_BOOL as u32),
                            ConstOrV::<Word32, u32>::from_v(
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_v(bitfield),
                                    ConstOrV::<Word32, u32>::new(BitField::<bool, 0, 1, u8>::MASK_BOOL as u32),
                                ),
                            ),
                        );
                    }
                    ObjectIsOpKind::Constructor => {
                        check = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::new(BitField::<bool, 5, 1, u8>::MASK_BOOL as u32),
                            ConstOrV::<Word32, u32>::from_v(
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_v(bitfield),
                                    ConstOrV::<Word32, u32>::new(BitField::<bool, 5, 1, u8>::MASK_BOOL as u32),
                                ),
                            ),
                        );
                    }
                    ObjectIsOpKind::DetectableCallable => {
                        check = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::new(BitField::<bool, 0, 1, u8>::MASK_BOOL as u32),
                            ConstOrV::<Word32, u32>::from_v(
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_v(bitfield),
                                    ConstOrV::<Word32, u32>::new(
                                        BitField::<bool, 0, 1, u8>::MASK_BOOL as u32
                                            | BitField::<bool, 1, 1, u8>::MASK_BOOL as u32,
                                    ),
                                ),
                            ),
                        );
                    }
                    ObjectIsOpKind::NonCallable | ObjectIsOpKind::Receiver => {
                        if kind == ObjectIsOpKind::NonCallable {
                            check = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::new(0), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(bitfield), ConstOrV::<Word32, u32>::new(BitField::<bool, 0, 1, u8>::MASK_BOOL as u32))));
                            goto_if_not_2!(this, ConditionWithHint::new(check, BranchHint::None), done, 0);
                        }
                        check = Self::js_any_is_not_primitive_heap_object::<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >(this, input, map);
                    }
                    ObjectIsOpKind::ReceiverOrNullOrUndefined => {
                        // Null and Undefined have already been checked before loading the
                        // map.
                        check = Self::js_any_is_not_primitive_heap_object::<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >(this, input, map);
                    }
                    ObjectIsOpKind::Undetectable => {
                        check = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::new(BitField::<bool, 1, 1, u8>::MASK_BOOL as u32),
                            ConstOrV::<Word32, u32>::from_v(
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_v(bitfield),
                                    ConstOrV::<Word32, u32>::new(BitField::<bool, 1, 1, u8>::MASK_BOOL as u32),
                                ),
                            ),
                        );
                    }
                    _ => {
                        unreachable!();
                    }
                }
                goto_2!(this, done, check);
                let result =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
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
            ObjectIsOpKind::Smi => {
                // If we statically know that this is a heap object, it cannot be a Smi.
                if !Self::needs_heap_object_check(this, input_assumptions) {
                    return AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_constant_i32_3(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        0,
                    );
                }
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_smi(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    input,
                )
            }
            ObjectIsOpKind::Number => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // Check for Smi if necessary.
                if Self::needs_heap_object_check(this, input_assumptions) {
                    goto_if_2!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                input
                            ),
                            BranchHint::None
                        ),
                        done,
                        1
                    );
                }
                let map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    input,
                    SharedFlag::new(false),
                );
                goto_2!(
                    this,
                    done,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<MaybeObject>::from_v::<Map>(map),
                        V::<MaybeObject>::from_v::<Map>(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<
                                Map,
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
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                FactoryBase::<Factory>::heap_number_map((*this).factory as *mut FactoryBase<Factory>)
                            )
                        )
                    )
                );
                let result =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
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
            ObjectIsOpKind::NumberOrUndefined => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // Check for Smi if necessary.
                if Self::needs_heap_object_check(this, input_assumptions) {
                    goto_if_2!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                input
                            ),
                            BranchHint::None
                        ),
                        done,
                        1
                    );
                }
                let map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    input,
                    SharedFlag::new(false),
                );
                goto_if_2!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::<MaybeObject>::from_v::<Map>(map),
                            V::<MaybeObject>::from_v::<Map>(
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<
                                    Map,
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
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    FactoryBase::<Factory>::heap_number_map(
                                        (*this).factory as *mut FactoryBase<Factory>
                                    )
                                )
                            )
                        ),
                        BranchHint::None
                    ),
                    done,
                    1
                );
                goto_2!(
                    this,
                    done,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<MaybeObject>::from_v::<Map>(map),
                        V::<MaybeObject>::from_v::<Map>(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<
                                Map,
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
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                FactoryBase::<Factory>::undefined_map::<Isolate>(
                                    (*this).factory as *mut FactoryBase<Factory>
                                )
                            )
                        )
                    )
                );
                let result =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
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
            ObjectIsOpKind::NumberFitsInt32 => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // Check for Smi if necessary.
                if Self::needs_heap_object_check(this, input_assumptions) {
                    goto_if_2!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                input
                            ),
                            BranchHint::None
                        ),
                        done,
                        1
                    );
                }
                let map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    input,
                    SharedFlag::new(false),
                );
                goto_if_not_2!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::<MaybeObject>::from_v::<Map>(map),
                            V::<MaybeObject>::from_v::<Map>(
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<
                                    Map,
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
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    FactoryBase::<Factory>::heap_number_map(
                                        (*this).factory as *mut FactoryBase<Factory>
                                    )
                                )
                            )
                        ),
                        BranchHint::None
                    ),
                    done,
                    0
                );
                goto_2!(
                    this,
                    done,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_is::<
                        FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_heap_number_value(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::<HeapNumber>::cast::<Object>(input)
                        ),
                        NumericKind::Int32
                    )
                );
                let result =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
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
            ObjectIsOpKind::NumberOrBigInt => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // Check for Smi if necessary.
                if Self::needs_heap_object_check(this, input_assumptions) {
                    goto_if_2!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                input
                            ),
                            BranchHint::None
                        ),
                        done,
                        1
                    );
                }
                let map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    input,
                    SharedFlag::new(false),
                );
                goto_if_2!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::<MaybeObject>::from_v::<Map>(map),
                            V::<MaybeObject>::from_v::<Map>(
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<
                                    Map,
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
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    FactoryBase::<Factory>::heap_number_map(
                                        (*this).factory as *mut FactoryBase<Factory>
                                    )
                                )
                            )
                        ),
                        BranchHint::None
                    ),
                    done,
                    1
                );
                goto_2!(
                    this,
                    done,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<MaybeObject>::from_v::<Map>(map),
                        V::<MaybeObject>::from_v::<Map>(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<
                                Map,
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
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                FactoryBase::<Factory>::bigint_map::<Isolate>(
                                    (*this).factory as *mut FactoryBase<Factory>
                                )
                            )
                        )
                    )
                );
                let result =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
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
            ObjectIsOpKind::StringOrOddball => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // Check for Smi if necessary.
                if Self::needs_heap_object_check(this, input_assumptions) {
                    goto_if_2!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                input
                            ),
                            BranchHint::None
                        ),
                        done,
                        0
                    );
                }
                let map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    input,
                    SharedFlag::new(false),
                );
                let instance_type =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_instance_type_field(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        map,
                    );
                goto_if_2!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(instance_type),
                            ConstOrV::<Word32, u32>::new(instance_types::ODDBALL_TYPE as u32)
                        ),
                        BranchHint::None
                    ),
                    done,
                    1
                );
                goto_2!(
                    this,
                    done,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_string_map(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<HeapObject>::from_v::<Map>(map)
                    )
                );
                let result =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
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
            ObjectIsOpKind::String => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // Check for Smi if necessary.
                if Self::needs_heap_object_check(this, input_assumptions) {
                    goto_if_2!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                input
                            ),
                            BranchHint::None
                        ),
                        done,
                        0
                    );
                }
                let map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    input,
                    SharedFlag::new(false),
                );
                goto_2!(
                    this,
                    done,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_string_map(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<HeapObject>::from_v::<Map>(map)
                    )
                );
                let result =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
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
            ObjectIsOpKind::Symbol => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // Check for Smi if necessary.
                if Self::needs_heap_object_check(this, input_assumptions) {
                    goto_if_2!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                input
                            ),
                            BranchHint::None
                        ),
                        done,
                        0
                    );
                }
                let map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    input,
                    SharedFlag::new(false),
                );
                goto_2!(this, done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_word_ptr_to_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::bitcast_heap_object_to_word_ptr::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<HeapObject>::from_v::<Map>(map))))), ConstOrV::<Word32, u32>::new(crate::static_roots::SymbolMap)));
                let result =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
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
            ObjectIsOpKind::ArrayBufferView => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // Check for Smi if necessary.
                if Self::needs_heap_object_check(this, input_assumptions) {
                    goto_if_2!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                input
                            ),
                            BranchHint::None
                        ),
                        done,
                        0
                    );
                }
                // Load instance type from map.
                let map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    input,
                    SharedFlag::new(false),
                );
                let instance_type =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_instance_type_field(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        map,
                    );
                let mut check: V<Word32> = match kind {
                    ObjectIsOpKind::ArrayBufferView => {
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint32_less_than(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_sub(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_v(instance_type),
                                    ConstOrV::<Word32, u32>::new(
                                        instance_types::FIRST_JS_ARRAY_BUFFER_VIEW_TYPE as u32,
                                    ),
                                ),
                            ),
                            ConstOrV::<Word32, u32>::new(
                                (instance_types::LAST_JS_ARRAY_BUFFER_VIEW_TYPE as u32)
                                    .wrapping_sub(instance_types::FIRST_JS_ARRAY_BUFFER_VIEW_TYPE as u32)
                                    .wrapping_add(1),
                            ),
                        )
                    }
                    _ => unreachable!(),
                };
                goto_2!(this, done, check);
                let result =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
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
            ObjectIsOpKind::InternalizedString => {
                // Load instance type from map.
                let map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    input,
                    SharedFlag::new(false),
                );
                let instance_type =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_instance_type_field(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        map,
                    );
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(instance_type),
                            ConstOrV::<Word32, u32>::new(IS_NOT_STRING_MASK | IS_NOT_INTERNALIZED_MASK),
                        ),
                    ),
                    ConstOrV::<Word32, u32>::new(kInternalizedTag),
                )
            }
            ObjectIsOpKind::StringOrStringWrapper => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // Check for Smi if necessary.
                if Self::needs_heap_object_check(this, input_assumptions) {
                    goto_if_2!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                input
                            ),
                            BranchHint::None
                        ),
                        done,
                        0
                    );
                }
                // Load instance type from map.
                let map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    input,
                    SharedFlag::new(false),
                );
                let instance_type =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_instance_type_field(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        map,
                    );
                goto_if_2!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint32_less_than(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(instance_type),
                            ConstOrV::<Word32, u32>::new(instance_types::FIRST_NONSTRING_TYPE as u32)
                        ),
                        BranchHint::None
                    ),
                    done,
                    1
                );
                goto_if_not_2!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(instance_type),
                            ConstOrV::<Word32, u32>::new(instance_types::JS_PRIMITIVE_WRAPPER_TYPE as u32)
                        ),
                        BranchHint::None
                    ),
                    done,
                    0
                );
                let bitfield2 = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                    Word32,
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_v::<Map>(map),
                    &AccessBuilder::for_map_bit_field2(),
                );
                let elements_kind =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(bitfield2),
                        ConstOrV::<Word32, u32>::new(BitField::<ElementsKind, 2, 6, u8>::MASK_ELEMENTS_KIND as u32),
                    );
                goto_if_2!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::new(
                                ((ElementsKind::FAST_STRING_WRAPPER_ELEMENTS as i32) << BIT_FIELD_SHIFT_2) as u32
                            ),
                            ConstOrV::<Word32, u32>::from_v(elements_kind)
                        ),
                        BranchHint::None
                    ),
                    done,
                    1
                );
                let mut check = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::new(
                        ((ElementsKind::SLOW_STRING_WRAPPER_ELEMENTS as i32) << BIT_FIELD_SHIFT_2) as u32,
                    ),
                    ConstOrV::<Word32, u32>::from_v(elements_kind),
                );
                goto_2!(this, done, check);
                let result =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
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
        }
    }

    #[inline]
    pub unsafe fn reduce_float_is(
        this: *mut Self,
        value: V<Float>,
        kind: NumericKind,
        rep: FloatRepresentation,
    ) -> V<Word32> {
        if eq(rep.base.base, FloatRepresentation::float32().base.base) {
            match kind {
                NumericKind::Finite => {
                    let value_f32 = V::<Float32>::cast::<Float>(value);
                    let diff = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float32_sub::<
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float32, f32>::from_v(value_f32),
                        ConstOrV::<Float32, f32>::from_v(value_f32),
                    );
                    return AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float32_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float32, f32>::from_v(diff),
                        ConstOrV::<Float32, f32>::from_v(diff),
                    );
                }
                _ => {
                    unreachable!();
                }
            }
        }
        let value_f64 = V::<Float64>::cast::<Float>(value);
        match kind {
            NumericKind::Float64Hole => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // First check whether {value} is a NaN at all...
                goto_if_2!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Float64, f64>::from_v(value_f64),
                            ConstOrV::<Float64, f64>::from_v(value_f64)
                        ),
                        BranchHint::True
                    ),
                    done,
                    0
                );
                // ...and only if {value} is a NaN, perform the expensive bit
                // check. See http://crbug.com/v8/8264 for details.
                goto_2!(this, done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_extract_high_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(value_f64))), ConstOrV::<Word32, u32>::new(HOLE_NAN_UPPER32)));
                let result =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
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
            NumericKind::Float64Undefined => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // First check whether {value} is a NaN at all...
                goto_if_2!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Float64, f64>::from_v(value_f64),
                            ConstOrV::<Float64, f64>::from_v(value_f64)
                        ),
                        BranchHint::True
                    ),
                    done,
                    0
                );
                // ...and only if {value} is a NaN, perform the expensive bit
                // check. See http://crbug.com/v8/8264 for details.
                goto_2!(this, done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_extract_high_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(value_f64))), ConstOrV::<Word32, u32>::new(UNDEFINED_NAN_UPPER32)));
                let result =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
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
            NumericKind::Float64UndefinedOrHole => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // First check whether {value} is a NaN at all...
                goto_if_2!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Float64, f64>::from_v(value_f64),
                            ConstOrV::<Float64, f64>::from_v(value_f64)
                        ),
                        BranchHint::True
                    ),
                    done,
                    0
                );
                // ...and only if {value} is a NaN, perform the expensive bit
                // check. See http://crbug.com/v8/8264 for details.
                let hi =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_extract_high_word32(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float64, f64>::from_v(value_f64),
                    );
                goto_if_2!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(hi),
                            ConstOrV::<Word32, u32>::new(UNDEFINED_NAN_UPPER32)
                        ),
                        BranchHint::None
                    ),
                    done,
                    1
                );
                goto_2!(
                    this,
                    done,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(hi),
                        ConstOrV::<Word32, u32>::new(HOLE_NAN_UPPER32)
                    )
                );
                let result =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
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
            NumericKind::Finite => {
                let diff =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_sub::<(), (), (), ()>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float64, f64>::from_v(value_f64),
                        ConstOrV::<Float64, f64>::from_v(value_f64),
                    );
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_v(diff),
                    ConstOrV::<Float64, f64>::from_v(diff),
                )
            }
            NumericKind::Integer => {
                let trunc = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_round_to_zero::<
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_v(value_f64),
                );
                let diff =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_sub::<(), (), (), ()>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float64, f64>::from_v(value_f64),
                        ConstOrV::<Float64, f64>::from_v(trunc),
                    );
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_v(diff),
                    ConstOrV::<Float64, f64>::new(0.0),
                )
            }
            NumericKind::SafeInteger => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                let trunc = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_round_to_zero::<
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_v(value_f64),
                );
                let diff =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_sub::<(), (), (), ()>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float64, f64>::from_v(value_f64),
                        ConstOrV::<Float64, f64>::from_v(trunc),
                    );
                goto_if_not_2!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Float64, f64>::from_v(diff),
                            ConstOrV::<Float64, f64>::new(0.0)
                        ),
                        BranchHint::None
                    ),
                    done,
                    0
                );
                let in_range =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_less_than_or_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float64, f64>::from_v(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_abs::<
                                (),
                                (),
                                (),
                                (),
                                (),
                                (),
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Float64, f64>::from_v(trunc),
                            ),
                        ),
                        ConstOrV::<Float64, f64>::new(MAX_SAFE_INTEGER),
                    );
                goto_2!(this, done, in_range);
                let result =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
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
            NumericKind::Int32 => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                let v32 = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_float64_to_int32_overflow_undefined_2(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(value_f64));
                goto_if_not_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(value_f64), ConstOrV::<Float64, f64>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_float64(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(v32)))), BranchHint::None), done, 0);
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(v32), ConstOrV::<Word32, u32>::new(0)), BranchHint::None), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            // Checking -0.
                            goto_if_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_extract_high_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(value_f64))), ConstOrV::<Word32, u32>::new(0)), BranchHint::None), done, 0);
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                    LabelBase<false, Word32>,
                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                    TupleV<V<Word32>>,
                    TupleConstOrV<ConstOrV<Word32, u32>>,
                    (),
                    List1MachineLoweringReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    done,
                    &TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(1),
                );
                let result =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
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
            NumericKind::Smi => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                let v32 = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_float64_to_int32_overflow_undefined_2(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(value_f64));
                goto_if_not_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(value_f64), ConstOrV::<Float64, f64>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_float64(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(v32)))), BranchHint::None), done, 0);
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(v32), ConstOrV::<Word32, u32>::new(0)), BranchHint::None), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            // Checking -0.
                            goto_if_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_extract_high_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(value_f64))), ConstOrV::<Word32, u32>::new(0)), BranchHint::None), done, 0);
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                let add =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_add_check_overflow_2::<
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                        >,
                        GraphEmitter<
                            StackBottom<
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                List1MachineLoweringReducer,
                            >,
                        >,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(v32),
                        ConstOrV::<Word32, u32>::from_v(v32),
                    );
                let overflow = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::projection::<
                    Word32Pair,
                    1,
                >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), add);
                goto_if_2!(this, ConditionWithHint::new(overflow, BranchHint::None), done, 0);
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                    LabelBase<false, Word32>,
                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                    TupleV<V<Word32>>,
                    TupleConstOrV<ConstOrV<Word32, u32>>,
                    (),
                    List1MachineLoweringReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    done,
                    &TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(1),
                );
                let result =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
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
            NumericKind::MinusZero => {
                if is64() {
                    let value64 =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::bitcast_float64_to_word64(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Float64, f64>::from_v(value_f64),
                        );
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word64, usize>::from_v(value64),
                        ConstOrV::<Word64, usize>::new(MINUS_ZERO_BITS as usize),
                    )
                } else {
                    rt::object!(
                        Label<LabelBase<false, Word32>>,
                        done = Label::<LabelBase<false, Word32>>::construct::<
                            MachineLoweringReducer<
                                FastApiCallLoweringReducer<
                                    VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                                >,
                            >,
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        >(
                            this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                        )
                    );
                    let value_lo =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_extract_low_word32(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Float64, f64>::from_v(value_f64),
                        );
                    goto_if_not_2!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_v(value_lo),
                                ConstOrV::<Word32, u32>::new(MINUS_ZERO_LO_BITS as u32)
                            ),
                            BranchHint::None
                        ),
                        done,
                        0
                    );
                    let value_hi =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_extract_high_word32(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Float64, f64>::from_v(value_f64),
                        );
                    goto_2!(
                        this,
                        done,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(value_hi),
                            ConstOrV::<Word32, u32>::new(MINUS_ZERO_HI_BITS as u32)
                        )
                    );
                    let result =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                            LabelBase<false, Word32>,
                            TupleBoolV<V<Word32>>,
                            List1MachineLoweringReducer,
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            done,
                            SourceLocation::current_if_debug(),
                        )
                        .parts()
                        .1;
                    result
                }
            }
            NumericKind::NaN => {
                let diff = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float64, f64>::from_v(value_f64),
                    ConstOrV::<Float64, f64>::from_v(value_f64),
                );
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(diff),
                    ConstOrV::<Word32, u32>::new(0),
                )
            }
        }
    }

    #[inline]
    pub unsafe fn reduce_object_is_numeric_value(
        this: *mut Self,
        input: V<Object>,
        kind: NumericKind,
        input_rep: FloatRepresentation,
    ) -> V<Word32> {
        rt::object!(
            Label<LabelBase<false, Word32>>,
            done = Label::<LabelBase<false, Word32>>::construct::<
                MachineLoweringReducer<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        match kind {
            NumericKind::Finite
            | NumericKind::Integer
            | NumericKind::SafeInteger
            | NumericKind::Int32
            | NumericKind::Smi => {
                goto_if_2!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_smi(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            input
                        ),
                        BranchHint::None
                    ),
                    done,
                    1
                );
            }
            NumericKind::MinusZero | NumericKind::NaN => {
                goto_if_2!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_smi(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            input
                        ),
                        BranchHint::None
                    ),
                    done,
                    0
                );
            }
            NumericKind::Float64Hole | NumericKind::Float64Undefined | NumericKind::Float64UndefinedOrHole => {
                unreachable!();
            }
        }
        let map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            input,
            SharedFlag::new(false),
        );
        goto_if_not_2!(
            this,
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<MaybeObject>::from_v::<Map>(map),
                    V::<MaybeObject>::from_v::<Map>(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<
                            Map,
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
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            FactoryBase::<Factory>::heap_number_map((*this).factory as *mut FactoryBase<Factory>)
                        )
                    )
                ),
                BranchHint::None
            ),
            done,
            0
        );
        let value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_heap_number_value(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::<HeapNumber>::cast::<Object>(input),
        );
        goto_2!(
            this,
            done,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_is::<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), value, kind)
        );
        let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
            LabelBase<false, Word32>,
            TupleBoolV<V<Word32>>,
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
    pub unsafe fn reduce_convert(
        this: *mut Self,
        input: V<Object>,
        from: ConvertOpKind,
        to: ConvertOpKind,
    ) -> V<Object> {
        match to {
            ConvertOpKind::Number => {
                if matches!(from, ConvertOpKind::PlainPrimitive) {
                    V::<Object>::from_v::<Number>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_plain_primitive_to_number(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &PlainPrimitiveToNumberArguments { input: V::<UnionBooleanSmi>::cast::<Object>(input) }))
                } else {
                    V::<Object>::from_v::<Number>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_string_to_number(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &StringToNumberArguments { input: V::<String>::cast::<Object>(input) }))
                }
            }
            ConvertOpKind::Boolean => V::<Object>::from_v::<Boolean>(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_to_boolean(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &ToBooleanArguments { input },
                ),
            ),
            ConvertOpKind::String => V::<Object>::from_v::<String>(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_number_to_string(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &NumberToStringArguments { input: V::<Number>::cast::<Object>(input) },
                ),
            ),
            ConvertOpKind::Smi => {
                rt::object!(
                    Label<LabelBase<false, Smi>>,
                    done = Label::<LabelBase<false, Smi>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<
                    LabelBase<false, Smi>,
                    *const TupleConstOrV<ConstOrV<Smi, TaggedSmi>>,
                    TupleV<V<Smi>>,
                    TupleConstOrV<ConstOrV<Smi, TaggedSmi>>,
                    (),
                    List1MachineLoweringReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            input,
                        ),
                        BranchHint::True,
                    ),
                    done,
                    &TupleConstOrV::<ConstOrV<Smi, TaggedSmi>>::new(V::<Smi>::cast::<Object>(input)),
                );
                let value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                    Float64,
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    input,
                    &AccessBuilder::for_heap_number_or_oddball_value(),
                );
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<LabelBase<false, Smi>, *const TupleConstOrV<ConstOrV<Smi, TaggedSmi>>, TupleV<V<Smi>>, TupleConstOrV<ConstOrV<Smi, TaggedSmi>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Smi, TaggedSmi>>::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tag_smi::<(), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::reversible_float64_to_int32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(value))))));
                let result =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        LabelBase<false, Smi>,
                        TupleBoolV<V<Smi>>,
                        List1MachineLoweringReducer,
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                V::<Object>::from_v::<Smi>(result)
            }
            ConvertOpKind::HeapObject => {
                rt::object!(ScopedVar<HeapObject, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>, result = ScopedVar::<HeapObject, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::construct::<MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>, V<HeapObject>, WasmLoweringReducer<StringEscapeAnalysisReducer>, List1MachineLoweringReducer>(this, V::<HeapObject>::cast::<Object>(input)));
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), input), BranchHint::False), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            Var::<HeapObject, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::assign::<V<HeapObject>, WasmLoweringReducer<StringEscapeAnalysisReducer>, List1MachineLoweringReducer>(result as *mut Var<HeapObject, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>, V::<HeapObject>::from_v::<HeapNumber>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::convert_int32_to_heap_number::<(), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Smi>::cast::<Object>(input)))));
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                Var::<HeapObject, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::to_object_v::<
                    WasmLoweringReducer<StringEscapeAnalysisReducer>,
                >(
                    result as *const Var<HeapObject, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>
                )
            }
            _ => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn reduce_convert_untagged_to_js_primitive(
        this: *mut Self,
        input: V<Untagged>,
        kind: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        input_rep: RegisterRepresentation,
        input_interpretation: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        minus_zero_mode: CheckForMinusZeroMode,
    ) -> V<JSPrimitive> {
        match kind {
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::BigInt => {
                let input_w64 = V::<Word64>::cast::<Untagged>(input);
                rt::object!(
                    Label<LabelBase<false, BigInt>>,
                    done = Label::<LabelBase<false, BigInt>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // BigInts with value 0 must be of size 0 (canonical form).
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<
                    LabelBase<false, BigInt>,
                    *const TupleV<V<BigInt>>,
                    TupleV<V<BigInt>>,
                    TupleV<V<BigInt>>,
                    (),
                    List1MachineLoweringReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word64, usize>::from_v(input_w64),
                            ConstOrV::<Word64, usize>::new(0),
                        ),
                        BranchHint::None,
                    ),
                    done,
                    &TupleV::<V<BigInt>>::from_u(Self::allocate_bigint(
                        this,
                        V::<Word32>::invalid(),
                        V::<Word64>::invalid(),
                    )),
                );
                // The GOTO_IF above could have been changed to an unconditional GOTO,
                // in which case we are now in unreachable code, so we can skip the
                // following step and return.
                if matches!(input_interpretation, ConvertUntaggedToJSPrimitiveOpInputInterpretation::Signed) {
                    // Shift sign bit into BigInt's sign bit position.
                    let bitfield = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_or(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::new(BitField::<u32, 8, 24, u32>::encode::<{ BitField::<u32, 8, 24, u32>::MAX }, { BIT_FIELD_SHIFT_8 }>(1)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_word64_to_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_shift_right_logical_2::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(input_w64), ConstOrV::<Word32, u32>::new((63 - BIT_FIELD_SHIFT_0) as u32))))));
                    // We use (value XOR (value >> 63)) - (value >> 63) to compute the
                    // absolute value, in a branchless fashion.
                    let sign_mask = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_shift_right_arithmetic_2(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(input_w64), ConstOrV::<Word32, u32>::new(63));
                    let absolute_value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_sub(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word64, usize>::from_v(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_bitwise_xor(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word64, usize>::from_v(input_w64),
                                ConstOrV::<Word64, usize>::from_v(sign_mask),
                            ),
                        ),
                        ConstOrV::<Word64, usize>::from_v(sign_mask),
                    );
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                        LabelBase<false, BigInt>,
                        *const TupleV<V<BigInt>>,
                        TupleV<V<BigInt>>,
                        TupleV<V<BigInt>>,
                        (),
                        List1MachineLoweringReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        done,
                        &TupleV::<V<BigInt>>::from_u(Self::allocate_bigint(this, bitfield, absolute_value)),
                    );
                } else {
                    let bitfield: u32 = 256;
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                        LabelBase<false, BigInt>,
                        *const TupleV<V<BigInt>>,
                        TupleV<V<BigInt>>,
                        TupleV<V<BigInt>>,
                        (),
                        List1MachineLoweringReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        done,
                        &TupleV::<V<BigInt>>::from_u(Self::allocate_bigint(
                            this,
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
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)), bitfield
                            ),
                            input_w64,
                        )),
                    );
                }
                let result =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        LabelBase<false, BigInt>,
                        TupleBoolV<V<BigInt>>,
                        List1MachineLoweringReducer,
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                V::<JSPrimitive>::from_v::<BigInt>(result)
            }
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Number => {
                if eq(input_rep.base, RegisterRepresentation::word32().base) {
                    let input_w32 = V::<Word32>::cast::<Untagged>(input);
                    if matches!(input_interpretation, ConvertUntaggedToJSPrimitiveOpInputInterpretation::Signed) {
                        if smi_values_are32_bits() {
                            return V::from_v::<Smi>(
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tag_smi::<
                                    (),
                                    (),
                                    (),
                                    (),
                                    (),
                                    (),
                                >(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_v(input_w32),
                                ),
                            );
                        }
                        rt::object!(
                            Label<LabelBase<false, Number>>,
                            done = Label::<LabelBase<false, Number>>::construct::<
                                MachineLoweringReducer<
                                    FastApiCallLoweringReducer<
                                        VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                                    >,
                                >,
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            >(
                                this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                            )
                        );
                        rt::object!(
                            Label<LabelBase_2<false>>,
                            overflow = Label::<LabelBase_2<false>>::construct::<
                                MachineLoweringReducer<
                                    FastApiCallLoweringReducer<
                                        VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                                    >,
                                >,
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            >(
                                this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                            )
                        );
                        Self::tag_smi_or_overflow_2::<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >(this, input_w32, overflow, done);
                        let is_bound_979 = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<LabelBase_2<false>, TupleBool, (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), overflow, SourceLocation::current_if_debug()).parts().0;
                        if is_bound_979 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<LabelBase<false, Number>, *const TupleV<V<Number>>, TupleV<V<Number>>, TupleV<V<Number>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleV::<V<Number>>::from_u_2::<V<HeapNumber>, HeapNumber>(Self::allocate_heap_number::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(this, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_float64(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(input_w32)))));
                        }
                        let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<LabelBase<false, Number>, TupleBoolV<V<Number>>, List1MachineLoweringReducer, (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                        V::<JSPrimitive>::from_v::<Number>(result)
                    } else {
                        let _cmp = cmp_eq_impl_input_interpretation(
                            input_interpretation,
                            ConvertUntaggedToJSPrimitiveOpInputInterpretation::Unsigned,
                        );
                        rt::check!(
                            _cmp,
                            v8_fatal,
                            c"input_interpretation == ConvertUntaggedToJSPrimitiveOp::InputInterpretation::kUnsigned"
                        );
                        rt::object!(
                            Label<LabelBase<false, Number>>,
                            done = Label::<LabelBase<false, Number>>::construct::<
                                MachineLoweringReducer<
                                    FastApiCallLoweringReducer<
                                        VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                                    >,
                                >,
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            >(
                                this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                            )
                        );
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<LabelBase<false, Number>, *const TupleV<V<Number>>, TupleV<V<Number>>, TupleV<V<Number>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint32_less_than_or_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(input_w32), ConstOrV::<Word32, u32>::new(Smi::MAX_VALUE as u32)), BranchHint::None), done, &TupleV::<V<Number>>::from_u_2::<V<Smi>, Smi>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tag_smi::<(), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(input_w32))));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<LabelBase<false, Number>, *const TupleV<V<Number>>, TupleV<V<Number>>, TupleV<V<Number>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleV::<V<Number>>::from_u_2::<V<HeapNumber>, HeapNumber>(Self::allocate_heap_number::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(this, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_uint32_to_float64(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(input_w32)))));
                        let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<LabelBase<false, Number>, TupleBoolV<V<Number>>, List1MachineLoweringReducer, (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                        V::<JSPrimitive>::from_v::<Number>(result)
                    }
                } else if eq(input_rep.base, RegisterRepresentation::word64().base) {
                    let input_w64 = V::<Word64>::cast::<Untagged>(input);
                    if matches!(input_interpretation, ConvertUntaggedToJSPrimitiveOpInputInterpretation::Signed) {
                        rt::object!(
                            Label<LabelBase<false, Number>>,
                            done = Label::<LabelBase<false, Number>>::construct::<
                                MachineLoweringReducer<
                                    FastApiCallLoweringReducer<
                                        VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                                    >,
                                >,
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            >(
                                this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                            )
                        );
                        rt::object!(
                            Label<LabelBase_2<false>>,
                            outside_smi_range =
                                Label::<LabelBase_2<false>>::construct::<
                                    MachineLoweringReducer<
                                        FastApiCallLoweringReducer<
                                            VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                                        >,
                                    >,
                                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                >(
                                    this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                                )
                        );
                        let v32 = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_word64_to_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(input_w64));
                        let v64 =
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int64(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_v(v32),
                            );
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if_not::<LabelBase_2<false>, tuple_0, tuple_0, tuple_0, (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(v64), ConstOrV::<Word64, usize>::from_v(input_w64)), BranchHint::None), outside_smi_range, rt::zeroed!(tuple_0));
                        Self::tag_smi_or_overflow_2::<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >(this, v32, outside_smi_range, done);
                        let is_bound_1016 = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<LabelBase_2<false>, TupleBool, (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), outside_smi_range, SourceLocation::current_if_debug()).parts().0;
                        if is_bound_1016 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<LabelBase<false, Number>, *const TupleV<V<Number>>, TupleV<V<Number>>, TupleV<V<Number>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleV::<V<Number>>::from_u_2::<V<HeapNumber>, HeapNumber>(Self::allocate_heap_number::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(this, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int64_to_float64(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(input_w64)))));
                        }
                        let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<LabelBase<false, Number>, TupleBoolV<V<Number>>, List1MachineLoweringReducer, (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                        V::<JSPrimitive>::from_v::<Number>(result)
                    } else {
                        let _cmp = cmp_eq_impl_input_interpretation(
                            input_interpretation,
                            ConvertUntaggedToJSPrimitiveOpInputInterpretation::Unsigned,
                        );
                        rt::check!(
                            _cmp,
                            v8_fatal,
                            c"input_interpretation == ConvertUntaggedToJSPrimitiveOp::InputInterpretation::kUnsigned"
                        );
                        rt::object!(
                            Label<LabelBase<false, Number>>,
                            done = Label::<LabelBase<false, Number>>::construct::<
                                MachineLoweringReducer<
                                    FastApiCallLoweringReducer<
                                        VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                                    >,
                                >,
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            >(
                                this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                            )
                        );
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<LabelBase<false, Number>, *const TupleV<V<Number>>, TupleV<V<Number>>, TupleV<V<Number>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint64_less_than_or_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(input_w64), ConstOrV::<Word64, usize>::new(Smi::MAX_VALUE as usize)), BranchHint::None), done, &TupleV::<V<Number>>::from_u_2::<V<Smi>, Smi>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tag_smi::<(), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_word64_to_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(input_w64))))));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<LabelBase<false, Number>, *const TupleV<V<Number>>, TupleV<V<Number>>, TupleV<V<Number>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleV::<V<Number>>::from_u_2::<V<HeapNumber>, HeapNumber>(Self::allocate_heap_number::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(this, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int64_to_float64(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(input_w64)))));
                        let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<LabelBase<false, Number>, TupleBoolV<V<Number>>, List1MachineLoweringReducer, (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                        V::<JSPrimitive>::from_v::<Number>(result)
                    }
                } else {
                    let input_f64 = V::<Float64>::cast::<Untagged>(input);
                    rt::object!(
                        Label<LabelBase<false, Number>>,
                        done = Label::<LabelBase<false, Number>>::construct::<
                            MachineLoweringReducer<
                                FastApiCallLoweringReducer<
                                    VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                                >,
                            >,
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        >(
                            this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                        )
                    );
                    rt::object!(
                        Label<LabelBase_2<false>>,
                        outside_smi_range = Label::<LabelBase_2<false>>::construct::<
                            MachineLoweringReducer<
                                FastApiCallLoweringReducer<
                                    VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                                >,
                            >,
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        >(
                            this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                        )
                    );
                    let v32 = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_float64_to_int32_overflow_undefined_2(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(input_f64));
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if_not::<LabelBase_2<false>, tuple_0, tuple_0, tuple_0, (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(input_f64), ConstOrV::<Float64, f64>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_float64(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(v32)))), BranchHint::None), outside_smi_range, rt::zeroed!(tuple_0));
                    if matches!(minus_zero_mode, CheckForMinusZeroMode::CheckForMinusZero) {
                        // In case of 0, we need to check the high bits for the IEEE -0
                        // pattern.
                        {
                            let mut state =
                                rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                } else if iteration == 0
                                    && {
                                        bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(v32), ConstOrV::<Word32, u32>::new(0)), BranchHint::None), &raw mut state) as i32;
                                        bound
                                    } != 0
                                {
                                    goto_if_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_extract_high_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(input_f64))), ConstOrV::<Word32, u32>::new(0)), BranchHint::None), outside_smi_range);
                                }
                                if bound != 0 {
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                }
                                bound = false as i32;
                                iteration += 1;
                            }
                        }
                    }
                    Self::tag_smi_or_overflow_2::<
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        List1MachineLoweringReducer,
                    >(this, v32, outside_smi_range, done);
                    let is_bound_1062 =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                            LabelBase_2<false>,
                            TupleBool,
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            outside_smi_range,
                            SourceLocation::current_if_debug(),
                        )
                        .parts()
                        .0;
                    if is_bound_1062 {
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                            LabelBase<false, Number>,
                            *const TupleV<V<Number>>,
                            TupleV<V<Number>>,
                            TupleV<V<Number>>,
                            (),
                            List1MachineLoweringReducer,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            done,
                            &TupleV::<V<Number>>::from_u_2::<V<HeapNumber>, HeapNumber>(Self::allocate_heap_number::<
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                List1MachineLoweringReducer,
                            >(
                                this, input_f64
                            )),
                        );
                    }
                    let result =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                            LabelBase<false, Number>,
                            TupleBoolV<V<Number>>,
                            List1MachineLoweringReducer,
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            done,
                            SourceLocation::current_if_debug(),
                        )
                        .parts()
                        .1;
                    V::<JSPrimitive>::from_v::<Number>(result)
                }
            }
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumber => {
                let f64_input: V<Float64> = if eq(input_rep.base, RegisterRepresentation::word32().base) {
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_float64(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(V::<Word32>::cast::<Untagged>(input)),
                    )
                } else {
                    V::<Float64>::cast::<Untagged>(input)
                };
                V::<JSPrimitive>::from_v::<HeapNumber>(Self::allocate_heap_number::<
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    List1MachineLoweringReducer,
                >(this, f64_input))
            }
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumberOrUndefined => {
                let input_f64 = V::<Float64>::cast::<Untagged>(input);
                rt::object!(
                    LabelHeapNumber,
                    done = LabelHeapNumber::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                rt::object!(
                    Label<LabelBase_2<false>>,
                    allocate_heap_number = Label::<LabelBase_2<false>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(
                        this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                    )
                );
                // First check whether {input} is a NaN at all...
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_is_nan::<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), input_f64), BranchHint::False), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            // ...and only if {input} is a NaN, perform the expensive signaling
                            // NaN bit check. See http://crbug.com/v8/8264 for details.
                            let mut need_hole_check = false;
                            let mut need_undefined_check = false;
                            match input_interpretation {
                                ConvertUntaggedToJSPrimitiveOpInputInterpretation::DoubleOrHole => {
                                    need_hole_check = true;
                                }
                                ConvertUntaggedToJSPrimitiveOpInputInterpretation::DoubleOrUndefinedOrHole
                                | ConvertUntaggedToJSPrimitiveOpInputInterpretation::DoubleOrUndefined => {
                                    if input_interpretation
                                        == ConvertUntaggedToJSPrimitiveOpInputInterpretation::DoubleOrUndefinedOrHole
                                    {
                                        need_hole_check = true;
                                    }
                                    need_undefined_check = true;
                                }
                                _ => {
                                    unreachable!();
                                }
                            }
                            let mut high_word = OptionalV::<Word32>::new();
                            if need_hole_check {
                                high_word = OptionalV::<Word32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_extract_high_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(input_f64)));
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<LabelBase<false, Union<HeapNumber, Undefined>>, *const TupleV<V<Union<HeapNumber, Undefined>>>, TupleV<V<Union<HeapNumber, Undefined>>>, TupleV<V<Union<HeapNumber, Undefined>>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(high_word.value()), ConstOrV::<Word32, u32>::new(HOLE_NAN_UPPER32)), BranchHint::None), done, &TupleV::<V<Union<HeapNumber, Undefined>>>::from_u_2::<V<Undefined>, Undefined>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<Undefined, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::undefined_value((*this).factory as *mut FactoryBase<Factory>))));
                            }
                            if need_undefined_check {
                                if !high_word.base.has_value() {
                                    high_word = OptionalV::<Word32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_extract_high_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(input_f64)));
                                }
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<LabelBase<false, Union<HeapNumber, Undefined>>, *const TupleV<V<Union<HeapNumber, Undefined>>>, TupleV<V<Union<HeapNumber, Undefined>>>, TupleV<V<Union<HeapNumber, Undefined>>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(high_word.value()), ConstOrV::<Word32, u32>::new(UNDEFINED_NAN_UPPER32)), BranchHint::None), done, &TupleV::<V<Union<HeapNumber, Undefined>>>::from_u_2::<V<Undefined>, Undefined>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<Undefined, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::undefined_value((*this).factory as *mut FactoryBase<Factory>))));
                            }
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                    LabelBase<false, Union<HeapNumber, Undefined>>,
                    *const TupleV<V<Union<HeapNumber, Undefined>>>,
                    TupleV<V<Union<HeapNumber, Undefined>>>,
                    TupleV<V<Union<HeapNumber, Undefined>>>,
                    (),
                    List1MachineLoweringReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    done,
                    &TupleV::<V<Union<HeapNumber, Undefined>>>::from_u_2::<V<HeapNumber>, HeapNumber>(
                        Self::allocate_heap_number::<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >(this, input_f64),
                    ),
                );
                let result =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        LabelBase<false, Union<HeapNumber, Undefined>>,
                        TupleBoolV<V<Union<HeapNumber, Undefined>>>,
                        List1MachineLoweringReducer,
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                V::<JSPrimitive>::from_v::<Union<HeapNumber, Undefined>>(result)
            }
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Smi => V::<JSPrimitive>::from_v::<Smi>(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tag_smi::<(), (), (), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(V::<Word32>::cast::<Untagged>(input)),
                ),
            ),
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Boolean => {
                rt::object!(
                    Label<LabelBase<false, Boolean>>,
                    done = Label::<LabelBase<false, Boolean>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(V::<Word32>::cast::<Untagged>(input), BranchHint::None), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<LabelBase<false, Boolean>, *const TupleV<V<Boolean>>, TupleV<V<Boolean>>, TupleV<V<Boolean>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleV::<V<Boolean>>::from_u_2::<V<True>, True>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<True, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::true_value((*this).factory as *mut FactoryBase<Factory>))));
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<LabelBase<false, Boolean>, *const TupleV<V<Boolean>>, TupleV<V<Boolean>>, TupleV<V<Boolean>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleV::<V<Boolean>>::from_u_2::<V<False>, False>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<False, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::false_value((*this).factory as *mut FactoryBase<Factory>))));
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                let result =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        LabelBase<false, Boolean>,
                        TupleBoolV<V<Boolean>>,
                        List1MachineLoweringReducer,
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                V::<JSPrimitive>::from_v::<Boolean>(result)
            }
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::String => {
                let input_w32 = V::<Word32>::cast::<Untagged>(input);
                match input_interpretation {
                    ConvertUntaggedToJSPrimitiveOpInputInterpretation::CharCode => {
                        V::<JSPrimitive>::from_v::<String>(Self::string_from_single_char_code::<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                            (),
                        >(
                            this,
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_v(input_w32),
                                ConstOrV::<Word32, u32>::new(0xFFFF),
                            ),
                        ))
                    }
                    ConvertUntaggedToJSPrimitiveOpInputInterpretation::CodePoint => {
                        V::<JSPrimitive>::from_v::<String>(Self::string_from_single_code_point::<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                            (),
                        >(
                            this, input_w32, UnicodeEncoding::UTF32
                        ))
                    }
                    _ => unreachable!(),
                }
            }
        }
    }

    #[inline]
    pub unsafe fn reduce_convert_js_primitive_to_untagged(
        this: *mut Self,
        object: V<JSPrimitive>,
        kind: ConvertJSPrimitiveToUntaggedOpUntaggedKind,
        input_assumptions: ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> V<Untagged> {
        match kind {
            ConvertJSPrimitiveToUntaggedOpUntaggedKind::Int32 => {
                if matches!(input_assumptions, ConvertJSPrimitiveToUntaggedOpInputAssumptions::Smi) {
                    V::<Untagged>::from_v::<Word32>(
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
                            V::<Smi>::cast::<JSPrimitive>(object),
                        ),
                    )
                } else if matches!(input_assumptions, ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball) {
                    rt::object!(
                        Label<LabelBase<false, Word32>>,
                        done = Label::<LabelBase<false, Word32>>::construct::<
                            MachineLoweringReducer<
                                FastApiCallLoweringReducer<
                                    VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                                >,
                            >,
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        >(
                            this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                        )
                    );
                    {
                        let mut state =
                            rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Object>::from_v::<JSPrimitive>(object)), BranchHint::True), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                goto_2!(
                                    this,
                                    done,
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi::<
                                        EmitProjectionReducer<
                                            ValueNumberingReducer<
                                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                            >,
                                        >,
                                        ValueNumberingReducer<
                                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                        >,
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
                                        V::<Smi>::cast::<JSPrimitive>(object)
                                    )
                                );
                            } else if iteration == 1
                                && {
                                    bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                let value =
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                                        Float64,
                                        (),
                                        (),
                                        (),
                                        (),
                                        (),
                                        (),
                                    >(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        V::<Object>::from_v::<JSPrimitive>(object),
                                        &AccessBuilder::for_heap_number_or_oddball_value(),
                                    );
                                goto_2!(this, done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::reversible_float64_to_int32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(value)));
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                    let mut result =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                            LabelBase<false, Word32>,
                            TupleBoolV<V<Word32>>,
                            List1MachineLoweringReducer,
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            done,
                            SourceLocation::current_if_debug(),
                        )
                        .parts()
                        .1;
                    V::<Untagged>::from_v::<Word32>(result)
                } else {
                    rt::object!(
                        Label<LabelBase<false, Word32>>,
                        done = Label::<LabelBase<false, Word32>>::construct::<
                            MachineLoweringReducer<
                                FastApiCallLoweringReducer<
                                    VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                                >,
                            >,
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        >(
                            this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                        )
                    );
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<
                        LabelBase<false, Word32>,
                        *const TupleConstOrV<ConstOrV<Word32, u32>>,
                        TupleV<V<Word32>>,
                        TupleConstOrV<ConstOrV<Word32, u32>>,
                        (),
                        List1MachineLoweringReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::<Object>::from_v::<JSPrimitive>(object),
                            ),
                            BranchHint::True,
                        ),
                        done,
                        &TupleConstOrV::<ConstOrV<Word32, u32>>::new(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi::<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                    >,
                                >,
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                >,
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
                                V::<Smi>::cast::<JSPrimitive>(object),
                            ),
                        ),
                    );
                    let number = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::convert_plain_primitive_to_number(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<UnionBooleanSmi>::cast::<JSPrimitive>(object));
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<
                        LabelBase<false, Word32>,
                        *const TupleConstOrV<ConstOrV<Word32, u32>>,
                        TupleV<V<Word32>>,
                        TupleConstOrV<ConstOrV<Word32, u32>>,
                        (),
                        List1MachineLoweringReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::<Object>::from_v::<Number>(number),
                            ),
                            BranchHint::None,
                        ),
                        done,
                        &TupleConstOrV::<ConstOrV<Word32, u32>>::new(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi::<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                    >,
                                >,
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                >,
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
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Smi>::cast::<Number>(number)
                            ),
                        ),
                    );
                    let f64_ =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_heap_number_value(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::<HeapNumber>::cast::<Number>(number),
                        );
                    goto_2!(this, done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::js_truncate_float64_to_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(f64_)));
                    let mut result =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                            LabelBase<false, Word32>,
                            TupleBoolV<V<Word32>>,
                            List1MachineLoweringReducer,
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            done,
                            SourceLocation::current_if_debug(),
                        )
                        .parts()
                        .1;
                    V::<Untagged>::from_v::<Word32>(result)
                }
            }
            ConvertJSPrimitiveToUntaggedOpUntaggedKind::Int64 => {
                if matches!(input_assumptions, ConvertJSPrimitiveToUntaggedOpInputAssumptions::Smi) {
                    V::<Untagged>::from_v::<Word64>(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int64(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi::<
                                    EmitProjectionReducer<
                                        ValueNumberingReducer<
                                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                        >,
                                    >,
                                    ValueNumberingReducer<
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                    >,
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
                                    V::<Smi>::cast::<JSPrimitive>(object),
                                ),
                            ),
                        ),
                    )
                } else {
                    rt::object!(
                        Label<LabelBase<false, Word64>>,
                        done = Label::<LabelBase<false, Word64>>::construct::<
                            MachineLoweringReducer<
                                FastApiCallLoweringReducer<
                                    VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                                >,
                            >,
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        >(
                            this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                        )
                    );
                    {
                        let mut state =
                            rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Object>::from_v::<JSPrimitive>(object)), BranchHint::True), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<LabelBase<false, Word64>, *const TupleConstOrV<ConstOrV<Word64, usize>>, TupleV<V<Word64>>, TupleConstOrV<ConstOrV<Word64, usize>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Word64, usize>>::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int64(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Smi>::cast::<JSPrimitive>(object))))));
                            } else if iteration == 1
                                && {
                                    bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                let value =
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                                        Float64,
                                        (),
                                        (),
                                        (),
                                        (),
                                        (),
                                        (),
                                    >(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        V::<Object>::from_v::<JSPrimitive>(object),
                                        &AccessBuilder::for_heap_number_or_oddball_value(),
                                    );
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<LabelBase<false, Word64>, *const TupleConstOrV<ConstOrV<Word64, usize>>, TupleV<V<Word64>>, TupleConstOrV<ConstOrV<Word64, usize>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Word64, usize>>::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::reversible_float64_to_int64(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(value))));
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                    let mut result =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                            LabelBase<false, Word64>,
                            TupleBoolV<V<Word64>>,
                            List1MachineLoweringReducer,
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            done,
                            SourceLocation::current_if_debug(),
                        )
                        .parts()
                        .1;
                    V::<Untagged>::from_v::<Word64>(result)
                }
            }
            ConvertJSPrimitiveToUntaggedOpUntaggedKind::Uint32 => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Object>::from_v::<JSPrimitive>(object)), BranchHint::True), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            goto_2!(
                                this,
                                done,
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi::<
                                    EmitProjectionReducer<
                                        ValueNumberingReducer<
                                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                        >,
                                    >,
                                    ValueNumberingReducer<
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                    >,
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
                                    V::<Smi>::cast::<JSPrimitive>(object)
                                )
                            );
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            let value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                                Float64,
                                (),
                                (),
                                (),
                                (),
                                (),
                                (),
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::<Object>::from_v::<JSPrimitive>(object),
                                &AccessBuilder::for_heap_number_or_oddball_value(),
                            );
                            goto_2!(this, done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::reversible_float64_to_uint32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(value)));
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                let mut result =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
                        List1MachineLoweringReducer,
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                V::<Untagged>::from_v::<Word32>(result)
            }
            ConvertJSPrimitiveToUntaggedOpUntaggedKind::Bit => V::<Untagged>::from_v::<Word32>(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<MaybeObject>::from_v::<JSPrimitive>(object),
                    V::<MaybeObject>::from_v::<True>(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<
                            True,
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
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            FactoryBase::<Factory>::true_value((*this).factory as *mut FactoryBase<Factory>),
                        ),
                    ),
                ),
            ),
            ConvertJSPrimitiveToUntaggedOpUntaggedKind::Float64 => {
                if matches!(input_assumptions, ConvertJSPrimitiveToUntaggedOpInputAssumptions::Smi) {
                    V::<Untagged>::from_v::<Float64>(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_float64(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi::<
                                    EmitProjectionReducer<
                                        ValueNumberingReducer<
                                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                        >,
                                    >,
                                    ValueNumberingReducer<
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                    >,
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
                                    V::<Smi>::cast::<JSPrimitive>(object),
                                ),
                            ),
                        ),
                    )
                } else if matches!(input_assumptions, ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball) {
                    rt::object!(
                        Label<LabelBase<false, Float64>>,
                        done = Label::<LabelBase<false, Float64>>::construct::<
                            MachineLoweringReducer<
                                FastApiCallLoweringReducer<
                                    VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                                >,
                            >,
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        >(
                            this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                        )
                    );
                    {
                        let mut state =
                            rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Object>::from_v::<JSPrimitive>(object)), BranchHint::True), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<LabelBase<false, Float64>, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_float64(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Smi>::cast::<JSPrimitive>(object))))));
                            } else if iteration == 1
                                && {
                                    bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                let value =
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                                        Float64,
                                        (),
                                        (),
                                        (),
                                        (),
                                        (),
                                        (),
                                    >(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        V::<Object>::from_v::<JSPrimitive>(object),
                                        &AccessBuilder::for_heap_number_or_oddball_value(),
                                    );
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<LabelBase<false, Float64>, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(value));
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                    let mut result =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                            LabelBase<false, Float64>,
                            TupleBoolV<V<Float64>>,
                            List1MachineLoweringReducer,
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            done,
                            SourceLocation::current_if_debug(),
                        )
                        .parts()
                        .1;
                    V::<Untagged>::from_v::<Float64>(result)
                } else if matches!(input_assumptions, ConvertJSPrimitiveToUntaggedOpInputAssumptions::SmiOrHole) {
                    rt::scoped!(ScopedVar<Float64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>, result = ScopedVar::<Float64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::new::<MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>, WasmLoweringReducer<StringEscapeAnalysisReducer>>(this));
                    {
                        let mut state =
                            rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Object>::from_v::<JSPrimitive>(object)), BranchHint::True), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                Var::<Float64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::assign::<ConstOrV<Float64, f64>, WasmLoweringReducer<StringEscapeAnalysisReducer>, List1MachineLoweringReducer>(&raw mut result.base, ConstOrV::<Float64, f64>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_float64(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Smi>::cast::<JSPrimitive>(object))))));
                            } else if iteration == 1
                                && {
                                    bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                Var::<Float64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::assign::<ConstOrV<Float64, f64>, WasmLoweringReducer<StringEscapeAnalysisReducer>, List1MachineLoweringReducer>(&raw mut result.base, ConstOrV::<Float64, f64>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_constant::<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), boxed_float::Float64::from_bits(HOLE_NAN_INT64))));
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                    Var::<Float64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::to_untagged_v::<
                        WasmLoweringReducer<StringEscapeAnalysisReducer>,
                    >(&raw const result.base)
                } else if matches!(input_assumptions, ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrHole) {
                    rt::object!(
                        Label<LabelBase<false, Float64>>,
                        done = Label::<LabelBase<false, Float64>>::construct::<
                            MachineLoweringReducer<
                                FastApiCallLoweringReducer<
                                    VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                                >,
                            >,
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        >(
                            this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                        )
                    );
                    goto_if_4!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::<Object>::from_v::<JSPrimitive>(object)
                            ),
                            BranchHint::None
                        ),
                        done,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_float64(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi::<
                                    EmitProjectionReducer<
                                        ValueNumberingReducer<
                                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                        >,
                                    >,
                                    ValueNumberingReducer<
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                    >,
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
                                    V::<Smi>::cast::<JSPrimitive>(object)
                                )
                            )
                        )
                    );
                    goto_if_4!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::<MaybeObject>::from_v::<JSPrimitive>(object),
                                V::<MaybeObject>::from_v::<TheHole>(
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<
                                        TheHole,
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
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        FactoryBase::<Factory>::the_hole_value(
                                            (*this).factory as *mut FactoryBase<Factory>
                                        )
                                    )
                                )
                            ),
                            BranchHint::True
                        ),
                        done,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_constant::<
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
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            boxed_float::Float64::from_bits(HOLE_NAN_INT64)
                        )
                    );
                    let value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                        Float64,
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<Object>::from_v::<JSPrimitive>(object),
                        &AccessBuilder::for_heap_number_value(),
                    );
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                        LabelBase<false, Float64>,
                        *const TupleConstOrV<ConstOrV<Float64, f64>>,
                        TupleV<V<Float64>>,
                        TupleConstOrV<ConstOrV<Float64, f64>>,
                        (),
                        List1MachineLoweringReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        done,
                        &TupleConstOrV::<ConstOrV<Float64, f64>>::new(value),
                    );
                    let mut result =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                            LabelBase<false, Float64>,
                            TupleBoolV<V<Float64>>,
                            List1MachineLoweringReducer,
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            done,
                            SourceLocation::current_if_debug(),
                        )
                        .parts()
                        .1;
                    V::<Untagged>::from_v::<Float64>(result)
                } else {
                    rt::object!(
                        Label<LabelBase<false, Float64>>,
                        done = Label::<LabelBase<false, Float64>>::construct::<
                            MachineLoweringReducer<
                                FastApiCallLoweringReducer<
                                    VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                                >,
                            >,
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        >(
                            this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                        )
                    );
                    goto_if_4!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::<Object>::from_v::<JSPrimitive>(object)
                            ),
                            BranchHint::True
                        ),
                        done,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_float64(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi::<
                                    EmitProjectionReducer<
                                        ValueNumberingReducer<
                                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                        >,
                                    >,
                                    ValueNumberingReducer<
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                    >,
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
                                    V::<Smi>::cast::<JSPrimitive>(object)
                                )
                            )
                        )
                    );
                    let number = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::convert_plain_primitive_to_number(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<UnionBooleanSmi>::cast::<JSPrimitive>(object));
                    goto_if_4!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::<Object>::from_v::<Number>(number)
                            ),
                            BranchHint::None
                        ),
                        done,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_float64(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi::<
                                    EmitProjectionReducer<
                                        ValueNumberingReducer<
                                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                        >,
                                    >,
                                    ValueNumberingReducer<
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                    >,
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
                                    V::<Smi>::cast::<Number>(number)
                                )
                            )
                        )
                    );
                    let f64_ =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_heap_number_value(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::<HeapNumber>::cast::<Number>(number),
                        );
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                        LabelBase<false, Float64>,
                        *const TupleConstOrV<ConstOrV<Float64, f64>>,
                        TupleV<V<Float64>>,
                        TupleConstOrV<ConstOrV<Float64, f64>>,
                        (),
                        List1MachineLoweringReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        done,
                        &TupleConstOrV::<ConstOrV<Float64, f64>>::new(f64_),
                    );
                    let mut result =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                            LabelBase<false, Float64>,
                            TupleBoolV<V<Float64>>,
                            List1MachineLoweringReducer,
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            done,
                            SourceLocation::current_if_debug(),
                        )
                        .parts()
                        .1;
                    V::<Untagged>::from_v::<Float64>(result)
                }
            }
            ConvertJSPrimitiveToUntaggedOpUntaggedKind::HoleyFloat64 => {
                rt::object!(
                    Label<LabelBase<false, Float64>>,
                    done = Label::<LabelBase<false, Float64>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Object>::from_v::<JSPrimitive>(object)), BranchHint::True), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<LabelBase<false, Float64>, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_float64(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Smi>::cast::<JSPrimitive>(object))))));
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            let map =
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    V::<Object>::from_v::<HeapObject>(V::<HeapObject>::cast::<JSPrimitive>(object)),
                                    SharedFlag::new(false),
                                );
                            goto_if_4!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v::<Map>(map), V::<MaybeObject>::from_v::<Map>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<Map, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::undefined_map::<Isolate>((*this).factory as *mut FactoryBase<Factory>)))), BranchHint::None), done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_constant::<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), boxed_float::Float64::undefined_nan()));
                            {
                                let mut state =
                                    rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                                let mut iteration: i32 = 0;
                                let mut bound = false as i32;
                                while iteration < 3 {
                                    if iteration == 2 {
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                    } else if iteration == 0
                                        && {
                                            bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v::<Map>(map), V::<MaybeObject>::from_v::<Map>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<Map, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::hole_map::<Isolate>((*this).factory as *mut FactoryBase<Factory>)))), BranchHint::False), &raw mut state) as i32;
                                            bound
                                        } != 0
                                    {
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::unreachable::<
                                            ValueNumberingReducer<
                                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                            >,
                                            EmitProjectionReducer<
                                                ValueNumberingReducer<
                                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                                >,
                                            >,
                                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                            GraphEmitter<
                                                StackBottom<
                                                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                                    List1MachineLoweringReducer,
                                                >,
                                            >,
                                            GraphEmitter<
                                                StackBottom<
                                                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                                    List1MachineLoweringReducer,
                                                >,
                                            >,
                                        >(
                                            rt::base_after::<AssemblerData, _, _>(
                                            Self::asm(this),
                                        )
                                        );
                                    }
                                    if bound != 0 {
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                    }
                                    bound = false as i32;
                                    iteration += 1;
                                }
                            }
                            let value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                                Float64,
                                (),
                                (),
                                (),
                                (),
                                (),
                                (),
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::<Object>::from_v::<JSPrimitive>(object),
                                &AccessBuilder::for_heap_number_or_oddball_value(),
                            );
                            let silenced_value =
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_silence_nan::<
                                    (),
                                    (),
                                >(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Float64, f64>::from_v(value),
                                );
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<LabelBase<false, Float64>, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(silenced_value));
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                let mut result =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        LabelBase<false, Float64>,
                        TupleBoolV<V<Float64>>,
                        List1MachineLoweringReducer,
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                V::<Untagged>::from_v::<Float64>(result)
            }
        }
    }

    #[inline]
    pub unsafe fn reduce_convert_js_primitive_to_untagged_or_deopt(
        this: *mut Self,
        object: V<Object>,
        frame_state: V<EagerFrameState>,
        mut from_kind: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        to_kind: ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
        minus_zero_mode: CheckForMinusZeroMode,
        feedback: *const FeedbackSource,
    ) -> V<Untagged> {
        match to_kind {
            ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::Int32 => {
                if matches!(from_kind, ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::Smi) {
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), object), frame_state, DeoptimizeReason::NotASmi, feedback);
                    V::<Untagged>::from_v::<Word32>(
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
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Smi>::cast::<Object>(object)
                        ),
                    )
                } else {
                    rt::object!(
                        Label<LabelBase<false, Word32>>,
                        done = Label::<LabelBase<false, Word32>>::construct::<
                            MachineLoweringReducer<
                                FastApiCallLoweringReducer<
                                    VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                                >,
                            >,
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        >(
                            this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                        )
                    );
                    {
                        let mut state =
                            rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), object), BranchHint::True), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                goto_2!(
                                    this,
                                    done,
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi::<
                                        EmitProjectionReducer<
                                            ValueNumberingReducer<
                                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                            >,
                                        >,
                                        ValueNumberingReducer<
                                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                        >,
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
                                        V::<Smi>::cast::<Object>(object)
                                    )
                                );
                            } else if iteration == 1
                                && {
                                    bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                let map =
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        object,
                                        SharedFlag::new(false),
                                    );
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v::<Map>(map), V::<MaybeObject>::from_v::<Map>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<Map, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::heap_number_map((*this).factory as *mut FactoryBase<Factory>)))), frame_state, DeoptimizeReason::NotAHeapNumber, feedback);
                                let heap_number_value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_heap_number_value(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<HeapNumber>::cast::<Object>(object));
                                goto_2!(this, done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_float64_to_int32_or_deopt(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), heap_number_value, frame_state, minus_zero_mode, *feedback));
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                    let result =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                            LabelBase<false, Word32>,
                            TupleBoolV<V<Word32>>,
                            List1MachineLoweringReducer,
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            done,
                            SourceLocation::current_if_debug(),
                        )
                        .parts()
                        .1;
                    V::<Untagged>::from_v::<Word32>(result)
                }
            }
            ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::AdditiveSafeInteger => {
                rt::object!(
                    Label<LabelBase<false, Word64>>,
                    done = Label::<LabelBase<false, Word64>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), object), BranchHint::True), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<LabelBase<false, Word64>, *const TupleConstOrV<ConstOrV<Word64, usize>>, TupleV<V<Word64>>, TupleConstOrV<ConstOrV<Word64, usize>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Word64, usize>>::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int64(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Smi>::cast::<Object>(object))))));
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            let map =
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    object,
                                    SharedFlag::new(false),
                                );
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v::<Map>(map), V::<MaybeObject>::from_v::<Map>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<Map, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::heap_number_map((*this).factory as *mut FactoryBase<Factory>)))), frame_state, DeoptimizeReason::NotAHeapNumber, feedback);
                            let heap_number_value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_heap_number_value(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<HeapNumber>::cast::<Object>(object));
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<LabelBase<false, Word64>, *const TupleConstOrV<ConstOrV<Word64, usize>>, TupleV<V<Word64>>, TupleConstOrV<ConstOrV<Word64, usize>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Word64, usize>>::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_float64_to_additive_safe_integer_or_deopt(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), heap_number_value, frame_state, minus_zero_mode, *feedback)));
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                let result =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        LabelBase<false, Word64>,
                        TupleBoolV<V<Word64>>,
                        List1MachineLoweringReducer,
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                V::<Untagged>::from_v::<Word64>(result)
            }
            ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::Int64 => {
                rt::object!(
                    Label<LabelBase<false, Word64>>,
                    done = Label::<LabelBase<false, Word64>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), object), BranchHint::True), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<LabelBase<false, Word64>, *const TupleConstOrV<ConstOrV<Word64, usize>>, TupleV<V<Word64>>, TupleConstOrV<ConstOrV<Word64, usize>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Word64, usize>>::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int64(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Smi>::cast::<Object>(object))))));
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            let map =
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    object,
                                    SharedFlag::new(false),
                                );
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v::<Map>(map), V::<MaybeObject>::from_v::<Map>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<Map, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::heap_number_map((*this).factory as *mut FactoryBase<Factory>)))), frame_state, DeoptimizeReason::NotAHeapNumber, feedback);
                            let heap_number_value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_heap_number_value(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<HeapNumber>::cast::<Object>(object));
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<LabelBase<false, Word64>, *const TupleConstOrV<ConstOrV<Word64, usize>>, TupleV<V<Word64>>, TupleConstOrV<ConstOrV<Word64, usize>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Word64, usize>>::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_float64_to_int64_or_deopt(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), heap_number_value, frame_state, minus_zero_mode, *feedback)));
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                let result =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        LabelBase<false, Word64>,
                        TupleBoolV<V<Word64>>,
                        List1MachineLoweringReducer,
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                V::<Untagged>::from_v::<Word64>(result)
            }
            ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::Uint64 => {
                rt::object!(
                    Label<LabelBase<false, Word64>>,
                    done = Label::<LabelBase<false, Word64>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), object), BranchHint::True), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            let untagged =
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi::<
                                    EmitProjectionReducer<
                                        ValueNumberingReducer<
                                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                        >,
                                    >,
                                    ValueNumberingReducer<
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                    >,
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
                                    V::<Smi>::cast::<Object>(object),
                                );
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<(), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(untagged), ConstOrV::<Word32, u32>::new(0)), frame_state, DeoptimizeReason::LostPrecision, feedback);
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<LabelBase<false, Word64>, *const TupleConstOrV<ConstOrV<Word64, usize>>, TupleV<V<Word64>>, TupleConstOrV<ConstOrV<Word64, usize>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Word64, usize>>::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_uint32_to_uint64(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(untagged))));
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            let map =
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    object,
                                    SharedFlag::new(false),
                                );
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v::<Map>(map), V::<MaybeObject>::from_v::<Map>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<Map, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::heap_number_map((*this).factory as *mut FactoryBase<Factory>)))), frame_state, DeoptimizeReason::NotAHeapNumber, feedback);
                            let heap_number_value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_heap_number_value(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<HeapNumber>::cast::<Object>(object));
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<LabelBase<false, Word64>, *const TupleConstOrV<ConstOrV<Word64, usize>>, TupleV<V<Word64>>, TupleConstOrV<ConstOrV<Word64, usize>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Word64, usize>>::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_float64_to_uint64_or_deopt(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), heap_number_value, frame_state, minus_zero_mode, *feedback)));
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                let result =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        LabelBase<false, Word64>,
                        TupleBoolV<V<Word64>>,
                        List1MachineLoweringReducer,
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                V::<Untagged>::from_v::<Word64>(result)
            }
            ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::Float64 => {
                rt::object!(
                    Label<LabelBase<false, Float64>>,
                    done = Label::<LabelBase<false, Float64>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // In the Smi case, just convert to int32 and then float64.
                // Otherwise, check heap numberness and load the number.
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), object), BranchHint::None), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<LabelBase<false, Float64>, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_float64(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Smi>::cast::<Object>(object))))));
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<LabelBase<false, Float64>, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(Self::convert_heap_object_to_float64_or_deopt::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(this, object, frame_state, from_kind, feedback, OptionalV::<Map>::nullopt())));
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                let result =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        LabelBase<false, Float64>,
                        TupleBoolV<V<Float64>>,
                        List1MachineLoweringReducer,
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                V::<Untagged>::from_v::<Float64>(result)
            }
            // TODO(nicohartmann): Consider merging this into
            // convert_heap_object_to_float64_or_deopt.
            ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::HoleyFloat64 => {
                rt::object!(
                    Label<LabelBase<false, Float64>>,
                    done = Label::<LabelBase<false, Float64>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), object), BranchHint::True), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<LabelBase<false, Float64>, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_float64(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Smi>::cast::<Object>(object))))));
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            let map =
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    V::<Object>::from_v::<HeapObject>(V::<HeapObject>::cast::<Object>(object)),
                                    SharedFlag::new(false),
                                );
                            goto_if_4!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v::<Map>(map), V::<MaybeObject>::from_v::<Map>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<Map, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::undefined_map::<Isolate>((*this).factory as *mut FactoryBase<Factory>)))), BranchHint::None), done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_constant::<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), boxed_float::Float64::undefined_nan()));
                            {
                                let mut state =
                                    rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                                let mut iteration: i32 = 0;
                                let mut bound = false as i32;
                                while iteration < 3 {
                                    if iteration == 2 {
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                    } else if iteration == 0
                                        && {
                                            bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v::<Map>(map), V::<MaybeObject>::from_v::<Map>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<Map, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::hole_map::<Isolate>((*this).factory as *mut FactoryBase<Factory>)))), BranchHint::False), &raw mut state) as i32;
                                            bound
                                        } != 0
                                    {
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::unreachable::<
                                            ValueNumberingReducer<
                                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                            >,
                                            EmitProjectionReducer<
                                                ValueNumberingReducer<
                                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                                >,
                                            >,
                                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                            GraphEmitter<
                                                StackBottom<
                                                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                                    List1MachineLoweringReducer,
                                                >,
                                            >,
                                            GraphEmitter<
                                                StackBottom<
                                                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                                    List1MachineLoweringReducer,
                                                >,
                                            >,
                                        >(
                                            rt::base_after::<AssemblerData, _, _>(
                                            Self::asm(this),
                                        )
                                        );
                                    }
                                    if bound != 0 {
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                    }
                                    bound = false as i32;
                                    iteration += 1;
                                }
                            }
                            if matches!(
                                from_kind,
                                ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::NumberOrUndefined
                            ) {
                                from_kind = ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::Number;
                            }
                            let value = Self::convert_heap_object_to_float64_or_deopt::<
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                List1MachineLoweringReducer,
                            >(
                                this, object, frame_state, from_kind, feedback, OptionalV::<Map>::from_v(map)
                            );
                            let silenced_value =
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_silence_nan::<
                                    (),
                                    (),
                                >(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Float64, f64>::from_v(value),
                                );
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<LabelBase<false, Float64>, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(silenced_value));
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                let result =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        LabelBase<false, Float64>,
                        TupleBoolV<V<Float64>>,
                        List1MachineLoweringReducer,
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                V::<Untagged>::from_v::<Float64>(result)
            }
            ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::ArrayIndex => {
                rt::object!(
                    Label<LabelBase<false, Word64>>,
                    done = Label::<LabelBase<false, Word64>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), object), BranchHint::True), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            // In the Smi case, just convert to intptr_t.
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<LabelBase<false, Word64>, *const TupleConstOrV<ConstOrV<Word64, usize>>, TupleV<V<Word64>>, TupleConstOrV<ConstOrV<Word64, usize>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Word64, usize>>::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int_ptr(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Smi>::cast::<Object>(object))))));
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            let map =
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    object,
                                    SharedFlag::new(false),
                                );
                            {
                                let mut state =
                                    rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                                let mut iteration: i32 = 0;
                                let mut bound = false as i32;
                                while iteration < 3 {
                                    if iteration == 2 {
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                    } else if iteration == 0
                                        && {
                                            bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v::<Map>(map), V::<MaybeObject>::from_v::<Map>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<Map, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::heap_number_map((*this).factory as *mut FactoryBase<Factory>)))), BranchHint::True), &raw mut state) as i32;
                                            bound
                                        } != 0
                                    {
                                        let heap_number_value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_heap_number_value(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<HeapNumber>::cast::<Object>(object));
                                        // Perform Turbofan's "CheckedFloat64ToIndex"
                                        let i64_ = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_float64_to_int64_overflow_undefined::<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(heap_number_value));
                                        // The TruncateKind above means there will be a precision loss
                                        // in case INT64_MAX input is passed, but that precision loss
                                        // would not be detected and would not lead to a deoptimization
                                        // from the first check. But in this case, we'll deopt anyway
                                        // because of the following checks.
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int64_to_float64(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(i64_))), ConstOrV::<Float64, f64>::from_v(heap_number_value)), frame_state, DeoptimizeReason::LostPrecisionOrNaN, feedback);
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int_ptr_less_than(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(i64_), ConstOrV::<Word64, usize>::new(MAX_SAFE_INTEGER_UINT64)), frame_state, DeoptimizeReason::NotAnArrayIndex, feedback);
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int_ptr_less_than(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::new(MAX_SAFE_INTEGER_UINT64.wrapping_neg()), ConstOrV::<Word64, usize>::from_v(i64_)), frame_state, DeoptimizeReason::NotAnArrayIndex, feedback);
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<LabelBase<false, Word64>, *const TupleConstOrV<ConstOrV<Word64, usize>>, TupleV<V<Word64>>, TupleConstOrV<ConstOrV<Word64, usize>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Word64, usize>>::new(i64_));
                                    } else if iteration == 1
                                        && {
                                            bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                            bound
                                        } != 0
                                    {
                                        let is_string_map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_string_map(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<HeapObject>::from_v::<Map>(map));
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), is_string_map, frame_state, DeoptimizeReason::NotAString, feedback);
                                        // TODO(nicohartmann@): We might introduce a Turboshaft way for
                                        // constructing call descriptors.
                                        let mut builder = SignatureBuilder::<MachineSignature, MachineType>::new(
                                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::graph_zone(
                                                Self::asm(this),
                                            ),
                                            1,
                                            1,
                                        );
                                        SignatureBuilder::<MachineSignature, MachineType>::add_return(
                                            &raw mut builder,
                                            MachineType::Int32(),
                                        );
                                        SignatureBuilder::<MachineSignature, MachineType>::add_param(
                                            &raw mut builder,
                                            MachineType::TaggedPointer(),
                                        );
                                        let desc = Linkage::get_simplified_c_descriptor(
                                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::graph_zone(
                                                Self::asm(this),
                                            ),
                                            SignatureBuilder::<MachineSignature, MachineType>::get(&raw const builder),
                                            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                                                CallDescriptorFlag::NoFlags,
                                            ),
                                            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                                                OperatorProperty::NoThrow,
                                            ),
                                        );
                                        let ts_desc = TSCallDescriptor::create(
                                            desc,
                                            CanThrow::new(false),
                                            LazyDeoptOnThrow::new(false),
                                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::graph_zone(
                                                Self::asm(this),
                                            ),
                                            std::ptr::null::<JSWasmCallParameters>(),
                                        );
                                        let callee = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::external_constant::<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ExternalReference::string_to_array_index_function());
                                        // NOTE: String::to_array_index() currently returns int32_t.
                                        let index = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int_ptr(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(V::<Word32>::cast::<AnyOrNone>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call::<AnyOrNone>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<CallTarget>::from_op_index(callee), initializer_list::of(&[object.base]), ts_desc, OpEffects::new().can_call_anything()))));
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<(), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(index), ConstOrV::<Word64, usize>::new(usize::MAX)), frame_state, DeoptimizeReason::NotAnArrayIndex, feedback);
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<LabelBase<false, Word64>, *const TupleConstOrV<ConstOrV<Word64, usize>>, TupleV<V<Word64>>, TupleConstOrV<ConstOrV<Word64, usize>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Word64, usize>>::new(index));
                                    }
                                    if bound != 0 {
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                    }
                                    bound = false as i32;
                                    iteration += 1;
                                }
                            }
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                let result =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        LabelBase<false, Word64>,
                        TupleBoolV<V<Word64>>,
                        List1MachineLoweringReducer,
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                V::<Untagged>::from_v::<Word64>(result)
            }
        }
    }

    #[inline]
    pub unsafe fn reduce_truncate_js_primitive_to_untagged(
        this: *mut Self,
        object: V<JSPrimitive>,
        kind: TruncateJSPrimitiveToUntaggedOpUntaggedKind,
        input_assumptions: TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> V<Word> {
        match kind {
            TruncateJSPrimitiveToUntaggedOpUntaggedKind::Int32 => {
                if matches!(input_assumptions, TruncateJSPrimitiveToUntaggedOpInputAssumptions::SmiOrHole) {
                    // Merge in the tagged domain and untag once at the end. This keeps
                    // the untag_smi out of the Smi-branch so consumers see a single
                    // shift_right_arithmetic_shift_out_zeros (untag) feeding their own shift
                    // or mask, enabling the consecutive-shift fold and the Ubfx pattern
                    // in arm64 instruction selection.
                    // Hole -> undefined -> NaN -> truncates to zero, which equals
                    // untag_smi(Smi::zero()).
                    rt::scoped!(ScopedVar<Object, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>, tagged = ScopedVar::<Object, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::new::<MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>, WasmLoweringReducer<StringEscapeAnalysisReducer>>(this));
                    {
                        let mut state =
                            rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Object>::from_v::<JSPrimitive>(object)), BranchHint::True), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                Var::<Object, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::assign::<
                                    V<Object>,
                                    WasmLoweringReducer<StringEscapeAnalysisReducer>,
                                    List1MachineLoweringReducer,
                                >(
                                    &raw mut tagged.base, V::<Object>::from_v::<JSPrimitive>(object)
                                );
                            } else if iteration == 1
                                && {
                                    bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                Var::<Object, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::assign::<V<Object>, WasmLoweringReducer<StringEscapeAnalysisReducer>, List1MachineLoweringReducer>(&raw mut tagged.base, V::<Object>::from_v::<Smi>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::smi_zero_constant(rt::base_after::<AssemblerData, _, _>(Self::asm(this)))));
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                    return V::from_v::<Word32>(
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
                            V::<Smi>::cast::<Object>(Var::<
                                Object,
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            >::to_object_v_2::<WasmLoweringReducer<StringEscapeAnalysisReducer>>(
                                &raw const tagged.base,
                            )),
                        ),
                    );
                }
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Object>::from_v::<JSPrimitive>(object)), BranchHint::True), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            goto_2!(
                                this,
                                done,
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi::<
                                    EmitProjectionReducer<
                                        ValueNumberingReducer<
                                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                        >,
                                    >,
                                    ValueNumberingReducer<
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                    >,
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
                                    V::<Smi>::cast::<JSPrimitive>(object)
                                )
                            );
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            if matches!(
                                input_assumptions,
                                TruncateJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddballOrHole
                            ) {
                                {
                                    let mut state = rt::room!(
                                        ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer
                                    );
                                    let mut iteration: i32 = 0;
                                    let mut bound = false as i32;
                                    while iteration < 3 {
                                        if iteration == 2 {
                                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                        } else if iteration == 0
                                            && {
                                                bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_the_hole(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Object>::from_v::<JSPrimitive>(object)), BranchHint::True), &raw mut state) as i32;
                                                bound
                                            } != 0
                                        {
                                            // Hole -> undefined -> NaN -> truncates to zero.
                                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<LabelBase<false, Word32>, *const TupleConstOrV<ConstOrV<Word32, u32>>, TupleV<V<Word32>>, TupleConstOrV<ConstOrV<Word32, u32>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(0));
                                        }
                                        if bound != 0 {
                                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                        }
                                        bound = false as i32;
                                        iteration += 1;
                                    }
                                }
                            }
                            let number_value =
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                                    Float64,
                                    (),
                                    (),
                                    (),
                                    (),
                                    (),
                                    (),
                                >(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    V::<Object>::from_v::<JSPrimitive>(object),
                                    &AccessBuilder::for_heap_number_or_oddball_value(),
                                );
                            goto_2!(this, done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::js_truncate_float64_to_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(number_value)));
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                let result =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
                        List1MachineLoweringReducer,
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                V::<Word>::from_v::<Word32>(result)
            }
            TruncateJSPrimitiveToUntaggedOpUntaggedKind::Int64 => {
                rt::object!(
                    Label<LabelBase<false, Word64>>,
                    done = Label::<LabelBase<false, Word64>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                let bitfield = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                    Word32,
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_v::<JSPrimitive>(object),
                    &AccessBuilder::for_bigint_bitfield(),
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(bitfield), ConstOrV::<Word32, u32>::new(0)), BranchHint::None), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<LabelBase<false, Word64>, *const TupleConstOrV<ConstOrV<Word64, usize>>, TupleV<V<Word64>>, TupleConstOrV<ConstOrV<Word64, usize>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Word64, usize>>::from_i32(0));
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            let lsd = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                                Word64,
                                (),
                                (),
                                (),
                                (),
                                (),
                                (),
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::<Object>::from_v::<JSPrimitive>(object),
                                &AccessBuilder::for_bigint_least_significant_digit64(),
                            );
                            let sign =
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_v(bitfield),
                                    ConstOrV::<Word32, u32>::new(<BitField<bool, 0, 1>>::MASK_BOOL),
                                );
                            {
                                let mut state =
                                    rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                                let mut iteration: i32 = 0;
                                let mut bound = false as i32;
                                while iteration < 3 {
                                    if iteration == 2 {
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                    } else if iteration == 0
                                        && {
                                            bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(sign), ConstOrV::<Word32, u32>::new(1)), BranchHint::None), &raw mut state) as i32;
                                            bound
                                        } != 0
                                    {
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<LabelBase<false, Word64>, *const TupleConstOrV<ConstOrV<Word64, usize>>, TupleV<V<Word64>>, TupleConstOrV<ConstOrV<Word64, usize>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Word64, usize>>::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_sub(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::new(0), ConstOrV::<Word64, usize>::from_v(lsd))));
                                    }
                                    if bound != 0 {
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                    }
                                    bound = false as i32;
                                    iteration += 1;
                                }
                            }
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<LabelBase<false, Word64>, *const TupleConstOrV<ConstOrV<Word64, usize>>, TupleV<V<Word64>>, TupleConstOrV<ConstOrV<Word64, usize>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Word64, usize>>::new(lsd));
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                let result =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        LabelBase<false, Word64>,
                        TupleBoolV<V<Word64>>,
                        List1MachineLoweringReducer,
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                V::<Word>::from_v::<Word64>(result)
            }
            TruncateJSPrimitiveToUntaggedOpUntaggedKind::Bit => {
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    done = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                if matches!(input_assumptions, TruncateJSPrimitiveToUntaggedOpInputAssumptions::Object) {
                    // Perform Smi check.
                    {
                        let mut state =
                            rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Object>::from_v::<JSPrimitive>(object)), BranchHint::False), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                goto_2!(this, done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v::<JSPrimitive>(object), V::<MaybeObject>::from_v::<Smi>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tag_smi::<(), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::new(0))))), ConstOrV::<Word32, u32>::new(0)));
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                    // Otherwise fall through into HeapObject case.
                }
                // Check if {object} is a falsey root or the true value.
                // Undefined is the first root, so it's the smallest possible pointer
                // value, which means we don't have to subtract it for the range check.
                let object_as_word32 = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_word_ptr_to_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::bitcast_heap_object_to_word_ptr::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<HeapObject>::cast::<JSPrimitive>(object))));
                let true_as_word32 =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_constant::<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                        >,
                        GraphEmitter<
                            StackBottom<
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                List1MachineLoweringReducer,
                            >,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), crate::static_roots::TrueValue
                    );
                goto_if_2!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint32_less_than(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(object_as_word32),
                            ConstOrV::<Word32, u32>::from_v(true_as_word32)
                        ),
                        BranchHint::None
                    ),
                    done,
                    0
                );
                goto_if_2!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(object_as_word32),
                            ConstOrV::<Word32, u32>::from_v(true_as_word32)
                        ),
                        BranchHint::None
                    ),
                    done,
                    1
                );
                // Load the map of {object}.
                let map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_v::<JSPrimitive>(object),
                    SharedFlag::new(false),
                );
                if !Self::depend_on_no_undetectable_objects_protector(this) {
                    // Check if the {object} is undetectable and immediately return false.
                    let bitfield = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                        Word32,
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<Object>::from_v::<Map>(map),
                        &AccessBuilder::for_map_bit_field(),
                    );
                    goto_if_2!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_v(bitfield),
                                ConstOrV::<Word32, u32>::new(BitField::<bool, 1, 1, u8>::MASK_BOOL as u32)
                            ),
                            BranchHint::None
                        ),
                        done,
                        0
                    );
                }
                // Check if {object} is a HeapNumber.
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v::<Map>(map), V::<MaybeObject>::from_v::<Map>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<Map, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::heap_number_map((*this).factory as *mut FactoryBase<Factory>)))), BranchHint::False), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            // For HeapNumber {object}, just check that its value is not 0.0, -0.0
                            // or NaN.
                            let number_value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_heap_number_value(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<HeapNumber>::cast::<JSPrimitive>(object));
                            goto_2!(
                                this,
                                done,
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_less_than(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Float64, f64>::new(0.0),
                                    ConstOrV::<Float64, f64>::from_v(
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_abs::<
                                            (),
                                            (),
                                            (),
                                            (),
                                            (),
                                            (),
                                        >(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            ConstOrV::<Float64, f64>::from_v(number_value)
                                        )
                                    )
                                )
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                // Check if {object} is a BigInt.
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v::<Map>(map), V::<MaybeObject>::from_v::<Map>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<Map, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::bigint_map::<Isolate>((*this).factory as *mut FactoryBase<Factory>)))), BranchHint::False), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            let bitfield =
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                                    Word32,
                                    (),
                                    (),
                                    (),
                                    (),
                                    (),
                                    (),
                                >(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    V::<Object>::from_v::<JSPrimitive>(object),
                                    &AccessBuilder::for_bigint_bitfield(),
                                );
                            goto_2!(this, done, Self::is_non_zero::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(this, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(bitfield), ConstOrV::<Word32, u32>::new(BIT_FIELD_MASK_8))));
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                // All other values that reach here are true.
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                    LabelBase<false, Word32>,
                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                    TupleV<V<Word32>>,
                    TupleConstOrV<ConstOrV<Word32, u32>>,
                    (),
                    List1MachineLoweringReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    done,
                    &TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(1),
                );
                let result =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
                        List1MachineLoweringReducer,
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                    )
                    .parts()
                    .1;
                V::<Word>::from_v::<Word32>(result)
            }
        }
    }

    #[inline]
    pub unsafe fn reduce_truncate_js_primitive_to_word32_or_deopt(
        this: *mut Self,
        input: V<JSPrimitive>,
        frame_state: V<EagerFrameState>,
        input_requirement: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        feedback: *const FeedbackSource,
    ) -> V<Word> {
        rt::object!(
            Label<LabelBase<false, Word32>>,
            done = Label::<LabelBase<false, Word32>>::construct::<
                MachineLoweringReducer<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        // In the Smi case, just convert to int32.
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<
            LabelBase<false, Word32>,
            *const TupleConstOrV<ConstOrV<Word32, u32>>,
            TupleV<V<Word32>>,
            TupleConstOrV<ConstOrV<Word32, u32>>,
            (),
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_v::<JSPrimitive>(input),
                ),
                BranchHint::True,
            ),
            done,
            &TupleConstOrV::<ConstOrV<Word32, u32>>::new(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi::<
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
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Smi>::cast::<JSPrimitive>(input)
                ),
            ),
        );
        // Otherwise, check that it's a heap number or oddball and truncate the
        // value to int32.
        let number_value = Self::convert_heap_object_to_float64_or_deopt::<
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            List1MachineLoweringReducer,
        >(
            this,
            V::<Object>::from_v::<JSPrimitive>(input),
            frame_state,
            input_requirement,
            feedback,
            OptionalV::<Map>::nullopt(),
        );
        goto_2!(
            this,
            done,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::js_truncate_float64_to_word32(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Float64, f64>::from_v(number_value)
            )
        );
        let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
            LabelBase<false, Word32>,
            TupleBoolV<V<Word32>>,
            List1MachineLoweringReducer,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
        )
        .parts()
        .1;
        V::from_v::<Word32>(result)
    }

    #[inline]
    pub unsafe fn reduce_convert_js_primitive_to_object(
        this: *mut Self,
        value: V<JSPrimitive>,
        native_context: V<Context>,
        global_proxy: V<JSGlobalProxy>,
        mode: ConvertReceiverMode,
    ) -> V<Object> {
        match mode {
            ConvertReceiverMode::NullOrUndefined => V::<Object>::from_v::<JSGlobalProxy>(global_proxy),
            ConvertReceiverMode::NotNullOrUndefined | ConvertReceiverMode::Any => {
                rt::object!(
                    Label<LabelBase<false, Object>>,
                    done = Label::<LabelBase<false, Object>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // Check if {value} is already a JSReceiver (or null/undefined).
                rt::object!(
                    Label<LabelBase_2<false>>,
                    convert_to_object = Label::<LabelBase_2<false>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(
                        this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                    )
                );
                goto_if_2!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::<Object>::from_v::<JSPrimitive>(value)
                        ),
                        BranchHint::False
                    ),
                    convert_to_object
                );
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if_not::<
                    LabelBase_2<false>,
                    tuple_0,
                    tuple_0,
                    tuple_0,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConditionWithHint::new(
                        Self::js_any_is_not_primitive_heap_object::<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::<Object>::from_v::<JSPrimitive>(value),
                            V::<Map>::invalid(),
                        ),
                        BranchHint::True,
                    ),
                    convert_to_object,
                    rt::zeroed!(tuple_0),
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
                    done,
                    &TupleV::<V<Object>>::from_u_2::<V<JSPrimitive>, JSPrimitive>(value),
                );
                // Wrap the primitive {value} into a JSPrimitiveWrapper.
                let is_bound_1918 =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        LabelBase_2<false>,
                        TupleBool,
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        convert_to_object,
                        SourceLocation::current_if_debug(),
                    )
                    .parts()
                    .0;
                if is_bound_1918 {
                    if !matches!(mode, ConvertReceiverMode::NotNullOrUndefined) {
                        // Replace the {value} with the {global_proxy}.
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<LabelBase<false, Object>, *const TupleV<V<Object>>, TupleV<V<Object>>, TupleV<V<Object>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v::<JSPrimitive>(value), V::<MaybeObject>::from_v::<Undefined>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<Undefined, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::undefined_value((*this).factory as *mut FactoryBase<Factory>)))), BranchHint::False), done, &TupleV::<V<Object>>::from_u_2::<V<JSGlobalProxy>, JSGlobalProxy>(global_proxy));
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<LabelBase<false, Object>, *const TupleV<V<Object>>, TupleV<V<Object>>, TupleV<V<Object>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v::<JSPrimitive>(value), V::<MaybeObject>::from_v::<Null>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<Null, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::null_value((*this).factory as *mut FactoryBase<Factory>)))), BranchHint::False), done, &TupleV::<V<Object>>::from_u_2::<V<JSGlobalProxy>, JSGlobalProxy>(global_proxy));
                    }
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<LabelBase<false, Object>, *const TupleV<V<Object>>, TupleV<V<Object>>, TupleV<V<Object>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleV::<V<Object>>::from_u_2::<V<JSReceiver>, JSReceiver>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_context_to_object(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), native_context, &ToObjectArguments { input: V::<Object>::from_v::<JSPrimitive>(value) })));
                }
                let result =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        LabelBase<false, Object>,
                        TupleBoolV<V<Object>>,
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
        }
    }

    #[inline]
    pub unsafe fn reduce_new_array(
        this: *mut Self,
        mut length: V<Word64>,
        kind: NewArrayOpKind,
        allocation_type: AllocationType,
    ) -> V<Union<FixedArray, FixedDoubleArray>> {
        rt::object!(
            LabelFixedArray,
            done = LabelFixedArray::construct::<
                MachineLoweringReducer<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<
            LabelBase<false, Union<FixedArray, FixedDoubleArray>>,
            *const TupleV<V<Union<FixedArray, FixedDoubleArray>>>,
            TupleV<V<Union<FixedArray, FixedDoubleArray>>>,
            TupleV<V<Union<FixedArray, FixedDoubleArray>>>,
            (),
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_v(length),
                    ConstOrV::<Word64, usize>::new(0),
                ),
                BranchHint::None,
            ),
            done,
            &TupleV::<V<Union<FixedArray, FixedDoubleArray>>>::from_u_2::<V<FixedArray>, FixedArray>(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<
                    FixedArray,
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    FactoryBase::<Factory>::empty_fixed_array((*this).factory as *mut FactoryBase<Factory>),
                ),
            ),
        );
        // Compute the effective size of the backing store.
        // TODO(nicohartmann@): Replace ElementAccess by a Turboshaft replacement.
        let size_log2: isize;
        let array_map: Handle<Map>;
        let access: ElementAccess;
        let the_hole_value: V<Any>;
        match kind {
            NewArrayOpKind::Double => {
                size_log2 = DOUBLE_SIZE_LOG2 as isize;
                array_map = FactoryBase::<Factory>::fixed_double_array_map::<Isolate>(
                    (*this).factory as *mut FactoryBase<Factory>,
                );
                access = ElementAccess::new(
                    BaseTaggedness::TaggedBase,
                    FixedDoubleArray::offset_of_data_start(),
                    Type::number_or_hole(),
                    MachineType::Float64(),
                    WriteBarrierKind::NoWriteBarrier,
                );
                the_hole_value = V::<Any>::from_v::<Float64>(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_constant::<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                        >,
                        GraphEmitter<
                            StackBottom<
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                List1MachineLoweringReducer,
                            >,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        boxed_float::Float64::from_bits(HOLE_NAN_INT64),
                    ),
                );
            }
            NewArrayOpKind::Object => {
                size_log2 = TAGGED_SIZE_LOG2 as isize;
                array_map = FactoryBase::<Factory>::fixed_array_map((*this).factory as *mut FactoryBase<Factory>);
                access = ElementAccess::new(
                    BaseTaggedness::TaggedBase,
                    FixedArray::offset_of_data_start_fixed_array(),
                    Type::any(),
                    MachineType::AnyTagged(),
                    WriteBarrierKind::NoWriteBarrier,
                );
                the_hole_value = V::<Any>::from_v::<TheHole>(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<
                        TheHole,
                        ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                        >,
                        GraphEmitter<
                            StackBottom<
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                List1MachineLoweringReducer,
                            >,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        FactoryBase::<Factory>::the_hole_value((*this).factory as *mut FactoryBase<Factory>),
                    ),
                );
            }
        }
        let size = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_add(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_shift_left_3::<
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
                    ConstOrV::<Word64, usize>::from_v(length),
                    ConstOrV::<Word32, u32>::new(size_log2 as u32),
                ),
            ),
            ConstOrV::<Word64, usize>::new(access.header_size as usize),
        );
        // Allocate the result and initialize the header.
        let mut uninitialized_array = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::allocate::<
            Union<FixedArray, FixedDoubleArray>,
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
            ConstOrV::<Word64, usize>::from_v(size),
            allocation_type,
            AllocationAlignment::TaggedAligned,
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::initialize_field_field_access::<
            Union<FixedArray, FixedDoubleArray>,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut uninitialized_array,
            &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)),
            V::<Any>::from_v::<Map>(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<
                    Map,
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), array_map),
            ),
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::initialize_field_field_access::<
            Union<FixedArray, FixedDoubleArray>,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut uninitialized_array,
            &AccessBuilder::for_fixed_array_length(),
            V::<Any>::from_v::<Word32>(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_word_ptr_to_word32(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_v(length),
                ),
            ),
        );
        rt::object!(ScopedVar<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>, index = ScopedVar::<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::construct::<MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>, ConstOrV<Word64, usize>, WasmLoweringReducer<StringEscapeAnalysisReducer>, List1MachineLoweringReducer>(this, ConstOrV::<Word64, usize>::new(0)));
        {
            rt::local!(parts, TupleBoolLoopLabel);
            {
                rt::temp!(t, function_2<V<Word32>>);
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_while(
                    parts,
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    {
                        function_2::<V<Word32>>::construct::<
                            ReduceNewArrayClosure<
                                FastApiCallLoweringReducer<
                                    VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                                >,
                            >,
                        >(
                            t.p(),
                            ReduceNewArrayClosure::<
                                FastApiCallLoweringReducer<
                                    VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                                >,
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            > {
                                this_: this,
                                index,
                                length: &raw mut length,
                            },
                        );
                        t.live()
                    },
                );
            }
            let _parts = rt::guard(parts);
            let run_loop_2071 = &raw mut (*parts).__base.base___tuple_leaf.__value;
            let loop_header_xx = &raw mut (*parts).__base.base___tuple_leaf_.__value;
            let loop_exit_xx = &raw mut (*parts).__base.base___tuple_leaf__.__value;
            while *run_loop_2071 {
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::initialize_non_array_buffer_element(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &raw mut uninitialized_array,
                    &raw const access,
                    Var::<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::to_word64_v::<
                        WasmLoweringReducer<StringEscapeAnalysisReducer>,
                    >(
                        index as *const Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>
                    ),
                    the_hole_value,
                );
                // Advance the {index}.
                Var::<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::assign::<ConstOrV<Word64, usize>, WasmLoweringReducer<StringEscapeAnalysisReducer>, List1MachineLoweringReducer>(index as *mut Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>, ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_add(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), Var::<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::to_word64_const_or_v::<WasmLoweringReducer<StringEscapeAnalysisReducer>>(index as *const Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>), ConstOrV::<Word64, usize>::new(1))));
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_while_loop(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    loop_header_xx,
                    loop_exit_xx,
                );
                *run_loop_2071 = false;
            }
        }
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
            LabelBase<false, Union<FixedArray, FixedDoubleArray>>,
            *const TupleV<V<Union<FixedArray, FixedDoubleArray>>>,
            TupleV<V<Union<FixedArray, FixedDoubleArray>>>,
            TupleV<V<Union<FixedArray, FixedDoubleArray>>>,
            (),
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            done,
            &TupleV::<V<Union<FixedArray, FixedDoubleArray>>>::from_u(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::finish_initialization::<
                    Union<FixedArray, FixedDoubleArray>,
                >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut uninitialized_array),
            ),
        );
        let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
            LabelBase<false, Union<FixedArray, FixedDoubleArray>>,
            TupleBoolV<V<Union<FixedArray, FixedDoubleArray>>>,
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
    pub unsafe fn reduce_load_field_by_index(this: *mut Self, object: V<Object>, field_index: V<Word32>) -> V<Object> {
        // Index encoding (see `src/objects/field-index-inl.h`):
        // For efficiency, the LoadByFieldIndex instruction takes an index that is
        // optimized for quick access. If the property is inline, the index is
        // positive. If it's out-of-line, the encoded index is -raw_index - 1 to
        // disambiguate the zero out-of-line index from the zero inobject case.
        // The index itself is shifted up by one bit, the lower-most bit
        // signifying if the field is a mutable double box (1) or not (0).
        let index = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int_ptr(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word32, u32>::from_v(field_index),
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            double_field = Label::<LabelBase_2<false>>::construct::<
                MachineLoweringReducer<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        rt::object!(
            Label<LabelBase<false, Object>>,
            done = Label::<LabelBase<false, Object>>::construct::<
                MachineLoweringReducer<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        // Check if field is a mutable double field.
        goto_if_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_word_ptr_to_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(index))), ConstOrV::<Word32, u32>::new(1))), ConstOrV::<Word32, u32>::new(1)), BranchHint::False), double_field);
        // The field is a proper Tagged field on {object}. The {index} is
        // shifted to the left by one in the code below.

        // Check if field is in-object or out-of-object.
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
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int_ptr_less_than(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word64, usize>::from_v(index),
                                    ConstOrV::<Word64, usize>::new(0),
                                ),
                                BranchHint::None,
                            ),
                            &raw mut state,
                        ) as i32;
                    bound
                } != 0
                {
                    // The field is located in the properties backing store of {object}.
                    // The {index} is equal to the negated out of property index plus 1.
                    let properties = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                        Object,
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        object,
                        &AccessBuilder::for_js_object_properties_or_hash_known_pointer(),
                    );
                    let out_of_object_index =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_sub(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word64, usize>::new(0),
                            ConstOrV::<Word64, usize>::from_v(index),
                        );
                    let result = V::<Object>::from_op_index(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_optional_op_index::<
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
                            properties.base,
                            OptionalOpIndex::from_op_index(out_of_object_index.base),
                            LoadOpKind::aligned(BaseTaggedness::TaggedBase),
                            MemoryRepresentation::any_tagged(),
                            FixedArray::offset_of_data_start_fixed_array().wrapping_sub(TAGGED_SIZE),
                            (TAGGED_SIZE_LOG2 - 1) as u8,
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
                        done,
                        &TupleV::<V<Object>>::from_u(result),
                    );
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    // This field is located in the {object} itself.
                    let result = V::<Object>::from_op_index(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_optional_op_index::<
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
                            object.base,
                            OptionalOpIndex::from_op_index(index.base),
                            LoadOpKind::aligned(BaseTaggedness::TaggedBase),
                            MemoryRepresentation::any_tagged(),
                            JSObject::HEADER_SIZE,
                            (TAGGED_SIZE_LOG2 - 1) as u8,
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
                        done,
                        &TupleV::<V<Object>>::from_u(result),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        let is_bound_2162 =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                LabelBase_2<false>,
                TupleBool,
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)), double_field, SourceLocation::current_if_debug()
            )
            .parts()
            .0;
        if is_bound_2162 {
            // If field is a Double field, either unboxed in the object on 64 bit
            // architectures, or a mutable HeapNumber.
            let double_index =
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_shift_right_arithmetic(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_v(index),
                    ConstOrV::<Word32, u32>::new(1),
                );
            rt::object!(
                Label<LabelBase<false, Object>>,
                loaded_field = Label::<LabelBase<false, Object>>::construct::<
                    MachineLoweringReducer<
                        FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                    >,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
            );
            // Check if field is in-object or out-of-object.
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
                            bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int_ptr_less_than(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(double_index), ConstOrV::<Word64, usize>::new(0)), BranchHint::None), &raw mut state) as i32;
                            bound
                        } != 0
                    {
                        let properties = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                            Object,
                            (),
                            (),
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            object,
                            &AccessBuilder::for_js_object_properties_or_hash_known_pointer(),
                        );
                        let out_of_object_index =
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_sub(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word64, usize>::new(0),
                                ConstOrV::<Word64, usize>::from_v(double_index),
                            );
                        let result = V::<Object>::from_op_index(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_optional_op_index::<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                    >,
                                >,
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                >,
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
                                properties.base,
                                OptionalOpIndex::from_op_index(out_of_object_index.base),
                                LoadOpKind::aligned(BaseTaggedness::TaggedBase),
                                MemoryRepresentation::any_tagged(),
                                FixedArray::offset_of_data_start_fixed_array().wrapping_sub(TAGGED_SIZE),
                                TAGGED_SIZE_LOG2 as u8,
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
                            loaded_field,
                            &TupleV::<V<Object>>::from_u(result),
                        );
                    } else if iteration == 1
                        && {
                            bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                            bound
                        } != 0
                    {
                        // The field is located in the {object} itself.
                        let result = V::<Object>::from_op_index(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_optional_op_index::<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                    >,
                                >,
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                >,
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
                                object.base,
                                OptionalOpIndex::from_op_index(double_index.base),
                                LoadOpKind::aligned(BaseTaggedness::TaggedBase),
                                MemoryRepresentation::any_tagged(),
                                JSObject::HEADER_SIZE,
                                TAGGED_SIZE_LOG2 as u8,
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
                            loaded_field,
                            &TupleV::<V<Object>>::from_u(result),
                        );
                    }
                    if bound != 0 {
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    bound = false as i32;
                    iteration += 1;
                }
            }
            let (is_bound_2190, field) =
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                    LabelBase<false, Object>,
                    TupleBoolV<V<Object>>,
                    List1MachineLoweringReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    loaded_field,
                    SourceLocation::current_if_debug(),
                )
                .parts();
            if is_bound_2190 {
                // We may have transitioned in-place away from double, so check that
                // this is a HeapNumber -- otherwise the load is fine and we don't need
                // to copy anything anyway.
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
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            field,
                        ),
                        BranchHint::None,
                    ),
                    done,
                    &TupleV::<V<Object>>::from_u(field),
                );
                let map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    field,
                    SharedFlag::new(false),
                );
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
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::<MaybeObject>::from_v::<Map>(map),
                            V::<MaybeObject>::from_v::<Map>(
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<
                                    Map,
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
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    FactoryBase::<Factory>::heap_number_map(
                                        (*this).factory as *mut FactoryBase<Factory>,
                                    ),
                                ),
                            ),
                        ),
                        BranchHint::None,
                    ),
                    done,
                    &TupleV::<V<Object>>::from_u(field),
                );
                let value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_heap_number_value(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<HeapNumber>::cast::<Object>(field),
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
                    done,
                    &TupleV::<V<Object>>::from_u_2::<V<HeapNumber>, HeapNumber>(Self::allocate_heap_number::<
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        List1MachineLoweringReducer,
                    >(this, value)),
                );
            }
        }
        let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
            LabelBase<false, Object>,
            TupleBoolV<V<Object>>,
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
    pub unsafe fn reduce_load_dictionary_field(
        this: *mut Self,
        object: V<JSReceiver>,
        receiver: V<Object>,
        context: V<Context>,
        frame_state: V<LazyFrameState>,
        raw_index: usize,
        name: NameRef,
        feedback: *const FeedbackSource,
        is_super: bool,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
    ) -> V<Object> {
        let index = InternalIndex::new(raw_index);
        rt::object!(
            Label<LabelBase<false, Object>>,
            done = Label::<LabelBase<false, Object>>::construct::<
                MachineLoweringReducer<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        let properties = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
            HeapObject,
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::<Object>::from_v::<JSReceiver>(object),
            &AccessBuilder::for_js_object_properties_or_hash(),
        );
        let entry_index = HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX
            .wrapping_add(index.as_int().wrapping_mul(HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE));
        let max_index =
            entry_index.wrapping_add(HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE).wrapping_sub(1);
        let length = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
            Word32,
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::<Object>::from_v::<HeapObject>(properties),
            &AccessBuilder::for_fixed_array_length(),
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
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint32_less_than(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::new(max_index as u32),
                                    ConstOrV::<Word32, u32>::from_v(length),
                                ),
                                BranchHint::True,
                            ),
                            &raw mut state,
                        ) as i32;
                    bound
                } != 0
                {
                    let key_offset =
                        <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(entry_index + ENTRY_KEY_INDEX);
                    let key = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_tagged_field::<
                        Object,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<Object>::from_v::<HeapObject>(properties),
                        key_offset,
                    );
                    {
                        let mut state =
                            rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v::<Object>(key), V::<MaybeObject>::from_v::<Name>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<Name, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), NameRef::object(&raw const name)))), BranchHint::True), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                let details_offset = <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(
                                    entry_index.wrapping_add(NameDictionary::ENTRY_DETAILS_INDEX),
                                );
                                let details = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_tagged_field::<Smi>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Object>::from_v::<HeapObject>(properties), details_offset);
                                let details_int =
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi::<
                                        EmitProjectionReducer<
                                            ValueNumberingReducer<
                                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                            >,
                                        >,
                                        ValueNumberingReducer<
                                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                        >,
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
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), details
                                    );
                                let kind = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(details_int), ConstOrV::<Word32, u32>::new(<BitField<PropertyKind, 0, 1>>::MASK_PROPERTY_KIND));
                                {
                                    let mut state = rt::room!(
                                        ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer
                                    );
                                    let mut iteration: i32 = 0;
                                    let mut bound = false as i32;
                                    while iteration < 3 {
                                        if iteration == 2 {
                                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                        } else if iteration == 0
                                            && {
                                                bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(kind), ConstOrV::<Word32, u32>::new(<BitField<PropertyKind, 0, 1>>::encode(PropertyKind::Data))), BranchHint::True), &raw mut state) as i32;
                                                bound
                                            } != 0
                                        {
                                            let value_offset =
                                                <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(
                                                    entry_index.wrapping_add(NameDictionary::ENTRY_VALUE_INDEX),
                                                );
                                            let value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_tagged_field::<Object>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Object>::from_v::<HeapObject>(properties), value_offset);
                                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<LabelBase<false, Object>, *const TupleV<V<Object>>, TupleV<V<Object>>, TupleV<V<Object>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleV::<V<Object>>::from_u(value));
                                        }
                                        if bound != 0 {
                                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                        }
                                        bound = false as i32;
                                        iteration += 1;
                                    }
                                }
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                }
                if bound != 0 {
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        let fallback_result: V<JSAny> = if is_super {
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_lazy_frame_state_context_load_super_ic(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), OptionalV::<LazyFrameState>::from_v(frame_state), context, &LoadSuperICArguments { receiver, lookup_start_object: V::<Object>::from_v::<JSReceiver>(object), name: AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<Name, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), NameRef::object(&raw const name)), slot: V::<Object>::from_op_index(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_index_constant::<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FeedbackSource::index(feedback))), vector: V::<HeapObject>::from_v::<FeedbackVector>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<FeedbackVector, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), (*feedback).vector)) }, lazy_deopt_on_throw)
        } else {
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_lazy_frame_state_context_load_ic(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), OptionalV::<LazyFrameState>::from_v(frame_state), context, &LoadICArguments { object: V::<Object>::from_v::<JSReceiver>(object), name: AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<Name, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), NameRef::object(&raw const name)), slot: V::<Object>::from_op_index(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_index_constant::<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FeedbackSource::index(feedback))), vector: V::<HeapObject>::from_v::<FeedbackVector>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<FeedbackVector, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), (*feedback).vector)) }, lazy_deopt_on_throw)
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
            done,
            &TupleV::<V<Object>>::from_u_2::<V<JSAny>, JSAny>(fallback_result),
        );
        let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
            LabelBase<false, Object>,
            TupleBoolV<V<Object>>,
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
    pub unsafe fn reduce_word_binop_deopt_on_overflow(
        this: *mut Self,
        left: V<Word>,
        right: V<Word>,
        frame_state: V<EagerFrameState>,
        kind: WordBinopDeoptOnOverflowOpKind,
        rep: WordRepresentation,
        feedback: FeedbackSource,
        mode: CheckForMinusZeroMode,
    ) -> V<Word> {
        match kind {
            WordBinopDeoptOnOverflowOpKind::SignedAdd => {
                let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int_add_check_overflow::<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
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
                >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), left, right, rep);
                let overflow = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::projection::<
                    Tuple<Word, Word32>,
                    1,
                >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), result);
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    overflow,
                    frame_state,
                    DeoptimizeReason::Overflow,
                    &raw const feedback,
                );
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::projection_tuple::<
                    Word,
                    Word32,
                    Word,
                    0,
                >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), result, rep.base)
            }
            WordBinopDeoptOnOverflowOpKind::SignedSub => {
                let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int_sub_check_overflow::<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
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
                >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), left, right, rep);
                let overflow = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::projection::<
                    Tuple<Word, Word32>,
                    1,
                >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), result);
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    overflow,
                    frame_state,
                    DeoptimizeReason::Overflow,
                    &raw const feedback,
                );
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::projection_tuple::<
                    Word,
                    Word32,
                    Word,
                    0,
                >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), result, rep.base)
            }
            WordBinopDeoptOnOverflowOpKind::SignedMul => {
                if eq(rep.base.base, WordRepresentation::word32().base.base) {
                    let left_w32 = V::<Word32>::cast::<Word>(left);
                    let right_w32 = V::<Word32>::cast::<Word>(right);
                    let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_mul_check_overflow_word32::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(left_w32), ConstOrV::<Word32, u32>::from_v(right_w32));
                    let overflow = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::projection::<
                        Word32Pair,
                        1,
                    >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), result);
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        overflow,
                        frame_state,
                        DeoptimizeReason::Overflow,
                        &raw const feedback,
                    );
                    let value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::projection::<
                        Word32Pair,
                        0,
                    >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), result);
                    if matches!(mode, CheckForMinusZeroMode::CheckForMinusZero) {
                        {
                            let mut state =
                                rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                } else if iteration == 0
                                    && {
                                        bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(value), ConstOrV::<Word32, u32>::new(0)), BranchHint::None), &raw mut state) as i32;
                                        bound
                                    } != 0
                                {
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<(), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_or(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(left_w32), ConstOrV::<Word32, u32>::from_v(right_w32))), ConstOrV::<Word32, u32>::new(0)), frame_state, DeoptimizeReason::MinusZero, &raw const feedback);
                                }
                                if bound != 0 {
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                }
                                bound = false as i32;
                                iteration += 1;
                            }
                        }
                    }
                    V::<Word>::from_v::<Word32>(value)
                } else {
                    let result =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int64_mul_check_overflow(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word64, usize>::from_v(V::<Word64>::cast::<Word>(left)),
                            ConstOrV::<Word64, usize>::from_v(V::<Word64>::cast::<Word>(right)),
                        );
                    let overflow = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::projection::<
                        Tuple<Word64, Word32>,
                        1,
                    >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), result);
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        overflow,
                        frame_state,
                        DeoptimizeReason::Overflow,
                        &raw const feedback,
                    );
                    V::<Word>::from_v::<Word64>(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::projection_word_with_bits::<
                            Tuple<Word64, Word32>,
                            0,
                        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), result),
                    )
                }
            }
            WordBinopDeoptOnOverflowOpKind::SignedDiv => {
                if eq(rep.base.base, WordRepresentation::word32().base.base) {
                    let left_w32 = V::<Word32>::cast::<Word>(left);
                    let right_w32 = V::<Word32>::cast::<Word>(right);
                    // Check if the {rhs} is a known power of two.
                    let mut divisor: i32 = 0;
                    if (*AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::matcher(
                        (Self::asm(this) as *const u8).add(size_of::<AssemblerData>())
                            as *const AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                    ))
                    .match_power_of_two_word32_constant(V::<Any>::from_v::<Word32>(right_w32), &raw mut divisor)
                    {
                        // Since we know that {rhs} is a power of two, we can perform a fast
                        // check to see if the relevant least significant bits of the {lhs}
                        // are all zero, and if so we know that we can perform a division
                        // safely (and fast by doing an arithmetic - aka sign preserving -
                        // right shift on {lhs}).
                        let check = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_v(left_w32),
                                    ConstOrV::<Word32, u32>::new(divisor.wrapping_sub(1) as u32),
                                ),
                            ),
                            ConstOrV::<Word32, u32>::new(0),
                        );
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), check, frame_state, DeoptimizeReason::LostPrecision, &raw const feedback);
                        V::<Word>::from_v::<Word32>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_shift_right_arithmetic_shift_out_zeros_2::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(left_w32), ConstOrV::<Word32, u32>::new(which_power_of_two_i32(divisor) as u32)))
                    } else {
                        rt::object!(
                            Label<LabelBase<false, Word32>>,
                            done = Label::<LabelBase<false, Word32>>::construct::<
                                MachineLoweringReducer<
                                    FastApiCallLoweringReducer<
                                        VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                                    >,
                                >,
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            >(
                                this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                            )
                        );
                        // Check if {rhs} is positive (and not zero).
                        {
                            let mut state =
                                rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                } else if iteration == 0
                                    && {
                                        bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::new(0), ConstOrV::<Word32, u32>::from_v(right_w32)), BranchHint::None), &raw mut state) as i32;
                                        bound
                                    } != 0
                                {
                                    goto_2!(
                                        this,
                                        done,
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_div(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            ConstOrV::<Word32, u32>::from_v(left_w32),
                                            ConstOrV::<Word32, u32>::from_v(right_w32)
                                        )
                                    );
                                } else if iteration == 1
                                    && {
                                        bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                        bound
                                    } != 0
                                {
                                    // Check if {rhs} is zero.
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<(), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(right_w32), ConstOrV::<Word32, u32>::new(0)), frame_state, DeoptimizeReason::DivisionByZero, &raw const feedback);
                                    // Check if {lhs} is zero, as that would produce minus zero.
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<(), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(left_w32), ConstOrV::<Word32, u32>::new(0)), frame_state, DeoptimizeReason::MinusZero, &raw const feedback);
                                    // Check if {lhs} is MIN_INT and {rhs} is -1, in which case we'd
                                    // have to return -kMinInt, which is not representable as Word32.
                                    {
                                        let mut state = rt::room!(
                                            ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer
                                        );
                                        let mut iteration: i32 = 0;
                                        let mut bound = false as i32;
                                        while iteration < 3 {
                                            if iteration == 2 {
                                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                            } else if iteration == 0
                                                && {
                                                    bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(left_w32), ConstOrV::<Word32, u32>::new(MIN_INT as u32)), BranchHint::False), &raw mut state) as i32;
                                                    bound
                                                } != 0
                                            {
                                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<(), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(right_w32), ConstOrV::<Word32, u32>::new(u32::MAX)), frame_state, DeoptimizeReason::Overflow, &raw const feedback);
                                            }
                                            if bound != 0 {
                                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                            }
                                            bound = false as i32;
                                            iteration += 1;
                                        }
                                    }
                                    goto_2!(
                                        this,
                                        done,
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_div(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            ConstOrV::<Word32, u32>::from_v(left_w32),
                                            ConstOrV::<Word32, u32>::from_v(right_w32)
                                        )
                                    );
                                }
                                if bound != 0 {
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                }
                                bound = false as i32;
                                iteration += 1;
                            }
                        }
                        let value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<LabelBase<false, Word32>, TupleBoolV<V<Word32>>, List1MachineLoweringReducer, (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                        let lossless = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(left_w32),
                            ConstOrV::<Word32, u32>::from_v(
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_mul(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_v(value),
                                    ConstOrV::<Word32, u32>::from_v(right_w32),
                                ),
                            ),
                        );
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), lossless, frame_state, DeoptimizeReason::LostPrecision, &raw const feedback);
                        V::<Word>::from_v::<Word32>(value)
                    }
                } else {
                    let left_w64 = V::<Word64>::cast::<Word>(left);
                    let right_w64 = V::<Word64>::cast::<Word>(right);
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word64, usize>::from_v(right_w64),
                            ConstOrV::<Word64, usize>::new(0),
                        ),
                        frame_state,
                        DeoptimizeReason::DivisionByZero,
                        &raw const feedback,
                    );
                    // Check if {lhs} is kMinInt64 and {rhs} is -1, in which case we'd
                    // have to return -kMinInt64, which is not representable as Word64.
                    {
                        let mut state =
                            rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(left_w64), ConstOrV::<Word64, usize>::new(isize::MIN as usize)), BranchHint::False), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<(), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(right_w64), ConstOrV::<Word64, usize>::new(usize::MAX)), frame_state, DeoptimizeReason::Overflow, &raw const feedback);
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                    V::<Word>::from_v::<Word64>(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int64_div(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word64, usize>::from_v(left_w64),
                            ConstOrV::<Word64, usize>::from_v(right_w64),
                        ),
                    )
                }
            }
            WordBinopDeoptOnOverflowOpKind::SignedMod => {
                if eq(rep.base.base, WordRepresentation::word32().base.base) {
                    let left_w32 = V::<Word32>::cast::<Word>(left);
                    let right_w32 = V::<Word32>::cast::<Word>(right);
                    // General case for signed integer modulus, with optimization for
                    // (unknown) power of 2 right hand side.
                    //
                    //   if rhs <= 0 then
                    //     rhs = -rhs
                    //     deopt if rhs == 0
                    //   if lhs < 0 then
                    //     let lhs_abs = -lhs in
                    //     let res = lhs_abs % rhs in
                    //     deopt if res == 0
                    //     -res
                    //   else
                    //     let msk = rhs - 1 in
                    //     if rhs & msk == 0 then
                    //       lhs & msk
                    //     else
                    //       lhs % rhs
                    //
                    rt::object!(
                        Label<LabelBase<false, Word32>>,
                        rhs_checked = Label::<LabelBase<false, Word32>>::construct::<
                            MachineLoweringReducer<
                                FastApiCallLoweringReducer<
                                    VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                                >,
                            >,
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        >(
                            this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                        )
                    );
                    rt::object!(
                        Label<LabelBase<false, Word32>>,
                        done = Label::<LabelBase<false, Word32>>::construct::<
                            MachineLoweringReducer<
                                FastApiCallLoweringReducer<
                                    VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                                >,
                            >,
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        >(
                            this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                        )
                    );
                    // Check if {rhs} is not strictly positive.
                    {
                        let mut state =
                            rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than_or_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(right_w32), ConstOrV::<Word32, u32>::new(0)), BranchHint::None), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                // Negate {rhs}, might still produce a negative result in case of
                                // -2^31, but that is handled safely below.
                                let temp =
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_sub(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Word32, u32>::new(0),
                                        ConstOrV::<Word32, u32>::from_v(right_w32),
                                    );
                                // Ensure that {rhs} is not zero, otherwise we'd have to return NaN.
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), temp, frame_state, DeoptimizeReason::DivisionByZero, &raw const feedback);
                                goto_2!(this, rhs_checked, temp);
                            } else if iteration == 1
                                && {
                                    bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                goto_2!(this, rhs_checked, right_w32);
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                    let rhs_value =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                            LabelBase<false, Word32>,
                            TupleBoolV<V<Word32>>,
                            List1MachineLoweringReducer,
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            rhs_checked,
                            SourceLocation::current_if_debug(),
                        )
                        .parts()
                        .1;
                    {
                        let mut state =
                            rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(left_w32), ConstOrV::<Word32, u32>::new(0)), BranchHint::None), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                // The {lhs} is a negative integer. This is very unlikely and
                                // we intentionally don't use the build_uint32_mod() here, which
                                // would try to figure out whether {rhs} is a power of two,
                                // since this is intended to be a slow-path.
                                let temp = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint32_mod(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_sub(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::new(0), ConstOrV::<Word32, u32>::from_v(left_w32))), ConstOrV::<Word32, u32>::from_v(rhs_value));
                                // Check if we would have to return -0.
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<(), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(temp), ConstOrV::<Word32, u32>::new(0)), frame_state, DeoptimizeReason::MinusZero, &raw const feedback);
                                goto_2!(
                                    this,
                                    done,
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_sub(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Word32, u32>::new(0),
                                        ConstOrV::<Word32, u32>::from_v(temp)
                                    )
                                );
                            } else if iteration == 1
                                && {
                                    bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                // The {lhs} is a non-negative integer.
                                goto_2!(
                                    this,
                                    done,
                                    Self::build_uint32_mod::<
                                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                        List1MachineLoweringReducer,
                                    >(this, left_w32, rhs_value)
                                );
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                    let result =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                            LabelBase<false, Word32>,
                            TupleBoolV<V<Word32>>,
                            List1MachineLoweringReducer,
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            done,
                            SourceLocation::current_if_debug(),
                        )
                        .parts()
                        .1;
                    V::<Word>::from_v::<Word32>(result)
                } else {
                    let left_w64 = V::<Word64>::cast::<Word>(left);
                    let right_w64 = V::<Word64>::cast::<Word>(right);
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word64, usize>::from_v(right_w64),
                            ConstOrV::<Word64, usize>::new(0),
                        ),
                        frame_state,
                        DeoptimizeReason::DivisionByZero,
                        &raw const feedback,
                    );
                    // While the mod-result cannot overflow, the underlying instruction is
                    // `idiv` and will trap when the accompanying div-result overflows.
                    {
                        let mut state =
                            rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(left_w64), ConstOrV::<Word64, usize>::new(isize::MIN as usize)), BranchHint::False), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<(), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word64_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(right_w64), ConstOrV::<Word64, usize>::new(usize::MAX)), frame_state, DeoptimizeReason::Overflow, &raw const feedback);
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                    V::<Word>::from_v::<Word64>(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int64_mod(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word64, usize>::from_v(left_w64),
                            ConstOrV::<Word64, usize>::from_v(right_w64),
                        ),
                    )
                }
            }
            WordBinopDeoptOnOverflowOpKind::UnsignedDiv => {
                let left_w32 = V::<Word32>::cast::<Word>(left);
                let right_w32 = V::<Word32>::cast::<Word>(right);
                // Check if the {rhs} is a known power of two.
                let mut divisor: i32 = 0;
                if (*AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::matcher(
                    (Self::asm(this) as *const u8).add(size_of::<AssemblerData>())
                        as *const AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                ))
                .match_power_of_two_word32_constant(V::<Any>::from_v::<Word32>(right_w32), &raw mut divisor)
                {
                    // Since we know that {rhs} is a power of two, we can perform a fast
                    // check to see if the relevant least significant bits of the {lhs}
                    // are all zero, and if so we know that we can perform a division
                    // safely (and fast by doing a logical - aka zero extending - right
                    // shift on {lhs}).
                    let check = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_v(left_w32),
                                ConstOrV::<Word32, u32>::new(divisor.wrapping_sub(1) as u32),
                            ),
                        ),
                        ConstOrV::<Word32, u32>::new(0),
                    );
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), check, frame_state, DeoptimizeReason::LostPrecision, &raw const feedback);
                    V::<Word>::from_v::<Word32>(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_shift_right_logical::<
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
                            ConstOrV::<Word32, u32>::from_v(left_w32),
                            ConstOrV::<Word32, u32>::new(which_power_of_two_i32(divisor) as u32),
                        ),
                    )
                } else {
                    // Ensure that {rhs} is not zero, otherwise we'd have to return NaN.
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(right_w32),
                            ConstOrV::<Word32, u32>::new(0),
                        ),
                        frame_state,
                        DeoptimizeReason::DivisionByZero,
                        &raw const feedback,
                    );
                    // Perform the actual unsigned integer division.
                    let value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint32_div(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(left_w32),
                        ConstOrV::<Word32, u32>::from_v(right_w32),
                    );
                    // Check if the remainder is non-zero.
                    let lossless = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(left_w32),
                        ConstOrV::<Word32, u32>::from_v(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_mul(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_v(right_w32),
                                ConstOrV::<Word32, u32>::from_v(value),
                            ),
                        ),
                    );
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), lossless, frame_state, DeoptimizeReason::LostPrecision, &raw const feedback);
                    V::<Word>::from_v::<Word32>(value)
                }
            }
            WordBinopDeoptOnOverflowOpKind::UnsignedMod => {
                let left_w32 = V::<Word32>::cast::<Word>(left);
                let right_w32 = V::<Word32>::cast::<Word>(right);
                // Ensure that {rhs} is not zero, otherwise we'd have to return NaN.
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(right_w32),
                        ConstOrV::<Word32, u32>::new(0),
                    ),
                    frame_state,
                    DeoptimizeReason::DivisionByZero,
                    &raw const feedback,
                );
                V::<Word>::from_v::<Word32>(Self::build_uint32_mod::<
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    List1MachineLoweringReducer,
                >(this, left_w32, right_w32))
            }
        }
    }

    #[inline]
    pub unsafe fn reduce_bigint_binop(
        this: *mut Self,
        left: V<BigInt>,
        right: V<BigInt>,
        frame_state: V<EagerFrameState>,
        kind: BigIntBinopOpKind,
    ) -> V<BigInt> {
        let builtin = Self::get_builtin_for_bigint_binop(this, kind);
        match kind {
            BigIntBinopOpKind::Add
            | BigIntBinopOpKind::Sub
            | BigIntBinopOpKind::BitwiseAnd
            | BigIntBinopOpKind::BitwiseXor
            | BigIntBinopOpKind::ShiftLeft
            | BigIntBinopOpKind::ShiftRightArithmetic => {
                let result =
                    V::<Numeric>::from_op_index(Self::call_builtin_for_bigint_op::<
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        List1MachineLoweringReducer,
                    >(
                        this, builtin, initializer_list::of(&[left.base, right.base])
                    ));
                // Check for exception sentinel: Smi 0 is returned to signal
                // BigIntTooBig.
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<Object>::from_v::<Numeric>(result),
                    ),
                    frame_state,
                    DeoptimizeReason::BigIntTooBig,
                    &FeedbackSource::new(),
                );
                V::<BigInt>::cast::<Numeric>(result)
            }
            BigIntBinopOpKind::Mul | BigIntBinopOpKind::Div | BigIntBinopOpKind::Mod => {
                let result =
                    V::<Numeric>::from_op_index(Self::call_builtin_for_bigint_op::<
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        List1MachineLoweringReducer,
                    >(
                        this, builtin, initializer_list::of(&[left.base, right.base])
                    ));
                // Check for exception sentinel: Smi 1 is returned to signal
                // TerminationRequested.
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v::<Numeric>(result), V::<MaybeObject>::from_v::<Smi>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tag_smi::<(), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::new(1)))), BranchHint::False), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_runtime_no_arguments::<Object, { TerminateExecution::FUNCTION as i32 }, (), TerminateExecution, ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Context>::from_v::<NativeContext>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<NativeContext, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), NativeContextRef::object(&JSHeapBroker::target_native_context((*this).broker)))), &NoArguments { _empty: 0 });
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::unreachable::<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                >,
                                EmitProjectionReducer<
                                    ValueNumberingReducer<
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                    >,
                                >,
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                GraphEmitter<
                                    StackBottom<
                                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                        List1MachineLoweringReducer,
                                    >,
                                >,
                                GraphEmitter<
                                    StackBottom<
                                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                        List1MachineLoweringReducer,
                                    >,
                                >,
                            >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)));
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                // Check for exception sentinel: Smi 0 is returned to signal
                // BigIntTooBig or DivisionByZero.
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<Object>::from_v::<Numeric>(result),
                    ),
                    frame_state,
                    if matches!(kind, BigIntBinopOpKind::Mul) {
                        DeoptimizeReason::BigIntTooBig
                    } else {
                        DeoptimizeReason::DivisionByZero
                    },
                    &FeedbackSource::new(),
                );
                V::<BigInt>::cast::<Numeric>(result)
            }
            BigIntBinopOpKind::BitwiseOr => {
                V::<BigInt>::from_op_index(Self::call_builtin_for_bigint_op::<
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    List1MachineLoweringReducer,
                >(
                    this, builtin, initializer_list::of(&[left.base, right.base])
                ))
            }
        }
    }

    #[inline]
    pub unsafe fn reduce_string_at(
        this: *mut Self,
        string: V<String>,
        pos: V<Word64>,
        kind: StringAtOpKind,
    ) -> V<Word32> {
        if matches!(kind, StringAtOpKind::CharCode) {
            rt::object!(
                Label<LabelBase<false, Word32>>,
                done = Label::<LabelBase<false, Word32>>::construct::<
                    MachineLoweringReducer<
                        FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                    >,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
            );
            let cst = (*AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::matcher(
                (Self::asm(this) as *const u8).add(size_of::<AssemblerData>())
                    as *const AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
            ))
            .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v::<String>(string));
            if !cst.is_null() && matches!((*cst).kind, ConstantOpKind::HeapObject) {
                // For constant SeqString, we have a fast-path that doesn't run through
                // the loop. It requires fewer loads (we only load the map once, but not
                // the instance type), uses static 1/2-byte, and only uses a single
                // comparison to check that the string has indeed the correct SeqString
                // map.
                rt::object!(unpark = UnparkedScopeIfNeeded::construct((*this).broker, true));
                let ref_ = make_ref_handle_heap_object((*this).broker, ConstantOp::handle(cst));
                if ObjectRef::is_string(&raw const ref_.base) {
                    let str_ = ObjectRef::as_string(&raw const ref_.base);
                    let map = HeapObjectRef::map(&raw const str_.base.base, (*this).broker);
                    if MapRef::is_seq_string_map(&raw const map) {
                        let dynamic_map =
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::<Object>::from_v::<String>(string),
                                SharedFlag::new(false),
                            );
                        let expected_map = MapRef::object(&raw const map);
                        {
                            let mut state =
                                rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                } else if iteration == 0
                                    && {
                                        bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v::<Map>(dynamic_map), V::<MaybeObject>::from_v::<Map>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<Map, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), expected_map))), BranchHint::None), &raw mut state) as i32;
                                        bound
                                    } != 0
                                {
                                    let one_byte = MapRef::is_one_byte_string_map(&raw const map);
                                    goto_2!(this, done, Self::load_from_seq_string::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(this, V::<Object>::from_v::<String>(string), pos, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_constant_i32_3(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), one_byte as i32)));
                                }
                                if bound != 0 {
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                }
                                bound = false as i32;
                                iteration += 1;
                            }
                        }
                    }
                }
            }
            rt::object!(
                Label<LabelBase_2<false>>,
                seq_string = Label::<LabelBase_2<false>>::construct::<
                    MachineLoweringReducer<
                        FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                    >,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
            );
            rt::object!(
                Label<LabelBase_2<false>>,
                external_string =
                    Label::<LabelBase_2<false>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
            );
            rt::object!(
                Label<LabelBase_2<false>>,
                cons_string = Label::<LabelBase_2<false>>::construct::<
                    MachineLoweringReducer<
                        FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                    >,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
            );
            rt::object!(
                Label<LabelBase_2<false>>,
                sliced_string =
                    Label::<LabelBase_2<false>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
            );
            rt::object!(
                Label<LabelBase_2<false>>,
                thin_string = Label::<LabelBase_2<false>>::construct::<
                    MachineLoweringReducer<
                        FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                    >,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
            );
            // TODO(dmercadier): the runtime label should be deferred, and because
            // Labels/Blocks don't have deferred annotation, we achieve this by
            // marking all branches to this Label as UNLIKELY, but 1) it's easy to
            // forget one, and 2) it makes the code less clear: `if(x) {} else
            // if(likely(y)) {} else {}` looks like `y` is more likely than `x`, but
            // it just means that `y` is more likely than `!y`.
            rt::object!(
                Label<LabelBase_2<false>>,
                runtime = Label::<LabelBase_2<false>>::construct::<
                    MachineLoweringReducer<
                        FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                    >,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
            );
            // We need a loop here to properly deal with indirect strings
            // (SlicedString, ConsString and ThinString).
            rt::object!(
                LoopLabel_2,
                loop_ = LoopLabel_2::construct::<
                    MachineLoweringReducer<
                        FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                    >,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                >(this, SourceLocation::current_if_debug())
            );
            rt::object!(ScopedVar<String, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>, receiver = ScopedVar::<String, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::construct::<MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>, V<String>, WasmLoweringReducer<StringEscapeAnalysisReducer>, List1MachineLoweringReducer>(this, string));
            rt::object!(ScopedVar<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>, position = ScopedVar::<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::construct::<MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>, ConstOrV<Word64, usize>, WasmLoweringReducer<StringEscapeAnalysisReducer>, List1MachineLoweringReducer>(this, ConstOrV::<Word64, usize>::from_v(pos)));
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_loop_label_ref::<
                LabelBase_2<true>,
                LabelBaseBlockData_2<true>,
                optional<tuple_0>,
                tuple_0,
                tuple_0,
                tuple_0,
                (),
                (),
            >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), loop_, rt::zeroed!(tuple_0));
            let mut run_loop_2644 =
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_loop::<
                    LabelBase_2<true>,
                    LabelBaseBlockData_2<true>,
                    optional<tuple_0>,
                    TupleBool,
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)), loop_, SourceLocation::current_if_debug()
                )
                .parts()
                .0;
            while run_loop_2644 {
                let map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Var::<String, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::to_object_v::<
                        WasmLoweringReducer<StringEscapeAnalysisReducer>,
                    >(
                        receiver as *const Var<String, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>
                    ),
                    SharedFlag::new(false),
                );
                let map_bits = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_word_ptr_to_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::bitcast_tagged_to_word_ptr_3::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Object>::from_v::<Map>(map))));
                // Check the string map ranges in dense increasing order, to avoid
                // needing to subtract away the lower bound.
                goto_if_2!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint32_less_than_or_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(map_bits),
                            ConstOrV::<Word32, u32>::new(UniqueMapRangeOfStringType::SEQ_STRING.second)
                        ),
                        BranchHint::None
                    ),
                    seq_string
                );
                goto_if_2!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint32_less_than_or_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(map_bits),
                            ConstOrV::<Word32, u32>::new(UniqueMapRangeOfStringType::EXTERNAL_STRING.second)
                        ),
                        BranchHint::None
                    ),
                    external_string
                );
                goto_if_2!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint32_less_than_or_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(map_bits),
                            ConstOrV::<Word32, u32>::new(UniqueMapRangeOfStringType::CONS_STRING.second)
                        ),
                        BranchHint::None
                    ),
                    cons_string
                );
                goto_if_2!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint32_less_than_or_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(map_bits),
                            ConstOrV::<Word32, u32>::new(UniqueMapRangeOfStringType::SLICED_STRING.second)
                        ),
                        BranchHint::None
                    ),
                    sliced_string
                );
                goto_if_2!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint32_less_than_or_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(map_bits),
                            ConstOrV::<Word32, u32>::new(UniqueMapRangeOfStringType::THIN_STRING.second)
                        ),
                        BranchHint::None
                    ),
                    thin_string
                );
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::unreachable::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)));
                let is_bound_2698 =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        LabelBase_2<false>,
                        TupleBool,
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        seq_string,
                        SourceLocation::current_if_debug(),
                    )
                    .parts()
                    .0;
                if is_bound_2698 {
                    let is_one_byte = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_v(map_bits),
                                ConstOrV::<Word32, u32>::new(STRING_MAP_ENCODING_MASK),
                            ),
                        ),
                        ConstOrV::<Word32, u32>::new(ONE_BYTE_STRING_MAP_BIT),
                    );
                    goto_2!(
                        this,
                        done,
                        Self::load_from_seq_string::<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >(
                            this,
                            Var::<String, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::to_object_v::<
                                WasmLoweringReducer<StringEscapeAnalysisReducer>,
                            >(
                                receiver as *const Var<String, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>
                            ),
                            Var::<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::to_word64_v::<
                                WasmLoweringReducer<StringEscapeAnalysisReducer>,
                            >(
                                position as *const Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>
                            ),
                            is_one_byte
                        )
                    );
                }
                let is_bound_2712 =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        LabelBase_2<false>,
                        TupleBool,
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        external_string,
                        SourceLocation::current_if_debug(),
                    )
                    .parts()
                    .0;
                if is_bound_2712 {
                    // We need to bailout to the runtime for uncached external
                    // strings.

                    let is_uncached_external_string =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint32_less_than_or_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_sub(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_v(map_bits),
                                    ConstOrV::<Word32, u32>::new(
                                        UniqueMapRangeOfStringType::UNCACHED_EXTERNAL_STRING.first,
                                    ),
                                ),
                            ),
                            ConstOrV::<Word32, u32>::new(
                                UniqueMapRangeOfStringType::UNCACHED_EXTERNAL_STRING
                                    .second
                                    .wrapping_sub(UniqueMapRangeOfStringType::UNCACHED_EXTERNAL_STRING.first),
                            ),
                        );
                    goto_if_2!(this, ConditionWithHint::new(is_uncached_external_string, BranchHint::False), runtime);
                    let data = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                        Any,
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        Var::<String, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::to_object_v::<
                            WasmLoweringReducer<StringEscapeAnalysisReducer>,
                        >(
                            receiver as *const Var<String, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>
                        ),
                        &AccessBuilder::for_external_string_resource_data(),
                    )
                    .base;
                    let is_two_byte = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_v(map_bits),
                                ConstOrV::<Word32, u32>::new(STRING_MAP_ENCODING_MASK),
                            ),
                        ),
                        ConstOrV::<Word32, u32>::new(TWO_BYTE_STRING_MAP_BIT),
                    );
                    {
                        let mut state =
                            rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(is_two_byte, BranchHint::None), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                let twobyte_size_log2: u8 = 1;
                                let value = V::<Word32>::from_op_index(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_optional_op_index::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), data, Var::<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::to_optional_op_index::<WasmLoweringReducer<StringEscapeAnalysisReducer>>(position as *const Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>), LoadOpKind::aligned(BaseTaggedness::UntaggedBase), MemoryRepresentation::uint16(), 0, twobyte_size_log2));
                                goto_2!(this, done, value);
                            } else if iteration == 1
                                && {
                                    bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                let onebyte_size_log2: u8 = 0;
                                let value = V::<Word32>::from_op_index(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_optional_op_index::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), data, Var::<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::to_optional_op_index::<WasmLoweringReducer<StringEscapeAnalysisReducer>>(position as *const Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>), LoadOpKind::aligned(BaseTaggedness::UntaggedBase), MemoryRepresentation::uint8(), 0, onebyte_size_log2));
                                goto_2!(this, done, value);
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                }
                let is_bound_2757 =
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
                    .parts()
                    .0;
                if is_bound_2757 {
                    let second = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                        String,
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        Var::<String, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::to_object_v::<
                            WasmLoweringReducer<StringEscapeAnalysisReducer>,
                        >(
                            receiver as *const Var<String, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>
                        ),
                        &AccessBuilder::for_cons_string_second(),
                    );
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if_not::<
                        LabelBase_2<false>,
                        tuple_0,
                        tuple_0,
                        tuple_0,
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::<MaybeObject>::from_v::<String>(second),
                                V::<MaybeObject>::from_v::<InternalizedString>(
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<
                                        InternalizedString,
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
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        FactoryBase::<Factory>::empty_string(
                                            (*this).factory as *mut FactoryBase<Factory>,
                                        ),
                                    ),
                                ),
                            ),
                            BranchHint::True,
                        ),
                        runtime,
                        rt::zeroed!(tuple_0),
                    );
                    Var::<String, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::assign::<
                        V<String>,
                        WasmLoweringReducer<StringEscapeAnalysisReducer>,
                        List1MachineLoweringReducer,
                    >(
                        receiver as *mut Var<String, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                            String,
                            (),
                            (),
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            Var::<String, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::to_object_v::<
                                WasmLoweringReducer<StringEscapeAnalysisReducer>,
                            >(
                                receiver as *const Var<String, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>
                            ),
                            &AccessBuilder::for_cons_string_first(),
                        ),
                    );
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_loop_label_ref::<LabelBase_2<true>, LabelBaseBlockData_2<true>, optional<tuple_0>, tuple_0, tuple_0, tuple_0, (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), loop_, rt::zeroed!(tuple_0));
                }
                let is_bound_2768 =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        LabelBase_2<false>,
                        TupleBool,
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        sliced_string,
                        SourceLocation::current_if_debug(),
                    )
                    .parts()
                    .0;
                if is_bound_2768 {
                    let offset = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                        Smi,
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        Var::<String, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::to_object_v::<
                            WasmLoweringReducer<StringEscapeAnalysisReducer>,
                        >(
                            receiver as *const Var<String, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>
                        ),
                        &AccessBuilder::for_sliced_string_offset(),
                    );
                    Var::<String, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::assign::<
                        V<String>,
                        WasmLoweringReducer<StringEscapeAnalysisReducer>,
                        List1MachineLoweringReducer,
                    >(
                        receiver as *mut Var<String, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                            String,
                            (),
                            (),
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            Var::<String, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::to_object_v::<
                                WasmLoweringReducer<StringEscapeAnalysisReducer>,
                            >(
                                receiver as *const Var<String, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>
                            ),
                            &AccessBuilder::for_sliced_string_parent(),
                        ),
                    );
                    // Clamp accumulated offsets using 32-bit wrapping arithmetic to
                    // prevent out-of-sandbox reads under memory corruption (see
                    // b/519768343).
                    let position_32 = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_word_ptr_to_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), Var::<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::to_word64_const_or_v::<WasmLoweringReducer<StringEscapeAnalysisReducer>>(position as *const Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>));
                    let new_position_32 =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_add(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(position_32),
                            ConstOrV::<Word32, u32>::from_v(
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi::<
                                    EmitProjectionReducer<
                                        ValueNumberingReducer<
                                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                        >,
                                    >,
                                    ValueNumberingReducer<
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                    >,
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
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)), offset
                                ),
                            ),
                        );
                    Var::<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::assign::<ConstOrV<Word64, usize>, WasmLoweringReducer<StringEscapeAnalysisReducer>, List1MachineLoweringReducer>(position as *mut Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>, ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_uint32_to_uint_ptr(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), new_position_32)));
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_loop_label_ref::<LabelBase_2<true>, LabelBaseBlockData_2<true>, optional<tuple_0>, tuple_0, tuple_0, tuple_0, (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), loop_, rt::zeroed!(tuple_0));
                }
                let is_bound_2783 =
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
                    .parts()
                    .0;
                if is_bound_2783 {
                    Var::<String, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::assign::<
                        V<String>,
                        WasmLoweringReducer<StringEscapeAnalysisReducer>,
                        List1MachineLoweringReducer,
                    >(
                        receiver as *mut Var<String, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                            String,
                            (),
                            (),
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            Var::<String, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::to_object_v::<
                                WasmLoweringReducer<StringEscapeAnalysisReducer>,
                            >(
                                receiver as *const Var<String, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>
                            ),
                            &AccessBuilder::for_thin_string_actual(),
                        ),
                    );
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_loop_label_ref::<LabelBase_2<true>, LabelBaseBlockData_2<true>, optional<tuple_0>, tuple_0, tuple_0, tuple_0, (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), loop_, rt::zeroed!(tuple_0));
                }
                let is_bound_2789 =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        LabelBase_2<false>,
                        TupleBool,
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        runtime,
                        SourceLocation::current_if_debug(),
                    )
                    .parts()
                    .0;
                if is_bound_2789 {
                    let value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_runtime::<StringCharCodeAtArguments, Smi, { runtime_call_descriptors::StringCharCodeAt::FUNCTION as i32 }, runtime_call_descriptors::StringCharCodeAt>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::no_context_constant(rt::base_after::<AssemblerData, _, _>(Self::asm(this))), &StringCharCodeAtArguments { string: Var::<String, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::to_string_v::<WasmLoweringReducer<StringEscapeAnalysisReducer>>(receiver as *const Var<String, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>), index: V::<Number>::from_v::<Smi>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tag_smi::<(), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_word_ptr_to_word32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), Var::<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::to_word64_const_or_v::<WasmLoweringReducer<StringEscapeAnalysisReducer>>(position as *const Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>))))) }));
                    goto_2!(this, done, value);
                }
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_loop::<
                    LabelBase_2<true>,
                    LabelBaseBlockData_2<true>,
                    optional<tuple_0>,
                >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), loop_);
                run_loop_2644 = false;
            }
            let result =
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                    LabelBase<false, Word32>,
                    TupleBoolV<V<Word32>>,
                    List1MachineLoweringReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                )
                .parts()
                .1;
            result
        } else {
            Self::load_surrogate_pair_at::<
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                List1MachineLoweringReducer,
            >(this, string, OptionalV::<Word64>::new(), pos, UnicodeEncoding::UTF32)
        }
    }

    #[inline]
    pub unsafe fn reduce_typed_array_length(
        this: *mut Self,
        typed_array: V<JSTypedArray>,
        elements_kind: ElementsKind,
    ) -> V<Word64> {
        // TODO(dmercadier): Somewhere (maybe not here but instead in a new
        // SimplifiedOptimizationReducer?), constant fold
        // typed_array_length(Constant).
        let byte_length = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
            Word64,
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::<Object>::from_v::<JSTypedArray>(typed_array),
            &AccessBuilder::for_js_typed_array_byte_length(),
        );
        check!(
            !is_rab_gsab_typed_array_elements_kind(elements_kind),
            c"!IsRabGsabTypedArrayElementsKind(elements_kind)"
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_shift_right_logical::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(byte_length),
            ConstOrV::<Word32, u32>::new(elements_kind_to_shift_size(elements_kind) as u32),
        )
    }

    #[inline]
    pub unsafe fn reduce_string_slice(
        this: *mut Self,
        string: V<String>,
        start: V<Word32>,
        end: V<Word32>,
    ) -> V<String> {
        let length =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::string_length_wasm_lowering_reducer(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                string,
            );
        // Avoid negating `start` and `end`, so that INT32_MIN is handled correctly.

        rt::scoped!(ScopedVar<Word32, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>, relative_start = ScopedVar::<Word32, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::new::<MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>, WasmLoweringReducer<StringEscapeAnalysisReducer>>(this));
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
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_v(start),
                                    ConstOrV::<Word32, u32>::new(0),
                                ),
                                BranchHint::None,
                            ),
                            &raw mut state,
                        ) as i32;
                    bound
                } != 0
                {
                    Var::<Word32, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::assign::<
                        ConstOrV<Word32, u32>,
                        WasmLoweringReducer<StringEscapeAnalysisReducer>,
                        List1MachineLoweringReducer,
                    >(
                        &raw mut relative_start.base,
                        ConstOrV::<Word32, u32>::from_v(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_add(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_v(length),
                                ConstOrV::<Word32, u32>::from_v(start),
                            ),
                        ),
                    );
                    Var::<Word32, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::assign::<ConstOrV<Word32, u32>, WasmLoweringReducer<StringEscapeAnalysisReducer>, List1MachineLoweringReducer>(&raw mut relative_start.base, ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_select::<SelectLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>>>, (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), Var::<Word32, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::to_word32_const_or_v::<WasmLoweringReducer<StringEscapeAnalysisReducer>>(&raw const relative_start.base), ConstOrV::<Word32, u32>::new(0))), ConstOrV::<Word32, u32>::new(0), Var::<Word32, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::to_word32_const_or_v::<WasmLoweringReducer<StringEscapeAnalysisReducer>>(&raw const relative_start.base))));
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    Var::<Word32, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::assign::<
                        ConstOrV<Word32, u32>,
                        WasmLoweringReducer<StringEscapeAnalysisReducer>,
                        List1MachineLoweringReducer,
                    >(
                        &raw mut relative_start.base,
                        ConstOrV::<Word32, u32>::from_v(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_select::<
                                SelectLoweringReducer<
                                    MachineOptimizationReducer<
                                        EmitProjectionReducer<
                                            ValueNumberingReducer<
                                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                            >,
                                        >,
                                    >,
                                >,
                                (),
                                (),
                                (),
                                (),
                                (),
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_v(
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Word32, u32>::from_v(start),
                                        ConstOrV::<Word32, u32>::from_v(length),
                                    ),
                                ),
                                ConstOrV::<Word32, u32>::from_v(start),
                                ConstOrV::<Word32, u32>::from_v(length),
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
        rt::scoped!(ScopedVar<Word32, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>, relative_end = ScopedVar::<Word32, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::new::<MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>, WasmLoweringReducer<StringEscapeAnalysisReducer>>(this));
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
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_v(end),
                                    ConstOrV::<Word32, u32>::new(0),
                                ),
                                BranchHint::None,
                            ),
                            &raw mut state,
                        ) as i32;
                    bound
                } != 0
                {
                    Var::<Word32, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::assign::<
                        ConstOrV<Word32, u32>,
                        WasmLoweringReducer<StringEscapeAnalysisReducer>,
                        List1MachineLoweringReducer,
                    >(
                        &raw mut relative_end.base,
                        ConstOrV::<Word32, u32>::from_v(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_add(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_v(length),
                                ConstOrV::<Word32, u32>::from_v(end),
                            ),
                        ),
                    );
                    Var::<Word32, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::assign::<ConstOrV<Word32, u32>, WasmLoweringReducer<StringEscapeAnalysisReducer>, List1MachineLoweringReducer>(&raw mut relative_end.base, ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_select::<SelectLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>>>, (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), Var::<Word32, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::to_word32_const_or_v::<WasmLoweringReducer<StringEscapeAnalysisReducer>>(&raw const relative_end.base), ConstOrV::<Word32, u32>::new(0))), ConstOrV::<Word32, u32>::new(0), Var::<Word32, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::to_word32_const_or_v::<WasmLoweringReducer<StringEscapeAnalysisReducer>>(&raw const relative_end.base))));
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    Var::<Word32, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::assign::<ConstOrV<Word32, u32>, WasmLoweringReducer<StringEscapeAnalysisReducer>, List1MachineLoweringReducer>(&raw mut relative_end.base, ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_select::<SelectLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>>>, (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than_or_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(end), ConstOrV::<Word32, u32>::from_v(length))), ConstOrV::<Word32, u32>::from_v(end), ConstOrV::<Word32, u32>::from_v(length))));
                }
                if bound != 0 {
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        // substring() and slice() handle end < start differently; return empty here
        // if end <= start.
        rt::scoped!(ScopedVar<String, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>, result = ScopedVar::<String, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::new::<MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>, WasmLoweringReducer<StringEscapeAnalysisReducer>>(this));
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
                        bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than_or_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), Var::<Word32, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::to_word32_const_or_v::<WasmLoweringReducer<StringEscapeAnalysisReducer>>(&raw const relative_end.base), Var::<Word32, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::to_word32_const_or_v::<WasmLoweringReducer<StringEscapeAnalysisReducer>>(&raw const relative_start.base)), BranchHint::None), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    Var::<String, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::assign::<
                        V<String>,
                        WasmLoweringReducer<StringEscapeAnalysisReducer>,
                        List1MachineLoweringReducer,
                    >(
                        &raw mut result.base,
                        V::<String>::from_v::<InternalizedString>(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<
                                InternalizedString,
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
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                FactoryBase::<Factory>::empty_string((*this).factory as *mut FactoryBase<Factory>),
                            ),
                        ),
                    );
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    Var::<String, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::assign::<
                        V<String>,
                        WasmLoweringReducer<StringEscapeAnalysisReducer>,
                        List1MachineLoweringReducer,
                    >(
                        &raw mut result.base,
                        Self::create_substring::<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                            WasmLoweringReducer<StringEscapeAnalysisReducer>,
                        >(
                            this,
                            string,
                            Var::<Word32, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::to_word32_v::<
                                WasmLoweringReducer<StringEscapeAnalysisReducer>,
                            >(&raw const relative_start.base),
                            Var::<Word32, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::to_word32_v::<
                                WasmLoweringReducer<StringEscapeAnalysisReducer>,
                            >(&raw const relative_end.base),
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
        Var::<String, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::to_string_v::<
            WasmLoweringReducer<StringEscapeAnalysisReducer>,
        >(&raw const result.base)
    }

    #[inline]
    pub unsafe fn reduce_string_comparison(
        this: *mut Self,
        left: V<String>,
        right: V<String>,
        kind: StringComparisonOpKind,
    ) -> V<Boolean> {
        match kind {
            StringComparisonOpKind::Equal => {
                rt::object!(
                    Label<LabelBase<false, Boolean>>,
                    done = Label::<LabelBase<false, Boolean>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<
                    LabelBase<false, Boolean>,
                    *const TupleV<V<Boolean>>,
                    TupleV<V<Boolean>>,
                    TupleV<V<Boolean>>,
                    (),
                    List1MachineLoweringReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::<MaybeObject>::from_v::<String>(left),
                            V::<MaybeObject>::from_v::<String>(right),
                        ),
                        BranchHint::None,
                    ),
                    done,
                    &TupleV::<V<Boolean>>::from_u_2::<V<True>, True>(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<
                            True,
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
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            FactoryBase::<Factory>::true_value((*this).factory as *mut FactoryBase<Factory>),
                        ),
                    ),
                );
                Self::generate_string_equal_builtin_call::<
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    List1MachineLoweringReducer,
                >(this, left, right, done);
                let result =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        LabelBase<false, Boolean>,
                        TupleBoolV<V<Boolean>>,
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
            StringComparisonOpKind::LessThan => {
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_string_comparison::<
                    { builtin::StringLessThan },
                    { BuiltinStringComparison::<{ builtin::StringLessThan }>::FUNCTION_STRING_LESS_THAN },
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &StringComparisonArguments::<{ builtin::StringLessThan }> { left, right },
                )
            }
            StringComparisonOpKind::LessThanOrEqual => {
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_string_comparison::<
                    { builtin::StringLessThanOrEqual },
                    {
                        BuiltinStringComparison::<{ builtin::StringLessThanOrEqual }>::FUNCTION_STRING_LESS_THAN_OR_EQUAL
                    },
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &StringComparisonArguments::<{ builtin::StringLessThanOrEqual }> { left, right },
                )
            }
        }
    }

    #[inline]
    pub unsafe fn reduce_string_or_oddball_strict_equal(
        this: *mut Self,
        left: V<HeapObject>,
        right: V<HeapObject>,
    ) -> V<Boolean> {
        rt::object!(
            Label<LabelBase<false, Boolean>>,
            done = Label::<LabelBase<false, Boolean>>::construct::<
                MachineLoweringReducer<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<
            LabelBase<false, Boolean>,
            *const TupleV<V<Boolean>>,
            TupleV<V<Boolean>>,
            TupleV<V<Boolean>>,
            (),
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<MaybeObject>::from_v::<HeapObject>(left),
                    V::<MaybeObject>::from_v::<HeapObject>(right),
                ),
                BranchHint::None,
            ),
            done,
            &TupleV::<V<Boolean>>::from_u_2::<V<True>, True>(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<
                    True,
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    FactoryBase::<Factory>::true_value((*this).factory as *mut FactoryBase<Factory>),
                ),
            ),
        );
        // This code is only used for strict equality. If either left or right
        // is not a string, then they must be non-equal (they cannot be the
        // same oddball, since that was checked above).

        let left_map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::<Object>::from_v::<HeapObject>(left),
            SharedFlag::new(false),
        );
        let left_instance_type =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_instance_type_field(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                left_map,
            );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<
            LabelBase<false, Boolean>,
            *const TupleV<V<Boolean>>,
            TupleV<V<Boolean>>,
            TupleV<V<Boolean>>,
            (),
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(left_instance_type),
                    ConstOrV::<Word32, u32>::new(instance_types::ODDBALL_TYPE as u32),
                ),
                BranchHint::None,
            ),
            done,
            &TupleV::<V<Boolean>>::from_u_2::<V<False>, False>(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<
                    False,
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    FactoryBase::<Factory>::false_value((*this).factory as *mut FactoryBase<Factory>),
                ),
            ),
        );
        let right_map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::<Object>::from_v::<HeapObject>(right),
            SharedFlag::new(false),
        );
        let right_instance_type =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_instance_type_field(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                right_map,
            );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<
            LabelBase<false, Boolean>,
            *const TupleV<V<Boolean>>,
            TupleV<V<Boolean>>,
            TupleV<V<Boolean>>,
            (),
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(right_instance_type),
                    ConstOrV::<Word32, u32>::new(instance_types::ODDBALL_TYPE as u32),
                ),
                BranchHint::None,
            ),
            done,
            &TupleV::<V<Boolean>>::from_u_2::<V<False>, False>(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<
                    False,
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    FactoryBase::<Factory>::false_value((*this).factory as *mut FactoryBase<Factory>),
                ),
            ),
        );
        Self::generate_string_equal_builtin_call::<
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            List1MachineLoweringReducer,
        >(this, V::<String>::cast::<HeapObject>(left), V::<String>::cast::<HeapObject>(right), done);
        let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
            LabelBase<false, Boolean>,
            TupleBoolV<V<Boolean>>,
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

    /// Inlines the ASCII fast path of String.prototype.localeCompare:
    ///   1. Bail unless both inputs are SeqOneByteString.
    ///   2. Pointer-eq receiver/arg -> 0 (after the type guards, so
    ///      localeCompare.call(null, null) still throws type_error).
    ///   3. Byte-equality prefix loop, restricted to ASCII (<128); min length
    ///      capped at Intl::INLINE_LOCALE_COMPARE_MAX_MIN_LENGTH.
    ///   4. At first differing byte: lookup L1 collation weight; bail if
    ///      either weight is 0 or weights tie; else return sign(left - right).
    ///   5. Equal prefix with equal lengths -> 0; with unequal lengths -> bail.
    #[inline]
    pub unsafe fn reduce_string_locale_compare_intl(
        this: *mut Self,
        locale_compare_fn: V<JSFunction>,
        receiver: V<Object>,
        compare_str: V<Object>,
        locales: V<Union<String, Undefined>>,
        frame_state: V<LazyFrameState>,
        context: V<Context>,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
    ) -> V<Smi> {
        // A constant operand whose map is outside the SeqOneByteString map set can
        // never reach the fast path: no string transition enters that set, so the
        // check below is statically false and the whole inline is dead.
        let can_be_seq_one_byte = move |value: V<Object>| -> bool {
            let c = Operation::try_cast_op_mask_t::<
                ConstantOp,
                { OP_MASK_T_MASK_1095216660735 },
                { OpMaskT::<ConstantOp, 0xff000000ff, 34359738450>::VALUE },
            >(AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::get(
                Self::asm(this),
                value.base,
            ));
            if c.is_null() {
                return true;
            }
            rt::object!(scope = UnparkedScopeIfNeeded::construct((*this).broker, true));
            let map = HeapObjectRef::map_direct_read(
                &make_ref_handle_heap_object((*this).broker, ConstantOp::handle(c)),
                (*this).broker,
            );
            !map.has_value()
                || MapRef::is_seq_one_byte_string_map(ArrowOperatorHelper::<MapRef>::arrow(&mut map.arrow()))
        };
        let always_bail = !can_be_seq_one_byte(receiver) || !can_be_seq_one_byte(compare_str);
        rt::object!(
            Label<LabelBase<false, Smi>>,
            done = Label::<LabelBase<false, Smi>>::construct::<
                MachineLoweringReducer<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            bailout = Label::<LabelBase_2<false>>::construct::<
                MachineLoweringReducer<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        rt::object!(
            Label<LabelBaseWord32>,
            weight_compare = Label::<LabelBaseWord32>::construct::<
                MachineLoweringReducer<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        let emit_bailout = move || {
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_lazy_frame_state_context_string_fast_locale_compare(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), OptionalV::<LazyFrameState>::from_v(frame_state), context, &StringFastLocaleCompareArguments { locale_compare_fn, left: receiver, right: compare_str, locales }, lazy_deopt_on_throw)
        };
        if always_bail {
            return emit_bailout();
        }
        // Both inputs must be SeqOneByteString. This has to be re-checked at
        // runtime even for constants: a string can be thinned, externalized,
        // internalized or shared in place after this code is compiled, and the
        // first two shrink the object while String::length keeps its old value.
        let check_seq_1byte = move |value: V<Object>| {
            goto_if_2!(
                this,
                ConditionWithHint::new(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        value
                    ),
                    BranchHint::None
                ),
                bailout
            );
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if_not::<
                LabelBase_2<false>,
                tuple_0,
                tuple_0,
                tuple_0,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConditionWithHint::new(
                    Self::is_seq_one_byte_string_map::<
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        List1MachineLoweringReducer,
                    >(
                        this,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            value,
                            SharedFlag::new(false),
                        ),
                    ),
                    BranchHint::None,
                ),
                bailout,
                rt::zeroed!(tuple_0),
            );
        };
        check_seq_1byte(receiver);
        check_seq_1byte(compare_str);
        // Pointer-eq receiver/arg -> 0. Done after the type guards so a
        // non-string receiver passed via .call falls through to the bailout
        // (which lets the builtin invoke the original localeCompare and surface
        // the right type_error).
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<
            LabelBase<false, Smi>,
            *const TupleConstOrV<ConstOrV<Smi, TaggedSmi>>,
            TupleV<V<Smi>>,
            TupleConstOrV<ConstOrV<Smi, TaggedSmi>>,
            (),
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<MaybeObject>::from_v::<Object>(receiver),
                    V::<MaybeObject>::from_v::<Object>(compare_str),
                ),
                BranchHint::None,
            ),
            done,
            &TupleConstOrV::<ConstOrV<Smi, TaggedSmi>>::new(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::smi_constant_2(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Smi::from_int(0),
                ),
            ),
        );
        let left = V::<String>::cast::<Object>(receiver);
        let right = V::<String>::cast::<Object>(compare_str);
        let left_length = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
            Word32,
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::<Object>::from_v::<String>(left),
            &AccessBuilder::for_string_length(),
        );
        let right_length = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
            Word32,
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::<Object>::from_v::<String>(right),
            &AccessBuilder::for_string_length(),
        );
        // The prefix loop runs to min(left_length, right_length). It still has
        // value for unequal-length strings: when a byte in the common prefix
        // differs we return via L1 weights without a stub call.
        let min_length = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_select::<
            SelectLoweringReducer<
                MachineOptimizationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                >,
            >,
            (),
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word32, u32>::from_v(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(right_length),
                    ConstOrV::<Word32, u32>::from_v(left_length),
                ),
            ),
            ConstOrV::<Word32, u32>::from_v(right_length),
            ConstOrV::<Word32, u32>::from_v(left_length),
        );
        // Cap the inlined prefix to bound the cost of fast-path-then-bail (the
        // builtin restarts from index 0).
        goto_if_2!(
            this,
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::new(Intl::INLINE_LOCALE_COMPARE_MAX_MIN_LENGTH as u32),
                    ConstOrV::<Word32, u32>::from_v(min_length)
                ),
                BranchHint::None
            ),
            bailout
        );
        let mut min_length_ptr =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int_ptr(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::from_v(min_length),
            );
        {
            rt::object!(ScopedVar<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>, i = ScopedVar::<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::construct::<MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>, ConstOrV<Word64, usize>, WasmLoweringReducer<StringEscapeAnalysisReducer>, List1MachineLoweringReducer>(this, ConstOrV::<Word64, usize>::new(0)));
            {
                rt::local!(parts, TupleBoolLoopLabel);
                {
                    rt::temp!(t, function_2<V<Word32>>);
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_while(
                        parts,
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        {
                            function_2::<V<Word32>>::construct::<
                                ReduceStringLocaleCompareIntlClosure<
                                    FastApiCallLoweringReducer<
                                        VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                                    >,
                                >,
                            >(
                                t.p(),
                                ReduceStringLocaleCompareIntlClosure::<
                                    FastApiCallLoweringReducer<
                                        VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                                    >,
                                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                > {
                                    this_: this,
                                    i,
                                    min_length_ptr: &raw mut min_length_ptr,
                                },
                            );
                            t.live()
                        },
                    );
                }
                let _parts = rt::guard(parts);
                let run_loop_3259 = &raw mut (*parts).__base.base___tuple_leaf.__value;
                let loop_header_xx = &raw mut (*parts).__base.base___tuple_leaf_.__value;
                let loop_exit_xx = &raw mut (*parts).__base.base___tuple_leaf__.__value;
                while *run_loop_3259 {
                    let lc = Self::load_from_seq_one_byte_string::<
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        List1MachineLoweringReducer,
                    >(
                        this,
                        V::<Object>::from_v::<String>(left),
                        Var::<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::to_word64_v::<
                            WasmLoweringReducer<StringEscapeAnalysisReducer>,
                        >(
                            i as *const Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>
                        ),
                    );
                    let rc = Self::load_from_seq_one_byte_string::<
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        List1MachineLoweringReducer,
                    >(
                        this,
                        V::<Object>::from_v::<String>(right),
                        Var::<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::to_word64_v::<
                            WasmLoweringReducer<StringEscapeAnalysisReducer>,
                        >(
                            i as *const Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>
                        ),
                    );
                    // If bytes differ, lookup L1 weights.
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if_not::<
                        LabelBaseWord32,
                        *const TupleWord32ConstOrV,
                        TupleVV<V<Word32>>,
                        TupleWord32ConstOrV,
                        List1MachineLoweringReducer,
                        List1MachineLoweringReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_v(lc),
                                ConstOrV::<Word32, u32>::from_v(rc),
                            ),
                            BranchHint::None,
                        ),
                        weight_compare,
                        &TupleWord32ConstOrV::new(lc, rc),
                    );
                    // Bytes equal but >=128: contraction with the next char is possible,
                    // so bail. Sound because COLLATION_WEIGHTS_L1[i] == 0 for i >= 128
                    // (see static_assert in src/objects/intl-objects.cc).
                    goto_if_2!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint32_less_than(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::new(127),
                                ConstOrV::<Word32, u32>::from_v(lc)
                            ),
                            BranchHint::None
                        ),
                        bailout
                    );
                    Var::<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::assign::<ConstOrV<Word64, usize>, WasmLoweringReducer<StringEscapeAnalysisReducer>, List1MachineLoweringReducer>(i as *mut Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>, ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_add(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), Var::<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::to_word64_const_or_v::<WasmLoweringReducer<StringEscapeAnalysisReducer>>(i as *const Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>), ConstOrV::<Word64, usize>::new(1))));
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_while_loop(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), loop_header_xx, loop_exit_xx);
                    *run_loop_3259 = false;
                }
            }
        }
        // Equal prefix. Equal lengths -> 0; else bail so the builtin can check
        // ignorable trailing chars (combining marks etc).
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<
            LabelBase<false, Smi>,
            *const TupleConstOrV<ConstOrV<Smi, TaggedSmi>>,
            TupleV<V<Smi>>,
            TupleConstOrV<ConstOrV<Smi, TaggedSmi>>,
            (),
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(left_length),
                    ConstOrV::<Word32, u32>::from_v(right_length),
                ),
                BranchHint::None,
            ),
            done,
            &TupleConstOrV::<ConstOrV<Smi, TaggedSmi>>::new(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::smi_constant_2(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Smi::from_int(0),
                ),
            ),
        );
        goto_4!(this, bailout);
        let (_, lc, rc) =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                LabelBaseWord32,
                TupleBoolWord32,
                List1MachineLoweringReducer,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                weight_compare,
                SourceLocation::current_if_debug(),
            )
            .parts();
        let l1_base = V::<Word64>::from_op_index(
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::external_constant::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                >,
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ExternalReference::intl_ascii_collation_weights_l1(),
            ),
        );
        let lw = V::<Word32>::from_op_index(
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_optional_op_index::<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                >,
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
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
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                l1_base.base,
                OptionalOpIndex::from_op_index(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int_ptr(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(lc),
                    )
                    .base,
                ),
                LoadOpKind::raw_aligned(),
                MemoryRepresentation::uint8(),
                0,
                0,
            ),
        );
        goto_if_2!(
            this,
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(lw),
                    ConstOrV::<Word32, u32>::new(0)
                ),
                BranchHint::None
            ),
            bailout
        );
        let rw = V::<Word32>::from_op_index(
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_optional_op_index::<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                >,
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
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
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                l1_base.base,
                OptionalOpIndex::from_op_index(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int_ptr(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(rc),
                    )
                    .base,
                ),
                LoadOpKind::raw_aligned(),
                MemoryRepresentation::uint8(),
                0,
                0,
            ),
        );
        goto_if_2!(
            this,
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(rw),
                    ConstOrV::<Word32, u32>::new(0)
                ),
                BranchHint::None
            ),
            bailout
        );
        // In case of L1 tie (e.g. 'a' vs 'A'): bail so the builtin breaks
        // the tie via L3.
        goto_if_2!(
            this,
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(lw),
                    ConstOrV::<Word32, u32>::from_v(rw)
                ),
                BranchHint::None
            ),
            bailout
        );
        let sign = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_select::<
            SelectLoweringReducer<
                MachineOptimizationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                >,
            >,
            (),
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word32, u32>::from_v(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint32_less_than(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(lw),
                    ConstOrV::<Word32, u32>::from_v(rw),
                ),
            ),
            ConstOrV::<Word32, u32>::new(u32::MAX),
            ConstOrV::<Word32, u32>::new(1),
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
            LabelBase<false, Smi>,
            *const TupleConstOrV<ConstOrV<Smi, TaggedSmi>>,
            TupleV<V<Smi>>,
            TupleConstOrV<ConstOrV<Smi, TaggedSmi>>,
            (),
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            done,
            &TupleConstOrV::<ConstOrV<Smi, TaggedSmi>>::new(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tag_smi::<(), (), (), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(sign),
                ),
            ),
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), bailout, SourceLocation::current_if_debug())
        .parts();
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
            LabelBase<false, Smi>,
            *const TupleConstOrV<ConstOrV<Smi, TaggedSmi>>,
            TupleV<V<Smi>>,
            TupleConstOrV<ConstOrV<Smi, TaggedSmi>>,
            (),
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            done,
            &TupleConstOrV::<ConstOrV<Smi, TaggedSmi>>::new(emit_bailout()),
        );
        let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
            LabelBase<false, Smi>,
            TupleBoolV<V<Smi>>,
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
    pub unsafe fn reduce_arguments_length(
        this: *mut Self,
        kind: ArgumentsLengthOpKind,
        formal_parameter_count: i32,
    ) -> V<Smi> {
        let count = V::<Word64>::from_op_index(
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_off_heap_i32(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::frame_pointer::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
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
                >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)))
                .base,
                StandardFrameConstants::ARG_C_OFFSET,
                MemoryRepresentation::uint_ptr(),
            ),
        );
        let arguments_length = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_sub(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(count),
            ConstOrV::<Word64, usize>::new(kJSArgcReceiverSlots as usize),
        );
        if matches!(kind, ArgumentsLengthOpKind::Arguments) {
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tag_smi::<(), (), (), (), (), ()>(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::from_v(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_word_ptr_to_word32(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word64, usize>::from_v(arguments_length),
                    ),
                ),
            )
        } else {
            let rest_length = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_sub(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word64, usize>::from_v(arguments_length),
                ConstOrV::<Word64, usize>::new(formal_parameter_count as usize),
            );
            rt::object!(
                Label<LabelBase<false, Word64>>,
                done = Label::<LabelBase<false, Word64>>::construct::<
                    MachineLoweringReducer<
                        FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                    >,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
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
                    } else if iteration == 0
                        && {
                            bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int_ptr_less_than(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(rest_length), ConstOrV::<Word64, usize>::new(0)), BranchHint::None), &raw mut state) as i32;
                            bound
                        } != 0
                    {
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                            LabelBase<false, Word64>,
                            *const TupleConstOrV<ConstOrV<Word64, usize>>,
                            TupleV<V<Word64>>,
                            TupleConstOrV<ConstOrV<Word64, usize>>,
                            (),
                            List1MachineLoweringReducer,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            done,
                            &TupleConstOrV::<ConstOrV<Word64, usize>>::from_i32(0),
                        );
                    } else if iteration == 1
                        && {
                            bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                            bound
                        } != 0
                    {
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                            LabelBase<false, Word64>,
                            *const TupleConstOrV<ConstOrV<Word64, usize>>,
                            TupleV<V<Word64>>,
                            TupleConstOrV<ConstOrV<Word64, usize>>,
                            (),
                            List1MachineLoweringReducer,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            done,
                            &TupleConstOrV::<ConstOrV<Word64, usize>>::new(rest_length),
                        );
                    }
                    if bound != 0 {
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    bound = false as i32;
                    iteration += 1;
                }
            }
            let value =
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                    LabelBase<false, Word64>,
                    TupleBoolV<V<Word64>>,
                    List1MachineLoweringReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                )
                .parts()
                .1;
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tag_smi::<(), (), (), (), (), ()>(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::from_v(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_word_ptr_to_word32(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word64, usize>::from_v(value),
                    ),
                ),
            )
        }
    }

    #[inline]
    pub unsafe fn reduce_transition_and_store_array_element(
        this: *mut Self,
        array: V<JSArray>,
        index: V<Word64>,
        value: OpIndex,
        kind: TransitionAndStoreArrayElementOpKind,
        fast_map: MaybeHandle<Map>,
        double_map: MaybeHandle<Map>,
    ) -> V<None_> {
        let map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::<Object>::from_v::<JSArray>(array),
            SharedFlag::new(false),
        );
        let bitfield2 = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
            Word32,
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::<Object>::from_v::<Map>(map),
            &AccessBuilder::for_map_bit_field2(),
        );
        let elements_kind =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_shift_right_logical::<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                >,
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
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
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::from_v(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(bitfield2),
                        ConstOrV::<Word32, u32>::new(BitField::<ElementsKind, 2, 6, u8>::MASK_ELEMENTS_KIND as u32),
                    ),
                ),
                ConstOrV::<Word32, u32>::new(BIT_FIELD_SHIFT_2 as u32),
            );
        match kind {
            TransitionAndStoreArrayElementOpKind::Element => {
                // Possibly transition array based on input and store.
                //
                //   -- TRANSITION PHASE -----------------
                //   kind = ElementsKind(array)
                //   if value is not smi {
                //     if kind == HOLEY_SMI_ELEMENTS {
                //       if value is heap number {
                //         Transition array to HOLEY_DOUBLE_ELEMENTS
                //         kind = HOLEY_DOUBLE_ELEMENTS
                //       } else {
                //         Transition array to HOLEY_ELEMENTS
                //         kind = HOLEY_ELEMENTS
                //       }
                //     } else if kind == HOLEY_DOUBLE_ELEMENTS {
                //       if value is not heap number {
                //         Transition array to HOLEY_ELEMENTS
                //         kind = HOLEY_ELEMENTS
                //       }
                //     }
                //   }
                //
                //   -- STORE PHASE ----------------------
                //   [make sure {kind} is up-to-date]
                //   if kind == HOLEY_DOUBLE_ELEMENTS {
                //     if value is smi {
                //       float_value = convert smi to float
                //       Store array[index] = float_value
                //     } else {
                //       float_value = value
                //       Store array[index] = float_value
                //     }
                //   } else {
                //     // kind is HOLEY_SMI_ELEMENTS or HOLEY_ELEMENTS
                //     Store array[index] = value
                //   }
                //
                rt::object!(
                    Label<LabelBase<false, Word32>>,
                    do_store = Label::<LabelBase<false, Word32>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(
                        this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                    )
                );
                // We can store a smi anywhere.
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<
                    LabelBase<false, Word32>,
                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                    TupleV<V<Word32>>,
                    TupleConstOrV<ConstOrV<Word32, u32>>,
                    (),
                    List1MachineLoweringReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::<Object>::from_op_index(value),
                        ),
                        BranchHint::None,
                    ),
                    do_store,
                    &TupleConstOrV::<ConstOrV<Word32, u32>>::new(elements_kind),
                );
                // {value} is a HeapObject.
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if_not(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::new(ElementsKind::HOLEY_SMI_ELEMENTS as u32), ConstOrV::<Word32, u32>::from_v(elements_kind)), BranchHint::True), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            // Transition {array} from HOLEY_SMI_ELEMENTS to HOLEY_DOUBLE_ELEMENTS
                            // or to HOLEY_ELEMENTS.
                            let value_map =
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    V::<Object>::from_op_index(value),
                                    SharedFlag::new(false),
                                );
                            {
                                let mut state =
                                    rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                                let mut iteration: i32 = 0;
                                let mut bound = false as i32;
                                while iteration < 3 {
                                    if iteration == 2 {
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                    } else if iteration == 0
                                        && {
                                            bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v::<Map>(value_map), V::<MaybeObject>::from_v::<Map>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<Map, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::heap_number_map((*this).factory as *mut FactoryBase<Factory>)))), BranchHint::None), &raw mut state) as i32;
                                            bound
                                        } != 0
                                    {
                                        // {value} is a HeapNumber.
                                        Self::transition_elements_to::<
                                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                            List1MachineLoweringReducer,
                                        >(
                                            this,
                                            array,
                                            ElementsKind::HOLEY_SMI_ELEMENTS,
                                            ElementsKind::HOLEY_DOUBLE_ELEMENTS,
                                            double_map.to_handle_checked(),
                                        );
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<LabelBase<false, Word32>, *const TupleConstOrV<ConstOrV<Word32, u32>>, TupleV<V<Word32>>, TupleConstOrV<ConstOrV<Word32, u32>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), do_store, &TupleConstOrV::<ConstOrV<Word32, u32>>::from_elements_kind(ElementsKind::HOLEY_DOUBLE_ELEMENTS));
                                    } else if iteration == 1
                                        && {
                                            bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                            bound
                                        } != 0
                                    {
                                        Self::transition_elements_to::<
                                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                            List1MachineLoweringReducer,
                                        >(
                                            this,
                                            array,
                                            ElementsKind::HOLEY_SMI_ELEMENTS,
                                            ElementsKind::HOLEY_ELEMENTS,
                                            fast_map.to_handle_checked(),
                                        );
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<LabelBase<false, Word32>, *const TupleConstOrV<ConstOrV<Word32, u32>>, TupleV<V<Word32>>, TupleConstOrV<ConstOrV<Word32, u32>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), do_store, &TupleConstOrV::<ConstOrV<Word32, u32>>::from_elements_kind(ElementsKind::HOLEY_ELEMENTS));
                                    }
                                    if bound != 0 {
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                    }
                                    bound = false as i32;
                                    iteration += 1;
                                }
                            }
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if_not::<
                    LabelBase<false, Word32>,
                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                    TupleV<V<Word32>>,
                    TupleConstOrV<ConstOrV<Word32, u32>>,
                    (),
                    List1MachineLoweringReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::new(ElementsKind::HOLEY_ELEMENTS as u32),
                            ConstOrV::<Word32, u32>::from_v(elements_kind),
                        ),
                        BranchHint::True,
                    ),
                    do_store,
                    &TupleConstOrV::<ConstOrV<Word32, u32>>::new(elements_kind),
                );
                // We have double elements kind. Only a HeapNumber can be stored
                // without effecting a transition.
                let value_map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_op_index(value),
                    SharedFlag::new(false),
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if_not(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v::<Map>(value_map), V::<MaybeObject>::from_v::<Map>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<Map, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::heap_number_map((*this).factory as *mut FactoryBase<Factory>)))), BranchHint::False), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            Self::transition_elements_to::<
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                List1MachineLoweringReducer,
                            >(
                                this,
                                array,
                                ElementsKind::HOLEY_DOUBLE_ELEMENTS,
                                ElementsKind::HOLEY_ELEMENTS,
                                fast_map.to_handle_checked(),
                            );
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<LabelBase<false, Word32>, *const TupleConstOrV<ConstOrV<Word32, u32>>, TupleV<V<Word32>>, TupleConstOrV<ConstOrV<Word32, u32>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), do_store, &TupleConstOrV::<ConstOrV<Word32, u32>>::from_elements_kind(ElementsKind::HOLEY_ELEMENTS));
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                goto_2!(this, do_store, elements_kind);
                let store_kind =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                        LabelBase<false, Word32>,
                        TupleBoolV<V<Word32>>,
                        List1MachineLoweringReducer,
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        do_store,
                        SourceLocation::current_if_debug(),
                    )
                    .parts()
                    .1;
                let elements = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                    Object,
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_v::<JSArray>(array),
                    &AccessBuilder::for_js_object_elements(),
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::new(ElementsKind::HOLEY_ELEMENTS as u32), ConstOrV::<Word32, u32>::from_v(store_kind)), BranchHint::None), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            // Our ElementsKind is HOLEY_DOUBLE_ELEMENTS.
                            {
                                let mut state =
                                    rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                                let mut iteration: i32 = 0;
                                let mut bound = false as i32;
                                while iteration < 3 {
                                    if iteration == 2 {
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                    } else if iteration == 0
                                        && {
                                            bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Object>::from_op_index(value)), BranchHint::None), &raw mut state) as i32;
                                            bound
                                        } != 0
                                    {
                                        let float_value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_float64(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Smi>::from_op_index(value))));
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::store_non_array_buffer_element::<Object>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), elements, &AccessBuilder::for_fixed_double_array_element(), index, V::<Any>::from_v::<Float64>(float_value), false);
                                    } else if iteration == 1
                                        && {
                                            bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                            bound
                                        } != 0
                                    {
                                        let float_value = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_heap_number_value(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<HeapNumber>::cast_op_index(value));
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::store_non_array_buffer_element::<Object>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), elements, &AccessBuilder::for_fixed_double_array_element(), index, V::<Any>::from_v::<Float64>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_silence_nan::<(), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(float_value))), false);
                                    }
                                    if bound != 0 {
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                    }
                                    bound = false as i32;
                                    iteration += 1;
                                }
                            }
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            // Our ElementsKind is HOLEY_SMI_ELEMENTS or HOLEY_ELEMENTS.
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::store_non_array_buffer_element::<Object>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), elements, &AccessBuilder::for_fixed_array_element_with_kind(ElementsKind::HOLEY_ELEMENTS), index, V::<Any>::from_op_index(value), false);
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
            }
            TransitionAndStoreArrayElementOpKind::NumberElement => {
                rt::object!(
                    Label<LabelBase_2<false>>,
                    done = Label::<LabelBase_2<false>>::construct::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
                );
                // Possibly transition array based on input and store.
                //
                //   -- TRANSITION PHASE -----------------
                //   kind = ElementsKind(array)
                //   if kind == HOLEY_SMI_ELEMENTS {
                //     Transition array to HOLEY_DOUBLE_ELEMENTS
                //   } else if kind != HOLEY_DOUBLE_ELEMENTS {
                //     if kind == HOLEY_ELEMENTS {
                //       Store value as a HeapNumber in array[index].
                //     } else {
                //       This is UNREACHABLE, execute a debug break.
                //     }
                //   }
                //
                //   -- STORE PHASE ----------------------
                //   Store array[index] = value (it's a float)
                //
                // {value} is a float64.
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if_not(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::new(ElementsKind::HOLEY_SMI_ELEMENTS as u32), ConstOrV::<Word32, u32>::from_v(elements_kind)), BranchHint::True), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            // Transition {array} from HOLEY_SMI_ELEMENTS to
                            // HOLEY_DOUBLE_ELEMENTS.
                            Self::transition_elements_to::<
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                List1MachineLoweringReducer,
                            >(
                                this,
                                array,
                                ElementsKind::HOLEY_SMI_ELEMENTS,
                                ElementsKind::HOLEY_DOUBLE_ELEMENTS,
                                double_map.to_handle_checked(),
                            );
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            // We expect that our input array started at HOLEY_SMI_ELEMENTS, and
                            // climbs the lattice up to HOLEY_DOUBLE_ELEMENTS. However, loop
                            // peeling can break this assumption, because in the peeled iteration,
                            // the array might have transitioned to HOLEY_ELEMENTS kind, so we
                            // handle this as well.
                            {
                                let mut state =
                                    rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                                let mut iteration: i32 = 0;
                                let mut bound = false as i32;
                                while iteration < 3 {
                                    if iteration == 2 {
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                    } else if iteration == 0
                                        && {
                                            bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if_not(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(elements_kind), ConstOrV::<Word32, u32>::new(ElementsKind::HOLEY_DOUBLE_ELEMENTS as u32)), BranchHint::True), &raw mut state) as i32;
                                            bound
                                        } != 0
                                    {
                                        {
                                            let mut state = rt::room!(
                                                ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer
                                            );
                                            let mut iteration: i32 = 0;
                                            let mut bound = false as i32;
                                            while iteration < 3 {
                                                if iteration == 2 {
                                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                                } else if iteration == 0
                                                    && {
                                                        bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(elements_kind), ConstOrV::<Word32, u32>::new(ElementsKind::HOLEY_ELEMENTS as u32)), BranchHint::None), &raw mut state) as i32;
                                                        bound
                                                    } != 0
                                                {
                                                    let elements = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<Object, (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Object>::from_v::<JSArray>(array), &AccessBuilder::for_js_object_elements());
                                                    // Our ElementsKind is HOLEY_ELEMENTS.
                                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::store_non_array_buffer_element::<Object>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), elements, &AccessBuilder::for_fixed_array_element_with_kind(ElementsKind::HOLEY_ELEMENTS), index, V::<Any>::from_v::<HeapNumber>(Self::allocate_heap_number::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(this, V::<Float64>::from_op_index(value))), false);
                                                    goto_4!(this, done);
                                                }
                                                if bound != 0 {
                                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                                }
                                                bound = false as i32;
                                                iteration += 1;
                                            }
                                        }
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::unreachable::<
                                            ValueNumberingReducer<
                                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                            >,
                                            EmitProjectionReducer<
                                                ValueNumberingReducer<
                                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                                >,
                                            >,
                                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                            GraphEmitter<
                                                StackBottom<
                                                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                                    List1MachineLoweringReducer,
                                                >,
                                            >,
                                            GraphEmitter<
                                                StackBottom<
                                                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                                    List1MachineLoweringReducer,
                                                >,
                                            >,
                                        >(
                                            rt::base_after::<AssemblerData, _, _>(
                                            Self::asm(this),
                                        )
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
                        if bound != 0 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                let elements = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                    Object,
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_v::<JSArray>(array),
                    &AccessBuilder::for_js_object_elements(),
                );
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::store_non_array_buffer_element::<
                    Object,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    elements,
                    &AccessBuilder::for_fixed_double_array_element(),
                    index,
                    V::<Any>::from_v::<Float64>(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_silence_nan::<(), ()>(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Float64, f64>::from_op_index(value),
                        ),
                    ),
                    false,
                );
                goto_4!(this, done);
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                    LabelBase_2<false>,
                    TupleBool,
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
                )
                .parts();
            }
            TransitionAndStoreArrayElementOpKind::OddballElement
            | TransitionAndStoreArrayElementOpKind::NonNumberElement => {
                // Possibly transition array based on input and store.
                //
                //   -- TRANSITION PHASE -----------------
                //   kind = ElementsKind(array)
                //   if kind == HOLEY_SMI_ELEMENTS {
                //     Transition array to HOLEY_ELEMENTS
                //   } else if kind == HOLEY_DOUBLE_ELEMENTS {
                //     Transition array to HOLEY_ELEMENTS
                //   }
                //
                //   -- STORE PHASE ----------------------
                //   // kind is HOLEY_ELEMENTS
                //   Store array[index] = value
                //
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if_not(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::new(ElementsKind::HOLEY_SMI_ELEMENTS as u32), ConstOrV::<Word32, u32>::from_v(elements_kind)), BranchHint::True), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            // Transition {array} from HOLEY_SMI_ELEMENTS to HOLEY_ELEMENTS.
                            Self::transition_elements_to::<
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                List1MachineLoweringReducer,
                            >(
                                this,
                                array,
                                ElementsKind::HOLEY_SMI_ELEMENTS,
                                ElementsKind::HOLEY_ELEMENTS,
                                fast_map.to_handle_checked(),
                            );
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            {
                                let mut state =
                                    rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                                let mut iteration: i32 = 0;
                                let mut bound = false as i32;
                                while iteration < 3 {
                                    if iteration == 2 {
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                    } else if iteration == 0
                                        && {
                                            bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::new(ElementsKind::HOLEY_ELEMENTS as u32), ConstOrV::<Word32, u32>::from_v(elements_kind)), BranchHint::False), &raw mut state) as i32;
                                            bound
                                        } != 0
                                    {
                                        Self::transition_elements_to::<
                                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                            List1MachineLoweringReducer,
                                        >(
                                            this,
                                            array,
                                            ElementsKind::HOLEY_DOUBLE_ELEMENTS,
                                            ElementsKind::HOLEY_ELEMENTS,
                                            fast_map.to_handle_checked(),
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
                        if bound != 0 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                let elements = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                    Object,
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_v::<JSArray>(array),
                    &AccessBuilder::for_js_object_elements(),
                );
                let mut access = AccessBuilder::for_fixed_array_element_with_kind(ElementsKind::HOLEY_ELEMENTS);
                if matches!(kind, TransitionAndStoreArrayElementOpKind::OddballElement) {
                    access.type_ = Type::boolean_or_null_or_undefined();
                    access.write_barrier_kind = WriteBarrierKind::NoWriteBarrier;
                }
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::store_non_array_buffer_element::<
                    Object,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    elements,
                    &raw const access,
                    index,
                    V::<Any>::from_op_index(value),
                    false,
                );
            }
            TransitionAndStoreArrayElementOpKind::SignedSmallElement => {
                // Store a signed small in an output array.
                //
                //   kind = ElementsKind(array)
                //
                //   -- STORE PHASE ----------------------
                //   if kind == HOLEY_DOUBLE_ELEMENTS {
                //     float_value = convert int32 to float
                //     Store array[index] = float_value
                //   } else {
                //     // kind is HOLEY_SMI_ELEMENTS or HOLEY_ELEMENTS
                //     smi_value = convert int32 to smi
                //     Store array[index] = smi_value
                //   }
                //
                let elements = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                    Object,
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_v::<JSArray>(array),
                    &AccessBuilder::for_js_object_elements(),
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::new(ElementsKind::HOLEY_ELEMENTS as u32), ConstOrV::<Word32, u32>::from_v(elements_kind)), BranchHint::None), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            // Our ElementsKind is HOLEY_DOUBLE_ELEMENTS.
                            let f64_ = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_float64(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_op_index(value));
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::store_non_array_buffer_element::<Object>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), elements, &AccessBuilder::for_fixed_double_array_element(), index, V::<Any>::from_v::<Float64>(f64_), false);
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            // Our ElementsKind is HOLEY_SMI_ELEMENTS or HOLEY_ELEMENTS.
                            // In this case, we know our value is a signed small, and we can
                            // optimize the ElementAccess information.
                            let mut access = AccessBuilder::for_fixed_array_element();
                            access.type_ = Type::signed_small();
                            access.machine_type = MachineType::TaggedSigned();
                            access.write_barrier_kind = WriteBarrierKind::NoWriteBarrier;
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::store_non_array_buffer_element::<Object>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), elements, &raw const access, index, V::<Any>::from_v::<Smi>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tag_smi::<(), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_op_index(value))), false);
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
            }
        }
        V::invalid()
    }

    #[inline]
    pub unsafe fn reduce_check_homomorphic(
        this: *mut Self,
        heap_object: V<Object>,
        frame_state: V<EagerFrameState>,
        name: NameRef,
        homomorphic_array: WeakHomomorphicFixedArrayRef,
        handler_value: i32,
        check_heap_object: bool,
        feedback: *const FeedbackSource,
    ) -> V<None_> {
        rt::object!(
            Label<LabelBase<false, Map>>,
            done = Label::<LabelBase<false, Map>>::construct::<
                MachineLoweringReducer<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        if check_heap_object {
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
                            bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if_not(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::is_smi(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), heap_object), BranchHint::None), &raw mut state) as i32;
                            bound
                        } != 0
                    {
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                            LabelBase<false, Map>,
                            *const TupleV<V<Map>>,
                            TupleV<V<Map>>,
                            TupleV<V<Map>>,
                            (),
                            List1MachineLoweringReducer,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            done,
                            &TupleV::<V<Map>>::from_u(
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    heap_object,
                                    SharedFlag::new(false),
                                ),
                            ),
                        );
                    } else if iteration == 1
                        && {
                            bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                            bound
                        } != 0
                    {
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                            LabelBase<false, Map>,
                            *const TupleV<V<Map>>,
                            TupleV<V<Map>>,
                            TupleV<V<Map>>,
                            (),
                            List1MachineLoweringReducer,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            done,
                            &TupleV::<V<Map>>::from_u(
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<
                                    Map,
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
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    FactoryBase::<Factory>::heap_number_map(
                                        (*this).factory as *mut FactoryBase<Factory>,
                                    ),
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
        } else {
            // TODO(leszeks): Assert that the object is not a Smi.
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                LabelBase<false, Map>,
                *const TupleV<V<Map>>,
                TupleV<V<Map>>,
                TupleV<V<Map>>,
                (),
                List1MachineLoweringReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                done,
                &TupleV::<V<Map>>::from_u(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        heap_object,
                        SharedFlag::new(false),
                    ),
                ),
            );
        }
        let map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
            LabelBase<false, Map>,
            TupleBoolV<V<Map>>,
            List1MachineLoweringReducer,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
        )
        .parts()
        .1;
        let handler = handler_value;
        let descriptor_index = BitField::<u32, 19, 11, u32>::decode::<
            { BitField::<u32, 19, 11, u32>::MASK_U32 },
            { BIT_FIELD_SHIFT_19 },
        >(handler as u32) as i32;
        let map_word = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::bitcast_tagged_to_word_ptr_3::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >,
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
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Object>::from_v::<Map>(map)
        );
        let cache_index = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_bitwise_and(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_shift_right_logical::<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_v(map_word),
                    ConstOrV::<Word32, u32>::new(TAGGED_SIZE_LOG2 as u32),
                ),
            ),
            ConstOrV::<Word64, usize>::from_v(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_constant::<(), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V8_FLAGS.homomorphic_ic_count.to_u32().wrapping_sub(1) as usize,
                ),
            ),
        );
        let array = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_heap_object::<
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            HeapObjectRef::object(&raw const homomorphic_array.base),
        );
        let weak_map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_bitwise_or(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(map_word),
            ConstOrV::<Word64, usize>::new(WEAK_HEAP_OBJECT_MASK),
        );
        let array_entry = V::<Object>::from_op_index(
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_optional_op_index::<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                >,
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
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
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                array.base,
                OptionalOpIndex::from_op_index(cache_index.base),
                LoadOpKind::tagged_base(),
                MemoryRepresentation::any_tagged(),
                <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(0),
                TAGGED_SIZE_LOG2 as u8,
            ),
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
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if_not(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::bitcast_tagged_to_word_ptr_3::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), array_entry)), ConstOrV::<Word64, usize>::from_v(weak_map)), BranchHint::None), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    // 0. Special receivers must deopt. Access checks and named interceptors
                    // imply special receiver.
                    let instance_type =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_instance_type_field(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            map,
                        );
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint32_less_than_or_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(instance_type),
                            ConstOrV::<Word32, u32>::new(instance_types::LAST_SPECIAL_RECEIVER_TYPE as u32),
                        ),
                        frame_state,
                        DeoptimizeReason::WrongMap,
                        feedback,
                    );
                    // 1. Check descriptor count.
                    let bitfield3 = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                        Word32,
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<Object>::from_v::<Map>(map),
                        &AccessBuilder::for_map_bit_field3(),
                    );
                    let nof_desc =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(bitfield3),
                            ConstOrV::<Word32, u32>::new(<BitField<i32, 10, 10>>::MASK_I32),
                        );
                    let encoded_descriptor_index = <BitField<i32, 10, 10>>::encode::<
                        { <BitField<i32, 10, 10>>::MAX },
                        { BIT_FIELD_SHIFT_10 },
                    >(descriptor_index);
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint32_less_than_or_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(nof_desc),
                            ConstOrV::<Word32, u32>::new(encoded_descriptor_index),
                        ),
                        frame_state,
                        DeoptimizeReason::WrongMap,
                        feedback,
                    );
                    // 2. Load descriptor array.
                    let descriptors = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                        DescriptorArray,
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<Object>::from_v::<Map>(map),
                        &AccessBuilder::for_map_descriptors(),
                    );
                    // 3. Check key.
                    let key_offset =
                        DescriptorArray::offset_of_descriptor_at(descriptor_index) + DescriptorArray::ENTRY_KEY_OFFSET;
                    let key = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_tagged_field::<
                        Object,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<Object>::from_v::<DescriptorArray>(descriptors),
                        key_offset,
                    );
                    let name_node = V::<Object>::from_v::<Name>(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<
                            Name,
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
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), NameRef::object(&raw const name)
                        ),
                    );
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v::<Object>(key), V::<MaybeObject>::from_v::<Object>(name_node)), frame_state, DeoptimizeReason::WrongMap, feedback);
                    // 4. Check details.
                    let details_offset = DescriptorArray::offset_of_descriptor_at(descriptor_index)
                        .wrapping_add(DescriptorArray::ENTRY_DETAILS_OFFSET);
                    let details_smi = V::<Smi>::from_op_index(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            descriptors.base,
                            LoadOpKind::tagged_base(),
                            MemoryRepresentation::tagged_signed(),
                            details_offset,
                        ),
                    );
                    let details = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi::<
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
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), details_smi
                    );
                    // 4a. Check kind, location, and in-object.
                    let storage_offset = BitField::<u32, 6, 11, u32>::decode::<
                        { BitField::<u32, 6, 11, u32>::MASK_U32 },
                        { BIT_FIELD_SHIFT_6 },
                    >(handler as u32) as u16;
                    let is_inobject =
                        <BitField<bool, 17, 1>>::decode::<{ <BitField<bool, 17, 1>>::MASK_BOOL }>(handler as u32);
                    let is_double =
                        <BitField<bool, 18, 1>>::decode::<{ <BitField<bool, 18, 1>>::MASK_BOOL }>(handler as u32);
                    let mut expected_details_mask = <BitField<PropertyKind, 0, 1>>::MASK_PROPERTY_KIND
                        | <BitField<PropertyLocation, 5, 1>>::MASK_PROPERTY_LOCATION
                        | <BitField<u16, 19, 11>>::MASK_U16
                        | <BitField<bool, 30, 1>>::MASK_BOOL;
                    let mut expected_details = <BitField<PropertyKind, 0, 1>>::encode(PropertyKind::Data)
                        | <BitField<PropertyLocation, 5, 1>>::encode(PropertyLocation::Field)
                        | <BitField<u16, 19, 11>>::encode_u16(storage_offset)
                        | <BitField<bool, 30, 1>>::encode::<{ BIT_FIELD_SHIFT_30 }>(is_inobject);
                    if is_double {
                        // 4b. Check Representation is exactly double, if needed.
                        expected_details_mask |= BitField::<u32, 6, 3, u32>::MASK_U32;
                        expected_details |= BitField::<u32, 6, 3, u32>::encode::<
                            { BitField::<u32, 6, 3, u32>::MAX },
                            { BIT_FIELD_SHIFT_6 },
                        >(PropertyDetails::encode_representation(
                            Representation::double(),
                        ) as u32);
                    }
                    let masked_details =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(details),
                            ConstOrV::<Word32, u32>::new(expected_details_mask),
                        );
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(masked_details), ConstOrV::<Word32, u32>::new(expected_details)), frame_state, DeoptimizeReason::WrongMap, feedback);
                    if !is_double {
                        // 4b. Check Representation is NOT double. If we wanted a double
                        // representation, we would have checked it already as part of the
                        // expected details check.
                        let repr_mask = BitField::<u32, 6, 3, u32>::MASK_U32;
                        let expected_repr = BitField::<u32, 6, 3, u32>::encode::<
                            { BitField::<u32, 6, 3, u32>::MAX },
                            { BIT_FIELD_SHIFT_6 },
                        >(PropertyDetails::encode_representation(
                            Representation::double(),
                        ) as u32);
                        let masked_repr =
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_v(details),
                                ConstOrV::<Word32, u32>::new(repr_mask),
                            );
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<(), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(masked_repr), ConstOrV::<Word32, u32>::new(expected_repr)), frame_state, DeoptimizeReason::WrongMap, feedback);
                    }
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::store_optional_op_index::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, (), ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), array.base, OptionalOpIndex::from_op_index(cache_index.base), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::bitcast_word_ptr_to_tagged_object_word64::<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(weak_map)).base, LoadOpKind::tagged_base(), MemoryRepresentation::any_tagged(), WriteBarrierKind::FullWriteBarrier, <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(0), TAGGED_SIZE_LOG2 as u8, false, TRUSTED_POINTER_NULL_TAG);
                }
                if bound != 0 {
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        V::new()
    }

    #[inline]
    pub unsafe fn reduce_float_unary(
        this: *mut Self,
        input: V<Float>,
        kind: FloatUnaryOpKind,
        rep: FloatRepresentation,
    ) -> V<Float> {
        'no_change: {
            match kind {
                FloatUnaryOpKind::RoundUp
                | FloatUnaryOpKind::RoundDown
                | FloatUnaryOpKind::RoundTiesEven
                | FloatUnaryOpKind::RoundToZero => {
                    // TODO(14108): Implement for Float32.
                    if eq(rep.base.base, FloatRepresentation::float32().base.base) {
                        break 'no_change;
                    }
                    let input_f64 = V::<Float64>::cast::<Float>(input);
                    if FloatUnaryOp::is_supported(kind, rep) {
                        // If we have a fast machine operation for this, we can just keep it.
                        break 'no_change;
                    }
                    // Otherwise we have to lower it.
                    let two_52 =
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
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), 4503599627370496.0E0
                        );
                    let minus_two_52 =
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
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), -4503599627370496.0E0
                        );
                    if matches!(kind, FloatUnaryOpKind::RoundUp) {
                        // General case for ceil.
                        //
                        //   if 0.0 < input then
                        //     if 2^52 <= input then
                        //       input
                        //     else
                        //       let temp1 = (2^52 + input) - 2^52 in
                        //       if temp1 < input then
                        //         temp1 + 1
                        //       else
                        //         temp1
                        //   else
                        //     if input == 0 then
                        //       input
                        //     else
                        //       if input <= -2^52 then
                        //         input
                        //       else
                        //         let temp1 = -0 - input in
                        //         let temp2 = (2^52 + temp1) - 2^52 in
                        //         if temp1 < temp2 then -0 - (temp2 - 1) else -0 - temp2

                        rt::object!(
                            Label<LabelBase<false, Float64>>,
                            done = Label::<LabelBase<false, Float64>>::construct::<
                                MachineLoweringReducer<
                                    FastApiCallLoweringReducer<
                                        VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                                    >,
                                >,
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            >(
                                this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                            )
                        );
                        {
                            let mut state =
                                rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                } else if iteration == 0
                                    && {
                                        bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_less_than(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::new(0.0), ConstOrV::<Float64, f64>::from_v(input_f64)), BranchHint::True), &raw mut state) as i32;
                                        bound
                                    } != 0
                                {
                                    goto_if_4!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_less_than_or_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(two_52), ConstOrV::<Float64, f64>::from_v(input_f64)), BranchHint::False), done, input_f64);
                                    let temp1 = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_sub::<(), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_add::<(), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(two_52), ConstOrV::<Float64, f64>::from_v(input_f64))), ConstOrV::<Float64, f64>::from_v(two_52));
                                    goto_if_not_4!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_less_than(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(temp1), ConstOrV::<Float64, f64>::from_v(input_f64)), BranchHint::None), done, temp1);
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<LabelBase<false, Float64>, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_add::<(), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(temp1), ConstOrV::<Float64, f64>::new(1.0))));
                                } else if iteration == 1
                                    && {
                                        bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                        bound
                                    } != 0
                                {
                                    {
                                        let mut state = rt::room!(
                                            ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer
                                        );
                                        let mut iteration: i32 = 0;
                                        let mut bound = false as i32;
                                        while iteration < 3 {
                                            if iteration == 2 {
                                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                            } else if iteration == 0
                                                && {
                                                    bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(input_f64), ConstOrV::<Float64, f64>::new(0.0)), BranchHint::False), &raw mut state) as i32;
                                                    bound
                                                } != 0
                                            {
                                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<LabelBase<false, Float64>, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(input_f64));
                                            } else if iteration == 1
                                                && {
                                                    bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                                    bound
                                                } != 0
                                            {
                                                {
                                                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                                                    let mut iteration: i32 = 0;
                                                    let mut bound = false as i32;
                                                    while iteration < 3 {
                                                        if iteration == 2 {
                                                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                                        } else if iteration == 0
                                                            && {
                                                                bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_less_than_or_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(input_f64), ConstOrV::<Float64, f64>::from_v(minus_two_52)), BranchHint::False), &raw mut state) as i32;
                                                                bound
                                                            } != 0
                                                        {
                                                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<LabelBase<false, Float64>, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(input_f64));
                                                        } else if iteration == 1
                                                            && {
                                                                bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                                                bound
                                                            } != 0
                                                        {
                                                            let temp1 = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_sub::<(), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::new(-0.0), ConstOrV::<Float64, f64>::from_v(input_f64));
                                                            let temp2 = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_sub::<(), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_add::<(), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(two_52), ConstOrV::<Float64, f64>::from_v(temp1))), ConstOrV::<Float64, f64>::from_v(two_52));
                                                            goto_if_not_4!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_less_than(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(temp1), ConstOrV::<Float64, f64>::from_v(temp2)), BranchHint::None), done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_sub::<(), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::new(-0.0), ConstOrV::<Float64, f64>::from_v(temp2)));
                                                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<LabelBase<false, Float64>, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_sub::<(), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::new(-0.0), ConstOrV::<Float64, f64>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_sub::<(), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(temp2), ConstOrV::<Float64, f64>::new(1.0))))));
                                                        }
                                                        if bound != 0 {
                                                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                                        }
                                                        bound = false as i32;
                                                        iteration = iteration.wrapping_add(1);
                                                    }
                                                }
                                            }
                                            if bound != 0 {
                                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                            }
                                            bound = false as i32;
                                            iteration = iteration.wrapping_add(1);
                                        }
                                    }
                                }
                                if bound != 0 {
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                }
                                bound = false as i32;
                                iteration = iteration.wrapping_add(1);
                            }
                        }
                        let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<LabelBase<false, Float64>, TupleBoolV<V<Float64>>, List1MachineLoweringReducer, (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                        return V::from_v::<Float64>(result);
                    } else if matches!(kind, FloatUnaryOpKind::RoundDown) {
                        // General case for floor.
                        //
                        //   if 0.0 < input then
                        //     if 2^52 <= input then
                        //       input
                        //     else
                        //       let temp1 = (2^52 + input) - 2^52 in
                        //       if input < temp1 then
                        //         temp1 - 1
                        //       else
                        //         temp1
                        //   else
                        //     if input == 0 then
                        //       input
                        //     else
                        //       if input <= -2^52 then
                        //         input
                        //       else
                        //         let temp1 = -0 - input in
                        //         let temp2 = (2^52 + temp1) - 2^52 in
                        //         if temp2 < temp1 then
                        //           -1 - temp2
                        //         else
                        //           -0 - temp2

                        rt::object!(
                            Label<LabelBase<false, Float64>>,
                            done = Label::<LabelBase<false, Float64>>::construct::<
                                MachineLoweringReducer<
                                    FastApiCallLoweringReducer<
                                        VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                                    >,
                                >,
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            >(
                                this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                            )
                        );
                        {
                            let mut state =
                                rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                } else if iteration == 0
                                    && {
                                        bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_less_than(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::new(0.0), ConstOrV::<Float64, f64>::from_v(input_f64)), BranchHint::True), &raw mut state) as i32;
                                        bound
                                    } != 0
                                {
                                    goto_if_4!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_less_than_or_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(two_52), ConstOrV::<Float64, f64>::from_v(input_f64)), BranchHint::False), done, input_f64);
                                    let temp1 = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_sub::<(), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_add::<(), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(two_52), ConstOrV::<Float64, f64>::from_v(input_f64))), ConstOrV::<Float64, f64>::from_v(two_52));
                                    goto_if_not_4!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_less_than(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(input_f64), ConstOrV::<Float64, f64>::from_v(temp1)), BranchHint::None), done, temp1);
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<LabelBase<false, Float64>, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_sub::<(), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(temp1), ConstOrV::<Float64, f64>::new(1.0))));
                                } else if iteration == 1
                                    && {
                                        bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                        bound
                                    } != 0
                                {
                                    {
                                        let mut state = rt::room!(
                                            ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer
                                        );
                                        let mut iteration: i32 = 0;
                                        let mut bound = false as i32;
                                        while iteration < 3 {
                                            if iteration == 2 {
                                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                            } else if iteration == 0
                                                && {
                                                    bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(input_f64), ConstOrV::<Float64, f64>::new(0.0)), BranchHint::False), &raw mut state) as i32;
                                                    bound
                                                } != 0
                                            {
                                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<LabelBase<false, Float64>, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(input_f64));
                                            } else if iteration == 1
                                                && {
                                                    bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                                    bound
                                                } != 0
                                            {
                                                {
                                                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                                                    let mut iteration: i32 = 0;
                                                    let mut bound = false as i32;
                                                    while iteration < 3 {
                                                        if iteration == 2 {
                                                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                                        } else if iteration == 0
                                                            && {
                                                                bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_less_than_or_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(input_f64), ConstOrV::<Float64, f64>::from_v(minus_two_52)), BranchHint::False), &raw mut state) as i32;
                                                                bound
                                                            } != 0
                                                        {
                                                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<LabelBase<false, Float64>, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(input_f64));
                                                        } else if iteration == 1
                                                            && {
                                                                bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                                                bound
                                                            } != 0
                                                        {
                                                            let temp1 = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_sub::<(), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::new(-0.0), ConstOrV::<Float64, f64>::from_v(input_f64));
                                                            let temp2 = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_sub::<(), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_add::<(), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(two_52), ConstOrV::<Float64, f64>::from_v(temp1))), ConstOrV::<Float64, f64>::from_v(two_52));
                                                            goto_if_not_4!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_less_than(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(temp2), ConstOrV::<Float64, f64>::from_v(temp1)), BranchHint::None), done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_sub::<(), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::new(-0.0), ConstOrV::<Float64, f64>::from_v(temp2)));
                                                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<LabelBase<false, Float64>, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_sub::<(), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::new(-1.0), ConstOrV::<Float64, f64>::from_v(temp2))));
                                                        }
                                                        if bound != 0 {
                                                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                                        }
                                                        bound = false as i32;
                                                        iteration = iteration.wrapping_add(1);
                                                    }
                                                }
                                            }
                                            if bound != 0 {
                                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                            }
                                            bound = false as i32;
                                            iteration = iteration.wrapping_add(1);
                                        }
                                    }
                                }
                                if bound != 0 {
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                }
                                bound = false as i32;
                                iteration = iteration.wrapping_add(1);
                            }
                        }
                        let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<LabelBase<false, Float64>, TupleBoolV<V<Float64>>, List1MachineLoweringReducer, (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                        return V::from_v::<Float64>(result);
                    } else if matches!(kind, FloatUnaryOpKind::RoundTiesEven) {
                        // Generate case for round ties to even:
                        //
                        //   let value = floor(input) in
                        //   let temp1 = input - value in
                        //   if temp1 < 0.5 then
                        //     value
                        //   else if 0.5 < temp1 then
                        //     value + 1.0
                        //   else
                        //     let temp2 = value % 2.0 in
                        //     if temp2 == 0.0 then
                        //       value
                        //     else
                        //       value + 1.0

                        rt::object!(
                            Label<LabelBase<false, Float64>>,
                            done = Label::<LabelBase<false, Float64>>::construct::<
                                MachineLoweringReducer<
                                    FastApiCallLoweringReducer<
                                        VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                                    >,
                                >,
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            >(
                                this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                            )
                        );
                        let value =
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_round_down::<
                                (),
                                (),
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Float64, f64>::from_v(input_f64),
                            );
                        let temp1 = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_sub::<
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Float64, f64>::from_v(input_f64),
                            ConstOrV::<Float64, f64>::from_v(value),
                        );
                        goto_if_4!(
                            this,
                            ConditionWithHint::new(
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_less_than(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Float64, f64>::from_v(temp1),
                                    ConstOrV::<Float64, f64>::new(0.5)
                                ),
                                BranchHint::None
                            ),
                            done,
                            value
                        );
                        goto_if_4!(
                            this,
                            ConditionWithHint::new(
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_less_than(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Float64, f64>::new(0.5),
                                    ConstOrV::<Float64, f64>::from_v(temp1)
                                ),
                                BranchHint::None
                            ),
                            done,
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_add::<
                                (),
                                (),
                                (),
                                (),
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Float64, f64>::from_v(value),
                                ConstOrV::<Float64, f64>::new(1.0)
                            )
                        );
                        let temp2 =
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_mod::<(), ()>(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Float64, f64>::from_v(value),
                                ConstOrV::<Float64, f64>::new(2.0),
                            );
                        goto_if_4!(
                            this,
                            ConditionWithHint::new(
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_equal(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Float64, f64>::from_v(temp2),
                                    ConstOrV::<Float64, f64>::new(0.0)
                                ),
                                BranchHint::None
                            ),
                            done,
                            value
                        );
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                            LabelBase<false, Float64>,
                            *const TupleConstOrV<ConstOrV<Float64, f64>>,
                            TupleV<V<Float64>>,
                            TupleConstOrV<ConstOrV<Float64, f64>>,
                            (),
                            List1MachineLoweringReducer,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            done,
                            &TupleConstOrV::<ConstOrV<Float64, f64>>::new(
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_add::<
                                    (),
                                    (),
                                    (),
                                    (),
                                >(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Float64, f64>::from_v(value),
                                    ConstOrV::<Float64, f64>::new(1.0),
                                ),
                            ),
                        );
                        let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<LabelBase<false, Float64>, TupleBoolV<V<Float64>>, List1MachineLoweringReducer, (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                        return V::from_v::<Float64>(result);
                    } else if matches!(kind, FloatUnaryOpKind::RoundToZero) {
                        // General case for trunc.
                        //
                        //   if 0.0 < input then
                        //     if 2^52 <= input then
                        //       input
                        //     else
                        //       let temp1 = (2^52 + input) - 2^52 in
                        //       if input < temp1 then
                        //         temp1 - 1
                        //       else
                        //         temp1
                        //   else
                        //     if input == 0 then
                        //        input
                        //     if input <= -2^52 then
                        //       input
                        //     else
                        //       let temp1 = -0 - input in
                        //       let temp2 = (2^52 + temp1) - 2^52 in
                        //       if temp1 < temp2 then
                        //          -0 - (temp2 - 1)
                        //       else
                        //          -0 - temp2

                        rt::object!(
                            Label<LabelBase<false, Float64>>,
                            done = Label::<LabelBase<false, Float64>>::construct::<
                                MachineLoweringReducer<
                                    FastApiCallLoweringReducer<
                                        VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                                    >,
                                >,
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            >(
                                this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                            )
                        );
                        {
                            let mut state =
                                rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                } else if iteration == 0
                                    && {
                                        bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_less_than(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::new(0.0), ConstOrV::<Float64, f64>::from_v(input_f64)), BranchHint::None), &raw mut state) as i32;
                                        bound
                                    } != 0
                                {
                                    goto_if_4!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_less_than_or_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(two_52), ConstOrV::<Float64, f64>::from_v(input_f64)), BranchHint::False), done, input_f64);
                                    let temp1 = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_sub::<(), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_add::<(), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(two_52), ConstOrV::<Float64, f64>::from_v(input_f64))), ConstOrV::<Float64, f64>::from_v(two_52));
                                    goto_if_4!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_less_than(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(input_f64), ConstOrV::<Float64, f64>::from_v(temp1)), BranchHint::None), done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_sub::<(), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(temp1), ConstOrV::<Float64, f64>::new(1.0)));
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<LabelBase<false, Float64>, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(temp1));
                                } else if iteration == 1
                                    && {
                                        bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                        bound
                                    } != 0
                                {
                                    goto_if_4!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(input_f64), ConstOrV::<Float64, f64>::new(0.0)), BranchHint::False), done, input_f64);
                                    goto_if_4!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_less_than_or_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(input_f64), ConstOrV::<Float64, f64>::from_v(minus_two_52)), BranchHint::False), done, input_f64);
                                    let temp1 =
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_sub::<
                                            (),
                                            (),
                                            (),
                                            (),
                                        >(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            ConstOrV::<Float64, f64>::new(-0.0),
                                            ConstOrV::<Float64, f64>::from_v(input_f64),
                                        );
                                    let temp2 = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_sub::<(), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_add::<(), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(two_52), ConstOrV::<Float64, f64>::from_v(temp1))), ConstOrV::<Float64, f64>::from_v(two_52));
                                    {
                                        let mut state = rt::room!(
                                            ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer
                                        );
                                        let mut iteration: i32 = 0;
                                        let mut bound = false as i32;
                                        while iteration < 3 {
                                            if iteration == 2 {
                                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                            } else if iteration == 0
                                                && {
                                                    bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_less_than(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(temp1), ConstOrV::<Float64, f64>::from_v(temp2)), BranchHint::None), &raw mut state) as i32;
                                                    bound
                                                } != 0
                                            {
                                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<LabelBase<false, Float64>, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_sub::<(), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::new(-0.0), ConstOrV::<Float64, f64>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_sub::<(), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(temp2), ConstOrV::<Float64, f64>::new(1.0))))));
                                            } else if iteration == 1
                                                && {
                                                    bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                                    bound
                                                } != 0
                                            {
                                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<LabelBase<false, Float64>, *const TupleConstOrV<ConstOrV<Float64, f64>>, TupleV<V<Float64>>, TupleConstOrV<ConstOrV<Float64, f64>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Float64, f64>>::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_sub::<(), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::new(-0.0), ConstOrV::<Float64, f64>::from_v(temp2))));
                                            }
                                            if bound != 0 {
                                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                            }
                                            bound = false as i32;
                                            iteration = iteration.wrapping_add(1);
                                        }
                                    }
                                }
                                if bound != 0 {
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                }
                                bound = false as i32;
                                iteration = iteration.wrapping_add(1);
                            }
                        }
                        let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<LabelBase<false, Float64>, TupleBoolV<V<Float64>>, List1MachineLoweringReducer, (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                        return V::from_v::<Float64>(result);
                    }
                    unreachable!();
                }
                _ => {}
            }
        }
        MachineOptimizationReducer::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >,
        >::reduce_float_unary::<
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
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            List1MachineLoweringReducer,
        >(
            this as *mut MachineOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                >,
            >,
            input,
            kind,
            rep,
        )
    }

    #[inline]
    pub unsafe fn reduce_check_equals_internalized_string(
        this: *mut Self,
        expected: V<Object>,
        value: V<Object>,
        frame_state: V<EagerFrameState>,
    ) -> V<None_> {
        rt::object!(
            Label<LabelBase_2<false>>,
            done = Label::<LabelBase_2<false>>::construct::<
                MachineLoweringReducer<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        // Check if {expected} and {value} are the same, which is the likely case.
        goto_if_2!(
            this,
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<MaybeObject>::from_v::<Object>(expected),
                    V::<MaybeObject>::from_v::<Object>(value)
                ),
                BranchHint::True
            ),
            done
        );
        // Now {value} could still be a non-internalized String that matches
        // {expected}.
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<(), ()>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                value,
            ),
            frame_state,
            DeoptimizeReason::WrongName,
            &FeedbackSource::new(),
        );
        let value_map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            value,
            SharedFlag::new(false),
        );
        let value_instance_type =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_instance_type_field(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                value_map,
            );
        let value_representation =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::from_v(value_instance_type),
                ConstOrV::<Word32, u32>::new(STRING_REPRESENTATION_MASK),
            );
        // ThinString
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
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_v(value_representation),
                                    ConstOrV::<Word32, u32>::new(kThinStringTag),
                                ),
                                BranchHint::None,
                            ),
                            &raw mut state,
                        ) as i32;
                    bound
                } != 0
                {
                    // The {value} is a ThinString, let's check the actual value.
                    let value_actual = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
                        String,
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        value,
                        &AccessBuilder::for_thin_string_actual(),
                    );
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v::<Object>(expected), V::<MaybeObject>::from_v::<String>(value_actual)), frame_state, DeoptimizeReason::WrongName, &FeedbackSource::new());
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    // Check that the {value} is a non-internalized String, if it's anything
                    // else it cannot match the recorded feedback {expected} anyways.
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(value_instance_type), ConstOrV::<Word32, u32>::new(IS_NOT_STRING_MASK | IS_NOT_INTERNALIZED_MASK))), ConstOrV::<Word32, u32>::new(STRING_TAG | kNotInternalizedTag)), frame_state, DeoptimizeReason::WrongName, &FeedbackSource::new());
                    // Try to find the {value} in the string table.
                    let mut builder = SignatureBuilder::<MachineSignature, MachineType>::new(
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::graph_zone(Self::asm(this)),
                        1,
                        2,
                    );
                    SignatureBuilder::<MachineSignature, MachineType>::add_return(
                        &raw mut builder,
                        MachineType::AnyTagged(),
                    );
                    SignatureBuilder::<MachineSignature, MachineType>::add_param(
                        &raw mut builder,
                        MachineType::Pointer(),
                    );
                    SignatureBuilder::<MachineSignature, MachineType>::add_param(
                        &raw mut builder,
                        MachineType::AnyTagged(),
                    );
                    let try_string_to_index_or_lookup_existing =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::external_constant::<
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
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ExternalReference::try_string_to_index_or_lookup_existing(),
                        );
                    let isolate_ptr =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::external_constant::<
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
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ExternalReference::isolate_address()
                        );
                    let value_internalized = V::<String>::cast::<AnyOrNone>(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call::<AnyOrNone>(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::<CallTarget>::from_op_index(try_string_to_index_or_lookup_existing),
                            initializer_list::of(&[isolate_ptr, value.base]),
                            TSCallDescriptor::create(
                                Linkage::get_simplified_c_descriptor(
                                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::graph_zone(Self::asm(
                                        this,
                                    )),
                                    SignatureBuilder::<MachineSignature, MachineType>::get(&raw const builder),
                                    <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                                        CallDescriptorFlag::NoFlags,
                                    ),
                                    <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                                        OperatorProperty::NoThrow,
                                    ),
                                ),
                                CanThrow::new(false),
                                LazyDeoptOnThrow::new(false),
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::graph_zone(Self::asm(this)),
                                std::ptr::null::<JSWasmCallParameters>(),
                            ),
                            OpEffects::new().can_call_anything(),
                        ),
                    );
                    // Now see if the results match.
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v::<Object>(expected), V::<MaybeObject>::from_v::<String>(value_internalized)), frame_state, DeoptimizeReason::WrongName, &FeedbackSource::new());
                }
                if bound != 0 {
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        goto_4!(this, done);
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug())
        .parts();
        V::invalid()
    }

    #[inline]
    pub unsafe fn reduce_float64_same_value(this: *mut Self, left: V<Float64>, right: V<Float64>) -> V<Word32> {
        rt::object!(
            Label<LabelBase<false, Word32>>,
            done = Label::<LabelBase<false, Word32>>::construct::<
                MachineLoweringReducer<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        // TODO(dmercadier): Optimize if one of the sides is a constant.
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
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_equal(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Float64, f64>::from_v(left),
                                    ConstOrV::<Float64, f64>::from_v(right),
                                ),
                                BranchHint::None,
                            ),
                            &raw mut state,
                        ) as i32;
                    bound
                } != 0
                {
                    // Even if the values are float64-equal, we still need to distinguish
                    // zero and minus zero.
                    let left_hi =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_extract_high_word32(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Float64, f64>::from_v(left),
                        );
                    let right_hi =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_extract_high_word32(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Float64, f64>::from_v(right),
                        );
                    goto_2!(
                        this,
                        done,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(left_hi),
                            ConstOrV::<Word32, u32>::from_v(right_hi)
                        )
                    );
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    // Return true iff both {lhs} and {rhs} are NaN.
                    goto_if_2!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_equal(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Float64, f64>::from_v(left),
                                ConstOrV::<Float64, f64>::from_v(left)
                            ),
                            BranchHint::None
                        ),
                        done,
                        0
                    );
                    goto_if_2!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_equal(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Float64, f64>::from_v(right),
                                ConstOrV::<Float64, f64>::from_v(right)
                            ),
                            BranchHint::None
                        ),
                        done,
                        0
                    );
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                        LabelBase<false, Word32>,
                        *const TupleConstOrV<ConstOrV<Word32, u32>>,
                        TupleV<V<Word32>>,
                        TupleConstOrV<ConstOrV<Word32, u32>>,
                        (),
                        List1MachineLoweringReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        done,
                        &TupleConstOrV::<ConstOrV<Word32, u32>>::from_i32(1),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
            LabelBase<false, Word32>,
            TupleBoolV<V<Word32>>,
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
    pub unsafe fn reduce_ensure_writable_fast_elements(
        this: *mut Self,
        object: V<Object>,
        elements: V<Object>,
    ) -> V<Object> {
        rt::object!(
            Label<LabelBase<false, Object>>,
            done = Label::<LabelBase<false, Object>>::construct::<
                MachineLoweringReducer<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        // Load the current map of {elements}.
        let map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            elements,
            SharedFlag::new(false),
        );
        // Check if {elements} is not a copy-on-write FixedArray.
        // Nothing to do if the {elements} are not copy-on-write.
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
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<MaybeObject>::from_v::<Map>(map),
                    V::<MaybeObject>::from_v::<Map>(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<
                            Map,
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
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            FactoryBase::<Factory>::fixed_array_map((*this).factory as *mut FactoryBase<Factory>),
                        ),
                    ),
                ),
                BranchHint::True,
            ),
            done,
            &TupleV::<V<Object>>::from_u(elements),
        );
        // We need to take a copy of the {elements} and set them up for {object}.
        let copy = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_copy_fast_smi_or_object_elements(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &CopyFastSmiOrObjectElementsArguments { object });
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            List1MachineLoweringReducer,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleV::<V<Object>>::from_u(copy));
        let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
            LabelBase<false, Object>,
            TupleBoolV<V<Object>>,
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
    pub unsafe fn reduce_maybe_grow_fast_elements(
        this: *mut Self,
        object: V<Object>,
        elements: V<Object>,
        index: V<Word32>,
        elements_length: V<Word32>,
        frame_state: V<EagerFrameState>,
        mode: GrowFastElementsMode,
        feedback: *const FeedbackSource,
    ) -> V<Object> {
        rt::object!(
            Label<LabelBase<false, Object>>,
            done = Label::<LabelBase<false, Object>>::construct::<
                MachineLoweringReducer<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        // Check if we need to grow the {elements} backing store.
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
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint32_less_than(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(index),
                    ConstOrV::<Word32, u32>::from_v(elements_length),
                ),
                BranchHint::True,
            ),
            done,
            &TupleV::<V<Object>>::from_u(elements),
        );
        // We need to grow the {elements} for {object}.
        let new_elements: V<Object> = match mode {
            GrowFastElementsMode::DoubleElements => {
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_grow_fast_elements::<
                    { builtin::GrowFastDoubleElements },
                    { GrowFastElements::<{ builtin::GrowFastDoubleElements }>::FUNCTION_GROW_FAST_DOUBLE_ELEMENTS },
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &GrowFastElementsArguments::<{ builtin::GrowFastDoubleElements }> {
                        object,
                        size: AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tag_smi::<
                            (),
                            (),
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(index),
                        ),
                    },
                )
            }
            GrowFastElementsMode::SmiOrObjectElements => {
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_grow_fast_elements::<
                    { builtin::GrowFastSmiOrObjectElements },
                    {
                        GrowFastElements::<{ builtin::GrowFastSmiOrObjectElements }>::FUNCTION_GROW_FAST_SMI_OR_OBJECT_ELEMENTS
                    },
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &GrowFastElementsArguments::<{ builtin::GrowFastSmiOrObjectElements }> {
                        object,
                        size: AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tag_smi::<
                            (),
                            (),
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(index),
                        ),
                    },
                )
            }
        };
        // Ensure that we were able to grow the {elements}.
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_if_deoptimize_reason::<(), ()>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                new_elements,
            ),
            frame_state,
            DeoptimizeReason::CouldNotGrowElements,
            feedback,
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleV::<V<Object>>::from_u(new_elements)
        );
        let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
            LabelBase<false, Object>,
            TupleBoolV<V<Object>>,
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
    pub unsafe fn reduce_transition_elements_kind_or_check_map(
        this: *mut Self,
        object: V<HeapObject>,
        map: V<Map>,
        frame_state: V<EagerFrameState>,
        transition: *const ElementsTransitionWithMultipleSources,
    ) -> V<None_> {
        rt::object!(
            Label<LabelBase_2<false>>,
            done = Label::<LabelBase_2<false>>::construct::<
                MachineLoweringReducer<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        let target = ElementsTransitionWithMultipleSources::target(transition);
        let target_map =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<
                Map,
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                >,
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), MapRef::object(&raw const target));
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
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    V::<MaybeObject>::from_v::<Map>(map),
                                    V::<MaybeObject>::from_v::<Map>(target_map),
                                ),
                                BranchHint::True,
                            ),
                            &raw mut state,
                        ) as i32;
                    bound
                } != 0
                {
                    goto_4!(this, done);
                }
                if bound != 0 {
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        let transition_sources = ElementsTransitionWithMultipleSources::sources(transition);
        let mut begin = ZoneCompactSet::<MapRef>::begin(transition_sources);
        let end = ZoneCompactSet::<MapRef>::end(transition_sources);
        while begin.ne(end) {
            let transition_source = begin.deref();
            let is_simple = is_simple_map_change_transition(
                MapRef::elements_kind(&raw const transition_source),
                MapRef::elements_kind(&raw const target),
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
                    } else if iteration == 0
                        && {
                            bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v::<Map>(map), V::<MaybeObject>::from_v::<Map>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<Map, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), MapRef::object(&raw const transition_source)))), BranchHint::None), &raw mut state) as i32;
                            bound
                        } != 0
                    {
                        if is_simple {
                            // In-place migration of {object}, just store the {target_map}.
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::store_field::<HeapObject>(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                object,
                                &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)),
                                V::<Any>::from_v::<Map>(target_map),
                            );
                        } else {
                            // Instance migration, call out to the runtime for {object}.
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_runtime::<
                                TransitionElementsKindArguments,
                                Object,
                                { RuntimeTransitionElementsKind::FUNCTION as i32 },
                                RuntimeTransitionElementsKind,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::no_context_constant(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ),
                                &TransitionElementsKindArguments { object, target_map },
                            );
                        }
                        goto_4!(this, done);
                    }
                    if bound != 0 {
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                    }
                    bound = false as i32;
                    iteration += 1;
                }
            }
            ZoneCompactSetConstIterator::inc(&raw mut begin);
        }
        // Successful transitions jumped to `done`. If we didn't jump, we know the
        // map is not the target map.
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize_deoptimize_reason::<
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            frame_state,
            DeoptimizeReason::WrongMap,
            ElementsTransitionWithMultipleSources::feedback(transition),
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug())
        .parts();
        // Inserting a AssumeMap so that subsequent optimizations know the map of
        // this object.
        let maps = ZoneCompactSet::<MapRef>::with_handles(
            initializer_list::of(&[target]),
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::graph_zone(Self::asm(this)),
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::assume_map::<
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), object, maps);
        V::invalid()
    }

    #[inline]
    pub unsafe fn reduce_find_ordered_hash_entry(
        this: *mut Self,
        data_structure: V<Object>,
        key: OpIndex,
        kind: FindOrderedHashEntryOpKind,
    ) -> OpIndex {
        match kind {
            FindOrderedHashEntryOpKind::FindOrderedHashMapEntry => AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_context::<{ builtin::FindOrderedHashMapEntry }, { FindOrderedHashEntry::<{ builtin::FindOrderedHashMapEntry }>::FUNCTION_FIND_ORDERED_HASH_MAP_ENTRY }>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::no_context_constant(rt::base_after::<AssemblerData, _, _>(Self::asm(this))), &FindOrderedHashEntryArguments::<{ builtin::FindOrderedHashMapEntry }> { table: data_structure, key: V::<Object>::from_op_index(key) }).base,
            FindOrderedHashEntryOpKind::FindOrderedHashMapEntryForInt32Key => {
                // Compute the integer hash code.
                let mut hash = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_uint32_to_uint_ptr(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), Self::compute_unseeded_hash(this, V::<Word32>::from_op_index(key)));
                let number_of_buckets = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int_ptr(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<Smi, (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), data_structure, &AccessBuilder::for_ordered_hash_map_or_set_number_of_buckets()))));
                hash = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_bitwise_and(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(hash), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_sub(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(number_of_buckets), ConstOrV::<Word64, usize>::new(1))));
                let first_entry = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int_ptr(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Smi>::from_op_index(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_optional_op_index::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), data_structure.base, OptionalOpIndex::from_op_index(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_add(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_shift_left_3::<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(hash), ConstOrV::<Word32, u32>::new(TAGGED_SIZE_LOG2 as u32))), ConstOrV::<Word64, usize>::new(OrderedHashTable::<OrderedHashMap, 2>::hash_table_start_offset() as usize)).base), LoadOpKind::tagged_base(), MemoryRepresentation::tagged_signed(), 0, 0)))));
                rt::object!(Label<LabelBase<false, Word64>>, done = Label::<LabelBase<false, Word64>>::construct::<MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()));
                rt::object!(LoopLabelWord64, loop_ = LoopLabelWord64::construct::<MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this, SourceLocation::current_if_debug()));
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_loop_label_ref::<LabelBase<true, Word64>, LabelBaseBlockData<true, Word64>, optional_2<TupleV<V<Word64>>, OptionalMoveBaseWord64>, *const TupleConstOrV<ConstOrV<Word64, usize>>, TupleV<V<Word64>>, TupleConstOrV<ConstOrV<Word64, usize>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), loop_, &TupleConstOrV::<ConstOrV<Word64, usize>>::new(first_entry));
                let (mut run_loop_4332, entry) = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_loop::<LabelBase<true, Word64>, LabelBaseBlockData<true, Word64>, optional_2<TupleV<V<Word64>>, OptionalMoveBaseWord64>, TupleBoolV<V<Word64>>, List1MachineLoweringReducer, (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), loop_, SourceLocation::current_if_debug()).parts();
                while run_loop_4332 {
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<LabelBase<false, Word64>, *const TupleConstOrV<ConstOrV<Word64, usize>>, TupleV<V<Word64>>, TupleConstOrV<ConstOrV<Word64, usize>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(entry), ConstOrV::<Word64, usize>::new(NOT_FOUND as usize)), BranchHint::None), done, &TupleConstOrV::<ConstOrV<Word64, usize>>::new(entry));
                    let candidate = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_add(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_mul(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(entry), ConstOrV::<Word64, usize>::new(OrderedHashTable::<OrderedHashMap, 2>::ENTRY_SIZE as usize))), ConstOrV::<Word64, usize>::from_v(number_of_buckets));
                    let candidate_key = V::<Object>::from_op_index(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_optional_op_index::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), data_structure.base, OptionalOpIndex::from_op_index(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_add(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_shift_left_3::<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(candidate), ConstOrV::<Word32, u32>::new(TAGGED_SIZE_LOG2 as u32))), ConstOrV::<Word64, usize>::new(OrderedHashTable::<OrderedHashMap, 2>::hash_table_start_offset() as usize)).base), LoadOpKind::tagged_base(), MemoryRepresentation::any_tagged(), 0, 0));
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            } else if iteration == 0 && {
                                bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), candidate_key), BranchHint::True), &raw mut state) as i32;
                                bound
                            } != 0 {
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<LabelBase<false, Word64>, *const TupleConstOrV<ConstOrV<Word64, usize>>, TupleV<V<Word64>>, TupleConstOrV<ConstOrV<Word64, usize>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Smi>::cast::<Object>(candidate_key))), ConstOrV::<Word32, u32>::from_op_index(key)), BranchHint::None), done, &TupleConstOrV::<ConstOrV<Word64, usize>>::new(candidate));
                            } else if iteration == 1 && {
                                bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                bound
                            } != 0 {
                                {
                                    let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                                    let mut iteration: i32 = 0;
                                    let mut bound = false as i32;
                                    while iteration < 3 {
                                        if iteration == 2 {
                                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                        } else if iteration == 0 && {
                                            bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v::<Object>(candidate_key), V::<MaybeObject>::from_v::<HashTableHole>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<HashTableHole, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::hash_table_hole_value::<Isolate>((*this).factory as *mut FactoryBase<Factory>)))), BranchHint::None), &raw mut state) as i32;
                                            bound
                                        } != 0 {
                                            // Deleted entry, continue to the next one.
                                        } else if iteration == 1 && {
                                            bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                            bound
                                        } != 0 {
                                            {
                                                let mut state = rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                                                let mut iteration: i32 = 0;
                                                let mut bound = false as i32;
                                                while iteration < 3 {
                                                    if iteration == 2 {
                                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                                    } else if iteration == 0 && {
                                                        bound = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v::<Map>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), candidate_key, SharedFlag::new(false))), V::<MaybeObject>::from_v::<Map>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant::<Map, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::heap_number_map((*this).factory as *mut FactoryBase<Factory>)))), BranchHint::None), &raw mut state) as i32;
                                                        bound
                                                    } != 0 {
                                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<LabelBase<false, Word64>, *const TupleConstOrV<ConstOrV<Word64, usize>>, TupleV<V<Word64>>, TupleConstOrV<ConstOrV<Word64, usize>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_heap_number_value(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<HeapNumber>::cast::<Object>(candidate_key))), ConstOrV::<Float64, f64>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_float64(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_op_index(key)))), BranchHint::None), done, &TupleConstOrV::<ConstOrV<Word64, usize>>::new(candidate));
                                                    }
                                                    if bound != 0 {
                                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                                    }
                                                    bound = false as i32;
                                                    iteration += 1;
                                                }
                                            }
                                        }
                                        if bound != 0 {
                                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                        }
                                        bound = false as i32;
                                        iteration += 1;
                                    }
                                }
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                    let next_entry = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int_ptr(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Smi>::from_op_index(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_optional_op_index::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), data_structure.base, OptionalOpIndex::from_op_index(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_add(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_shift_left_3::<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(candidate), ConstOrV::<Word32, u32>::new(TAGGED_SIZE_LOG2 as u32))), ConstOrV::<Word64, usize>::new(OrderedHashTable::<OrderedHashMap, 2>::hash_table_start_offset().wrapping_add(OrderedHashTable::<OrderedHashMap, 2>::CHAIN_OFFSET * TAGGED_SIZE) as usize)).base), LoadOpKind::tagged_base(), MemoryRepresentation::tagged_signed(), 0, 0)))));
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_loop_label_ref::<LabelBase<true, Word64>, LabelBaseBlockData<true, Word64>, optional_2<TupleV<V<Word64>>, OptionalMoveBaseWord64>, *const TupleConstOrV<ConstOrV<Word64, usize>>, TupleV<V<Word64>>, TupleConstOrV<ConstOrV<Word64, usize>>, (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), loop_, &TupleConstOrV::<ConstOrV<Word64, usize>>::new(next_entry));
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_loop::<LabelBase<true, Word64>, LabelBaseBlockData<true, Word64>, optional_2<TupleV<V<Word64>>, OptionalMoveBaseWord64>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), loop_);
                    run_loop_4332 = false;
                }
                let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<LabelBase<false, Word64>, TupleBoolV<V<Word64>>, List1MachineLoweringReducer, (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                result.base
            }
            FindOrderedHashEntryOpKind::FindOrderedHashSetEntry => AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_context::<{ builtin::FindOrderedHashSetEntry }, { FindOrderedHashEntry::<{ builtin::FindOrderedHashSetEntry }>::FUNCTION_FIND_ORDERED_HASH_SET_ENTRY }>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::no_context_constant(rt::base_after::<AssemblerData, _, _>(Self::asm(this))), &FindOrderedHashEntryArguments::<{ builtin::FindOrderedHashSetEntry }> { table: data_structure, key: V::<Object>::from_op_index(key) }).base,
        }
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy> test_api::Call<index::V<Word32>, 0, U, V> for ReduceNewArrayClosure<Next, T>
where
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: Resolve<Word32, u32>
        + ReduceIfReachableComparison<index::V<Word64>, WordRepresentation>
        + Resolve<Word64, usize>,
    MachineLoweringReducer<Next>: Asm_3<T>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self) -> index::V<Word32> { ReduceNewArrayClosure::<Next, T>::call::<U, V>(this) }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy> test_api::Call<index::V<Word32>, 0, U, V>
    for ReduceDoubleArrayMinMaxClosure<Next, T>
where
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: Resolve<Word32, u32>
        + ReduceIfReachableComparison<index::V<Word64>, WordRepresentation>
        + Resolve<Word64, usize>,
    MachineLoweringReducer<Next>: Asm_3<T>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self) -> index::V<Word32> {
        ReduceDoubleArrayMinMaxClosure::<Next, T>::call::<U, V>(this)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy> test_api::Call<index::V<Word32>, 0, U, V>
    for MachineLoweringReducerCreateSubstringClosure<Next, T>
where
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: Resolve<Word32, u32>
        + ReduceIfReachableComparison<index::V<Word64>, WordRepresentation>
        + Resolve<Word64, usize>,
    MachineLoweringReducer<Next>: Asm_3<T>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self) -> index::V<Word32> {
        MachineLoweringReducerCreateSubstringClosure::<Next, T>::call::<U, V>(this)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy> test_api::Call<index::V<Word32>, 0, U, V>
    for MachineLoweringReducerCreateSubstringClosure_2<Next, T>
where
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: Resolve<Word32, u32>
        + ReduceIfReachableComparison<index::V<Word64>, WordRepresentation>
        + Resolve<Word64, usize>,
    MachineLoweringReducer<Next>: Asm_3<T>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self) -> index::V<Word32> {
        MachineLoweringReducerCreateSubstringClosure_2::<Next, T>::call::<U, V>(this)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy> test_api::Call<index::V<Word32>, 0, U, V>
    for ReduceStringLocaleCompareIntlClosure<Next, T>
where
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: Resolve<Word32, u32>
        + ReduceIfReachableComparison<index::V<Word64>, WordRepresentation>
        + Resolve<Word64, usize>,
    MachineLoweringReducer<Next>: Asm_3<T>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self) -> index::V<Word32> {
        ReduceStringLocaleCompareIntlClosure::<Next, T>::call::<U, V>(this)
    }
}

pub trait Int32AddCheckOverflow<T, U, V, W>: Sized {
    unsafe fn int32_add_check_overflow(
        this: *mut Self,
        left: ConstOrV<Word32, u32>,
        right: ConstOrV<Word32, u32>,
    ) -> index::V<Word32Pair>;
}
