// Copyright 2023 the V8 project authors. All rights reserved.
// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/turboshaft-graph-interface-inl.h, src/wasm/turboshaft-graph-interface.cc, src/wasm/turboshaft-graph-interface.h
// What libv8.so has in another form than src/wasm/turboshaft_graph_interface.rs, or alone.

use super::*;
use crate::lib::functional::{__policy_func, __policy_storage};
use crate::src::base::logging::unreachable;

impl TurboshaftGraphBuildingInterface {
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
            if AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if_not(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                ConditionWithHint::new(
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_equal_select_lowering_reducer(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        ConstOrV::<Word32, u32>::from_v((*length).get::<Word32>()),
                        ConstOrV::<Word32, u32>::new(0),
                    ),
                    BranchHint::None,
                ),
                &raw mut state,
            ) {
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
                    if AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::uint32_less_than_variable_reducer(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Word32, u32>::new(array_copy_max_loop_length as u32), ConstOrV::<Word32, u32>::from_v((*length).get::<Word32>())), BranchHint::None), &raw mut state) {
                        {
                            // Builtin
                            let mut arg_types: [MachineType; 5] = [MachineType::TaggedPointer(), MachineType::Uint32(), MachineType::TaggedPointer(), MachineType::Uint32(), MachineType::Uint32()];
                            let sig = MachineSignature::new(0, 5, &raw mut arg_types as *const MachineType);
                            WasmGraphBuilderBase::call_c_initializer_list::<List1ReducerBase>(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>, &raw const sig, ExternalReference::wasm_array_copy(), initializer_list::of(&[dst_array.base, (*dst_index).op.base, src_array.base, (*src_index).op.base, (*length).op.base]));
                        }
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                    }
                    if AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_else(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        &raw mut state,
                    ) {
                        let src_end_index = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_sub(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_add_select_lowering_reducer(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Word32, u32>::from_v((*src_index).get::<Word32>()), ConstOrV::<Word32, u32>::from_v((*length).get::<Word32>()))), ConstOrV::new(1));
                        {
                            let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer);
                            if AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::uint32_less_than_variable_reducer(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Word32, u32>::from_v((*src_index).get::<Word32>()), ConstOrV::<Word32, u32>::from_v((*dst_index).get::<Word32>())), BranchHint::None), &raw mut state) {
                                {
                                    // Reverse
                                    let dst_end_index = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_sub(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_add_select_lowering_reducer(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Word32, u32>::from_v((*dst_index).get::<Word32>()), ConstOrV::<Word32, u32>::from_v((*length).get::<Word32>()))), ConstOrV::new(1));
                                    rt::object!(ScopedVar<Word32, AssemblerDataViewLoweringReducerVariableReducer>, src_index_loop = ScopedVar::<Word32, AssemblerDataViewLoweringReducerVariableReducer>::construct_const_or_v::<Self, u32, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>, List1ReducerBase>(this, ConstOrV::<Word32, u32>::from_v(src_end_index)));
                                    rt::object!(ScopedVar<Word32, AssemblerDataViewLoweringReducerVariableReducer>, dst_index_loop = ScopedVar::<Word32, AssemblerDataViewLoweringReducerVariableReducer>::construct_const_or_v::<Self, u32, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>, List1ReducerBase>(this, ConstOrV::<Word32, u32>::from_v(dst_end_index)));
                                    {
                                        rt::local!(parts, TupleBoolLoopLabel);
                                        {
                                            rt::temp!(t, function_2<__policy_func<unsafe fn(*const __policy_storage) -> V<Word32>>>);
                                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_while(parts, rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), {
                                                function_2::<__policy_func<unsafe fn(*const __policy_storage) -> V<Word32>>>::construct(t.p(), TurboshaftGraphBuildingInterfaceArrayCopyClosure { this_: this });
                                                t.live()
                                            });
                                        }
                                        let _parts = rt::guard(parts);
                                        let run_loop_5818 = &raw mut (*parts).__base.base___tuple_leaf.__value;
                                        let loop_header_xx = &raw mut (*parts).__base.base___tuple_leaf_.__value;
                                        let loop_exit_xx = &raw mut (*parts).__base.base___tuple_leaf__.__value;
                                        if *run_loop_5818 {
                                            let value = AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::array_get::<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer, (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), src_array, Var::to_v::<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>(src_index_loop as *const Var<Word32, AssemblerDataViewLoweringReducerVariableReducer>), (*src_imm).array_type, true, optional::<u8>::new_2(), (*src).base.type_.base.is_shared());
                                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::array_set::<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer, (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), dst_array, Var::to_v::<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>(dst_index_loop as *const Var<Word32, AssemblerDataViewLoweringReducerVariableReducer>), value, element_type, (*dst).base.type_.base.is_shared(), optional::<u8>::new_2(), array_index_immediate_to_write_barrier(src_imm), ArraySetOpKind::Assign);
                                            {
                                                let mut state = rt::room!(ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer);
                                                if AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if_not(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::uint32_less_than_variable_reducer(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Word32, u32>::from_v((*src_index).get::<Word32>()), Var::to_const_or_v::<u32, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>(src_index_loop as *const Var<Word32, AssemblerDataViewLoweringReducerVariableReducer>)), BranchHint::None), &raw mut state) {
                                                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_goto::<_, tuple_0, tuple_0, tuple_0, (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), loop_exit_xx, rt::zeroed!(tuple_0));
                                                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                                                }
                                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                                            }
                                            Var::assign::<_, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>, List1ReducerBase, (), (), (), (), ()>(src_index_loop as *mut Var<Word32, AssemblerDataViewLoweringReducerVariableReducer>, ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_sub(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), Var::to_const_or_v::<_, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>(src_index_loop as *const Var<Word32, AssemblerDataViewLoweringReducerVariableReducer>), ConstOrV::new(1))));
                                            Var::assign::<_, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>, List1ReducerBase, (), (), (), (), ()>(dst_index_loop as *mut Var<Word32, AssemblerDataViewLoweringReducerVariableReducer>, ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_sub(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), Var::to_const_or_v::<_, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>(dst_index_loop as *const Var<Word32, AssemblerDataViewLoweringReducerVariableReducer>), ConstOrV::new(1))));
                                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_while_loop(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), loop_header_xx, loop_exit_xx);
                                        }
                                    }
                                }
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                            }
                            if AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_else(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                &raw mut state,
                            ) {
                                {
                                    rt::object!(ScopedVar<Word32, AssemblerDataViewLoweringReducerVariableReducer>, src_index_loop = ScopedVar::<Word32, AssemblerDataViewLoweringReducerVariableReducer>::construct_const_or_v::<Self, u32, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>, List1ReducerBase>(this, ConstOrV::<Word32, u32>::from_v((*src_index).get::<Word32>())));
                                    rt::object!(ScopedVar<Word32, AssemblerDataViewLoweringReducerVariableReducer>, dst_index_loop = ScopedVar::<Word32, AssemblerDataViewLoweringReducerVariableReducer>::construct_const_or_v::<Self, u32, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>, List1ReducerBase>(this, ConstOrV::<Word32, u32>::from_v((*dst_index).get::<Word32>())));
                                    {
                                        rt::local!(parts, TupleBoolLoopLabel);
                                        {
                                            rt::temp!(
                                                t,
                                                function_2<
                                                    __policy_func<unsafe fn(*const __policy_storage) -> V<Word32>>,
                                                >
                                            );
                                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_while(parts, rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), {
                                                function_2::<__policy_func<unsafe fn(*const __policy_storage) -> V<Word32>>>::construct(t.p(), TurboshaftGraphBuildingInterfaceArrayCopyClosure_2 { this_: this });
                                                t.live()
                                            });
                                        }
                                        let _parts = rt::guard(parts);
                                        let run_loop_5837 = &raw mut (*parts).__base.base___tuple_leaf.__value;
                                        let loop_header_xx = &raw mut (*parts).__base.base___tuple_leaf_.__value;
                                        let loop_exit_xx = &raw mut (*parts).__base.base___tuple_leaf__.__value;
                                        if *run_loop_5837 {
                                            let value =
                                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::array_get::<
                                                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                                                    (),
                                                    (),
                                                    (),
                                                    (),
                                                >(
                                                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                                                        this as *mut WasmGraphBuilderBase<
                                                            AssemblerDataViewLoweringReducerVariableReducer,
                                                        >,
                                                    )),
                                                    src_array,
                                                    Var::to_v::<
                                                        EmitProjectionReducer<
                                                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                                                        >,
                                                    >(
                                                        src_index_loop
                                                            as *const Var<
                                                                Word32,
                                                                AssemblerDataViewLoweringReducerVariableReducer,
                                                            >,
                                                    ),
                                                    (*src_imm).array_type,
                                                    true,
                                                    optional::<u8>::new_2(),
                                                    (*src).base.type_.base.is_shared(),
                                                );
                                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::array_set::<
                                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                                                (),
                                                (),
                                                (),
                                                (),
                                            >(
                                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                                                    this as *mut WasmGraphBuilderBase<
                                                        AssemblerDataViewLoweringReducerVariableReducer,
                                                    >,
                                                )),
                                                dst_array,
                                                Var::to_v::<
                                                    EmitProjectionReducer<
                                                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                                                    >,
                                                >(
                                                    dst_index_loop
                                                        as *const Var<
                                                            Word32,
                                                            AssemblerDataViewLoweringReducerVariableReducer,
                                                        >,
                                                ),
                                                value,
                                                element_type,
                                                (*dst).base.type_.base.is_shared(),
                                                optional::<u8>::new_2(),
                                                array_index_immediate_to_write_barrier(src_imm),
                                                ArraySetOpKind::Assign,
                                            );
                                            {
                                                let mut state = rt::room!(
                                                    ControlFlowHelperIfStateDataViewLoweringReducerVariableReducer
                                                );
                                                if AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if_not(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::uint32_less_than_variable_reducer(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), Var::to_const_or_v::<u32, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>(src_index_loop as *const Var<Word32, AssemblerDataViewLoweringReducerVariableReducer>), ConstOrV::<Word32, u32>::from_v(src_end_index)), BranchHint::None), &raw mut state) {
                                                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_goto::<_, tuple_0, tuple_0, tuple_0, (), (), ()>(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), loop_exit_xx, rt::zeroed!(tuple_0));
                                                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                                                }
                                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                                            }
                                            Var::assign::<_, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>, List1ReducerBase, (), (), (), (), ()>(src_index_loop as *mut Var<Word32, AssemblerDataViewLoweringReducerVariableReducer>, ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_add_select_lowering_reducer(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), Var::to_const_or_v::<_, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>(src_index_loop as *const Var<Word32, AssemblerDataViewLoweringReducerVariableReducer>), ConstOrV::new(1))));
                                            Var::assign::<_, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>, List1ReducerBase, (), (), (), (), ()>(dst_index_loop as *mut Var<Word32, AssemblerDataViewLoweringReducerVariableReducer>, ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_add_select_lowering_reducer(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), Var::to_const_or_v::<_, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>(dst_index_loop as *const Var<Word32, AssemblerDataViewLoweringReducerVariableReducer>), ConstOrV::new(1))));
                                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_while_loop(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), loop_header_xx, loop_exit_xx);
                                        }
                                    }
                                }
                                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                            }
                            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(
                                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                                )),
                                &raw mut state,
                            );
                        }
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            &raw mut state,
                        );
                    }
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                        )),
                        &raw mut state,
                    );
                }
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    &raw mut state,
                );
            }
            AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(
                rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                )),
                &raw mut state,
            );
        }
    }
}

