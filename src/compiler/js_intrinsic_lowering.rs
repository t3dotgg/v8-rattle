// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/js-intrinsic-lowering.cc, src/compiler/js-intrinsic-lowering.h

use crate::builtin_definitions::builtin;
use crate::opaque::SharedFlagTag;
use crate::src::base::flags::Flags;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::callable::Callable;
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::common::globals::{BranchHint, ConvertReceiverMode, SpeculationMode, StubCallMode};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::common_operator::{BranchSemantics, CommonOperatorBuilder, FrameState};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::frame_states::FrameStateInfo;
use crate::src::compiler::globals::CallFeedbackRelation;
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, Reducer, Reduction};
use crate::src::compiler::heap_refs::ObjectRef;
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::js_operator::{
    CallFrequency, JSCallOrConstructNode, JSOperatorBuilder, call_runtime_parameters_of,
};
use crate::src::compiler::linkage::{CallDescriptorFlag, Linkage};
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_matchers::{HeapObjectMatcherImpl, ValueMatcherHeapObject};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::simplified_operator::SimplifiedOperatorBuilder;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::Handle;
use crate::src::objects::code::Code;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::runtime::runtime::{FunctionId, IntrinsicType, Runtime};
use crate::src::zone::zone::Zone;

/// Lowers certain JS-level runtime calls.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSIntrinsicLowering {
    pub base: AdvancedReducer,
    pub jsgraph: *mut JSGraph,
    pub broker: *mut JSHeapBroker,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FrameStateFlag {
    NeedsFrameState,
    DoesNotNeedFrameState,
}

impl JSIntrinsicLowering {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AdvancedReducer::destroy(this as *mut AdvancedReducer); }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"JSIntrinsicLowering".as_ptr() }

    #[inline]
    pub unsafe fn jsgraph(this: *const Self) -> *mut JSGraph { (*this).jsgraph }

    #[inline]
    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker { (*this).broker }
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
        type_info: std::ptr::null(),
        slots: JSIntrinsicLoweringVtable {
            destroy: JSIntrinsicLowering::destroy,
            delete: |p0| unsafe {
                JSIntrinsicLowering::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: JSIntrinsicLowering::reducer_name,
            finalize: |p0| unsafe { Reducer::finalize(p0 as *mut Reducer) },
            reduce: JSIntrinsicLowering::reduce,
        },
    },));

