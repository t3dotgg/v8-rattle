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
use crate::src::codegen::machine_type::machine_representation;
use crate::src::common::globals::{branch_hint, convert_receiver_mode, speculation_mode, stub_call_mode};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::common_operator::{CommonOperatorBuilder, FrameState, branch_semantics};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::frame_states::FrameStateInfo;
use crate::src::compiler::globals::call_feedback_relation;
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducer_Editor, Reducer, Reduction};
use crate::src::compiler::heap_refs::ObjectRef;
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::js_operator::{CallFrequency, CallRuntimeParametersOf, JSCallOrConstructNode, JSOperatorBuilder};
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_matchers::{HeapObjectMatcher, ValueMatcher_Handle_HeapObject_25};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::simplified_operator::{FieldAccess, SimplifiedOperatorBuilder};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::write_barrier_kind::kMapWriteBarrier;
use crate::src::deoptimizer::deoptimize_reason::deoptimize_reason;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::Handle;
use crate::src::objects::code::Code;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::runtime::runtime::Runtime;
use crate::src::zone::zone::Zone;

impl JSIntrinsicLowering {
    pub unsafe fn ctor(
        this: *mut Self,
        editor: *mut AdvancedReducer_Editor,
        jsgraph: *mut JSGraph,
        broker: *mut JSHeapBroker,
    ) {
        *(this as *mut AdvancedReducer) = AdvancedReducer::new(editor);
        (*this).base.base.vptr = &raw const JSIntrinsicLowering_VTABLE.0.0.slots as *const rt::Table;
        (*this).jsgraph_ = jsgraph;
        (*this).broker_ = broker;
    }

    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction {
        if Node::opcode(node) != IrOpcode::kJSCallRuntime {
            return Reducer::NoChange();
        }
        let f = Runtime::FunctionForId((*CallRuntimeParametersOf(Node::op(node))).id());
        match (*f).function_id {
            Runtime::kIsBeingInterpreted => return Self::ReduceIsBeingInterpreted(this, node),
            Runtime::kMajorGCForCompilerTesting => return Self::ReduceMajorGCForCompilerTesting(this, node),
            Runtime::kTurbofanStaticAssert => return Self::ReduceTurbofanStaticAssert(this, node),
            Runtime::kVerifyType => return Self::ReduceVerifyType(this, node),
            Runtime::kCheckTurboshaftTypeOf => return Self::ReduceCheckTurboshaftTypeOf(this, node),
            _ => {}
        }
        if (*f).intrinsic_type != Runtime::INLINE {
            return Reducer::NoChange();
        }
        match (*f).function_id {
            Runtime::kInlineCopyDataProperties => return Self::ReduceCopyDataProperties(this, node),
            Runtime::kInlineCopyDataPropertiesWithExcludedPropertiesOnStack => {
                return Self::ReduceCopyDataPropertiesWithExcludedPropertiesOnStack(this, node);
            }
            Runtime::kInlineCreateIterResultObject => return Self::ReduceCreateIterResultObject(this, node),
            Runtime::kInlineGeneratorYieldResult => return Self::ReduceGeneratorYieldResult(this, node),
            Runtime::kInlineDeoptimizeNow => return Self::ReduceDeoptimizeNow(this, node),
            Runtime::kInlineGeneratorClose => return Self::ReduceGeneratorClose(this, node),
            Runtime::kInlineCreateJSGeneratorObject => return Self::ReduceCreateJSGeneratorObject(this, node),
            Runtime::kInlineAsyncFunctionAwait => return Self::ReduceAsyncFunctionAwait(this, node),
            Runtime::kInlineAsyncFunctionEnter => return Self::ReduceAsyncFunctionEnter(this, node),
            Runtime::kInlineAsyncFunctionReject => return Self::ReduceAsyncFunctionReject(this, node),
            Runtime::kInlineAsyncFunctionResolve => return Self::ReduceAsyncFunctionResolve(this, node),
            Runtime::kInlineAsyncGeneratorAwait => return Self::ReduceAsyncGeneratorAwait(this, node),
            Runtime::kInlineAsyncGeneratorReject => return Self::ReduceAsyncGeneratorReject(this, node),
            Runtime::kInlineAsyncGeneratorResolve => return Self::ReduceAsyncGeneratorResolve(this, node),
            Runtime::kInlineAsyncGeneratorYieldWithAwait => {
                return Self::ReduceAsyncGeneratorYieldWithAwait(this, node);
            }
            Runtime::kInlineGeneratorGetResumeMode => return Self::ReduceGeneratorGetResumeMode(this, node),
            Runtime::kInlineIncBlockCounter => return Self::ReduceIncBlockCounter(this, node),
            Runtime::kInlineAddLhsIsStringConstantInternalize => {
                return Self::ReduceAddLhsIsStringConstantInternalize(this, node);
            }
            Runtime::kInlineAddRhsIsStringConstantInternalize => {
                return Self::ReduceAddRhsIsStringConstantInternalize(this, node);
            }
            Runtime::kInlineGetImportMetaObject => return Self::ReduceGetImportMetaObject(this, node),
            _ => {}
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceCopyDataProperties(this: *mut Self, node: *mut Node) -> Reduction {
        Self::Change_Callable_ref(
            this,
            node,
            &Builtins::CallableFor(Self::isolate(this), builtin::CopyDataProperties),
            0,
            Self::kNeedsFrameState,
        )
    }

    pub unsafe fn ReduceCopyDataPropertiesWithExcludedPropertiesOnStack(this: *mut Self, node: *mut Node) -> Reduction {
        let input_count = (*CallRuntimeParametersOf(Node::op(node))).arity() as i32;
        let flags = Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kNeedsFrameState);
        let callable = Builtins::CallableFor(Self::isolate(this), builtin::CopyDataPropertiesWithExcludedProperties);
        let call_descriptor = Linkage::GetStubCallDescriptor(
            TFGraph::zone(Self::graph(this)),
            &callable.descriptor(),
            input_count.wrapping_sub(1),
            flags,
            Operator::properties(Node::op(node)),
            stub_call_mode::kCallCodeObject,
        );
        Node::InsertInput(
            node,
            TFGraph::zone(Self::graph(this)),
            0,
            JSGraph::HeapConstantNoHole(Self::jsgraph(this), Handle::<HeapObject>::new_T_172::<Code>(callable.code())),
        );
        Node::InsertInput(
            node,
            TFGraph::zone(Self::graph(this)),
            2,
            JSGraph::SmiConstant(Self::jsgraph(this), input_count.wrapping_sub(1)),
        );
        NodeProperties::ChangeOp(node, CommonOperatorBuilder::Call(Self::common(this), call_descriptor));
        Reducer::Changed(node)
    }

    pub unsafe fn ReduceGeneratorYieldResult(this: *mut Self, node: *mut Node) -> Reduction {
        let value = NodeProperties::GetValueInput(node, 0);
        let done = JSGraph::FalseConstant(Self::jsgraph(this)).to_Node_ptr();
        let context = NodeProperties::GetContextInput(node);
        let effect = NodeProperties::GetEffectInput(node, 0);
        Self::compiler_Change_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_Node_pt_3411b(
            this,
            node,
            JSOperatorBuilder::CreateIterResultObject(Self::javascript(this)),
            value,
            done,
            context,
            effect,
        )
    }

    pub unsafe fn ReduceCreateIterResultObject(this: *mut Self, node: *mut Node) -> Reduction {
        let value = NodeProperties::GetValueInput(node, 0);
        let done = NodeProperties::GetValueInput(node, 1);
        let context = NodeProperties::GetContextInput(node);
        let effect = NodeProperties::GetEffectInput(node, 0);
        Self::compiler_Change_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_Node_pt_3411b(
            this,
            node,
            JSOperatorBuilder::CreateIterResultObject(Self::javascript(this)),
            value,
            done,
            context,
            effect,
        )
    }

    pub unsafe fn ReduceDeoptimizeNow(this: *mut Self, node: *mut Node) -> Reduction {
        let frame_state = NodeProperties::GetFrameStateInput(node);
        let effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        let deoptimize = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Deoptimize(
                Self::common(this),
                deoptimize_reason::kDeoptimizeNow,
                &FeedbackSource::new(),
            ),
            frame_state,
            effect,
            control,
        );
        AdvancedReducer::MergeControlToEnd(
            this as *mut AdvancedReducer,
            Self::graph(this),
            Self::common(this),
            deoptimize,
        );
        Node::TrimInputCount(node, 0);
        NodeProperties::ChangeOp(node, CommonOperatorBuilder::Dead(Self::common(this)));
        Reducer::Changed(node)
    }