impl TurboshaftGraphBuildingInterface {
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
                if AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind_if_not(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::uint32_less_than_variable_reducer(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), ConstOrV::<Word32, u32>::from_op_index(length), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_constant_data_view_lowering_reducer(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), array_new_minimum_size_for_mem_set))), BranchHint::None), &raw mut state) {
                    {
                        let stack_slot = Self::store_in_stack_slot(this, value.base, element_type).base;
                        let mut arg_types: [MachineType; 6] = [MachineType::TaggedPointer(), MachineType::Uint32(), MachineType::Uint32(), MachineType::Uint32(), MachineType::Uint32(), MachineType::Pointer()];
                        let sig = MachineSignature::new(0, 6, &raw mut arg_types as *const MachineType);
                        let write_barrier_bool: i32 = if matches!(write_barrier, WriteBarrierKind::FullWriteBarrier) { 1 } else { 0 };
                        WasmGraphBuilderBase::call_c_initializer_list::<List1ReducerBase>(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>, &raw const sig, ExternalReference::wasm_array_fill(), initializer_list::of(&[array.base, index.base, length, AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_constant_i32_variable_reducer(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), write_barrier_bool).base, AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_constant_data_view_lowering_reducer(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), element_type.base.raw_bit_field()).base, stack_slot]));
                        goto!(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>, done);
                    }
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>)), &raw mut state);
                }
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_if(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    &raw mut state,
                );
            }
        }
        rt::object!(ScopedVar<Word32, AssemblerDataViewLoweringReducerVariableReducer>, current_index = ScopedVar::<Word32, AssemblerDataViewLoweringReducerVariableReducer>::construct_const_or_v::<Self, u32, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>, List1ReducerBase>(this, ConstOrV::<Word32, u32>::from_v(index)));
        {
            rt::local!(parts, TupleBoolLoopLabel);
            {
                rt::temp!(t, function_2<__policy_func<unsafe fn(*const __policy_storage) -> V<Word32>>>);
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_while(
                    parts,
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    {
                        function_2::<__policy_func<unsafe fn(*const __policy_storage) -> V<Word32>>>::construct(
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
            if *run_loop_9279 {
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::array_set::<
                    AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    V::from_v(array),
                    Var::to_v::<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>(
                        current_index as *const Var<Word32, AssemblerDataViewLoweringReducerVariableReducer>,
                    ),
                    value,
                    (*type_).element_type(),
                    (*type_).base.is_shared(),
                    optional::<u8>::new_2(),
                    write_barrier,
                    kind,
                );
                Var::assign::<
                    _,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                    List1ReducerBase,
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    current_index as *mut Var<Word32, AssemblerDataViewLoweringReducerVariableReducer>,
                    ConstOrV::<Word32, u32>::from_v(
                        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::word32_add_select_lowering_reducer(
                            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                            )),
                            Var::to_const_or_v::<
                                _,
                                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
                            >(
                                current_index as *const Var<Word32, AssemblerDataViewLoweringReducerVariableReducer>
                            ),
                            ConstOrV::new(1),
                        ),
                    ),
                );
                AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_end_while_loop(
                    rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
                    )),
                    loop_header_xx,
                    loop_exit_xx,
                );
            }
        }
        goto!(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>, done);
        AssemblerOpInterfaceDataViewLoweringReducerVariableReducer::control_flow_helper_bind::<_, TupleBool, ()>(
            rt::base_after::<AssemblerData, _, _>(WasmGraphBuilderBase::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerVariableReducer>,
            )),
            done,
            SourceLocation::current_if_debug(),
        )
        .parts();
    }
}
