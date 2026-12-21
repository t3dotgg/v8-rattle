// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/growable-stacks-reducer.h

use crate::builtin_definitions::builtin;
use crate::lib::initializer_list::initializer_list;
use crate::src::base::flags::Flags;
use crate::src::base::logging::v8_fatal;
use crate::src::base::strong_alias::{CanThrow, LazyDeoptOnThrow};
use crate::src::common::globals::{BranchHint, SYSTEM_POINTER_SIZE, StubCallMode};
use crate::src::compiler::globals::StackCheckKind;
use crate::src::compiler::linkage::{CallDescriptor, CallDescriptorFlag, Linkage};
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
    AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer, ConditionWithHint,
    ControlFlowHelperIfStateDeadCodeEliminationReducer,
};
use crate::src::compiler::turboshaft::index::{ConstOrV, None_, V, Word64};
use crate::src::compiler::turboshaft::load_store_simplification_reducer::LoadStoreSimplificationReducerDeadCodeEliminationReducer;
use crate::src::compiler::turboshaft::operations::{JSStackCheckOpKind, LoadOpKind, OpEffects, TSCallDescriptor};
use crate::src::compiler::turboshaft::representations::MemoryRepresentation;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::wasm_compiler_definitions::{WasmCallKind, get_wasm_call_descriptor};
use crate::src::execution::isolate_data_fields::IsolateFieldId;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::gen_::intl_wasm::interface_descriptors::WasmGrowableStackGuardDescriptor;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowableStacksReducer {
    pub base: LoadStoreSimplificationReducerDeadCodeEliminationReducer,
    pub skip_reducer: bool,
    pub call_descriptor: Ptr<CallDescriptor>,
}

rt::derives!(GrowableStacksReducer, base: LoadStoreSimplificationReducerDeadCodeEliminationReducer);

impl GrowableStacksReducer {
    #[inline]
    pub unsafe fn destroy(&self) { LoadStoreSimplificationReducerDeadCodeEliminationReducer::destroy(self); }

    #[inline]
    pub unsafe fn asm(&self) -> Ptr<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer> {
        self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast()
    }

    #[inline]
    pub unsafe fn construct(&self) {
        LoadStoreSimplificationReducerDeadCodeEliminationReducer::construct(self);
        self.m().skip_reducer = false;
        self.m().call_descriptor = Ptr::null();
        if self.asm().data().wasm_module_sig().is_null() || !V8_FLAGS.wasm_growable_stacks.to_value() {
            // We are not compiling a wasm function if there is no signature.
            self.m().skip_reducer = true;
            return;
        }
        self.m().call_descriptor = get_wasm_call_descriptor(
            self.asm().graph_zone(),
            self.asm().data().wasm_module_sig(),
            WasmCallKind::WasmFunction,
            false,
        );
    }

    #[inline]
    pub unsafe fn reduce_wasm_stack_check(&self, kind: JSStackCheckOpKind) -> V<None_> {
        let _cmp = matches!(kind, JSStackCheckOpKind::FunctionEntry);
        rt::check!(_cmp, v8_fatal, c"kind == WasmStackCheckOp::Kind::kFunctionEntry");
        if self.skip_reducer {
            return V::from_op_index(UniformReducerAdapter::<
                ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
            >::reduce_wasm_stack_check(self, kind));
        }
        // Loads of the stack limit should not be load-eliminated as it can be
        // modified by another thread.
        let limit = V::<Word64>::from_op_index(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
            )
            .load(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                )
                .isolate_field(IsolateFieldId::JsLimit),
                Ptr::to(&mut LoadOpKind::raw_aligned()).not_load_eliminable(),
                MemoryRepresentation::uint_ptr(),
                0,
            ),
        );
        {
            let mut state = rt::room!(ControlFlowHelperIfStateDeadCodeEliminationReducer);
            if rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
            )
            .control_flow_helper_bind_if_not(
                ConditionWithHint::new(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                    )
                    .stack_pointer_greater_than(limit, StackCheckKind::Wasm),
                    BranchHint::True,
                ),
                state.p(),
            ) {
                let stack_parameter_count: i32 = 0;
                let stub_call_descriptor = Linkage::get_stub_call_descriptor(
                    self.asm().graph_zone(),
                    Ptr::to(&mut WasmGrowableStackGuardDescriptor::new().base.base),
                    stack_parameter_count,
                    <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
                    <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                    StubCallMode::CallWasmRuntimeStub,
                );
                let ts_stub_call_descriptor = TSCallDescriptor::create(
                    stub_call_descriptor,
                    CanThrow::new(true),
                    LazyDeoptOnThrow::new(false),
                    self.asm().graph_zone(),
                    Ptr::null(),
                );
                let builtin = rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                )
                .relocatable_wasm_builtin_call_target(builtin::WasmGrowableStackGuard);
                let stack_param_and_return_slots_size = rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                )
                .int_ptr_constant(
                    self.call_descriptor
                        .parameter_slot_count()
                        .wrapping_add(self.call_descriptor.return_slot_count())
                        .wrapping_mul(SYSTEM_POINTER_SIZE as usize) as isize,
                );
                let gap = rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                )
                .change_int32_to_int_ptr(ConstOrV::from_v(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                    )
                    .untag_smi(
                        rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                        )
                        .stack_check_offset(),
                    ),
                ));
                let parameter_slots_size = rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                )
                .int_ptr_constant(
                    self.call_descriptor.parameter_slot_count().wrapping_mul(SYSTEM_POINTER_SIZE as usize) as isize,
                );
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                )
                .call(
                    V::from_v_word64_word_with_bits(builtin),
                    initializer_list::of(&[
                        stack_param_and_return_slots_size.base,
                        gap.base,
                        parameter_slots_size.base,
                    ]),
                    ts_stub_call_descriptor,
                    OpEffects::new().can_call_anything(),
                );
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                )
                .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
            )
            .control_flow_helper_end_if(state.p());
        }
        V::invalid()
    }
}
