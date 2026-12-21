// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/js-intrinsic-lowering.cc, src/compiler/js-intrinsic-lowering.h

use std::ptr;
use crate::builtin_definitions::builtin;
use crate::src::base::flags::Flags;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::callable::Callable;
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::common::globals::{BranchHint, ConvertReceiverMode, SpeculationMode, StubCallMode};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::common_operator::{BranchSemantics, CommonOperatorBuilder, FrameState};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::CallFeedbackRelation;
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, Reducer, Reduction};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::js_operator::{
    CallFrequency, JSCallOrConstructNode, JSOperatorBuilder, call_runtime_parameters_of,
};
use crate::src::compiler::linkage::{CallDescriptorFlag, Linkage};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_matchers::HeapObjectMatcher;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::simplified_operator::SimplifiedOperatorBuilder;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::Handle_2;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::runtime::runtime::{FunctionId, IntrinsicType, Runtime};
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

/// Lowers certain JS-level runtime calls.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSIntrinsicLowering {
    pub base: AdvancedReducer,
    pub jsgraph: Ptr<JSGraph>,
    pub broker: Ptr<JSHeapBroker>,
}

rt::derives!(JSIntrinsicLowering, base: AdvancedReducer);

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FrameStateFlag {
    NeedsFrameState,
    DoesNotNeedFrameState,
}

impl JSIntrinsicLowering {
    #[inline]
    pub unsafe fn destroy(&self) { AdvancedReducer::destroy(self); }

    #[inline]
    pub unsafe fn reducer_name(&self) -> Ptr<i8> { c"JSIntrinsicLowering".p() }

    #[inline]
    pub unsafe fn jsgraph(&self) -> Ptr<JSGraph> { self.jsgraph }

    #[inline]
    pub unsafe fn broker(&self) -> Ptr<JSHeapBroker> { self.broker }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSIntrinsicLoweringVtable {
    pub destroy: unsafe fn(*mut JSIntrinsicLowering),
    pub delete: unsafe fn(*mut JSIntrinsicLowering),
    pub reducer_name: unsafe fn(*const JSIntrinsicLowering) -> *const i8,
    pub finalize: unsafe fn(*mut JSIntrinsicLowering),
    pub reduce: unsafe fn(*mut JSIntrinsicLowering, *mut Node) -> Reduction,
}

pub static JS_INTRINSIC_LOWERING_VTABLE: rt::Const<(rt::VTable<JSIntrinsicLoweringVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: JSIntrinsicLoweringVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            reducer_name: |p0| unsafe { (*p0).reducer_name().raw() as *const i8 },
            finalize: |p0| unsafe { Ptr::new(p0 as *mut Reducer).finalize() },
            reduce: |p0, p1| unsafe { (*p0).reduce(Ptr::new(p1)) },
        },
    },));