    pub unsafe fn ReduceCreateJSGeneratorObject(this: *mut Self, node: *mut Node) -> Reduction {
        let closure = NodeProperties::GetValueInput(node, 0);
        let receiver = NodeProperties::GetValueInput(node, 1);
        let context = NodeProperties::GetContextInput(node);
        let effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        let frame_state = FrameState::new(NodeProperties::GetFrameStateInput(node));
        let op = JSOperatorBuilder::CreateGeneratorObject(
            Self::javascript(this),
            FrameStateInfo::bytecode_array(frame_state.frame_state_info()).ToHandleChecked(),
        );
        let create_generator = TFGraph::NewNode_Node_ptr_c7fb(
            Self::graph(this),
            op,
            closure,
            receiver,
            context,
            frame_state,
            effect,
            control,
        );
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            create_generator,
            create_generator,
            std::ptr::null_mut::<Node>(),
        );
        Reducer::Changed(create_generator)
    }

    pub unsafe fn ReduceGeneratorClose(this: *mut Self, node: *mut Node) -> Reduction {
        let generator = NodeProperties::GetValueInput(node, 0);
        let effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        let closed = JSGraph::ConstantNoHole(Self::jsgraph(this), JSGeneratorObject::kGeneratorClosed as f64);
        let undefined = JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr();
        let op = SimplifiedOperatorBuilder::StoreField(
            Self::simplified(this),
            &AccessBuilder::ForJSGeneratorObjectContinuation(),
            true,
        );
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            undefined,
            node,
            std::ptr::null_mut::<Node>(),
        );
        NodeProperties::RemoveType(node);
        Self::compiler_Change_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_Node_pt_3411b(
            this, node, op, generator, closed, effect, control,
        )
    }

    pub unsafe fn ReduceAsyncFunctionAwait(this: *mut Self, node: *mut Node) -> Reduction {
        NodeProperties::ChangeOp(node, JSOperatorBuilder::AsyncFunctionAwait(Self::javascript(this)));
        Reducer::Changed(node)
    }

    pub unsafe fn ReduceAsyncFunctionEnter(this: *mut Self, node: *mut Node) -> Reduction {
        NodeProperties::ChangeOp(node, JSOperatorBuilder::AsyncFunctionEnter(Self::javascript(this)));
        Reducer::Changed(node)
    }

    pub unsafe fn ReduceAsyncFunctionReject(this: *mut Self, node: *mut Node) -> Reduction {
        AdvancedReducer::RelaxControls(this as *mut AdvancedReducer, node, std::ptr::null_mut::<Node>());
        NodeProperties::ChangeOp(node, JSOperatorBuilder::AsyncFunctionReject(Self::javascript(this)));
        Reducer::Changed(node)
    }

    pub unsafe fn ReduceAsyncFunctionResolve(this: *mut Self, node: *mut Node) -> Reduction {
        AdvancedReducer::RelaxControls(this as *mut AdvancedReducer, node, std::ptr::null_mut::<Node>());
        NodeProperties::ChangeOp(node, JSOperatorBuilder::AsyncFunctionResolve(Self::javascript(this)));
        Reducer::Changed(node)
    }

    pub unsafe fn ReduceAsyncGeneratorAwait(this: *mut Self, node: *mut Node) -> Reduction {
        Self::Change_Callable_ref(
            this,
            node,
            &Builtins::CallableFor(Self::isolate(this), builtin::AsyncGeneratorAwait),
            0,
            Self::kNeedsFrameState,
        )
    }

    pub unsafe fn ReduceAsyncGeneratorReject(this: *mut Self, node: *mut Node) -> Reduction {
        Self::Change_Callable_ref(
            this,
            node,
            &Builtins::CallableFor(Self::isolate(this), builtin::AsyncGeneratorReject),
            0,
            Self::kNeedsFrameState,
        )
    }

    pub unsafe fn ReduceAsyncGeneratorResolve(this: *mut Self, node: *mut Node) -> Reduction {
        Self::Change_Callable_ref(
            this,
            node,
            &Builtins::CallableFor(Self::isolate(this), builtin::AsyncGeneratorResolve),
            0,
            Self::kNeedsFrameState,
        )
    }

    pub unsafe fn ReduceAsyncGeneratorYieldWithAwait(this: *mut Self, node: *mut Node) -> Reduction {
        Self::Change_Callable_ref(
            this,
            node,
            &Builtins::CallableFor(Self::isolate(this), builtin::AsyncGeneratorYieldWithAwait),
            0,
            Self::kNeedsFrameState,
        )
    }

    pub unsafe fn ReduceGeneratorGetResumeMode(this: *mut Self, node: *mut Node) -> Reduction {
        let generator = NodeProperties::GetValueInput(node, 0);
        let effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        let op = SimplifiedOperatorBuilder::LoadField(
            Self::simplified(this),
            &AccessBuilder::ForJSGeneratorObjectResumeMode(),
        );
        Self::compiler_Change_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_Node_pt_0d728(
            this, node, op, generator, effect, control,
        )
    }

    pub unsafe fn ReduceIsInstanceType(this: *mut Self, node: *mut Node, instance_type: InstanceType) -> Reduction {
        // if (%_IsSmi(value)) {
        //   return false;
        // } else {
        //   return %_GetInstanceType(%_GetMap(value)) == instance_type;
        // }
        let value = NodeProperties::GetValueInput(node, 0);
        let effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        let check = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            SimplifiedOperatorBuilder::ObjectIsSmi(Self::simplified(this)),
            value,
        );
        let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kNone, branch_semantics::kUnspecified),
            check,
            control,
        );
        let if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfTrue(Self::common(this)),
            branch,
        );
        let etrue = effect;
        let vtrue = JSGraph::FalseConstant(Self::jsgraph(this)).to_Node_ptr();
        let if_false = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            branch,
        );
        let mut efalse = effect;
        let map: *mut Node = {
            let mut t_1 = rt::room!(FieldAccess);
            efalse = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                SimplifiedOperatorBuilder::LoadField(Self::simplified(this), {
                    t_1 = AccessBuilder::ForMap(
                        kMapWriteBarrier,
                        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    );
                    &raw const t_1
                }),
                value,
                efalse,
                if_false,
            );
            efalse
        };
        let map_instance_type: *mut Node = {
            let mut t_2 = rt::room!(FieldAccess);
            efalse = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                SimplifiedOperatorBuilder::LoadField(Self::simplified(this), {
                    t_2 = AccessBuilder::ForMapInstanceType();
                    &raw const t_2
                }),
                map,
                efalse,
                if_false,
            );
            efalse
        };
        let vfalse = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this)),
            map_instance_type,
            JSGraph::ConstantNoHole(Self::jsgraph(this), instance_type as f64),
        );
        let merge = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Merge(Self::common(this), 2),
            if_true,
            if_false,
        );
        // Replace all effect uses of {node} with the {ephi}.
        let ephi = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
            etrue,
            efalse,
            merge,
        );
        AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, node, node, ephi, merge);
        // Turn the {node} into a Phi.
        Self::compiler_Change_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_Node_pt_0d728(
            this,
            node,
            CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kTagged, 2),
            vtrue,
            vfalse,
            merge,
        )
    }

    pub unsafe fn ReduceIsJSReceiver(this: *mut Self, node: *mut Node) -> Reduction {
        Self::Change(this, node, SimplifiedOperatorBuilder::ObjectIsReceiver(Self::simplified(this)))
    }

    pub unsafe fn ReduceMajorGCForCompilerTesting(this: *mut Self, node: *mut Node) -> Reduction {
        let effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        // Removing all inputs and re-inserting the effect/control input in order to
        // remove all value inputs.
        Node::TrimInputCount(node, 0);
        Node::AppendInput(node, Self::zone(this), effect);
        Node::AppendInput(node, Self::zone(this), control);
        NodeProperties::ChangeOp(node, CommonOperatorBuilder::MajorGCForCompilerTesting(Self::common(this)));
        // Replacing value uses of {node} by uses of UndefinedConstant, since
        // MajorGCForCompilerTesting doesn't return anything.
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            JSGraph::UndefinedConstant((*this).jsgraph_).to_Node_ptr(),
            node,
            node,
        );
        Reducer::Changed(node)
    }

    pub unsafe fn ReduceTurbofanStaticAssert(this: *mut Self, node: *mut Node) -> Reduction {
        let value = NodeProperties::GetValueInput(node, 0);
        let effect = NodeProperties::GetEffectInput(node, 0);
        let assert_ = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::StaticAssert(Self::common(this), c"%TurbofanStaticAssert".as_ptr()),
            value,
            effect,
        );
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            node,
            assert_,
            std::ptr::null_mut::<Node>(),
        );
        Reducer::Changed(JSGraph::UndefinedConstant((*this).jsgraph_).to_Node_ptr())
    }

    pub unsafe fn ReduceVerifyType(this: *mut Self, node: *mut Node) -> Reduction {
        let value = NodeProperties::GetValueInput(node, 0);
        let mut effect = NodeProperties::GetEffectInput(node, 0);
        effect = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::VerifyType(Self::simplified(this)),
            value,
            effect,
        );
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            value,
            effect,
            std::ptr::null_mut::<Node>(),
        );
        Reducer::Changed(effect)
    }

    pub unsafe fn ReduceCheckTurboshaftTypeOf(this: *mut Self, node: *mut Node) -> Reduction {
        let value = Node::InputAt(node, 0);
        if !(*v8_flags.p()).turboshaft.to_bool() {
            AdvancedReducer::RelaxEffectsAndControls(this as *mut AdvancedReducer, node);
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                value,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return Reducer::Changed(value);
        }
        let pattern = Node::InputAt(node, 1);
        let effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        let check = TFGraph::NewNode_Node_ptr_7d0a(
            Self::graph(this),
            SimplifiedOperatorBuilder::CheckTurboshaftTypeOf(Self::simplified(this)),
            value,
            pattern,
            effect,
            control,
        );
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            value,
            check,
            std::ptr::null_mut::<Node>(),
        );
        Reducer::Changed(value)
    }

    pub unsafe fn ReduceIsBeingInterpreted(this: *mut Self, node: *mut Node) -> Reduction {
        AdvancedReducer::RelaxEffectsAndControls(this as *mut AdvancedReducer, node);
        Reducer::Changed(JSGraph::FalseConstant((*this).jsgraph_).to_Node_ptr())
    }

    pub unsafe fn Change(this: *mut Self, node: *mut Node, op: *const Operator) -> Reduction {
        // Replace all effect uses of {node} with the effect dependency.
        AdvancedReducer::RelaxEffectsAndControls(this as *mut AdvancedReducer, node);
        // Remove the inputs corresponding to context, effect and control.
        NodeProperties::RemoveNonValueInputs(node);
        // Finally update the operator to the new one.
        NodeProperties::ChangeOp(node, op);
        Reducer::Changed(node)
    }

    pub unsafe fn ReduceToLength(this: *mut Self, node: *mut Node) -> Reduction {
        NodeProperties::ChangeOp(node, JSOperatorBuilder::ToLength(Self::javascript(this)));
        Reducer::Changed(node)
    }

    pub unsafe fn ReduceToObject(this: *mut Self, node: *mut Node) -> Reduction {
        NodeProperties::ChangeOp(node, JSOperatorBuilder::ToObject(Self::javascript(this)));
        Reducer::Changed(node)
    }

    pub unsafe fn ReduceToString(this: *mut Self, node: *mut Node) -> Reduction {
        // ToString is unnecessary if the input is a string.
        let m = HeapObjectMatcher::new(NodeProperties::GetValueInput(node, 0));
        if ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(&raw const m.base)
            && ObjectRef::IsString(&HeapObjectMatcher::Ref(&raw const m, Self::broker(this)).base)
        {
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                m.base.base.node(),
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::Replace(m.base.base.node());
        }
        NodeProperties::ChangeOp(node, JSOperatorBuilder::ToString(Self::javascript(this)));
        Reducer::Changed(node)
    }

    pub unsafe fn ReduceCall(this: *mut Self, node: *mut Node) -> Reduction {
        let arity = (*CallRuntimeParametersOf(Node::op(node))).arity() as i32;
        let feedback = JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr();
        Node::InsertInput(node, TFGraph::zone(Self::graph(this)), arity, feedback);
        NodeProperties::ChangeOp(
            node,
            JSOperatorBuilder::Call(
                Self::javascript(this),
                JSCallOrConstructNode::ArityForArgc(
                    arity.wrapping_sub(JSIntrinsicLowering_ReduceCall_kTargetAndReceiver),
                ) as usize,
                &CallFrequency::new(),
                &FeedbackSource::new(),
                convert_receiver_mode::kAny,
                speculation_mode::kDisallowSpeculation,
                call_feedback_relation::kUnrelated,
            ),
        );
        Reducer::Changed(node)
    }
}