impl JSIntrinsicLowering {
    pub unsafe fn construct(
        this: *mut Self,
        editor: *mut AdvancedReducerEditor,
        jsgraph: *mut JSGraph,
        broker: *mut JSHeapBroker,
    ) {
        *(this as *mut AdvancedReducer) = AdvancedReducer::new(editor);
        (*this).base.base.vptr = &raw const JS_INTRINSIC_LOWERING_VTABLE.0.0.slots as *const rt::Table;
        (*this).jsgraph = jsgraph;
        (*this).broker = broker;
    }

    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction {
        if !matches!(Node::opcode(node), IrOpcodeValue::JSCallRuntime) {
            return Reducer::no_change();
        }
        let f = Runtime::function_for_id((*call_runtime_parameters_of(Node::op(node))).id());
        match (*f).function_id {
            FunctionId::IsBeingInterpreted => return Self::reduce_is_being_interpreted(this, node),
            FunctionId::MajorGCForCompilerTesting => return Self::reduce_major_gc_for_compiler_testing(this, node),
            FunctionId::TurbofanStaticAssert => return Self::reduce_turbofan_static_assert(this, node),
            FunctionId::VerifyType => return Self::reduce_verify_type(this, node),
            FunctionId::CheckTurboshaftTypeOf => return Self::reduce_check_turboshaft_type_of(this, node),
            _ => {}
        }
        if !matches!((*f).intrinsic_type, IntrinsicType::INLINE) {
            return Reducer::no_change();
        }
        match (*f).function_id {
            FunctionId::InlineCopyDataProperties => return Self::reduce_copy_data_properties(this, node),
            FunctionId::InlineCopyDataPropertiesWithExcludedPropertiesOnStack => {
                return Self::reduce_copy_data_properties_with_excluded_properties_on_stack(this, node);
            }
            FunctionId::InlineCreateIterResultObject => return Self::reduce_create_iter_result_object(this, node),
            FunctionId::InlineGeneratorYieldResult => return Self::reduce_generator_yield_result(this, node),
            FunctionId::InlineDeoptimizeNow => return Self::reduce_deoptimize_now(this, node),
            FunctionId::InlineGeneratorClose => return Self::reduce_generator_close(this, node),
            FunctionId::InlineCreateJSGeneratorObject => return Self::reduce_create_js_generator_object(this, node),
            FunctionId::InlineAsyncFunctionAwait => return Self::reduce_async_function_await(this, node),
            FunctionId::InlineAsyncFunctionEnter => return Self::reduce_async_function_enter(this, node),
            FunctionId::InlineAsyncFunctionReject => return Self::reduce_async_function_reject(this, node),
            FunctionId::InlineAsyncFunctionResolve => return Self::reduce_async_function_resolve(this, node),
            FunctionId::InlineAsyncGeneratorAwait => return Self::reduce_async_generator_await(this, node),
            FunctionId::InlineAsyncGeneratorReject => return Self::reduce_async_generator_reject(this, node),
            FunctionId::InlineAsyncGeneratorResolve => return Self::reduce_async_generator_resolve(this, node),
            FunctionId::InlineAsyncGeneratorYieldWithAwait => {
                return Self::reduce_async_generator_yield_with_await(this, node);
            }
            FunctionId::InlineGeneratorGetResumeMode => return Self::reduce_generator_get_resume_mode(this, node),
            FunctionId::InlineIncBlockCounter => return Self::reduce_inc_block_counter(this, node),
            FunctionId::InlineAddLhsIsStringConstantInternalize => {
                return Self::reduce_add_lhs_is_string_constant_internalize(this, node);
            }
            FunctionId::InlineAddRhsIsStringConstantInternalize => {
                return Self::reduce_add_rhs_is_string_constant_internalize(this, node);
            }
            FunctionId::InlineGetImportMetaObject => return Self::reduce_get_import_meta_object(this, node),
            _ => {}
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_copy_data_properties(this: *mut Self, node: *mut Node) -> Reduction {
        Self::change_callable(
            this,
            node,
            &Builtins::CallableFor(Self::isolate(this), builtin::CopyDataProperties),
            0,
            FrameStateFlag::NeedsFrameState,
        )
    }

    pub unsafe fn reduce_copy_data_properties_with_excluded_properties_on_stack(
        this: *mut Self,
        node: *mut Node,
    ) -> Reduction {
        let input_count = (*call_runtime_parameters_of(Node::op(node))).arity() as i32;
        let flags =
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NeedsFrameState);
        let callable = Builtins::CallableFor(Self::isolate(this), builtin::CopyDataPropertiesWithExcludedProperties);
        let call_descriptor = Linkage::get_stub_call_descriptor(
            TFGraph::zone(Self::graph(this)),
            &callable.descriptor(),
            input_count.wrapping_sub(1),
            flags,
            Operator::properties(Node::op(node)),
            StubCallMode::CallCodeObject,
        );
        Node::insert_input(
            node,
            TFGraph::zone(Self::graph(this)),
            0,
            JSGraph::heap_constant_no_hole(
                Self::jsgraph(this),
                Handle::<HeapObject>::from_handle::<Code>(callable.code()),
            ),
        );
        Node::insert_input(
            node,
            TFGraph::zone(Self::graph(this)),
            2,
            JSGraph::smi_constant(Self::jsgraph(this), input_count.wrapping_sub(1)),
        );
        NodeProperties::change_op(node, CommonOperatorBuilder::call(Self::common(this), call_descriptor));
        Reducer::changed(node)
    }

    pub unsafe fn reduce_generator_yield_result(this: *mut Self, node: *mut Node) -> Reduction {
        let value = NodeProperties::get_value_input(node, 0);
        let done = JSGraph::false_constant(Self::jsgraph(this)).to_node_ptr();
        let context = NodeProperties::get_context_input(node);
        let effect = NodeProperties::get_effect_input(node, 0);
        Self::change_with_a_and_c_and_d(
            this,
            node,
            JSOperatorBuilder::create_iter_result_object(Self::javascript(this)),
            value,
            done,
            context,
            effect,
        )
    }

    pub unsafe fn reduce_create_iter_result_object(this: *mut Self, node: *mut Node) -> Reduction {
        let value = NodeProperties::get_value_input(node, 0);
        let done = NodeProperties::get_value_input(node, 1);
        let context = NodeProperties::get_context_input(node);
        let effect = NodeProperties::get_effect_input(node, 0);
        Self::change_with_a_and_c_and_d(
            this,
            node,
            JSOperatorBuilder::create_iter_result_object(Self::javascript(this)),
            value,
            done,
            context,
            effect,
        )
    }

    pub unsafe fn reduce_deoptimize_now(this: *mut Self, node: *mut Node) -> Reduction {
        let frame_state = NodeProperties::get_frame_state_input(node);
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let deoptimize = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            CommonOperatorBuilder::deoptimize(
                Self::common(this),
                DeoptimizeReason::DeoptimizeNow,
                &FeedbackSource::new(),
            ),
            frame_state,
            effect,
            control,
        );
        AdvancedReducer::merge_control_to_end(
            this as *mut AdvancedReducer,
            Self::graph(this),
            Self::common(this),
            deoptimize,
        );
        Node::trim_input_count(node, 0);
        NodeProperties::change_op(node, CommonOperatorBuilder::dead(Self::common(this)));
        Reducer::changed(node)
    }