impl JSIntrinsicLowering {
    pub unsafe fn construct(
        &self,
        editor: Ptr<AdvancedReducerEditor>,
        jsgraph: Ptr<JSGraph>,
        broker: Ptr<JSHeapBroker>,
    ) {
        *self.p().cast::<AdvancedReducer>().m() = AdvancedReducer::new(editor);
        self.m().vptr = Ptr::new(rt::table!(JS_INTRINSIC_LOWERING_VTABLE));
        self.m().jsgraph = jsgraph;
        self.m().broker = broker;
    }

    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Reduction {
        if !matches!(node.opcode(), IrOpcodeValue::JSCallRuntime) {
            return Reducer::no_change();
        }
        let f = Runtime::function_for_id(call_runtime_parameters_of(node.op()).id());
        match f.function_id {
            FunctionId::IsBeingInterpreted => return self.reduce_is_being_interpreted(node),
            FunctionId::MajorGCForCompilerTesting => return self.reduce_major_gc_for_compiler_testing(node),
            FunctionId::TurbofanStaticAssert => return self.reduce_turbofan_static_assert(node),
            FunctionId::VerifyType => return self.reduce_verify_type(node),
            FunctionId::CheckTurboshaftTypeOf => return self.reduce_check_turboshaft_type_of(node),
            _ => {}
        }
        if !matches!(f.intrinsic_type, IntrinsicType::INLINE) {
            return Reducer::no_change();
        }
        match f.function_id {
            FunctionId::InlineCopyDataProperties => return self.reduce_copy_data_properties(node),
            FunctionId::InlineCopyDataPropertiesWithExcludedPropertiesOnStack => {
                return self.reduce_copy_data_properties_with_excluded_properties_on_stack(node);
            }
            FunctionId::InlineCreateIterResultObject => return self.reduce_create_iter_result_object(node),
            FunctionId::InlineGeneratorYieldResult => return self.reduce_generator_yield_result(node),
            FunctionId::InlineDeoptimizeNow => return self.reduce_deoptimize_now(node),
            FunctionId::InlineGeneratorClose => return self.reduce_generator_close(node),
            FunctionId::InlineCreateJSGeneratorObject => return self.reduce_create_js_generator_object(node),
            FunctionId::InlineAsyncFunctionAwait => return self.reduce_async_function_await(node),
            FunctionId::InlineAsyncFunctionEnter => return self.reduce_async_function_enter(node),
            FunctionId::InlineAsyncFunctionReject => return self.reduce_async_function_reject(node),
            FunctionId::InlineAsyncFunctionResolve => return self.reduce_async_function_resolve(node),
            FunctionId::InlineAsyncGeneratorAwait => return self.reduce_async_generator_await(node),
            FunctionId::InlineAsyncGeneratorReject => return self.reduce_async_generator_reject(node),
            FunctionId::InlineAsyncGeneratorResolve => return self.reduce_async_generator_resolve(node),
            FunctionId::InlineAsyncGeneratorYieldWithAwait => {
                return self.reduce_async_generator_yield_with_await(node);
            }
            FunctionId::InlineGeneratorGetResumeMode => return self.reduce_generator_get_resume_mode(node),
            FunctionId::InlineIncBlockCounter => return self.reduce_inc_block_counter(node),
            FunctionId::InlineAddLhsIsStringConstantInternalize => {
                return self.reduce_add_lhs_is_string_constant_internalize(node);
            }
            FunctionId::InlineAddRhsIsStringConstantInternalize => {
                return self.reduce_add_rhs_is_string_constant_internalize(node);
            }
            FunctionId::InlineGetImportMetaObject => return self.reduce_get_import_meta_object(node),
            _ => {}
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_copy_data_properties(&self, node: Ptr<Node>) -> Reduction {
        self.change_callable(
            node,
            Ptr::to(&mut Builtins::CallableFor(self.isolate(), builtin::CopyDataProperties)),
            0,
            FrameStateFlag::NeedsFrameState,
        )
    }

    pub unsafe fn reduce_copy_data_properties_with_excluded_properties_on_stack(&self, node: Ptr<Node>) -> Reduction {
        let input_count = call_runtime_parameters_of(node.op()).arity() as i32;
        let flags =
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NeedsFrameState);
        let callable = Builtins::CallableFor(self.isolate(), builtin::CopyDataPropertiesWithExcludedProperties);
        let call_descriptor = Linkage::get_stub_call_descriptor(
            self.graph().zone(),
            Ptr::to(&mut callable.descriptor()),
            input_count.wrapping_sub(1),
            flags,
            node.op().properties(),
            StubCallMode::CallCodeObject,
        );
        node.insert_input(
            self.graph().zone(),
            0,
            self.jsgraph().heap_constant_no_hole(Handle_2::from_handle(callable.code())),
        );
        node.insert_input(self.graph().zone(), 2, self.jsgraph().smi_constant(input_count.wrapping_sub(1)));
        NodeProperties::change_op(node, self.common().call(call_descriptor));
        Reducer::changed(node)
    }

    pub unsafe fn reduce_generator_yield_result(&self, node: Ptr<Node>) -> Reduction {
        let value = NodeProperties::get_value_input(node, 0);
        let done = self.jsgraph().false_constant().to_node_ptr();
        let context = NodeProperties::get_context_input(node);
        let effect = NodeProperties::get_effect_input(node, 0);
        self.change_with_node_and_node_and_node(
            node,
            self.javascript().create_iter_result_object(),
            value,
            done,
            context,
            effect,
        )
    }

    pub unsafe fn reduce_create_iter_result_object(&self, node: Ptr<Node>) -> Reduction {
        let value = NodeProperties::get_value_input(node, 0);
        let done = NodeProperties::get_value_input(node, 1);
        let context = NodeProperties::get_context_input(node);
        let effect = NodeProperties::get_effect_input(node, 0);
        self.change_with_node_and_node_and_node(
            node,
            self.javascript().create_iter_result_object(),
            value,
            done,
            context,
            effect,
        )
    }

    pub unsafe fn reduce_deoptimize_now(&self, node: Ptr<Node>) -> Reduction {
        let frame_state = NodeProperties::get_frame_state_input(node);
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let deoptimize = self.graph().new_node_with_3_nodes(
            self.common().deoptimize(DeoptimizeReason::DeoptimizeNow, Ptr::to(&mut FeedbackSource::new())),
            frame_state,
            effect,
            control,
        );
        self.merge_control_to_end(self.graph(), self.common(), deoptimize);
        node.trim_input_count(0);
        NodeProperties::change_op(node, self.common().dead());
        Reducer::changed(node)
    }

    pub unsafe fn reduce_create_js_generator_object(&self, node: Ptr<Node>) -> Reduction {
        let closure = NodeProperties::get_value_input(node, 0);
        let receiver = NodeProperties::get_value_input(node, 1);
        let context = NodeProperties::get_context_input(node);
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let frame_state = FrameState::new(NodeProperties::get_frame_state_input(node));
        let op = self
            .javascript()
            .create_generator_object(frame_state.frame_state_info().bytecode_array().to_handle_checked());
        let create_generator =
            self.graph().new_node_node_node_frame_state_2(op, closure, receiver, context, frame_state, effect, control);
        self.replace_with_value(node, create_generator, create_generator, Ptr::null());
        Reducer::changed(create_generator)
    }

    pub unsafe fn reduce_generator_close(&self, node: Ptr<Node>) -> Reduction {
        let generator = NodeProperties::get_value_input(node, 0);
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let closed = self.jsgraph().constant_no_hole(JSGeneratorObject::GENERATOR_CLOSED as f64);
        let undefined = self.jsgraph().undefined_constant().to_node_ptr();
        let op =
            self.simplified().store_field(Ptr::to(&mut AccessBuilder::for_js_generator_object_continuation()), true);
        self.replace_with_value(node, undefined, node, Ptr::null());
        NodeProperties::remove_type(node);
        self.change_with_node_and_node_and_node(node, op, generator, closed, effect, control)
    }

    pub unsafe fn reduce_async_function_await(&self, node: Ptr<Node>) -> Reduction {
        NodeProperties::change_op(node, self.javascript().async_function_await());
        Reducer::changed(node)
    }

    pub unsafe fn reduce_async_function_enter(&self, node: Ptr<Node>) -> Reduction {
        NodeProperties::change_op(node, self.javascript().async_function_enter());
        Reducer::changed(node)
    }

    pub unsafe fn reduce_async_function_reject(&self, node: Ptr<Node>) -> Reduction {
        self.relax_controls(node, Ptr::null());
        NodeProperties::change_op(node, self.javascript().async_function_reject());
        Reducer::changed(node)
    }

    pub unsafe fn reduce_async_function_resolve(&self, node: Ptr<Node>) -> Reduction {
        self.relax_controls(node, Ptr::null());
        NodeProperties::change_op(node, self.javascript().async_function_resolve());
        Reducer::changed(node)
    }

    pub unsafe fn reduce_async_generator_await(&self, node: Ptr<Node>) -> Reduction {
        self.change_callable(
            node,
            Ptr::to(&mut Builtins::CallableFor(self.isolate(), builtin::AsyncGeneratorAwait)),
            0,
            FrameStateFlag::NeedsFrameState,
        )
    }

    pub unsafe fn reduce_async_generator_reject(&self, node: Ptr<Node>) -> Reduction {
        self.change_callable(
            node,
            Ptr::to(&mut Builtins::CallableFor(self.isolate(), builtin::AsyncGeneratorReject)),
            0,
            FrameStateFlag::NeedsFrameState,
        )
    }

    pub unsafe fn reduce_async_generator_resolve(&self, node: Ptr<Node>) -> Reduction {
        self.change_callable(
            node,
            Ptr::to(&mut Builtins::CallableFor(self.isolate(), builtin::AsyncGeneratorResolve)),
            0,
            FrameStateFlag::NeedsFrameState,
        )
    }

    pub unsafe fn reduce_async_generator_yield_with_await(&self, node: Ptr<Node>) -> Reduction {
        self.change_callable(
            node,
            Ptr::to(&mut Builtins::CallableFor(self.isolate(), builtin::AsyncGeneratorYieldWithAwait)),
            0,
            FrameStateFlag::NeedsFrameState,
        )
    }

    pub unsafe fn reduce_generator_get_resume_mode(&self, node: Ptr<Node>) -> Reduction {
        let generator = NodeProperties::get_value_input(node, 0);
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let op = self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_js_generator_object_resume_mode()));
        self.change_with_node_and_node(node, op, generator, effect, control)
    }

    pub unsafe fn reduce_is_instance_type(&self, node: Ptr<Node>, instance_type: InstanceType) -> Reduction {
        // if (%_IsSmi(value)) {
        //   return false;
        // } else {
        //   return %_GetInstanceType(%_GetMap(value)) == instance_type;
        // }
        let value = NodeProperties::get_value_input(node, 0);
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let check = self.graph().new_node_with_node(self.simplified().object_is_smi(), value);
        let branch = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        let if_true = self.graph().new_node_with_node(self.common().if_true(), branch);
        let etrue = effect;
        let vtrue = self.jsgraph().false_constant().to_node_ptr();
        let if_false = self.graph().new_node_with_node(self.common().if_false(), branch);
        let mut efalse = effect;
        efalse = self.graph().new_node_with_3_nodes(
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_map(
                WriteBarrierKind::MapWriteBarrier,
                SharedFlag::new(false),
            ))),
            value,
            efalse,
            if_false,
        );
        let map = efalse;
        efalse = self.graph().new_node_with_3_nodes(
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_map_instance_type())),
            map,
            efalse,
            if_false,
        );
        let map_instance_type = efalse;
        let vfalse = self.graph().new_node_with_2_nodes(
            self.simplified().number_equal(),
            map_instance_type,
            self.jsgraph().constant_no_hole(instance_type as f64),
        );
        let merge = self.graph().new_node_with_2_nodes(self.common().merge(2), if_true, if_false);
        // Replace all effect uses of {node} with the {ephi}.
        let ephi = self.graph().new_node_with_3_nodes(self.common().effect_phi(2), etrue, efalse, merge);
        self.replace_with_value(node, node, ephi, merge);
        // Turn the {node} into a Phi.
        self.change_with_node_and_node(node, self.common().phi(MachineRepresentation::Tagged, 2), vtrue, vfalse, merge)
    }

    pub unsafe fn reduce_is_js_receiver(&self, node: Ptr<Node>) -> Reduction {
        self.change(node, self.simplified().object_is_receiver())
    }

    pub unsafe fn reduce_major_gc_for_compiler_testing(&self, node: Ptr<Node>) -> Reduction {
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        // Removing all inputs and re-inserting the effect/control input in order to
        // remove all value inputs.
        node.trim_input_count(0);
        node.append_input(self.zone(), effect);
        node.append_input(self.zone(), control);
        NodeProperties::change_op(node, self.common().major_gc_for_compiler_testing());
        // Replacing value uses of {node} by uses of UndefinedConstant, since
        // MajorGCForCompilerTesting doesn't return anything.
        self.replace_with_value(node, self.jsgraph.undefined_constant().to_node_ptr(), node, node);
        Reducer::changed(node)
    }

    pub unsafe fn reduce_turbofan_static_assert(&self, node: Ptr<Node>) -> Reduction {
        let value = NodeProperties::get_value_input(node, 0);
        let effect = NodeProperties::get_effect_input(node, 0);
        let assert_ = self.graph().new_node_with_2_nodes(
            self.common().static_assert(c"%TurbofanStaticAssert".p()),
            value,
            effect,
        );
        self.replace_with_value(node, node, assert_, Ptr::null());
        Reducer::changed(self.jsgraph.undefined_constant().to_node_ptr())
    }

    pub unsafe fn reduce_verify_type(&self, node: Ptr<Node>) -> Reduction {
        let value = NodeProperties::get_value_input(node, 0);
        let mut effect = NodeProperties::get_effect_input(node, 0);
        effect = self.graph().new_node_with_2_nodes(self.simplified().verify_type(), value, effect);
        self.replace_with_value(node, value, effect, Ptr::null());
        Reducer::changed(effect)
    }

    pub unsafe fn reduce_check_turboshaft_type_of(&self, node: Ptr<Node>) -> Reduction {
        let value = node.input_at(0);
        if !V8_FLAGS.turboshaft.to_value() {
            self.relax_effects_and_controls(node);
            self.replace_with_value(node, value, Ptr::null(), Ptr::null());
            return Reducer::changed(value);
        }
        let pattern = node.input_at(1);
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let check = self.graph().new_node_with_4_nodes(
            self.simplified().check_turboshaft_type_of(),
            value,
            pattern,
            effect,
            control,
        );
        self.replace_with_value(node, value, check, Ptr::null());
        Reducer::changed(value)
    }

    pub unsafe fn reduce_is_being_interpreted(&self, node: Ptr<Node>) -> Reduction {
        self.relax_effects_and_controls(node);
        Reducer::changed(self.jsgraph.false_constant().to_node_ptr())
    }

    pub unsafe fn change(&self, node: Ptr<Node>, op: Ptr<Operator>) -> Reduction {
        // Replace all effect uses of {node} with the effect dependency.
        self.relax_effects_and_controls(node);
        // Remove the inputs corresponding to context, effect and control.
        NodeProperties::remove_non_value_inputs(node);
        // Finally update the operator to the new one.
        NodeProperties::change_op(node, op);
        Reducer::changed(node)
    }

    pub unsafe fn reduce_to_length(&self, node: Ptr<Node>) -> Reduction {
        NodeProperties::change_op(node, self.javascript().to_length());
        Reducer::changed(node)
    }

    pub unsafe fn reduce_to_object(&self, node: Ptr<Node>) -> Reduction {
        NodeProperties::change_op(node, self.javascript().to_object());
        Reducer::changed(node)
    }

    pub unsafe fn reduce_to_string(&self, node: Ptr<Node>) -> Reduction {
        // ToString is unnecessary if the input is a string.
        let m = HeapObjectMatcher::new(NodeProperties::get_value_input(node, 0));
        if m.has_resolved_value() && m.ref_(self.broker()).is_string() {
            self.replace_with_value(node, m.node(), Ptr::null(), Ptr::null());
            return AdvancedReducer::replace(m.node());
        }
        NodeProperties::change_op(node, self.javascript().to_string());
        Reducer::changed(node)
    }

    pub unsafe fn reduce_call(&self, node: Ptr<Node>) -> Reduction {
        let arity = call_runtime_parameters_of(node.op()).arity() as i32;
        let feedback = self.jsgraph().undefined_constant().to_node_ptr();
        node.insert_input(self.graph().zone(), arity, feedback);
        NodeProperties::change_op(
            node,
            self.javascript().call(
                JSCallOrConstructNode::arity_for_argc(arity.wrapping_sub(TARGET_AND_RECEIVER)) as usize,
                Ptr::to(&mut CallFrequency::new()),
                Ptr::to(&mut FeedbackSource::new()),
                ConvertReceiverMode::Any,
                SpeculationMode::DisallowSpeculation,
                CallFeedbackRelation::Unrelated,
            ),
        );
        Reducer::changed(node)
    }
}