pub const JSIntrinsicLowering_ReduceCall_kTargetAndReceiver: i32 = 2;

impl JSIntrinsicLowering {
    pub unsafe fn ReduceIncBlockCounter(this: *mut Self, node: *mut Node) -> Reduction {
        Self::Change_Callable_ref(
            this,
            node,
            &Builtins::CallableFor(Self::isolate(this), builtin::IncBlockCounter),
            0,
            Self::kDoesNotNeedFrameState,
        )
    }

    pub unsafe fn ReduceAddLhsIsStringConstantInternalize(this: *mut Self, node: *mut Node) -> Reduction {
        let builtin = builtin::AddLhsIsStringConstantInternalizeWithVector;
        Self::Change_Callable_ref(
            this,
            node,
            &Builtins::CallableFor(Self::isolate(this), builtin),
            0,
            Self::kNeedsFrameState,
        )
    }

    pub unsafe fn ReduceAddRhsIsStringConstantInternalize(this: *mut Self, node: *mut Node) -> Reduction {
        let builtin = builtin::AddRhsIsStringConstantInternalizeWithVector;
        Self::Change_Callable_ref(
            this,
            node,
            &Builtins::CallableFor(Self::isolate(this), builtin),
            0,
            Self::kNeedsFrameState,
        )
    }

