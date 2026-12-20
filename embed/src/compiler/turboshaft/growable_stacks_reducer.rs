// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/growable-stacks-reducer.h
// What libv8.so has in another form than src/compiler/turboshaft/growable_stacks_reducer.rs, or alone.

use super::*;

impl GrowableStacksReducer {
    #[inline]
    pub unsafe fn reduce_wasm_stack_check(this: *mut Self, kind: JSStackCheckOpKind) -> V<None_> {
        let _cmp = cmp_eq_impl_js_stack_check_op_kind(kind, JSStackCheckOpKind::FunctionEntry);
        rt::check!(_cmp, v8_fatal, c"kind == WasmStackCheckOp::Kind::kFunctionEntry");
        if (*this).skip_reducer {
            return V::from_op_index(UniformReducerAdapter::<
                ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
            >::reduce_wasm_stack_check::<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
                >,
                AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
                GraphEmitter<
                    StackBottom<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor>,
                >,
                ReducerBase<
                    GraphEmitter<
                        StackBottom<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor>,
                    >,
                >,
                ReducerBase<
                    GraphEmitter<
                        StackBottom<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor>,
                    >,
                >,
                GraphEmitter<
                    StackBottom<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor>,
                >,
                (),
                (),
            >(
                this as *mut UniformReducerAdapter<
                    ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
                >,
                kind,
            ));
        }
        // Loads of the stack limit should not be load-eliminated as it can be
        // modified by another thread.
        let limit = V::<Word64>::from_op_index(
            AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::load(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::isolate_field::<(), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    IsolateFieldId::JsLimit,
                ),
                LoadOpKind::not_load_eliminable(&mut LoadOpKind::raw_aligned()),
                MemoryRepresentation::uint_ptr(),
                0,
            ),
        );
        {
            let mut state = rt::room!(ControlFlowHelperIfStateDeadCodeEliminationReducer);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::control_flow_helper_bind_if_not(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::stack_pointer_greater_than::<Self>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), limit, StackCheckKind::Wasm), BranchHint::True), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    let stack_parameter_count: i32 = 0;
                    let stub_call_descriptor = Linkage::get_stub_call_descriptor(
                        AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer::graph_zone(Self::asm(this)),
                        &WasmGrowableStackGuardDescriptor::new().base.base,
                        stack_parameter_count,
                        <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
                        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                        StubCallMode::CallWasmRuntimeStub,
                    ) as *const CallDescriptor;
                    let ts_stub_call_descriptor = TSCallDescriptor::create(
                        stub_call_descriptor,
                        CanThrow::new(true),
                        LazyDeoptOnThrow::new(false),
                        AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer::graph_zone(Self::asm(this)),
                        std::ptr::null::<JSWasmCallParameters>(),
                    );
                    let builtin = AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::relocatable_wasm_builtin_call_target_2::<Self>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), builtin::WasmGrowableStackGuard);
                    let stack_param_and_return_slots_size =
                        AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::int_ptr_constant(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            CallDescriptor::parameter_slot_count((*this).call_descriptor)
                                .wrapping_add(CallDescriptor::return_slot_count((*this).call_descriptor))
                                .wrapping_mul(SYSTEM_POINTER_SIZE as usize) as isize,
                        );
                    let gap = AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::change_int32_to_int_ptr(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::untag_smi_smi_2::<(), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::stack_check_offset::<Self>(rt::base_after::<AssemblerData, _, _>(Self::asm(this))))));
                    let parameter_slots_size =
                        AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::int_ptr_constant(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            CallDescriptor::parameter_slot_count((*this).call_descriptor)
                                .wrapping_mul(SYSTEM_POINTER_SIZE as usize) as isize,
                        );
                    AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::call::<AnyOrNone>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<CallTarget>::from_v::<Word64>(builtin),
                        initializer_list::of(&[
                            stack_param_and_return_slots_size.base,
                            gap.base,
                            parameter_slots_size.base,
                        ]),
                        ts_stub_call_descriptor,
                        OpEffects::new().can_call_anything(),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        V::invalid()
    }
}