pub const TARGET_AND_RECEIVER: i32 = 2;

impl JSIntrinsicLowering {
    // DCHECK(!Linkage::needs_frame_state_input(Runtime::IncBlockCounter));
    // DCHECK(!Linkage::needs_frame_state_input(Runtime::InlineIncBlockCounter));
    pub unsafe fn reduce_inc_block_counter(&self, node: Ptr<Node>) -> Reduction {
        self.change_callable(
            node,
            Ptr::to(&mut Builtins::CallableFor(self.isolate(), builtin::IncBlockCounter)),
            0,
            FrameStateFlag::DoesNotNeedFrameState,
        )
    }

    pub unsafe fn reduce_add_lhs_is_string_constant_internalize(&self, node: Ptr<Node>) -> Reduction {
        let builtin = builtin::AddLhsIsStringConstantInternalizeWithVector;
        self.change_callable(
            node,
            Ptr::to(&mut Builtins::CallableFor(self.isolate(), builtin)),
            0,
            FrameStateFlag::NeedsFrameState,
        )
    }

    pub unsafe fn reduce_add_rhs_is_string_constant_internalize(&self, node: Ptr<Node>) -> Reduction {
        let builtin = builtin::AddRhsIsStringConstantInternalizeWithVector;
        self.change_callable(
            node,
            Ptr::to(&mut Builtins::CallableFor(self.isolate(), builtin)),
            0,
            FrameStateFlag::NeedsFrameState,
        )
    }