    pub unsafe fn ReduceGetImportMetaObject(this: *mut Self, node: *mut Node) -> Reduction {
        NodeProperties::ChangeOp(node, JSOperatorBuilder::GetImportMeta(Self::javascript(this)));
        Reducer::Changed(node)
    }

    pub unsafe fn Change_Node_ptr_Operator_ptr_Node_ptr_Node_ptr(
        this: *mut Self,
        node: *mut Node,
        op: *const Operator,
        a: *mut Node,
        b: *mut Node,
    ) -> Reduction {
        AdvancedReducer::RelaxControls(this as *mut AdvancedReducer, node, std::ptr::null_mut::<Node>());
        Node::ReplaceInput(node, 0, a);
        Node::ReplaceInput(node, 1, b);
        Node::TrimInputCount(node, 2);
        NodeProperties::ChangeOp(node, op);
        Reducer::Changed(node)
    }

    pub unsafe fn compiler_Change_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_Node_pt_0d728(
        this: *mut Self,
        node: *mut Node,
        op: *const Operator,
        a: *mut Node,
        b: *mut Node,
        c: *mut Node,
    ) -> Reduction {
        AdvancedReducer::RelaxControls(this as *mut AdvancedReducer, node, std::ptr::null_mut::<Node>());
        Node::ReplaceInput(node, 0, a);
        Node::ReplaceInput(node, 1, b);
        Node::ReplaceInput(node, 2, c);
        Node::TrimInputCount(node, 3);
        NodeProperties::ChangeOp(node, op);
        Reducer::Changed(node)
    }