    pub unsafe fn reduce_create_js_generator_object(this: *mut Self, node: *mut Node) -> Reduction {
        let closure = NodeProperties::get_value_input(node, 0);
        let receiver = NodeProperties::get_value_input(node, 1);
        let context = NodeProperties::get_context_input(node);
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let frame_state = FrameState::new(NodeProperties::get_frame_state_input(node));
        let op = JSOperatorBuilder::create_generator_object(
            Self::javascript(this),
            FrameStateInfo::bytecode_array(frame_state.frame_state_info()).to_handle_checked(),
        );
        let create_generator = TFGraph::new_node_node_node_frame_state_2(
            Self::graph(this),
            op,
            closure,
            receiver,
            context,
            frame_state,
            effect,
            control,
        );
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            create_generator,
            create_generator,
            std::ptr::null_mut::<Node>(),
        );
        Reducer::changed(create_generator)
    }

    pub unsafe fn reduce_generator_close(this: *mut Self, node: *mut Node) -> Reduction {
        let generator = NodeProperties::get_value_input(node, 0);
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let closed = JSGraph::constant_no_hole(Self::jsgraph(this), JSGeneratorObject::GENERATOR_CLOSED as f64);
        let undefined = JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr();
        let op = SimplifiedOperatorBuilder::store_field(
            Self::simplified(this),
            &AccessBuilder::for_js_generator_object_continuation(),
            true,
        );
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            undefined,
            node,
            std::ptr::null_mut::<Node>(),
        );
        NodeProperties::remove_type(node);
        Self::change_with_a_and_c_and_d(this, node, op, generator, closed, effect, control)
    }

    pub unsafe fn reduce_async_function_await(this: *mut Self, node: *mut Node) -> Reduction {
        NodeProperties::change_op(node, JSOperatorBuilder::async_function_await(Self::javascript(this)));
        Reducer::changed(node)
    }

    pub unsafe fn reduce_async_function_enter(this: *mut Self, node: *mut Node) -> Reduction {
        NodeProperties::change_op(node, JSOperatorBuilder::async_function_enter(Self::javascript(this)));
        Reducer::changed(node)
    }

    pub unsafe fn reduce_async_function_reject(this: *mut Self, node: *mut Node) -> Reduction {
        AdvancedReducer::relax_controls(this as *mut AdvancedReducer, node, std::ptr::null_mut::<Node>());
        NodeProperties::change_op(node, JSOperatorBuilder::async_function_reject(Self::javascript(this)));
        Reducer::changed(node)
    }

    pub unsafe fn reduce_async_function_resolve(this: *mut Self, node: *mut Node) -> Reduction {
        AdvancedReducer::relax_controls(this as *mut AdvancedReducer, node, std::ptr::null_mut::<Node>());
        NodeProperties::change_op(node, JSOperatorBuilder::async_function_resolve(Self::javascript(this)));
        Reducer::changed(node)
    }

    pub unsafe fn reduce_async_generator_await(this: *mut Self, node: *mut Node) -> Reduction {
        Self::change_callable(
            this,
            node,
            &Builtins::CallableFor(Self::isolate(this), builtin::AsyncGeneratorAwait),
            0,
            FrameStateFlag::NeedsFrameState,
        )
    }

    pub unsafe fn reduce_async_generator_reject(this: *mut Self, node: *mut Node) -> Reduction {
        Self::change_callable(
            this,
            node,
            &Builtins::CallableFor(Self::isolate(this), builtin::AsyncGeneratorReject),
            0,
            FrameStateFlag::NeedsFrameState,
        )
    }

    pub unsafe fn reduce_async_generator_resolve(this: *mut Self, node: *mut Node) -> Reduction {
        Self::change_callable(
            this,
            node,
            &Builtins::CallableFor(Self::isolate(this), builtin::AsyncGeneratorResolve),
            0,
            FrameStateFlag::NeedsFrameState,
        )
    }

    pub unsafe fn reduce_async_generator_yield_with_await(this: *mut Self, node: *mut Node) -> Reduction {
        Self::change_callable(
            this,
            node,
            &Builtins::CallableFor(Self::isolate(this), builtin::AsyncGeneratorYieldWithAwait),
            0,
            FrameStateFlag::NeedsFrameState,
        )
    }

    pub unsafe fn reduce_generator_get_resume_mode(this: *mut Self, node: *mut Node) -> Reduction {
        let generator = NodeProperties::get_value_input(node, 0);
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let op = SimplifiedOperatorBuilder::load_field(
            Self::simplified(this),
            &AccessBuilder::for_js_generator_object_resume_mode(),
        );
        Self::change_with_a_and_c(this, node, op, generator, effect, control)
    }

    pub unsafe fn reduce_is_instance_type(this: *mut Self, node: *mut Node, instance_type: InstanceType) -> Reduction {
        // if (%_IsSmi(value)) {
        //   return false;
        // } else {
        //   return %_GetInstanceType(%_GetMap(value)) == instance_type;
        // }
        let value = NodeProperties::get_value_input(node, 0);
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let check = TFGraph::new_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::object_is_smi(Self::simplified(this)),
            value,
        );
        let branch = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        let if_true = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_true(Self::common(this)),
            branch,
        );
        let etrue = effect;
        let vtrue = JSGraph::false_constant(Self::jsgraph(this)).to_node_ptr();
        let if_false = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            branch,
        );
        let mut efalse = effect;
        efalse = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            SimplifiedOperatorBuilder::load_field(
                Self::simplified(this),
                &AccessBuilder::for_map(
                    WriteBarrierKind::MapWriteBarrier,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                ),
            ),
            value,
            efalse,
            if_false,
        );
        let map = efalse;
        efalse = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            SimplifiedOperatorBuilder::load_field(Self::simplified(this), &AccessBuilder::for_map_instance_type()),
            map,
            efalse,
            if_false,
        );
        let map_instance_type = efalse;
        let vfalse = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
            map_instance_type,
            JSGraph::constant_no_hole(Self::jsgraph(this), instance_type as f64),
        );
        let merge = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::merge(Self::common(this), 2),
            if_true,
            if_false,
        );
        // Replace all effect uses of {node} with the {ephi}.
        let ephi = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            CommonOperatorBuilder::effect_phi(Self::common(this), 2),
            etrue,
            efalse,
            merge,
        );
        AdvancedReducer::replace_with_value(this as *mut AdvancedReducer, node, node, ephi, merge);
        // Turn the {node} into a Phi.
        Self::change_with_a_and_c(
            this,
            node,
            CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Tagged, 2),
            vtrue,
            vfalse,
            merge,
        )
    }

    pub unsafe fn reduce_is_js_receiver(this: *mut Self, node: *mut Node) -> Reduction {
        Self::change(this, node, SimplifiedOperatorBuilder::object_is_receiver(Self::simplified(this)))
    }

    pub unsafe fn reduce_major_gc_for_compiler_testing(this: *mut Self, node: *mut Node) -> Reduction {
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        // Removing all inputs and re-inserting the effect/control input in order to
        // remove all value inputs.
        Node::trim_input_count(node, 0);
        Node::append_input(node, Self::zone(this), effect);
        Node::append_input(node, Self::zone(this), control);
        NodeProperties::change_op(node, CommonOperatorBuilder::major_gc_for_compiler_testing(Self::common(this)));
        // Replacing value uses of {node} by uses of UndefinedConstant, since
        // MajorGCForCompilerTesting doesn't return anything.
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            JSGraph::undefined_constant((*this).jsgraph).to_node_ptr(),
            node,
            node,
        );
        Reducer::changed(node)
    }

    pub unsafe fn reduce_turbofan_static_assert(this: *mut Self, node: *mut Node) -> Reduction {
        let value = NodeProperties::get_value_input(node, 0);
        let effect = NodeProperties::get_effect_input(node, 0);
        let assert_ = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::static_assert(Self::common(this), c"%TurbofanStaticAssert".as_ptr()),
            value,
            effect,
        );
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            node,
            assert_,
            std::ptr::null_mut::<Node>(),
        );
        Reducer::changed(JSGraph::undefined_constant((*this).jsgraph).to_node_ptr())
    }

    pub unsafe fn reduce_verify_type(this: *mut Self, node: *mut Node) -> Reduction {
        let value = NodeProperties::get_value_input(node, 0);
        let mut effect = NodeProperties::get_effect_input(node, 0);
        effect = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::verify_type(Self::simplified(this)),
            value,
            effect,
        );
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            value,
            effect,
            std::ptr::null_mut::<Node>(),
        );
        Reducer::changed(effect)
    }

    pub unsafe fn reduce_check_turboshaft_type_of(this: *mut Self, node: *mut Node) -> Reduction {
        let value = Node::input_at(node, 0);
        if !(*V8_FLAGS.p()).turboshaft.to_bool() {
            AdvancedReducer::relax_effects_and_controls(this as *mut AdvancedReducer, node);
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                value,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return Reducer::changed(value);
        }
        let pattern = Node::input_at(node, 1);
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let check = TFGraph::new_node_node_node_node_16(
            Self::graph(this),
            SimplifiedOperatorBuilder::check_turboshaft_type_of(Self::simplified(this)),
            value,
            pattern,
            effect,
            control,
        );
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            value,
            check,
            std::ptr::null_mut::<Node>(),
        );
        Reducer::changed(value)
    }

    pub unsafe fn reduce_is_being_interpreted(this: *mut Self, node: *mut Node) -> Reduction {
        AdvancedReducer::relax_effects_and_controls(this as *mut AdvancedReducer, node);
        Reducer::changed(JSGraph::false_constant((*this).jsgraph).to_node_ptr())
    }

    pub unsafe fn change(this: *mut Self, node: *mut Node, op: *const Operator) -> Reduction {
        // Replace all effect uses of {node} with the effect dependency.
        AdvancedReducer::relax_effects_and_controls(this as *mut AdvancedReducer, node);
        // Remove the inputs corresponding to context, effect and control.
        NodeProperties::remove_non_value_inputs(node);
        // Finally update the operator to the new one.
        NodeProperties::change_op(node, op);
        Reducer::changed(node)
    }

    pub unsafe fn reduce_to_length(this: *mut Self, node: *mut Node) -> Reduction {
        NodeProperties::change_op(node, JSOperatorBuilder::to_length(Self::javascript(this)));
        Reducer::changed(node)
    }

    pub unsafe fn reduce_to_object(this: *mut Self, node: *mut Node) -> Reduction {
        NodeProperties::change_op(node, JSOperatorBuilder::to_object(Self::javascript(this)));
        Reducer::changed(node)
    }

    pub unsafe fn reduce_to_string(this: *mut Self, node: *mut Node) -> Reduction {
        // ToString is unnecessary if the input is a string.
        let m = HeapObjectMatcherImpl::new(NodeProperties::get_value_input(node, 0));
        if ValueMatcherHeapObject::has_resolved_value(&raw const m.base)
            && ObjectRef::is_string(&HeapObjectMatcherImpl::ref_(&raw const m, Self::broker(this)).base)
        {
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                m.base.base.node(),
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::replace(m.base.base.node());
        }
        NodeProperties::change_op(node, JSOperatorBuilder::to_string(Self::javascript(this)));
        Reducer::changed(node)
    }

    pub unsafe fn reduce_call(this: *mut Self, node: *mut Node) -> Reduction {
        let arity = (*call_runtime_parameters_of(Node::op(node))).arity() as i32;
        let feedback = JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr();
        Node::insert_input(node, TFGraph::zone(Self::graph(this)), arity, feedback);
        NodeProperties::change_op(
            node,
            JSOperatorBuilder::call(
                Self::javascript(this),
                JSCallOrConstructNode::arity_for_argc(arity.wrapping_sub(TARGET_AND_RECEIVER)) as usize,
                &CallFrequency::new(),
                &FeedbackSource::new(),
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
    pub unsafe fn reduce_inc_block_counter(this: *mut Self, node: *mut Node) -> Reduction {
        Self::change_callable(
            this,
            node,
            &Builtins::CallableFor(Self::isolate(this), builtin::IncBlockCounter),
            0,
            FrameStateFlag::DoesNotNeedFrameState,
        )
    }

    pub unsafe fn reduce_add_lhs_is_string_constant_internalize(this: *mut Self, node: *mut Node) -> Reduction {
        let builtin = builtin::AddLhsIsStringConstantInternalizeWithVector;
        Self::change_callable(
            this,
            node,
            &Builtins::CallableFor(Self::isolate(this), builtin),
            0,
            FrameStateFlag::NeedsFrameState,
        )
    }

    pub unsafe fn reduce_add_rhs_is_string_constant_internalize(this: *mut Self, node: *mut Node) -> Reduction {
        let builtin = builtin::AddRhsIsStringConstantInternalizeWithVector;
        Self::change_callable(
            this,
            node,
            &Builtins::CallableFor(Self::isolate(this), builtin),
            0,
            FrameStateFlag::NeedsFrameState,
        )
    }

    pub unsafe fn reduce_get_import_meta_object(this: *mut Self, node: *mut Node) -> Reduction {
        NodeProperties::change_op(node, JSOperatorBuilder::get_import_meta(Self::javascript(this)));
        Reducer::changed(node)
    }

    pub unsafe fn change_with_a(
        this: *mut Self,
        node: *mut Node,
        op: *const Operator,
        a: *mut Node,
        b: *mut Node,
    ) -> Reduction {
        AdvancedReducer::relax_controls(this as *mut AdvancedReducer, node, std::ptr::null_mut::<Node>());
        Node::replace_input(node, 0, a);
        Node::replace_input(node, 1, b);
        Node::trim_input_count(node, 2);
        NodeProperties::change_op(node, op);
        Reducer::changed(node)
    }

    pub unsafe fn change_with_a_and_c(
        this: *mut Self,
        node: *mut Node,
        op: *const Operator,
        a: *mut Node,
        b: *mut Node,
        c: *mut Node,
    ) -> Reduction {
        AdvancedReducer::relax_controls(this as *mut AdvancedReducer, node, std::ptr::null_mut::<Node>());
        Node::replace_input(node, 0, a);
        Node::replace_input(node, 1, b);
        Node::replace_input(node, 2, c);
        Node::trim_input_count(node, 3);
        NodeProperties::change_op(node, op);
        Reducer::changed(node)
    }

    pub unsafe fn change_with_a_and_c_and_d(
        this: *mut Self,
        node: *mut Node,
        op: *const Operator,
        a: *mut Node,
        b: *mut Node,
        c: *mut Node,
        d: *mut Node,
    ) -> Reduction {
        AdvancedReducer::relax_controls(this as *mut AdvancedReducer, node, std::ptr::null_mut::<Node>());
        Node::replace_input(node, 0, a);
        Node::replace_input(node, 1, b);
        Node::replace_input(node, 2, c);
        Node::replace_input(node, 3, d);
        Node::trim_input_count(node, 4);
        NodeProperties::change_op(node, op);
        Reducer::changed(node)
    }

    pub unsafe fn change_callable(
        this: *mut Self,
        node: *mut Node,
        callable: *const Callable,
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
            TFGraph::zone(Self::graph(this)),
            &(*callable).descriptor(),
            stack_parameter_count,
            flags,
            Operator::properties(Node::op(node)),
            StubCallMode::CallCodeObject,
        );
        Node::insert_input(
            node,
            TFGraph::zone(Self::graph(this)),
            0,
            JSGraph::heap_constant_no_hole(
                Self::jsgraph(this),
                Handle::<HeapObject>::from_handle::<Code>((*callable).code()),
            ),
        );
        NodeProperties::change_op(node, CommonOperatorBuilder::call(Self::common(this), call_descriptor));
        Reducer::changed(node)
    }

    pub unsafe fn graph(this: *const Self) -> *mut TFGraph {
        MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph)
    }

    pub unsafe fn zone(this: *const Self) -> *mut Zone { TFGraph::zone(Self::graph(this)) }

    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { JSGraph::isolate(Self::jsgraph(this)) }

    pub unsafe fn common(this: *const Self) -> *mut CommonOperatorBuilder {
        MachineGraph::common(Self::jsgraph(this) as *const MachineGraph)
    }

    pub unsafe fn javascript(this: *const Self) -> *mut JSOperatorBuilder { JSGraph::javascript((*this).jsgraph) }

    pub unsafe fn simplified(this: *const Self) -> *mut SimplifiedOperatorBuilder {
        JSGraph::simplified(Self::jsgraph(this))
    }
}