    pub unsafe fn reduce_get_import_meta_object(&self, node: Ptr<Node>) -> Reduction {
        NodeProperties::change_op(node, self.javascript().get_import_meta());
        Reducer::changed(node)
    }

    pub unsafe fn change_with_node(&self, node: Ptr<Node>, op: Ptr<Operator>, a: Ptr<Node>, b: Ptr<Node>) -> Reduction {
        self.relax_controls(node, Ptr::null());
        node.replace_input(0, a);
        node.replace_input(1, b);
        node.trim_input_count(2);
        NodeProperties::change_op(node, op);
        Reducer::changed(node)
    }

    pub unsafe fn change_with_node_and_node(
        &self,
        node: Ptr<Node>,
        op: Ptr<Operator>,
        a: Ptr<Node>,
        b: Ptr<Node>,
        c: Ptr<Node>,
    ) -> Reduction {
        self.relax_controls(node, Ptr::null());
        node.replace_input(0, a);
        node.replace_input(1, b);
        node.replace_input(2, c);
        node.trim_input_count(3);
        NodeProperties::change_op(node, op);
        Reducer::changed(node)
    }

    pub unsafe fn change_with_node_and_node_and_node(
        &self,
        node: Ptr<Node>,
        op: Ptr<Operator>,
        a: Ptr<Node>,
        b: Ptr<Node>,
        c: Ptr<Node>,
        d: Ptr<Node>,
    ) -> Reduction {
        self.relax_controls(node, Ptr::null());
        node.replace_input(0, a);
        node.replace_input(1, b);
        node.replace_input(2, c);
        node.replace_input(3, d);
        node.trim_input_count(4);
        NodeProperties::change_op(node, op);
        Reducer::changed(node)
    }