    pub unsafe fn compiler_Change_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_Node_pt_3411b(
        this: *mut Self,
        node: *mut Node,
        op: *const Operator,
        a: *mut Node,
        b: *mut Node,
        c: *mut Node,
        d: *mut Node,
    ) -> Reduction {
        AdvancedReducer::RelaxControls(this as *mut AdvancedReducer, node, std::ptr::null_mut::<Node>());
        Node::ReplaceInput(node, 0, a);
        Node::ReplaceInput(node, 1, b);
        Node::ReplaceInput(node, 2, c);
        Node::ReplaceInput(node, 3, d);
        Node::TrimInputCount(node, 4);
        NodeProperties::ChangeOp(node, op);
        Reducer::Changed(node)
    }

    pub unsafe fn Change_Callable_ref(
        this: *mut Self,
        node: *mut Node,
        callable: *const Callable,
        stack_parameter_count: i32,
        frame_state_flag: JSIntrinsicLowering_FrameStateFlag,
    ) -> Reduction {
        let flags = Flags::<u32, u32>::base_new_T_a7beb(if frame_state_flag == Self::kNeedsFrameState {
            CallDescriptor::kNeedsFrameState
        } else {
            CallDescriptor::kNoFlags
        });
        let call_descriptor = Linkage::GetStubCallDescriptor(
            TFGraph::zone(Self::graph(this)),
            &(*callable).descriptor(),
            stack_parameter_count,
            flags,
            Operator::properties(Node::op(node)),
            stub_call_mode::kCallCodeObject,
        );
        Node::InsertInput(
            node,
            TFGraph::zone(Self::graph(this)),
            0,
            JSGraph::HeapConstantNoHole(
                Self::jsgraph(this),
                Handle::<HeapObject>::new_T_172::<Code>((*callable).code()),
            ),
        );
        NodeProperties::ChangeOp(node, CommonOperatorBuilder::Call(Self::common(this), call_descriptor));
        Reducer::Changed(node)
    }

