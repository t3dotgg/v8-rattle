// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/growable-stacks-reducer.h

use crate::builtin_definitions::builtin;
use crate::lib::initializer_list::initializer_list;
use crate::opaque::{CanThrowTag, LazyDeoptOnThrowTag};
use crate::src::base::flags::Flags;
use crate::src::base::logging::v8_fatal;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{BranchHint, SYSTEM_POINTER_SIZE, StubCallMode};
use crate::src::compiler::globals::StackCheckKind;
use crate::src::compiler::js_operator::JSWasmCallParameters;
use crate::src::compiler::linkage::{CallDescriptor, CallDescriptorFlag, Linkage};
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, AssemblerOpInterface,
    ConditionWithHint, Construct, ControlFlowHelperIfState, Destroy, EmitProjectionReducer,
    GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer, ReducerBase,
};
use crate::src::compiler::turboshaft::duplication_optimization_reducer::DuplicationOptimizationReducerDeadCodeEliminationReducer;
use crate::src::compiler::turboshaft::index::{
    Any, ConstOrVWord32, None_, OpIndex, UntaggedUnion, UntaggedUnionWord64, V, WordWithBits,
};
use crate::src::compiler::turboshaft::load_store_simplification_reducer::LoadStoreSimplificationReducer;
use crate::src::compiler::turboshaft::operations::{JSStackCheckOpKind, LoadOpKind, OpEffects, TSCallDescriptor};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::representations::MemoryRepresentation;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducerDeadCodeEliminationReducer;
use crate::src::compiler::wasm_compiler_definitions::{WasmCallKind, get_wasm_call_descriptor};
use crate::src::copies::base::logging::cmp_eq_impl_js_stack_check_op_kind;
use crate::src::execution::isolate_data_fields::IsolateFieldId;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::gen_::intl_wasm::interface_descriptors::WasmGrowableStackGuardDescriptor;
use crate::src::wasm::value_type::ValueType;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowableStacksReducer {
    pub base: LoadStoreSimplificationReducer<DuplicationOptimizationReducerDeadCodeEliminationReducer>,
    pub skip_reducer: bool,
    pub call_descriptor: *mut CallDescriptor,
}

impl GrowableStacksReducer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LoadStoreSimplificationReducer::<DuplicationOptimizationReducerDeadCodeEliminationReducer>::destroy(
            this as *mut LoadStoreSimplificationReducer<DuplicationOptimizationReducerDeadCodeEliminationReducer>,
        );
    }

    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>())
            as *mut AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoadStoreSimplificationReducer::<DuplicationOptimizationReducerDeadCodeEliminationReducer>::construct::<
            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
            (),
            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
        >(this as *mut LoadStoreSimplificationReducer<DuplicationOptimizationReducerDeadCodeEliminationReducer>);
        (*this).skip_reducer = false;
        (*this).call_descriptor = std::ptr::null_mut::<CallDescriptor>();
        if PipelineData::wasm_module_sig(AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer::data(Self::asm(
            this,
        )))
        .is_null()
            || !(*V8_FLAGS.p()).wasm_growable_stacks.to_bool()
        {
            // We are not compiling a wasm function if there is no signature.
            (*this).skip_reducer = true;
            return;
        }
        (*this).call_descriptor = get_wasm_call_descriptor::<ValueType>(
            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer::graph_zone(Self::asm(this)),
            PipelineData::wasm_module_sig(AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer::data(
                Self::asm(this),
            )),
            WasmCallKind::WasmFunction,
            false,
        );
    }

    #[inline]
    pub unsafe fn reduce_wasm_stack_check(this: *mut Self, kind: JSStackCheckOpKind) -> V<None_> {
        let _cmp = cmp_eq_impl_js_stack_check_op_kind(kind, JSStackCheckOpKind::FunctionEntry);
        rt::check!(_cmp, v8_fatal, c"kind == WasmStackCheckOp::Kind::kFunctionEntry");
        if (*this).skip_reducer {
            return V::from_op_index(
                UniformReducerAdapter::<ValueNumberingReducerDeadCodeEliminationReducer>::reduce_wasm_stack_check::<
                    EmitProjectionReducer<ValueNumberingReducerDeadCodeEliminationReducer>,
                    AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
                    GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer,
                    ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                    ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                    (),
                    (),
                    (),
                >(
                    this as *mut UniformReducerAdapter<ValueNumberingReducerDeadCodeEliminationReducer>, kind
                ),
            );
        }
        // Loads of the stack limit should not be load-eliminated as it can be
        // modified by another thread.
        let limit = V::<WordWithBits<64>>::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>::load(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>::isolate_field_dead_code_elimination_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>, IsolateFieldId::JsLimit), LoadOpKind::not_load_eliminable(&mut LoadOpKind::raw_aligned()), MemoryRepresentation::uint_ptr(), 0));
        {
            let mut state = rt::room!(
                ControlFlowHelperIfState<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>
            );
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>::control_flow_helper_end_if(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>, &raw mut state);
                } else if iteration == 0 && {
                    bound = AssemblerOpInterface::<
                        ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                    >::control_flow_helper_bind_if_not(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                            >,
                        ConditionWithHint::new(
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                            >::stack_pointer_greater_than(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                                    >,
                                limit,
                                StackCheckKind::Wasm,
                            ),
                            BranchHint::True,
                        ),
                        &raw mut state,
                    ) as i32;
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
                        StrongAlias::<CanThrowTag, bool>::from_move(true),
                        StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
                        AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer::graph_zone(Self::asm(this)),
                        std::ptr::null::<JSWasmCallParameters>(),
                    );
                    let builtin = AssemblerOpInterface::<
                        ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                    >::relocatable_wasm_builtin_call_target_assembler(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                            >,
                        builtin::WasmGrowableStackGuard,
                    );
                    let stack_param_and_return_slots_size = AssemblerOpInterface::<
                        ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                    >::int_ptr_constant_dead_code_elimination_reducer(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                            >,
                        CallDescriptor::parameter_slot_count((*this).call_descriptor)
                            .wrapping_add(CallDescriptor::return_slot_count((*this).call_descriptor))
                            .wrapping_mul(SYSTEM_POINTER_SIZE as usize) as isize,
                    );
                    let gap = AssemblerOpInterface::<
                        ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                    >::change_int32_to_int_ptr_assembler(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                            >,
                        ConstOrVWord32::from_v(AssemblerOpInterface::<
                            ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                        >::untag_smi_graph_visitor(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                                >,
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                            >::stack_check_offset(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                                    >,
                            ),
                        )),
                    );
                    let parameter_slots_size = AssemblerOpInterface::<
                        ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                    >::int_ptr_constant_dead_code_elimination_reducer(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                            >,
                        CallDescriptor::parameter_slot_count((*this).call_descriptor)
                            .wrapping_mul(SYSTEM_POINTER_SIZE as usize) as isize,
                    );
                    AssemblerOpInterface::<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>::call::<UntaggedUnion<Any, None_>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>, V::<UntaggedUnionWord64>::from_v_word64_word_with_bits(builtin), initializer_list::<OpIndex> { __begin: &[stack_param_and_return_slots_size.base, gap.base, parameter_slots_size.base] as *const [OpIndex; 3] as *const OpIndex, __size: 3 }, ts_stub_call_descriptor, OpEffects::new().can_call_anything());
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>::control_flow_helper_finish_if_block(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        V::invalid()
    }
}

impl Destroy for GrowableStacksReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { GrowableStacksReducer::destroy(this) }
}

impl Construct<(), (), (), (), (), ()> for GrowableStacksReducer {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { GrowableStacksReducer::construct(this) }
}