    pub unsafe fn change_callable(
        &self,
        node: Ptr<Node>,
        callable: Ptr<Callable>,
        stack_parameter_count: i32,
        frame_state_flag: FrameStateFlag,
    ) -> Reduction {
        let flags = <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
            if matches!(frame_state_flag, FrameStateFlag::NeedsFrameState) {
                CallDescriptorFlag::NeedsFrameState
            } else {
                CallDescriptorFlag::NoFlags
            },
        );
        let call_descriptor = Linkage::get_stub_call_descriptor(
            self.graph().zone(),
            Ptr::to(&mut callable.descriptor()),
            stack_parameter_count,
            flags,
            node.op().properties(),
            StubCallMode::CallCodeObject,
        );
        node.insert_input(
            self.graph().zone(),
            0,
            self.jsgraph().heap_constant_no_hole(Handle_2::from_handle(callable.code())),
        );
        NodeProperties::change_op(node, self.common().call(call_descriptor));
        Reducer::changed(node)
    }

    pub unsafe fn graph(&self) -> Ptr<TFGraph> { self.jsgraph().graph() }

    pub unsafe fn zone(&self) -> Ptr<Zone> { self.graph().zone() }

    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.jsgraph().isolate() }

    pub unsafe fn common(&self) -> Ptr<CommonOperatorBuilder> { self.jsgraph().common() }

    pub unsafe fn javascript(&self) -> Ptr<JSOperatorBuilder> { self.jsgraph.javascript() }

    pub unsafe fn simplified(&self) -> Ptr<SimplifiedOperatorBuilder> { self.jsgraph().simplified() }
}