    pub unsafe fn graph(this: *const Self) -> *mut TFGraph {
        MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph)
    }

    pub unsafe fn zone(this: *const Self) -> *mut Zone { TFGraph::zone(Self::graph(this)) }

    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { JSGraph::isolate(Self::jsgraph(this)) }

    pub unsafe fn common(this: *const Self) -> *mut CommonOperatorBuilder {
        MachineGraph::common(Self::jsgraph(this) as *const MachineGraph)
    }

    pub unsafe fn javascript(this: *const Self) -> *mut JSOperatorBuilder { JSGraph::javascript((*this).jsgraph_) }

    pub unsafe fn simplified(this: *const Self) -> *mut SimplifiedOperatorBuilder {
        JSGraph::simplified(Self::jsgraph(this))
    }
}

// Lowers certain JS-level runtime calls.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSIntrinsicLowering {
    pub base: AdvancedReducer,
    pub jsgraph_: *mut JSGraph,
    pub broker_: *mut JSHeapBroker,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSIntrinsicLowering_vtable {
    pub destroy: unsafe fn(*mut JSIntrinsicLowering),
    pub delete: unsafe fn(*mut JSIntrinsicLowering),
    pub reducer_name: unsafe fn(*const JSIntrinsicLowering) -> *const i8,
    pub Finalize: unsafe fn(*mut JSIntrinsicLowering),
    pub Reduce: unsafe fn(*mut JSIntrinsicLowering, *mut Node) -> Reduction,
}

pub static JSIntrinsicLowering_VTABLE: rt::Const<(rt::VTable<JSIntrinsicLowering_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JSIntrinsicLowering_vtable {
            destroy: JSIntrinsicLowering::dtor,
            delete: |p0| unsafe {
                JSIntrinsicLowering::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: JSIntrinsicLowering::reducer_name,
            Finalize: |p0| unsafe { Reducer::Finalize(p0 as *mut Reducer) },
            Reduce: JSIntrinsicLowering::Reduce,
        },
    },));

impl JSIntrinsicLowering {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AdvancedReducer::dtor(this as *mut AdvancedReducer); }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"JSIntrinsicLowering".as_ptr() }
}

pub type JSIntrinsicLowering_FrameStateFlag = u32;
impl JSIntrinsicLowering {
    pub const kNeedsFrameState: JSIntrinsicLowering_FrameStateFlag = 0;
    pub const kDoesNotNeedFrameState: JSIntrinsicLowering_FrameStateFlag = 1;

    #[inline]
    pub unsafe fn jsgraph(this: *const Self) -> *mut JSGraph { (*this).jsgraph_ }

    #[inline]
    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker { (*this).broker_ }
}
