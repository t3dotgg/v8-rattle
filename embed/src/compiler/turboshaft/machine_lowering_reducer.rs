// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/machine-lowering-reducer-inl.h
// What libv8.so has in another form than src/compiler/turboshaft/machine_lowering_reducer.rs, or alone.

use super::*;
use crate::lib::functional::{__policy_func, __policy_storage};

impl
    MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>
{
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
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<_, *const TupleV<V<Union<FixedArray, FixedDoubleArray>>>, TupleV<V<Union<FixedArray, FixedDoubleArray>>>, TupleV<V<Union<FixedArray, FixedDoubleArray>>>, (), (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_equal_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(length), ConstOrV::new(0)), BranchHint::None), done, &TupleV::<V<Union<FixedArray, FixedDoubleArray>>>::from_value_2::<_, FixedArray>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_fixed_array(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::empty_fixed_array((*this).factory as *mut FactoryBase<Factory>))));
        // Compute the effective size of the backing store.
        // TODO(nicohartmann@): Replace ElementAccess by a Turboshaft replacement.
        let size_log2: isize;
        let array_map: Handle<Map>;
        let access: ElementAccess;
        let the_hole_value: V<Any>;
        match kind {
            NewArrayOpKind::Double => {
                size_log2 = DOUBLE_SIZE_LOG2 as isize;
                array_map =
                    FactoryBase::fixed_double_array_map::<Isolate>((*this).factory as *mut FactoryBase<Factory>);
                access = ElementAccess::new(
                    BaseTaggedness::TaggedBase,
                    FixedDoubleArray::offset_of_data_start(),
                    Type::number_or_hole(),
                    MachineType::Float64(),
                    WriteBarrierKind::NoWriteBarrier,
                );
                the_hole_value = V::<Any>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_constant_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), boxed_float::Float64::from_bits(HOLE_NAN_INT64)));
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
                the_hole_value = V::<Any>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_the_hole(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), FactoryBase::<Factory>::the_hole_value((*this).factory as *mut FactoryBase<Factory>)));
            }
        }
        let size = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_add(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_shift_left(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_v(length),
                    ConstOrV::new(size_log2 as u32),
                ),
            ),
            ConstOrV::new(access.header_size as usize),
        );
        // Allocate the result and initialize the header.
        let mut uninitialized_array = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::allocate::<
            Union<FixedArray, FixedDoubleArray>,
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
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
            ConstOrV::<Word64, usize>::from_v(size),
            allocation_type,
            AllocationAlignment::TaggedAligned,
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::initialize_field_field_access(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut uninitialized_array, &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)), V::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::heap_constant_select_lowering_reducer_map(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), array_map)));
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::initialize_field_field_access(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut uninitialized_array, &AccessBuilder::for_fixed_array_length(), V::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_word_ptr_to_word32_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(length))));
        rt::object!(ScopedVar<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>, index = ScopedVar::<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::construct::<MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>, ConstOrV<Word64, usize>, WasmLoweringReducer<StringEscapeAnalysisReducer>, List1MachineLoweringReducer>(this, ConstOrV::<Word64, usize>::new(0)));
        {
            rt::local!(parts, TupleBoolLoopLabel);
            {
                rt::temp!(t, function_2<__policy_func<unsafe fn(*const __policy_storage) -> V<Word32>>>);
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_while(
                    parts,
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    {
                        function_2::<__policy_func<unsafe fn(*const __policy_storage) -> V<Word32>>>::construct(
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
            if *run_loop_2071 {
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::initialize_non_array_buffer_element(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &raw mut uninitialized_array,
                    &raw const access,
                    Var::to_v::<WasmLoweringReducer<StringEscapeAnalysisReducer>>(
                        index as *const Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
                    ),
                    the_hole_value,
                );
                // Advance the {index}.
                Var::assign::<
                    _,
                    WasmLoweringReducer<StringEscapeAnalysisReducer>,
                    List1MachineLoweringReducer,
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    index as *mut Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
                    ConstOrV::<Word64, usize>::from_v(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_add(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            Var::to_const_or_v::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>>(
                                index as *const Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
                            ),
                            ConstOrV::new(1),
                        ),
                    ),
                );
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_while_loop(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    loop_header_xx,
                    loop_exit_xx,
                );
            }
        }
        goto_2!(this, done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::finish_initialization_select_lowering_reducer_fixed_array(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut uninitialized_array), *const TupleV<V<Union<FixedArray, FixedDoubleArray>>>, TupleV<V<Union<FixedArray, FixedDoubleArray>>>);
        let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
            _,
            TupleBoolV<V<Union<FixedArray, FixedDoubleArray>>>,
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
        )
        .parts()
        .1;
        result
    }

    #[inline]
    pub unsafe fn reduce_double_array_min_max(
        this: *mut Self,
        array: V<JSArray>,
        kind: DoubleArrayMinMaxOpKind,
    ) -> V<Number> {
        let is_max = matches!(kind, DoubleArrayMinMaxOpKind::Max);
        // Iterate the elements and find the result.
        let mut array_length = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int_ptr_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::untag_smi_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<Smi, (), (), (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(array), &AccessBuilder::for_js_array_length_with_elements_kind(ElementsKind::PACKED_DOUBLE_ELEMENTS)))));
        let elements = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
            Object,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::from_v(array),
            &AccessBuilder::for_js_object_elements(),
        );
        rt::object!(ScopedVar<Float64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>, result = ScopedVar::<Float64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::construct::<MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>, ConstOrV<Float64, f64>, WasmLoweringReducer<StringEscapeAnalysisReducer>, List1MachineLoweringReducer>(this, ConstOrV::<Float64, f64>::new(if is_max { -f64::INFINITY } else { f64::INFINITY })));
        rt::object!(ScopedVar<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>, index = ScopedVar::<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::construct::<MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>, ConstOrV<Word64, usize>, WasmLoweringReducer<StringEscapeAnalysisReducer>, List1MachineLoweringReducer>(this, ConstOrV::<Word64, usize>::new(0)));
        {
            rt::local!(parts, TupleBoolLoopLabel);
            {
                rt::temp!(t, function_2<__policy_func<unsafe fn(*const __policy_storage) -> V<Word32>>>);
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_while(
                    parts,
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    {
                        function_2::<__policy_func<unsafe fn(*const __policy_storage) -> V<Word32>>>::construct(
                            t.p(),
                            ReduceDoubleArrayMinMaxClosure::<
                                FastApiCallLoweringReducer<
                                    VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                                >,
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            > {
                                this_: this,
                                index,
                                array_length: &raw mut array_length,
                            },
                        );
                        t.live()
                    },
                );
            }
            let _parts = rt::guard(parts);
            let run_loop_2101 = &raw mut (*parts).__base.base___tuple_leaf.__value;
            let loop_header_xx = &raw mut (*parts).__base.base___tuple_leaf_.__value;
            let loop_exit_xx = &raw mut (*parts).__base.base___tuple_leaf__.__value;
            if *run_loop_2101 {
                let element =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_non_array_buffer_element::<
                        Float64,
                        _,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        elements,
                        &AccessBuilder::for_fixed_double_array_element(),
                        Var::to_v::<WasmLoweringReducer<StringEscapeAnalysisReducer>>(
                            index as *const Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
                        ),
                    );
                Var::assign::<
                    _,
                    WasmLoweringReducer<StringEscapeAnalysisReducer>,
                    List1MachineLoweringReducer,
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    result as *mut Var<Float64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
                    ConstOrV::<Float64, f64>::from_v(if is_max {
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_max::<
                            (),
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            Var::to_const_or_v::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>>(
                                result as *const Var<Float64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
                            ),
                            ConstOrV::<Float64, f64>::from_v(element),
                        )
                    } else {
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_min::<
                            (),
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            Var::to_const_or_v::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>>(
                                result as *const Var<Float64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
                            ),
                            ConstOrV::<Float64, f64>::from_v(element),
                        )
                    }),
                );
                Var::assign::<
                    _,
                    WasmLoweringReducer<StringEscapeAnalysisReducer>,
                    List1MachineLoweringReducer,
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    index as *mut Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
                    ConstOrV::<Word64, usize>::from_v(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_add(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            Var::to_const_or_v::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>>(
                                index as *const Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
                            ),
                            ConstOrV::new(1),
                        ),
                    ),
                );
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_while_loop(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    loop_header_xx,
                    loop_exit_xx,
                );
            }
        }
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::convert_float64_to_number(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            Var::to_v::<WasmLoweringReducer<StringEscapeAnalysisReducer>>(
                result as *const Var<Float64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
            ),
            CheckForMinusZeroMode::CheckForMinusZero,
        )
    }

    #[inline]
    pub unsafe fn create_substring(this: *mut Self, string: V<String>, start: V<Word32>, end: V<Word32>) -> V<String> {
        rt::object!(
            Label<LabelBase<false, String>>,
            done = Label::<LabelBase<false, String>>::construct::<
                MachineLoweringReducer<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            right_type = Label::<LabelBase_2<false>>::construct::<
                MachineLoweringReducer<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            single_char = Label::<LabelBase_2<false>>::construct::<
                MachineLoweringReducer<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            slow = Label::<LabelBase_2<false>>::construct::<
                MachineLoweringReducer<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        let map =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field_wasm_lowering_reducer(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                V::from_v(string),
                SharedFlag::new(false),
            );
        let instance_type =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_instance_type_field(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                map,
            );
        // Fast path for INTERNALIZED_ONE_BYTE_STRING_TYPE /
        // SEQ_ONE_BYTE_STRING_TYPE and length < Substring::MIN_LENGTH.
        goto_if_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(instance_type), ConstOrV::new(instance_types::INTERNALIZED_ONE_BYTE_STRING_TYPE as u32)), BranchHint::None), right_type);
        goto_if_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(instance_type), ConstOrV::new(instance_types::SEQ_ONE_BYTE_STRING_TYPE as u32)), BranchHint::None), right_type);
        goto_3!(this, slow);
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<_, TupleBool, ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), right_type, SourceLocation::current_if_debug()).parts();
        {
            let length =
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_sub_wasm_lowering_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(end),
                    ConstOrV::<Word32, u32>::from_v(start),
                );
            let mut length_ptr = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int_ptr_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(length));
            goto_if_not_3!(
                this,
                ConditionWithHint::new(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int_ptr_less_than(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word64, usize>::from_v(length_ptr),
                        ConstOrV::new(SlicedString::MIN_LENGTH as usize)
                    ),
                    BranchHint::None
                ),
                slow
            );
            goto_if_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_equal_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(length_ptr), ConstOrV::new(1)), BranchHint::None), single_char);
            // Calculate the allocation size: Header + Length * 1 (ONE_BYTE_SIZE),
            // aligned to OBJECT_ALIGNMENT.
            let mut size = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_add(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word64, usize>::from_v(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int_ptr_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ObjectTraitsSeqOneByteString::HEADER_SIZE as isize,
                    ),
                ),
                ConstOrV::<Word64, usize>::from_v(length_ptr),
            );
            // Align: (size + OBJECT_ALIGNMENT_MASK) & ~OBJECT_ALIGNMENT_MASK
            size = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_bitwise_and(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word64, usize>::from_v(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_add(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word64, usize>::from_v(size),
                        ConstOrV::<Word64, usize>::from_v(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int_ptr_constant(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                OBJECT_ALIGNMENT - 1,
                            ),
                        ),
                    ),
                ),
                ConstOrV::<Word64, usize>::from_v(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int_ptr_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        !(OBJECT_ALIGNMENT - 1),
                    ),
                ),
            );
            let mut new_string = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::allocate::<
                SeqOneByteString,
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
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
                ConstOrV::<Word64, usize>::from_v(size),
                AllocationType::Young,
                AllocationAlignment::TaggedAligned,
            );
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::initialize_field_object(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                &raw mut new_string,
                &AccessBuilderTS::for_map(WriteBarrierKind::MapWriteBarrier),
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::seq_one_byte_string_map_constant(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ),
            );
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::initialize_field(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut new_string, &AccessBuilderTS::for_name_raw_hash_field(), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_constant_i32_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), Name::EMPTY_HASH_FIELD)));
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::initialize_field(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                &raw mut new_string,
                &AccessBuilderTS::for_string_length(),
                ConstOrV::<Word32, u32>::from_v(length),
            );
            let access = AccessBuilderTS::for_seq_one_byte_string_character();
            let start_ptr = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int_ptr_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(start));
            rt::object!(ScopedVar<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>, index = ScopedVar::<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::construct::<MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>, ConstOrV<Word64, usize>, WasmLoweringReducer<StringEscapeAnalysisReducer>, List1MachineLoweringReducer>(this, ConstOrV::<Word64, usize>::new(0)));
            // TODO(marja): Loop 4 bytes at once.
            {
                rt::local!(parts, TupleBoolLoopLabel);
                {
                    rt::temp!(t, function_2<__policy_func<unsafe fn(*const __policy_storage) -> V<Word32>>>);
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_while(
                        parts,
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        {
                            function_2::<__policy_func<unsafe fn(*const __policy_storage) -> V<Word32>>>::construct(
                                t.p(),
                                MachineLoweringReducerCreateSubstringClosure::<
                                    FastApiCallLoweringReducer<
                                        VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                                    >,
                                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                > {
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
                if *run_loop_2904 {
                    let char_code = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_non_array_buffer_element::<Word32, _>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), string, &AccessBuilder::for_seq_one_byte_string_character(), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_add(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), Var::to_const_or_v::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>>(index as *const Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>), ConstOrV::<Word64, usize>::from_v(start_ptr)));
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::initialize_element(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut new_string,
                        &raw const access,
                        Var::to_const_or_v::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>>(
                            index as *const Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
                        ),
                        char_code,
                    );
                    Var::assign::<
                        _,
                        WasmLoweringReducer<StringEscapeAnalysisReducer>,
                        List1MachineLoweringReducer,
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        index as *mut Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
                        ConstOrV::<Word64, usize>::from_v(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_add(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                Var::to_const_or_v::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>>(
                                    index
                                        as *const Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
                                ),
                                ConstOrV::new(1),
                            ),
                        ),
                    );
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_while_loop(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), loop_header_xx, loop_exit_xx);
                }
            }
            // Padding must be zeroed.
            let mut payload_size = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_sub(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word64, usize>::from_v(size),
                ConstOrV::<Word64, usize>::from_v(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int_ptr_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        access.header_size as isize,
                    ),
                ),
            );
            {
                rt::local!(parts, TupleBoolLoopLabel);
                {
                    rt::temp!(t, function_2<__policy_func<unsafe fn(*const __policy_storage) -> V<Word32>>>);
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_while(
                        parts,
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        {
                            function_2::<__policy_func<unsafe fn(*const __policy_storage) -> V<Word32>>>::construct(
                                t.p(),
                                MachineLoweringReducerCreateSubstringClosure_2::<
                                    FastApiCallLoweringReducer<
                                        VariableReducerMachineOptimizationReducerSelectLoweringReducer,
                                    >,
                                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                > {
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
                if *run_loop_2915 {
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::initialize_element(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut new_string, &raw const access, Var::to_const_or_v::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>>(index as *const Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_constant_i32_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), 0));
                    Var::assign::<
                        _,
                        WasmLoweringReducer<StringEscapeAnalysisReducer>,
                        List1MachineLoweringReducer,
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        index as *mut Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
                        ConstOrV::<Word64, usize>::from_v(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_add(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                Var::to_const_or_v::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>>(
                                    index
                                        as *const Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
                                ),
                                ConstOrV::new(1),
                            ),
                        ),
                    );
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_while_loop(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), loop_header_xx, loop_exit_xx);
                }
            }
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleV<V<String>>, TupleV<V<String>>, TupleV<V<String>>, (), (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleV::<V<String>>::from_value_2::<_, SeqOneByteString>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::finish_initialization_select_lowering_reducer_seq_one_byte_string(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut new_string)));
        }
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<_, TupleBool, ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), single_char, SourceLocation::current_if_debug()).parts();
        let start_ptr = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int_ptr_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(start));
        let char_code =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_non_array_buffer_element::<
                Word32,
                _,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                string,
                &AccessBuilder::for_seq_one_byte_string_character(),
                start_ptr,
            );
        goto_2!(
            this,
            done,
            Self::string_from_single_char_code(this, char_code),
            *const TupleV<V<String>>,
            TupleV<V<String>>
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<_, TupleBool, ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), slow, SourceLocation::current_if_debug()).parts();
        goto_2!(this, done, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_by_pointer_string_substring_arguments(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &StringSubstringArguments { string, from: AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int_ptr_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(start)), to: AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int_ptr_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(end)) }), *const TupleV<V<String>>, TupleV<V<String>>);
        let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
            _,
            TupleBoolV<V<String>>,
            List1MachineLoweringReducer,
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
            !map.has_value() || MapRef::is_seq_one_byte_string_map(ArrowOperatorHelper::arrow(&mut map.arrow()))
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
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_lazy_frame_state_context::<
                StringFastLocaleCompare,
                _,
                Smi,
                { StringFastLocaleCompare::FUNCTION },
                { StringFastLocaleCompare::CAN_TRIGGER_LAZY_DEOPT },
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                OptionalV::from_v(frame_state),
                context,
                &StringFastLocaleCompareArguments { locale_compare_fn, left: receiver, right: compare_str, locales },
                lazy_deopt_on_throw,
            )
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
            goto_if_not_3!(this, ConditionWithHint::new(Self::is_seq_one_byte_string_map::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(this, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), value, SharedFlag::new(false))), BranchHint::None), bailout);
        };
        check_seq_1byte(receiver);
        check_seq_1byte(compare_str);
        // Pointer-eq receiver/arg -> 0. Done after the type guards so a
        // non-string receiver passed via .call falls through to the bailout
        // (which lets the builtin invoke the original localeCompare and surface
        // the right type_error).
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<_, *const TupleConstOrV<ConstOrV<Smi, TaggedSmi>>, TupleV<V<Smi>>, TupleConstOrV<ConstOrV<Smi, TaggedSmi>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(receiver), V::from_v(compare_str)), BranchHint::None), done, &TupleConstOrV::<ConstOrV<Smi, TaggedSmi>>::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::smi_constant_data_view_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), Smi::from_int(0))));
        let left = V::<String>::cast(receiver);
        let right = V::<String>::cast(compare_str);
        let left_length = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field::<
            Word32,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::from_v(left),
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
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::from_v(right),
            &AccessBuilder::for_string_length(),
        );
        // The prefix loop runs to min(left_length, right_length). It still has
        // value for unequal-length strings: when a byte in the common prefix
        // differs we return via L1 weights without a stub call.
        let min_length = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_select::<SelectLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>>>, _, _, _, _, _>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(right_length), ConstOrV::<Word32, u32>::from_v(left_length))), ConstOrV::<Word32, u32>::from_v(right_length), ConstOrV::<Word32, u32>::from_v(left_length));
        // Cap the inlined prefix to bound the cost of fast-path-then-bail (the
        // builtin restarts from index 0).
        goto_if_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::int32_less_than_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::new(Intl::INLINE_LOCALE_COMPARE_MAX_MIN_LENGTH as u32), ConstOrV::<Word32, u32>::from_v(min_length)), BranchHint::None), bailout);
        let mut min_length_ptr = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int_ptr_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(min_length));
        {
            rt::object!(ScopedVar<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>, i = ScopedVar::<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>::construct::<MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>, ConstOrV<Word64, usize>, WasmLoweringReducer<StringEscapeAnalysisReducer>, List1MachineLoweringReducer>(this, ConstOrV::<Word64, usize>::new(0)));
            {
                rt::local!(parts, TupleBoolLoopLabel);
                {
                    rt::temp!(t, function_2<__policy_func<unsafe fn(*const __policy_storage) -> V<Word32>>>);
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_while(
                        parts,
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        {
                            function_2::<__policy_func<unsafe fn(*const __policy_storage) -> V<Word32>>>::construct(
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
                if *run_loop_3259 {
                    let lc = Self::load_from_seq_one_byte_string::<
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        List1MachineLoweringReducer,
                    >(
                        this,
                        V::from_v(left),
                        Var::to_v::<WasmLoweringReducer<StringEscapeAnalysisReducer>>(
                            i as *const Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
                        ),
                    );
                    let rc = Self::load_from_seq_one_byte_string::<
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        List1MachineLoweringReducer,
                    >(
                        this,
                        V::from_v(right),
                        Var::to_v::<WasmLoweringReducer<StringEscapeAnalysisReducer>>(
                            i as *const Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
                        ),
                    );
                    // If bytes differ, lookup L1 weights.
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if_not::<_, *const TupleWord32ConstOrV, TupleVV<V<Word32>>, TupleWord32ConstOrV, List1MachineLoweringReducer, List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(lc), ConstOrV::<Word32, u32>::from_v(rc)), BranchHint::None), weight_compare, &TupleWord32ConstOrV::new(lc, rc));
                    // Bytes equal but >=128: contraction with the next char is possible,
                    // so bail. Sound because COLLATION_WEIGHTS_L1[i] == 0 for i >= 128
                    // (see static_assert in src/objects/intl-objects.cc).
                    goto_if_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint32_less_than_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::new(127), ConstOrV::<Word32, u32>::from_v(lc)), BranchHint::None), bailout);
                    Var::assign::<
                        _,
                        WasmLoweringReducer<StringEscapeAnalysisReducer>,
                        List1MachineLoweringReducer,
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        i as *mut Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
                        ConstOrV::<Word64, usize>::from_v(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_add(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                Var::to_const_or_v::<_, WasmLoweringReducer<StringEscapeAnalysisReducer>>(
                                    i as *const Var<Word64, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>,
                                ),
                                ConstOrV::new(1),
                            ),
                        ),
                    );
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_while_loop(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), loop_header_xx, loop_exit_xx);
                }
            }
        }
        // Equal prefix. Equal lengths -> 0; else bail so the builtin can check
        // ignorable trailing chars (combining marks etc).
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<_, *const TupleConstOrV<ConstOrV<Smi, TaggedSmi>>, TupleV<V<Smi>>, TupleConstOrV<ConstOrV<Smi, TaggedSmi>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(left_length), ConstOrV::<Word32, u32>::from_v(right_length)), BranchHint::None), done, &TupleConstOrV::<ConstOrV<Smi, TaggedSmi>>::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::smi_constant_data_view_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), Smi::from_int(0))));
        goto_3!(this, bailout);
        let (_, lc, rc) =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                _,
                TupleBoolWord32,
                List1MachineLoweringReducer,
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
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                ConstantOp,
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ExternalReference::intl_ascii_collation_weights_l1(),
            ),
        );
        let lw = V::<Word32>::from_op_index(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_optional_op_index::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), l1_base.base, OptionalOpIndex::from_op_index(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int_ptr_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(lc)).base), LoadOpKind::raw_aligned(), MemoryRepresentation::uint8(), 0, 0));
        goto_if_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(lw), ConstOrV::new(0)), BranchHint::None), bailout);
        let rw = V::<Word32>::from_op_index(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_optional_op_index::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), l1_base.base, OptionalOpIndex::from_op_index(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::change_int32_to_int_ptr_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(rc)).base), LoadOpKind::raw_aligned(), MemoryRepresentation::uint8(), 0, 0));
        goto_if_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(rw), ConstOrV::new(0)), BranchHint::None), bailout);
        // In case of L1 tie (e.g. 'a' vs 'A'): bail so the builtin breaks
        // the tie via L3.
        goto_if_2!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(lw), ConstOrV::<Word32, u32>::from_v(rw)), BranchHint::None), bailout);
        let sign = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_select::<SelectLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>>>, _, _, _, _, _>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::uint32_less_than_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(lw), ConstOrV::<Word32, u32>::from_v(rw))), ConstOrV::<Word32, u32>::new(u32::MAX), ConstOrV::new(1));
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
            _,
            *const TupleConstOrV<ConstOrV<Smi, TaggedSmi>>,
            TupleV<V<Smi>>,
            TupleConstOrV<ConstOrV<Smi, TaggedSmi>>,
            (),
            List1MachineLoweringReducer,
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            done,
            &TupleConstOrV::<ConstOrV<Smi, TaggedSmi>>::new(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tag_smi_js_generic_lowering_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(sign),
                ),
            ),
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<_, TupleBool, ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), bailout, SourceLocation::current_if_debug()).parts();
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
            _,
            *const TupleConstOrV<ConstOrV<Smi, TaggedSmi>>,
            TupleV<V<Smi>>,
            TupleConstOrV<ConstOrV<Smi, TaggedSmi>>,
            (),
            List1MachineLoweringReducer,
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            done,
            &TupleConstOrV::<ConstOrV<Smi, TaggedSmi>>::new(emit_bailout()),
        );
        let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
            _,
            TupleBoolV<V<Smi>>,
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
        )
        .parts()
        .1;
        result
    }
}
