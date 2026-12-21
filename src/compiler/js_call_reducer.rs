// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/js-call-reducer.cc, src/compiler/js-call-reducer.h

use std::ptr;
use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_fast_api_calls::{CFunctionInfo, c_type_info_type};
use crate::include::v8_internal::{SMI_MAX_VALUE, is64};
use crate::lib::algorithm::{all_of_3, find};
use crate::lib::functional::{__policy_storage, function, function_2, function_3, function_40, function_6};
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, OptionalMoveBaseFnFunction_21, optional, optional_3};
use crate::lib::ostream::{ostream, shl, shl_2};
use crate::lib::set::{SetElementsKind, SetNodeAllocator};
use crate::lib::string::string;
use crate::lib::tree::ne_tree_const_iterator;
use crate::lib::tuple::tie_with_2_args;
use crate::lib::unordered_set::UnorderedSetNodeAllocator;
use crate::lib::utility::{make_pair, pair};
use crate::lib::vector::vector;
use crate::src::api::api::ApiFunction;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_2, BitField};
use crate::src::base::flags::{BytecodeGraphBuilderFlags, CheckMapsFlags, Flags, bitand_4};
use crate::src::base::logging::{check, unreachable, v8_fatal};
use crate::src::base::macros::{Use, arraysize_2, use_};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::builtins::builtins_promise::PromiseBuiltins;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::callable::Callable;
use crate::src::codegen::external_reference::{ExternalReference, ExternalReferenceType};
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::tnode::{
    MACHINE_REPRESENTATION_OF_VALUE_3, PHI_MACHINE_REPRESENTATION_OF_NUMBER, PHI_MACHINE_REPRESENTATION_OF_OBJECT,
    PHI_MACHINE_REPRESENTATION_OF_STRING, SloppyTNode, TNode, UintPtrT, Word32T,
};
use crate::src::common::globals::{
    AllocationHint, AllocationType, ArgvMode, BranchHint, CollectionKind, ConvertReceiverMode, CreateArgumentsType,
    EXTERNAL_BIGINT64_ARRAY, EXTERNAL_BIG_UINT64_ARRAY, EXTERNAL_FLOAT16_ARRAY, EXTERNAL_FLOAT32_ARRAY,
    EXTERNAL_FLOAT64_ARRAY, EXTERNAL_INT16_ARRAY, EXTERNAL_INT32_ARRAY, EXTERNAL_INT8_ARRAY, EXTERNAL_UINT16_ARRAY,
    EXTERNAL_UINT32_ARRAY, EXTERNAL_UINT8_ARRAY, EXTERNAL_UINT8_CLAMPED_ARRAY, ExternalArrayType, IterationKind,
    ScopeType, SilenceNanMode, SpeculationMode, StubCallMode, TypedArrayAccessMode, WhereToStart, js_parameter_count,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::simplified_operator;
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::access_info::{AccessInfoFactory, PropertyAccessInfo};
use crate::src::compiler::allocation_builder::AllocationBuilder;
use crate::src::compiler::common_operator::{BranchSemantics, CommonOperatorBuilder, FrameState, SparseInputMask};
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::fast_api_calls::get_fast_api_call_target;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::frame_states::{
    ContinuationFrameStateMode, FrameStateType, OutputFrameStateCombine,
    create_generic_lazy_deopt_continuation_frame_state, create_inlined_api_function_frame_state,
    create_java_script_builtin_continuation_frame_state, create_stub_builtin_continuation_frame_state,
};
use crate::src::compiler::globals::{CallFeedbackRelation, external_array_element_size};
use crate::src::compiler::graph_assembler::{
    CatchScope, GraphAssemblerDynamicLabel, GraphAssemblerLabel, GraphAssemblerLabel0, GraphAssemblerLoopScope,
    IfBuilder0, IfBuilder1, JSGraphAssembler, LoopScopeInternal, LoopScopeInternalTagged,
};
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, Reducer, Reduction};
use crate::src::compiler::heap_refs::{
    AccessMode, CFunctionInfoWithDetails, FeedbackCellRef, FunctionTemplateInfoRef, JSFunctionRef, MapRef,
    NativeContextRef, ObjectRef, OptionalAllocationSiteRef, OptionalHeapObjectRef, OptionalJSObjectRef,
    OptionalObjectRef, OptionalSharedFunctionInfoRef, SharedFunctionInfoRef, StringRef,
};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::{JSHeapBroker, make_ref_handle};
use crate::src::compiler::js_operator::{
    CallFrequency, ForInMode, JSCallNode, JSCallOrConstructNode, JSCallWithArrayLikeNode,
    JSCallWithArrayLikeOrSpreadNode, JSCallWithSpreadNode, JSConstructForwardAllArgsNode, JSConstructNode,
    JSConstructWithArrayLikeNode, JSConstructWithSpreadNode, JSCreateClosureNode, JSCreateLiteralOpNode,
    JSForInNextNode, JSOperatorBuilder, ToObjectMode, call_parameters_of, create_arguments_type_of,
    create_array_iterator_parameters_of, create_bound_function_parameters_of, create_collection_iterator_parameters_of,
    to_object_mode_of,
};
use crate::src::compiler::linkage::{CallDescriptor, CallDescriptorFlag, Linkage};
use crate::src::compiler::map_inference::MapInference;
use crate::src::compiler::node::{Control, Effect, Node};
use crate::src::compiler::node_matchers::{HeapObjectMatcher, NumberMatcher, ValueMatcher};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::{IrOpcode, IrOpcodeValue};
use crate::src::compiler::operator::{Operator, OperatorProperty, bitor};
use crate::src::compiler::simplified_operator::{
    BigIntOperationHint, CheckMapsFlag, ElementAccess, FastApiCallFunction, FastApiCallNode, FieldAccess,
    NumberOperationHint, SimplifiedOperatorBuilder, check_bounds_flag, feedback_cell_of, field_access_of,
};
use crate::src::compiler::state_values_utils::StateValuesAccess;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::type_cache::TypeCache;
use crate::src::compiler::use_info::UseInfo;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::small_vector::{INLINE_SIZE_1, INLINE_SIZE_16, INLINE_SIZE_4};
use crate::src::copies::lib::ostream::{
    endl_plain, shl_context_ref, shl_feedback_cell_ref, shl_function_template_info_ref, shl_map_ref,
    shl_shared_function_info_ref, shl_string_2,
};
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2};
use crate::src::heap::factory::Factory;
use crate::src::ic::call_optimization::HolderLookup;
use crate::src::numbers::conversions::double_to_int32;
use crate::src::objects::arguments::{JSSloppyArgumentsObject, JSStrictArgumentsObject};
use crate::src::objects::casting::try_cast_tagged_union;
use crate::src::objects::code::Code;
use crate::src::objects::contexts::{Context, ContextField};
use crate::src::objects::elements_kind::{
    ElementsKind, elements_kind_to_shift_size, get_holey_elements_kind, get_packed_elements_kind,
    is_double_elements_kind, is_holey_elements_kind, is_rab_gsab_typed_array_elements_kind, is_smi_elements_kind,
    is_smi_or_object_elements_kind, is_typed_array_elements_kind, union_elements_kind_upto_packedness,
    union_elements_kind_upto_size,
};
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::function_kind::is_class_constructor;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::{
    InstanceType, is_js_function_or_bound_function_or_wrapped_function, is_js_map_iterator, is_js_set_iterator,
};
use crate::src::objects::internal_index::{InternalIndex, InternalIndexRange};
use crate::src::objects::intl_objects::{CompareStringsOptions, Intl};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSArrayBufferView, JSTypedArray};
use crate::src::objects::js_function::{JSFunction, JSFunctionOrBoundFunctionOrWrappedFunction};
use crate::src::objects::js_generator::{JSGeneratorObject, ResumeMode};
use crate::src::objects::js_objects::{JSDateFieldIndex, JSObject};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{CastTraitsWasmExportedFunctionData, Object, is_special_receiver_instance_type};
use crate::src::objects::oddball::{Boolean, Undefined};
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashSet, OrderedHashTable};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{SeqTwoByteString, String};
use crate::src::objects::tagged::Tagged;
use crate::src::objects::union::Number;
use crate::src::runtime::runtime::FunctionId;
use crate::src::sandbox::check::sbxcheck_ge;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::BytecodeOffset;
use crate::src::wasm::value_type::{CanonicalSig, WASM_EXTERN_REF, WASM_F32, WASM_F64, WASM_I32, WASM_I64};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_objects::{
    METHOD_WRAPPER_CONTEXT_SLOT, WasmExportedFunctionData, WasmInternalFunction, WasmTrustedInstanceData,
};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::src::zone::zone_containers::{NodeVector, ZoneVector};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::common::globals::CallFeedbackContent, src::compiler::heap_refs::eq_object_ref};

/// Performs strength reduction on {JSConstruct} and {js_call} nodes,
/// which might allow inlining or other optimizations to be performed afterwards.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducer {
    pub base: AdvancedReducer,
    pub jsgraph: Ptr<JSGraph>,
    pub broker: Ptr<JSHeapBroker>,
    pub temp_zone: Ptr<Zone>,
    pub flags: Flags<JSCallReducerFlag, u32>,
    pub waitlist: SetNodeAllocator,
    /// True while the nodes of the waitlist are reduced.
    pub finalizing: bool,
    /// For preventing infinite recursion via ReduceJSCallWithArrayLikeOrSpread.
    pub generated_calls_with_array_like_or_spread: UnorderedSetNodeAllocator,
    pub wasm_native_module_for_inlining: Ptr<NativeModule>,
}

rt::derives!(JSCallReducer, base: AdvancedReducer);

impl JSCallReducer {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.generated_calls_with_array_like_or_spread.destroy();
        self.waitlist.destroy();
        AdvancedReducer::destroy(self);
    }
}

/// Flags that control the mode of operation.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum JSCallReducerFlag {
    NoFlags = 0,
    BailoutOnUninitialized = 1 << 0,
    InlineJSToWasmCalls = 1 << 1,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ArrayIteratorKind {
    ArrayLike,
    TypedArray,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StringIndexOfIncludesVariant {
    Includes,
    IndexOf,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DataViewAccess {
    Get,
    Set,
}

impl JSCallReducer {
    #[inline]
    pub unsafe fn construct(
        &self,
        editor: Ptr<AdvancedReducerEditor>,
        jsgraph: Ptr<JSGraph>,
        broker: Ptr<JSHeapBroker>,
        temp_zone: Ptr<Zone>,
        flags: Flags<JSCallReducerFlag, u32>,
    ) {
        *self.p().cast::<AdvancedReducer>().m() = AdvancedReducer::new(editor);
        self.m().vptr = Ptr::new(rt::table!(JS_CALL_REDUCER_VTABLE));
        self.m().jsgraph = jsgraph;
        self.m().broker = broker;
        self.m().temp_zone = temp_zone;
        self.m().flags = flags;
        self.waitlist.construct();
        self.m().finalizing = false;
        self.m().generated_calls_with_array_like_or_spread = UnorderedSetNodeAllocator::new();
        self.m().wasm_native_module_for_inlining = Ptr::null();
    }

    /// Max string length for inlining entire match sequence for
    /// String.prototype.startsWith in JSCallReducer.
    pub const MAX_INLINE_MATCH_SEQUENCE: i32 = 3;

    #[inline]
    pub unsafe fn reducer_name(&self) -> Ptr<i8> { c"JSCallReducer".p() }

    /// JSCallReducer outsources much work to a graph assembler.
    #[inline]
    pub unsafe fn revisit_for_graph_assembler(&self, node: Ptr<Node>) { self.revisit(node); }

    #[inline]
    pub unsafe fn zone_for_graph_assembler(&self) -> Ptr<Zone> { self.temp_zone() }

    #[inline]
    pub unsafe fn js_graph_for_graph_assembler(&self) -> Ptr<JSGraph> { self.jsgraph() }

    #[inline]
    pub unsafe fn has_js_wasm_calls(&self) -> bool { !self.wasm_native_module_for_inlining.is_null() }

    #[inline]
    pub unsafe fn wasm_native_module_for_inlining(&self) -> Ptr<NativeModule> { self.wasm_native_module_for_inlining }

    #[inline]
    pub unsafe fn broker(&self) -> Ptr<JSHeapBroker> { self.broker }

    #[inline]
    pub unsafe fn jsgraph(&self) -> Ptr<JSGraph> { self.jsgraph }

    #[inline]
    pub unsafe fn temp_zone(&self) -> Ptr<Zone> { self.temp_zone }

    #[inline]
    pub unsafe fn flags(&self) -> Flags<JSCallReducerFlag, u32> { self.flags }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerVtable {
    pub destroy: unsafe fn(*mut JSCallReducer),
    pub delete: unsafe fn(*mut JSCallReducer),
    pub reducer_name: unsafe fn(*const JSCallReducer) -> *const i8,
    pub finalize: unsafe fn(*mut JSCallReducer),
    pub reduce: unsafe fn(*mut JSCallReducer, *mut Node) -> Reduction,
}

impl rt::Destroy for JSCallReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSCallReducer) { JSCallReducer::destroy(&*this) }
}

pub static JS_CALL_REDUCER_VTABLE: rt::Const<(rt::VTable<JSCallReducerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSCallReducerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        reducer_name: |p0| unsafe { (*p0).reducer_name().raw() as *const i8 },
        finalize: |p0| unsafe { (*p0).finalize() },
        reduce: |p0, p1| unsafe { (*p0).reduce(Ptr::new(p1)) },
    },
},));

// Shorter lambda declarations with less visual clutter.

/// Optional integer positions treat an omitted or known undefined value as 0.
pub unsafe fn get_argument_or_zero_if_undefined(call: Ptr<JSCallNode>, index: i32, jsgraph: Ptr<JSGraph>) -> Ptr<Node> {
    let argument =
        JSCallOrConstructNode::argument_or(&*call, index, TNode::from_t_node_number(jsgraph.zero_constant()))
            .to_node_ptr();
    if argument == jsgraph.undefined_constant().to_node_ptr() {
        jsgraph.zero_constant().to_node_ptr()
    } else {
        argument
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssembler {
    pub base: JSGraphAssembler,
    pub dependencies: Ptr<CompilationDependencies>,
    pub node: Ptr<Node>,
}

rt::derives!(JSCallReducerAssembler, base: JSGraphAssembler);

impl JSCallReducerAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { JSGraphAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryCatchBuilder0 {
    pub gasm: Ptr<JSCallReducerAssembler>,
    pub try_body: function_6,
}

impl TryCatchBuilder0 {
    #[inline]
    pub unsafe fn new(gasm: Ptr<JSCallReducerAssembler>, try_body: Ptr<function_6>) -> Self {
        Self { gasm, try_body: function_6::new_copy(try_body) }
    }

    #[inline]
    pub unsafe fn catch(&self, catch_body: Ptr<function<*const __policy_storage, *mut TNode<Object>>>) {
        let mut handler_exception = TNode::<Object>::new();
        let mut handler_effect = Effect::new(Ptr::null());
        let mut handler_control = Control::new(Ptr::null());
        rt::local!(GraphAssemblerLabel0, continuation = self.gasm.make_label());
        // Try.
        {
            rt::object!(mut catch_scope = CatchScope::inner(self.gasm.temp_zone(), self.gasm.cast()));
            self.try_body.call();
            self.gasm.goto_graph_assembler_label(continuation);
            catch_scope.merge_exceptional_paths(handler_exception.p(), handler_effect.p(), handler_control.p());
        }
        // Catch.
        self.gasm.initialize_effect_control(handler_effect.to_node_ptr(), handler_control.to_node_ptr());
        catch_body.call_2(handler_exception);
        self.gasm.goto_graph_assembler_label(continuation);
        self.gasm.bind_0(continuation);
    }
}

impl rt::Destroy for TryCatchBuilder0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut TryCatchBuilder0) { TryCatchBuilder0::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForBuilder0 {
    pub gasm: Ptr<JSGraphAssembler>,
    pub initial_value: TNode<Number>,
    pub cond: function_2<*mut TNode<Number>, TNode<Boolean>>,
    pub step: function_2<*mut TNode<Number>, TNode<Number>>,
}

impl ForBuilder0 {
    #[inline]
    pub unsafe fn new(
        gasm: Ptr<JSGraphAssembler>,
        initial_value: TNode<Number>,
        cond: Ptr<function_2<*mut TNode<Number>, TNode<Boolean>>>,
        step: Ptr<function_2<*mut TNode<Number>, TNode<Number>>>,
    ) -> Self {
        Self { gasm, initial_value, cond: function_2::new_copy(cond), step: function_2::new_copy(step) }
    }

    #[inline]
    pub unsafe fn do_(&self, body: Ptr<function<*const __policy_storage, *mut TNode<Number>>>) {
        rt::local!(GraphAssemblerLabel0, loop_exit = self.gasm.make_label());
        {
            rt::object!(loop_scope = GraphAssemblerLoopScope::<LoopScopeInternal, 1>::construct(self.gasm.cast()));
            let loop_header = loop_scope.loop_header_label();
            rt::local!(GraphAssemblerLabel0, loop_body = self.gasm.make_label());
            self.gasm.goto::<TNode<Number>>(loop_header, self.initial_value);
            self.gasm.bind::<1>(loop_header);
            let i = loop_header.phi_at_as::<Number>(0);
            self.gasm.branch_with_hint_node(self.cond.call(i).to_node_ptr(), loop_body, loop_exit, BranchHint::True);
            self.gasm.bind_0(loop_body);
            body.call_2(i);
            self.gasm.goto::<TNode<Number>>(loop_header, self.step.call(i));
        }
        self.gasm.bind_0(loop_exit);
    }
}

impl rt::Destroy for ForBuilder0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ForBuilder0) { ForBuilder0::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForBuilder1 {
    pub gasm: Ptr<JSGraphAssembler>,
    pub initial_value: TNode<Number>,
    pub cond: function_2<*mut TNode<Number>, TNode<Boolean>>,
    pub step: function_2<*mut TNode<Number>, TNode<Number>>,
    pub body: function_40,
    pub initial_arg0: TNode<Object>,
}

impl ForBuilder1 {
    #[inline]
    pub unsafe fn new(
        gasm: Ptr<JSGraphAssembler>,
        initial_value: TNode<Number>,
        cond: Ptr<function_2<*mut TNode<Number>, TNode<Boolean>>>,
        step: Ptr<function_2<*mut TNode<Number>, TNode<Number>>>,
        initial_arg0: TNode<Object>,
    ) -> Self {
        Self {
            gasm,
            initial_value,
            cond: function_2::new_copy(cond),
            step: function_2::new_copy(step),
            body: function_40::new(),
            initial_arg0,
        }
    }

    #[inline]
    pub unsafe fn do_(&self, body: Ptr<function_40>) -> Ptr<Self> {
        self.body.assign(body);
        self.p()
    }

    #[inline]
    pub unsafe fn value(&self) -> TNode<Object> {
        // DCHECK(body);
        rt::local!(GraphAssemblerLabel<1>, mut loop_exit = self.gasm.make_deferred_label_machine_representation(Self::PHI_REPRESENTATION));
        let mut arg0: TNode<Object>;
        {
            rt::object!(
                loop_scope = GraphAssemblerLoopScope::<LoopScopeInternalTagged, 2>::construct(self.gasm.cast())
            );
            let loop_header = loop_scope.loop_header_label();
            rt::local!(GraphAssemblerLabel<1>, mut loop_body = self.gasm.make_deferred_label_machine_representation(Self::PHI_REPRESENTATION));
            self.gasm.goto_t_node::<Number, Object>(loop_header, self.initial_value, self.initial_arg0);
            self.gasm.bind::<2>(loop_header);
            let i = loop_header.phi_at_as::<Number>(0);
            arg0 = loop_header.phi_at_as::<Object>(1);
            self.gasm.branch_with_hint::<Object>(
                self.cond.call(i).to_node_ptr(),
                loop_body.p(),
                loop_exit.p(),
                BranchHint::True,
                arg0,
            );
            self.gasm.bind::<1>(loop_body.p());
            self.body.call_4(i, arg0.p());
            self.gasm.goto_t_node::<Number, Object>(loop_header, self.step.call(i), arg0);
        }
        self.gasm.bind::<1>(loop_exit.p());
        TNode::unchecked_cast(loop_exit.phi_at_as::<Object>(0).to_node_ptr())
    }

    #[inline]
    pub unsafe fn value_is_unused(&self) {
        use_!(Use::new(Ptr::to(&mut self.value())));
    }

    pub const PHI_REPRESENTATION: MachineRepresentation = MachineRepresentation::Tagged;
}

impl rt::Destroy for ForBuilder1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ForBuilder1) { ForBuilder1::destroy(&*this) }
}

impl JSCallReducerAssembler {
    pub const MARK_LOOP_EXITS: bool = true;

    #[inline]
    pub unsafe fn construct(
        &self,
        reducer: Ptr<JSCallReducer>,
        node: Ptr<Node>,
        effect: Ptr<Node>,
        control: Ptr<Node>,
    ) {
        self.m().vptr = Ptr::new(rt::table!(JS_CALL_REDUCER_ASSEMBLER_VTABLE));
        {
            let mut t = rt::room!(JSCallReducerAssemblerClosure);
            rt::temp!(t_2, optional<function<*const __policy_storage, *mut Node>, OptionalMoveBaseFnFunction_21>);
            JSGraphAssembler::construct(
                self,
                reducer.broker(),
                reducer.js_graph_for_graph_assembler(),
                reducer.zone_for_graph_assembler(),
                BranchSemantics::JS,
                {
                    t_2.p().construct_from_value_js_call_reducer_assembler_closure({
                        t = JSCallReducerAssemblerClosure { reducer };
                        t.p()
                    });
                    t_2.live()
                },
                Self::MARK_LOOP_EXITS,
            );
        }
        self.m().vptr = Ptr::new(rt::table!(JS_CALL_REDUCER_ASSEMBLER_VTABLE));
        self.m().dependencies = reducer.dependencies();
        self.m().node = node;
        self.initialize_effect_control(
            if !effect.is_null() { effect } else { NodeProperties::get_effect_input(node, 0) },
            if !control.is_null() { control } else { NodeProperties::get_control_input(node, 0) },
        );
        // Finish initializing the outermost catch scope.
        let has_handler = NodeProperties::is_exceptional_call(node, self.outermost_handler.p());
        self.outermost_catch_scope.set_has_handler(has_handler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssemblerClosure {
    pub reducer: Ptr<JSCallReducer>,
}

impl JSCallReducerAssemblerClosure {
    #[inline]
    pub unsafe fn call(&self, n: Ptr<Node>) { self.reducer.revisit_for_graph_assembler(n); }
}

impl JSCallReducerAssembler {
    #[inline]
    pub unsafe fn target_input(&self) -> TNode<Object> { JSCallNode::new(self.node_ptr()).target() }

    #[inline]
    pub unsafe fn receiver_input_as<T: Copy>(&self) -> TNode<T> {
        TNode::unchecked_cast(JSCallNode::new(self.node_ptr()).receiver().to_node_ptr())
    }

    #[inline]
    pub unsafe fn receiver_input(&self) -> TNode<Object> { self.receiver_input_as::<Object>() }

    #[inline]
    pub unsafe fn node_ptr(&self) -> Ptr<Node> { self.node }

    #[inline]
    pub unsafe fn number_inc(&self, value: TNode<Number>) -> TNode<Number> {
        self.number_add(value, self.one_constant())
    }

    #[inline]
    pub unsafe fn enter_machine_graph(&self, input: TNode<UintPtrT>, use_info: UseInfo) -> TNode<UintPtrT> {
        self.add_node_as::<UintPtrT>(
            self.graph().new_node_operator_t_node(self.common().enter_machine_graph(use_info), input),
        )
    }

    #[inline]
    pub unsafe fn exit_machine_graph(
        &self,
        input: TNode<UintPtrT>,
        output_representation: MachineRepresentation,
        output_type: Type,
    ) -> TNode<Number> {
        self.add_node_as::<Number>(
            self.graph()
                .new_node_operator_t_node(self.common().exit_machine_graph(output_representation, output_type), input),
        )
    }

    #[inline]
    pub unsafe fn maybe_insert_map_checks(&self, inference: Ptr<MapInference>, has_stability_dependency: bool) {
        // TODO(jgruber): Implement MapInference::insert_map_checks in graph
        // assembler.
        if !has_stability_dependency {
            let mut e = self.effect();
            inference.insert_map_checks(self.jsgraph(), e.p(), self.control(), self.feedback(), Ptr::null());
            self.initialize_effect_control(e.to_node_ptr(), self.control().to_node_ptr());
        }
    }

    #[inline]
    pub unsafe fn convert_hole_to_undefined(&self, value: TNode<Object>, kind: ElementsKind) -> TNode<Object> {
        rt::dcheck!(is_holey_elements_kind(kind));
        if matches!(kind, ElementsKind::HOLEY_DOUBLE_ELEMENTS) {
            return TNode::from_t_node_number(
                self.add_node_as::<Number>(self.graph().new_node_operator_t_node(
                    self.simplified().change_float64_or_undefined_or_hole_to_tagged(),
                    value,
                )),
            );
        }
        self.convert_tagged_hole_to_undefined(value)
    }
}

impl TryCatchBuilder0 {
    #[inline]
    pub unsafe fn destroy(&self) { self.try_body.destroy(); }
}

impl JSCallReducerAssembler {
    #[inline]
    pub unsafe fn try_(&self, ret: Ptr<TryCatchBuilder0>, try_body: Ptr<function_6>) {
        *ret.m() = TryCatchBuilder0::new(self.p(), try_body);
    }
}

impl ForBuilder0 {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.step.destroy();
        self.cond.destroy();
    }
}

impl JSCallReducerAssembler {
    #[inline]
    pub unsafe fn for_zero_until(&self, ret: Ptr<ForBuilder0>, excluded_limit: TNode<Number>) {
        let initial_value = self.zero_constant();
        let cond = JSCallReducerAssemblerForZeroUntilClosure { this_: self.p(), excluded_limit };
        let step = JSCallReducerAssemblerForZeroUntilClosure_2 { this_: self.p() };
        *ret.m() = {
            rt::object!(
                function_2<*mut TNode<Number>, TNode<Boolean>>,
                t = function_2::<*mut TNode<Number>, TNode<Boolean>>::construct_2::<
                    JSCallReducerAssemblerForZeroUntilClosure,
                >(cond)
            );
            rt::object!(
                function_2<*mut TNode<Number>, TNode<Number>>,
                t_2 = function_2::<*mut TNode<Number>, TNode<Number>>::construct_2::<
                    JSCallReducerAssemblerForZeroUntilClosure_2,
                >(step)
            );
            ForBuilder0::new(self.p().cast(), initial_value, t, t_2)
        };
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssemblerForZeroUntilClosure {
    pub this_: Ptr<JSCallReducerAssembler>,
    pub excluded_limit: TNode<Number>,
}

impl JSCallReducerAssemblerForZeroUntilClosure {
    #[inline]
    pub unsafe fn call(&self, i: TNode<Number>) -> TNode<Boolean> {
        self.this_.number_less_than(i, self.excluded_limit)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssemblerForZeroUntilClosure_2 {
    pub this_: Ptr<JSCallReducerAssembler>,
}

impl JSCallReducerAssemblerForZeroUntilClosure_2 {
    #[inline]
    pub unsafe fn call(&self, i: TNode<Number>) -> TNode<Number> { self.this_.number_add(i, self.this_.one_constant()) }
}

impl JSCallReducerAssembler {
    #[inline]
    pub unsafe fn forever(
        &self,
        ret: Ptr<ForBuilder0>,
        initial_value: TNode<Number>,
        step: Ptr<function_2<*mut TNode<Number>, TNode<Number>>>,
    ) {
        *ret.m() = {
            ForBuilder0::new(
                self.p().cast(),
                initial_value,
                Ptr::to(
                    &mut rt::scoped::<function_2<*mut TNode<Number>, TNode<Boolean>>>(rt::function!(
                        move |_: *mut TNode<Number>| self.true_constant()
                    ))
                    .0,
                ),
                step,
            )
        };
    }
}

impl ForBuilder1 {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.body.destroy();
        self.step.destroy();
        self.cond.destroy();
    }
}

impl JSCallReducerAssembler {
    #[inline]
    pub unsafe fn for1(
        &self,
        ret: Ptr<ForBuilder1>,
        initial_value: TNode<Number>,
        cond: Ptr<function_2<*mut TNode<Number>, TNode<Boolean>>>,
        step: Ptr<function_2<*mut TNode<Number>, TNode<Number>>>,
        initial_arg0: TNode<Object>,
    ) {
        *ret.m() = ForBuilder1::new(self.p().cast(), initial_value, cond, step, initial_arg0);
    }

    #[inline]
    pub unsafe fn for1_zero_until(
        &self,
        ret: Ptr<ForBuilder1>,
        excluded_limit: TNode<Number>,
        initial_arg0: TNode<Object>,
    ) {
        let initial_value = self.zero_constant();
        let cond = JSCallReducerAssemblerFor1ZeroUntilClosure { this_: self.p(), excluded_limit };
        let step = JSCallReducerAssemblerFor1ZeroUntilClosure_2 { this_: self.p() };
        *ret.m() = {
            rt::object!(
                function_2<*mut TNode<Number>, TNode<Boolean>>,
                t = function_2::<*mut TNode<Number>, TNode<Boolean>>::construct_2::<
                    JSCallReducerAssemblerFor1ZeroUntilClosure,
                >(cond)
            );
            rt::object!(
                function_2<*mut TNode<Number>, TNode<Number>>,
                t_2 = function_2::<*mut TNode<Number>, TNode<Number>>::construct_2::<
                    JSCallReducerAssemblerFor1ZeroUntilClosure_2,
                >(step)
            );
            ForBuilder1::new(self.p().cast(), initial_value, t, t_2, initial_arg0)
        };
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssemblerFor1ZeroUntilClosure {
    pub this_: Ptr<JSCallReducerAssembler>,
    pub excluded_limit: TNode<Number>,
}

impl JSCallReducerAssemblerFor1ZeroUntilClosure {
    #[inline]
    pub unsafe fn call(&self, i: TNode<Number>) -> TNode<Boolean> {
        self.this_.number_less_than(i, self.excluded_limit)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssemblerFor1ZeroUntilClosure_2 {
    pub this_: Ptr<JSCallReducerAssembler>,
}

impl JSCallReducerAssemblerFor1ZeroUntilClosure_2 {
    #[inline]
    pub unsafe fn call(&self, i: TNode<Number>) -> TNode<Number> { self.this_.number_add(i, self.this_.one_constant()) }
}

impl JSCallReducerAssembler {
    #[inline]
    pub unsafe fn throw_if_not_callable(&self, maybe_callable: TNode<Object>, mut frame_state: FrameState) {
        rt::object!(IfBuilder0, t = self.if_not(self.object_is_callable(maybe_callable)));
        rt::temp!(t_2, function_6);
        t.then({
            let frame_state = frame_state.p();
            *t_2.p().m() = rt::function!(move || {
                self.js_call_runtime1(
                    FunctionId::ThrowCalledNonCallable,
                    maybe_callable,
                    self.context_input(),
                    optional_3::from_value_2(*frame_state),
                    <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                );
                self.unreachable(); // The runtime call throws unconditionally.
            });
            t_2.live()
        })
        .expect_true();
    }

    #[inline]
    pub unsafe fn feedback(&self) -> Ptr<FeedbackSource> {
        let p = call_parameters_of(self.node_ptr().op());
        p.feedback()
    }

    #[inline]
    pub unsafe fn argument_count(&self) -> i32 { JSCallNode::new(self.node_ptr()).argument_count() }

    #[inline]
    pub unsafe fn argument(&self, index: i32) -> TNode<Object> {
        TNode::unchecked_cast(JSCallOrConstructNode::argument(&JSCallNode::new(self.node_ptr()), index).to_node_ptr())
    }

    #[inline]
    pub unsafe fn argument_or_nan(&self, index: i32) -> TNode<Object> {
        TNode::unchecked_cast(
            (if self.argument_count() > index {
                self.argument(index)
            } else {
                TNode::<Object>::from_t_node_number(self.nan_constant())
            })
            .to_node_ptr(),
        )
    }

    #[inline]
    pub unsafe fn argument_or_undefined(&self, index: i32) -> TNode<Object> {
        TNode::unchecked_cast(
            (if self.argument_count() > index {
                self.argument(index)
            } else {
                TNode::<Object>::from_t_node_undefined(self.undefined_constant())
            })
            .to_node_ptr(),
        )
    }

    #[inline]
    pub unsafe fn argument_or_zero_if_undefined(&self, index: i32) -> TNode<Object> {
        TNode::unchecked_cast(get_argument_or_zero_if_undefined(
            Ptr::to(&mut JSCallNode::new(self.node_ptr())),
            index,
            self.jsgraph(),
        ))
    }

    #[inline]
    pub unsafe fn context_input(&self) -> TNode<Context> {
        TNode::unchecked_cast(NodeProperties::get_context_input(self.node))
    }

    #[inline]
    pub unsafe fn frame_state_input(&self) -> FrameState {
        FrameState::new(NodeProperties::get_frame_state_input(self.node))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssemblerVtable {
    pub destroy: unsafe fn(*mut JSCallReducerAssembler),
    pub delete: unsafe fn(*mut JSCallReducerAssembler),
    pub simplified: unsafe fn(*mut JSCallReducerAssembler) -> *mut SimplifiedOperatorBuilder,
}

impl rt::Destroy for JSCallReducerAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSCallReducerAssembler) { JSCallReducerAssembler::destroy(&*this) }
}

pub static JS_CALL_REDUCER_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<JSCallReducerAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: JSCallReducerAssemblerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            simplified: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut JSGraphAssembler).simplified();
                p_.raw()
            },
        },
    },));

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ArrayReduceDirection {
    Left,
    Right,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ArrayFindVariant {
    Find,
    FindIndex,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ArrayEverySomeVariant {
    Every,
    Some,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ArrayIndexOfIncludesVariant {
    Includes,
    IndexOf,
}

/// This subclass bundles functionality specific to reducing iterating array
/// builtins.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratingArrayBuiltinReducerAssembler {
    pub base: JSCallReducerAssembler,
}

rt::derives!(IteratingArrayBuiltinReducerAssembler, base: JSCallReducerAssembler);

impl IteratingArrayBuiltinReducerAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { JSCallReducerAssembler::destroy(self); }

    /// Not all users consult turbo_inline_array_builtins; reduce_array_prototype_push
    /// inlines unconditionally.
    #[inline]
    pub unsafe fn construct(&self, reducer: Ptr<JSCallReducer>, node: Ptr<Node>) {
        JSCallReducerAssembler::construct(self, reducer, node, Ptr::null(), Ptr::null());
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(ITERATING_ARRAY_BUILTIN_REDUCER_ASSEMBLER_VTABLE));
    }

    /// Returns {index,value}. Assumes that the map has not changed, but possibly
    /// the length and backing store.
    #[inline]
    pub unsafe fn safe_load_element(
        &self,
        kind: ElementsKind,
        o: TNode<JSArray>,
        mut index: TNode<Number>,
    ) -> pair<TNode<Number>, TNode<Object>> {
        // Make sure that the access is still in bounds, since the callback could
        // have changed the array's size.
        let length = TNode::<Number>::from_t_node_smi(self.load_js_array_length(o, kind));
        index = self.check_bounds(TNode::from_t_node_number(index), length, BytecodeGraphBuilderFlags::new());
        // Reload the elements pointer before calling the callback, since the
        // previous callback might have resized the array causing the elements
        // buffer to be re-allocated.
        let elements = self.load_field::<HeapObject>(
            Ptr::to(&mut AccessBuilder::for_js_object_elements()),
            TNode::from_t_node_js_array(o),
        );
        let value =
            self.load_element(Ptr::to(&mut AccessBuilder::for_fixed_array_element_with_kind(kind)), elements, index);
        make_pair::<Ptr<TNode<Number>>, Ptr<TNode<Object>>, _, _, _, _>(index, value)
    }

    #[inline]
    pub unsafe fn maybe_skip_hole_object(
        &self,
        o: TNode<Object>,
        kind: ElementsKind,
        continue_label: Ptr<GraphAssemblerLabel0>,
    ) -> TNode<Object> {
        if !is_holey_elements_kind(kind) {
            return o;
        }
        rt::local!(GraphAssemblerLabel0, if_not_hole = self.make_label());
        self.branch_with_hint_node(
            self.hole_check(kind, o).to_node_ptr(),
            continue_label,
            if_not_hole,
            BranchHint::False,
        );
        // The contract is that we don't leak "the hole" into "user JavaScript",
        // so we must rename the {element} here to explicitly exclude "the hole"
        // from the type of {element}.
        self.bind_0(if_not_hole);
        self.type_guard_non_internal(o)
    }

    #[inline]
    pub unsafe fn maybe_skip_hole<Vars0: Copy>(
        &self,
        o: TNode<Object>,
        kind: ElementsKind,
        continue_label: Ptr<GraphAssemblerLabel<1>>,
        vars: TNode<Vars0>,
    ) -> TNode<Object> {
        if !is_holey_elements_kind(kind) {
            return o;
        }
        rt::local!(GraphAssemblerLabel<1>, mut if_not_hole = self.make_label_with_rep(MACHINE_REPRESENTATION_OF_VALUE_3));
        self.branch_with_hint::<Vars0>(
            self.hole_check(kind, o).to_node_ptr(),
            continue_label,
            if_not_hole.p(),
            BranchHint::False,
            vars,
        );
        // The contract is that we don't leak "the hole" into "user JavaScript",
        // so we must rename the {element} here to explicitly exclude "the hole"
        // from the type of {element}.
        self.bind::<1>(if_not_hole.p());
        self.type_guard_non_internal(o)
    }

    #[inline]
    pub unsafe fn load_js_array_length(&self, array: TNode<JSArray>, kind: ElementsKind) -> TNode<Smi> {
        self.load_field::<Smi>(
            Ptr::to(&mut AccessBuilder::for_js_array_length_with_elements_kind(kind)),
            TNode::from_t_node_js_array(array),
        )
    }

    #[inline]
    pub unsafe fn store_js_array_length(&self, array: TNode<JSArray>, value: TNode<Number>, kind: ElementsKind) {
        self.store_field(
            Ptr::to(&mut AccessBuilder::for_js_array_length_with_elements_kind(kind)),
            array.to_node_ptr(),
            value.to_node_ptr(),
        );
    }

    #[inline]
    pub unsafe fn store_fixed_array_base_element(
        &self,
        o: TNode<FixedArrayBase>,
        index: TNode<Number>,
        v: TNode<Object>,
        kind: ElementsKind,
    ) {
        self.store_element(
            Ptr::to(&mut AccessBuilder::for_fixed_array_element_with_kind(kind)),
            o.to_node_ptr(),
            index.to_node_ptr(),
            v.to_node_ptr(),
        );
    }

    #[inline]
    pub unsafe fn load_elements(&self, o: TNode<JSObject>) -> TNode<FixedArrayBase> {
        self.load_field::<FixedArrayBase>(
            Ptr::to(&mut AccessBuilder::for_js_object_elements()),
            TNode::from_t_node_js_object(o),
        )
    }

    #[inline]
    pub unsafe fn load_fixed_array_base_length(&self, o: TNode<FixedArrayBase>) -> TNode<Smi> {
        self.load_field::<Smi>(
            Ptr::to(&mut AccessBuilder::for_fixed_array_length_legacy()),
            TNode::from_t_node_fixed_array_base(o),
        )
    }

    #[inline]
    pub unsafe fn hole_check(&self, kind: ElementsKind, v: TNode<Object>) -> TNode<Boolean> {
        if is_double_elements_kind(kind) {
            self.number_is_float64_hole(TNode::unchecked_cast(v.to_node_ptr()))
        } else {
            self.is_the_hole(v)
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratingArrayBuiltinReducerAssemblerVtable {
    pub destroy: unsafe fn(*mut IteratingArrayBuiltinReducerAssembler),
    pub delete: unsafe fn(*mut IteratingArrayBuiltinReducerAssembler),
    pub simplified: unsafe fn(*mut IteratingArrayBuiltinReducerAssembler) -> *mut SimplifiedOperatorBuilder,
}

impl rt::Destroy for IteratingArrayBuiltinReducerAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut IteratingArrayBuiltinReducerAssembler) {
        IteratingArrayBuiltinReducerAssembler::destroy(&*this)
    }
}

pub static ITERATING_ARRAY_BUILTIN_REDUCER_ASSEMBLER_VTABLE: rt::Const<(
    rt::VTable<IteratingArrayBuiltinReducerAssemblerVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IteratingArrayBuiltinReducerAssemblerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        simplified: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut JSGraphAssembler).simplified();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromiseBuiltinReducerAssembler {
    pub base: JSCallReducerAssembler,
}

rt::derives!(PromiseBuiltinReducerAssembler, base: JSCallReducerAssembler);

impl PromiseBuiltinReducerAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { JSCallReducerAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, reducer: Ptr<JSCallReducer>, node: Ptr<Node>) {
        JSCallReducerAssembler::construct(self, reducer, node, Ptr::null(), Ptr::null());
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(PROMISE_BUILTIN_REDUCER_ASSEMBLER_VTABLE));
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSConstruct));
    }

    #[inline]
    pub unsafe fn construct_arity(&self) -> i32 { JSConstructNode::new(self.node_ptr()).argument_count() }

    #[inline]
    pub unsafe fn target_input(&self) -> TNode<Object> { JSConstructNode::new(self.node_ptr()).target() }

    #[inline]
    pub unsafe fn new_target_input(&self) -> TNode<Object> { JSConstructNode::new(self.node_ptr()).new_target() }

    #[inline]
    pub unsafe fn create_promise(&self, context: TNode<Context>) -> TNode<JSPromise> {
        self.add_node_as::<JSPromise>(self.graph().new_node_effect_t_node_operator(
            self.javascript().create_promise(),
            context,
            self.effect(),
        ))
    }

    #[inline]
    pub unsafe fn create_function_context(
        &self,
        native_context: NativeContextRef,
        outer_context: TNode<Context>,
        slot_count: i32,
    ) -> TNode<Context> {
        self.add_node_as::<Context>(self.graph().new_node_effect_t_node_control(
            self.javascript().create_function_context(
                native_context.scope_info(self.broker()),
                slot_count.wrapping_sub(ContextField::MIN_CONTEXT_SLOTS as i32),
                ScopeType::FUNCTION_SCOPE,
            ),
            outer_context,
            self.effect(),
            self.control(),
        ))
    }

    #[inline]
    pub unsafe fn store_context_no_cell_slot(&self, context: TNode<Context>, slot_index: usize, value: TNode<Object>) {
        self.store_field(
            Ptr::to(&mut AccessBuilder::for_context_slot(slot_index)),
            context.to_node_ptr(),
            value.to_node_ptr(),
        );
    }

    #[inline]
    pub unsafe fn create_closure_from_builtin_shared_function_info(
        &self,
        shared: SharedFunctionInfoRef,
        context: TNode<Context>,
    ) -> TNode<JSFunction> {
        rt::dcheck!(shared.has_builtin_id());
        let feedback_cell = self.isolate().factory().many_closures_cell();
        self.add_node_as::<JSFunction>(self.graph().new_node_t_node_effect(
            self.javascript().create_closure(shared),
            self.heap_constant(Handle_2::from_handle(feedback_cell)),
            context,
            self.effect(),
            self.control(),
        ))
    }

    #[inline]
    pub unsafe fn call_promise_executor(
        &self,
        executor: TNode<Object>,
        resolve: TNode<JSFunction>,
        reject: TNode<JSFunction>,
        frame_state: FrameState,
    ) {
        let n = JSConstructNode::new(self.node_ptr());
        let p = n.parameters();
        let mut no_feedback_source = FeedbackSource::new();
        let no_feedback = self.undefined_constant().to_node_ptr();
        self.may_throw(Ptr::to(
            &mut rt::scoped::<function_3<TNode<Object>>>(rt::function!({
                let no_feedback_source = no_feedback_source.p();
                let n = n.p();
                move || {
                    self.add_node_as::<Object>(self.graph().new_node_undefined_object(
                        self.javascript().call(
                            JSCallOrConstructNode::arity_for_argc(2) as usize,
                            p.frequency(),
                            no_feedback_source,
                            ConvertReceiverMode::NullOrUndefined,
                            SpeculationMode::DisallowSpeculation,
                            CallFeedbackRelation::Unrelated,
                        ),
                        executor,
                        self.undefined_constant(),
                        resolve,
                        reject,
                        no_feedback,
                        n.base.base.context(),
                        frame_state,
                        self.effect(),
                        self.control(),
                    ))
                }
            }))
            .0,
        ));
    }

    #[inline]
    pub unsafe fn call_promise_reject(
        &self,
        reject: TNode<JSFunction>,
        exception: TNode<Object>,
        frame_state: FrameState,
    ) {
        let n = JSConstructNode::new(self.node_ptr());
        let p = n.parameters();
        let mut no_feedback_source = FeedbackSource::new();
        let no_feedback = self.undefined_constant().to_node_ptr();
        self.may_throw(Ptr::to(
            &mut rt::scoped::<function_3<TNode<Object>>>(rt::function!({
                let no_feedback_source = no_feedback_source.p();
                let n = n.p();
                move || {
                    self.add_node_as::<Object>(self.graph().new_node_undefined_js_function(
                        self.javascript().call(
                            JSCallOrConstructNode::arity_for_argc(1) as usize,
                            p.frequency(),
                            no_feedback_source,
                            ConvertReceiverMode::NullOrUndefined,
                            SpeculationMode::DisallowSpeculation,
                            CallFeedbackRelation::Unrelated,
                        ),
                        reject,
                        self.undefined_constant(),
                        exception,
                        no_feedback,
                        n.base.base.context(),
                        frame_state,
                        self.effect(),
                        self.control(),
                    ))
                }
            }))
            .0,
        ));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromiseBuiltinReducerAssemblerVtable {
    pub destroy: unsafe fn(*mut PromiseBuiltinReducerAssembler),
    pub delete: unsafe fn(*mut PromiseBuiltinReducerAssembler),
    pub simplified: unsafe fn(*mut PromiseBuiltinReducerAssembler) -> *mut SimplifiedOperatorBuilder,
}

impl rt::Destroy for PromiseBuiltinReducerAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut PromiseBuiltinReducerAssembler) { PromiseBuiltinReducerAssembler::destroy(&*this) }
}

pub static PROMISE_BUILTIN_REDUCER_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<PromiseBuiltinReducerAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PromiseBuiltinReducerAssemblerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            simplified: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut JSGraphAssembler).simplified();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiCallReducerAssembler {
    pub base: JSCallReducerAssembler,
    pub c_function: FastApiCallFunction,
    pub function_template_info: FunctionTemplateInfoRef,
    pub receiver: Ptr<Node>,
    pub shared: SharedFunctionInfoRef,
    pub target: Ptr<Node>,
    pub arity: i32,
}

rt::derives!(FastApiCallReducerAssembler, base: JSCallReducerAssembler);

impl FastApiCallReducerAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { JSCallReducerAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(
        &self,
        reducer: Ptr<JSCallReducer>,
        node: Ptr<Node>,
        function_template_info: FunctionTemplateInfoRef,
        c_function: FastApiCallFunction,
        receiver: Ptr<Node>,
        shared: SharedFunctionInfoRef,
        target: Ptr<Node>,
        arity: i32,
        effect: Ptr<Node>,
    ) {
        JSCallReducerAssembler::construct(self, reducer, node, Ptr::null(), Ptr::null());
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(FAST_API_CALL_REDUCER_ASSEMBLER_VTABLE));
        self.m().c_function = c_function;
        self.m().function_template_info = function_template_info;
        self.m().receiver = receiver;
        self.m().shared = shared;
        self.m().target = target;
        self.m().arity = arity;
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSCall));
        self.initialize_effect_control(effect, NodeProperties::get_control_input(node, 0));
    }

    #[inline]
    pub unsafe fn reduce_fast_api_call(&self) -> TNode<Object> {
        let n = JSCallNode::new(self.node_ptr());
        // C arguments include the receiver at index 0. Thus C index 1 corresponds
        // to the JS argument 0, etc.
        // All functions in c_candidate_functions have the same number of
        // arguments, so extract c_argument_count from the first function.
        let c_argument_count = self.c_function.signature.argument_count() as i32;
        let _cmp = c_argument_count >= Self::RECEIVER;
        rt::check!(_cmp, v8_fatal, c"c_argument_count >= kReceiver");
        // Arguments for CallApiCallbackOptimizedXXX builtin including
        // context, see CallApiCallbackOptimizedDescriptor.
        // JS arguments.
        let slow_arg_count = (Self::SLOW_BUILTIN_PARAMS + Self::RECEIVER).wrapping_add(self.arity);
        let value_input_count = FastApiCallNode::arity_for_argc(c_argument_count, slow_arg_count);
        rt::object!(
            SmallVector<Ptr<Node>, 16>,
            inputs = <SmallVector<Ptr<Node>, 16>>::construct_with_size::<{ INLINE_SIZE_16 }>(
                value_input_count.wrapping_add(Self::EFFECT_AND_CONTROL) as usize,
                rt::zeroed!(allocator<Ptr<Node>>)
            )
        );
        let mut cursor: i32 = 0;
        *inputs
            .index_mut({
                let v = cursor;
                cursor = v.wrapping_add(1);
                v
            } as usize)
            .m() = self.receiver;
        // TODO(turbofan): Consider refactoring CFunctionInfo to distinguish
        // between receiver and arguments, simplifying this (and related) spots.
        let js_args_count = c_argument_count.wrapping_sub(Self::RECEIVER);
        for i in 0..js_args_count {
            if i < n.argument_count() {
                *inputs
                    .index_mut({
                        let v = cursor;
                        cursor = v.wrapping_add(1);
                        v
                    } as usize)
                    .m() = JSCallOrConstructNode::argument(&n, i).to_node_ptr();
            } else {
                *inputs
                    .index_mut({
                        let v = cursor;
                        cursor = v.wrapping_add(1);
                        v
                    } as usize)
                    .m() = self.undefined_constant().to_node_ptr();
            }
        }
        // Here we add the arguments for the slow call, which will be
        // reconstructed at a later phase. Those are effectively the same
        // arguments as for the fast call, but we want to have them as
        // separate inputs, so that SimplifiedLowering can provide the best
        // possible UseInfos for each of them. The inputs to fast_api_call
        // look like:
        // [receiver, ... C arguments, callback data,
        //  slow call code, external constant for function, argc,
        //  FunctionTemplateInfo, holder, receiver, ... JS arguments,
        //  context, new frame state].
        let no_profiling = self.broker().dependencies().depend_on_no_profiling_protector();
        let call_api_callback = Builtins::CallableFor(
            self.isolate(),
            if no_profiling { builtin::CallApiCallbackOptimizedNoProfiling } else { builtin::CallApiCallbackOptimized },
        );
        let cid = call_api_callback.descriptor();
        rt::dcheck!(
            cid.get_parameter_count().wrapping_add(if cid.has_context_parameter() { 1 } else { 0 })
                == Self::SLOW_BUILTIN_PARAMS
        );
        let call_descriptor = Linkage::get_stub_call_descriptor(
            self.graph().zone(),
            cid.p(),
            self.arity.wrapping_add(Self::RECEIVER),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NeedsFrameState),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            StubCallMode::CallCodeObject,
        );
        rt::local!(
            ZoneVector<CFunctionInfoWithDetails>,
            overloads = self.function_template_info.c_functions_with_signatures(self.broker())
        );
        let overloads_count = overloads.size();
        let c_functions = ZoneVector::<usize>::with_size_usize_usize(overloads_count, self.graph().zone());
        let c_signatures = ZoneVector::<Ptr<CFunctionInfo>>::with_size_usize_zone(overloads_count, self.graph().zone());
        for i in 0..overloads_count {
            *c_functions.index_mut(i).m() = overloads.index(i).address;
            *c_signatures.index_mut(i).m() = overloads.index(i).signature;
        }
        let mut api_function = ApiFunction::new(self.function_template_info.callback(self.broker()));
        let function_reference = ExternalReference::create_isolate(
            self.isolate(),
            api_function.p(),
            ExternalReferenceType::DIRECT_API_CALL,
            c_functions.data_mut(),
            c_signatures.data_mut(),
            overloads_count as u32,
        );
        // LINT.IfChange
        // TODO(crbug.com/418936518): Support deopt for functions with return value.
        let mut error_message = self.jsgraph().smi_constant(AbortReason::UnsupportedDeopt as i32);
        let continuation_frame_state: Ptr<Node> =
            if self.c_function.signature.return_info().get_type() == c_type_info_type::VOID {
                create_inlined_api_function_frame_state(
                    self.jsgraph(),
                    self.shared,
                    self.target,
                    self.context_input().to_node_ptr(),
                    self.receiver,
                    self.frame_state_input().to_node_ptr(),
                )
            } else {
                create_stub_builtin_continuation_frame_state(
                    self.jsgraph(),
                    builtin::Abort,
                    self.context_input().to_node_ptr(),
                    error_message.p(),
                    1,
                    self.frame_state_input().to_node_ptr(),
                    ContinuationFrameStateMode::LAZY,
                    Ptr::null(),
                )
                .to_node_ptr()
            };
        // The `DeoptimizationEntry_LazyAfterFastCall` builtin currently sets the
        // return value unconditionally to `undefined`. If a continuation builtin is
        // set up here, then the entry builtin should not overwrite the return
        // value.
        // LINT.ThenChange(/src/builtins/x64/builtins-x64.cc:DeoptAfterFastCallSetReturnValue)

        // Callback data value for fast Api calls. Unlike slow Api calls, the fast
        // variant passes callback data directly.
        *inputs
            .index_mut({
                let v = cursor;
                cursor = v.wrapping_add(1);
                v
            } as usize)
            .m() =
            self.constant(self.function_template_info.callback_data(self.broker()).value_object_ref()).to_node_ptr();
        *inputs
            .index_mut({
                let v = cursor;
                cursor = v.wrapping_add(1);
                v
            } as usize)
            .m() = self.heap_constant(Handle_2::from_handle(call_api_callback.code())).to_node_ptr();
        *inputs
            .index_mut({
                let v = cursor;
                cursor = v.wrapping_add(1);
                v
            } as usize)
            .m() = self.external_constant(function_reference);
        *inputs
            .index_mut({
                let v = cursor;
                cursor = v.wrapping_add(1);
                v
            } as usize)
            .m() = self.number_constant(self.arity as f64).to_node_ptr();
        *inputs
            .index_mut({
                let v = cursor;
                cursor = v.wrapping_add(1);
                v
            } as usize)
            .m() = self.heap_constant(Handle_2::from_handle(self.function_template_info.object())).to_node_ptr();
        *inputs
            .index_mut({
                let v = cursor;
                cursor = v.wrapping_add(1);
                v
            } as usize)
            .m() = self.receiver;
        for i in 0..self.arity {
            *inputs
                .index_mut({
                    let v = cursor;
                    cursor = v.wrapping_add(1);
                    v
                } as usize)
                .m() = self.argument(i).to_node_ptr();
        }
        *inputs
            .index_mut({
                let v = cursor;
                cursor = v.wrapping_add(1);
                v
            } as usize)
            .m() = self.context_input().to_node_ptr();
        *inputs
            .index_mut({
                let v = cursor;
                cursor = v.wrapping_add(1);
                v
            } as usize)
            .m() = continuation_frame_state;
        *inputs
            .index_mut({
                let v = cursor;
                cursor = v.wrapping_add(1);
                v
            } as usize)
            .m() = self.effect().to_node_ptr();
        *inputs
            .index_mut({
                let v = cursor;
                cursor = v.wrapping_add(1);
                v
            } as usize)
            .m() = self.control().to_node_ptr();
        rt::dcheck!(cursor == value_input_count.wrapping_add(Self::EFFECT_AND_CONTROL));
        self.fast_api_call(call_descriptor, inputs.begin_mut(), inputs.size())
    }

    pub const EFFECT_AND_CONTROL: i32 = 2;

    /// Api function address, argc, FunctionTemplateInfo, context.
    /// See CallApiCallbackOptimizedDescriptor.
    pub const SLOW_BUILTIN_PARAMS: i32 = 4;

    pub const RECEIVER: i32 = 1;

    #[inline]
    pub unsafe fn fast_api_call(
        &self,
        descriptor: Ptr<CallDescriptor>,
        inputs: Ptr<Ptr<Node>>,
        inputs_size: usize,
    ) -> TNode<Object> {
        self.add_node_as::<Object>(self.graph().new_node_with_input_count(
            self.simplified().fast_api_call(self.c_function, self.feedback(), descriptor),
            inputs_size as i32,
            inputs,
            false,
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiCallReducerAssemblerVtable {
    pub destroy: unsafe fn(*mut FastApiCallReducerAssembler),
    pub delete: unsafe fn(*mut FastApiCallReducerAssembler),
    pub simplified: unsafe fn(*mut FastApiCallReducerAssembler) -> *mut SimplifiedOperatorBuilder,
}

impl rt::Destroy for FastApiCallReducerAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut FastApiCallReducerAssembler) { FastApiCallReducerAssembler::destroy(&*this) }
}

pub static FAST_API_CALL_REDUCER_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<FastApiCallReducerAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: FastApiCallReducerAssemblerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            simplified: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut JSGraphAssembler).simplified();
                p_.raw()
            },
        },
    },));

impl JSCallReducerAssembler {
    /// Simplified operators.
    pub unsafe fn speculative_to_number(&self, value: TNode<Object>, hint: NumberOperationHint) -> TNode<Number> {
        self.add_node_as::<Number>(self.graph().new_node_effect_t_node_control(
            self.simplified().speculative_to_number(hint, self.feedback()),
            value,
            self.effect(),
            self.control(),
        ))
    }

    pub unsafe fn check_smi(&self, value: TNode<Object>) -> TNode<Smi> {
        self.add_node_as::<Smi>(self.graph().new_node_effect_t_node_control(
            self.simplified().check_smi(self.feedback()),
            value,
            self.effect(),
            self.control(),
        ))
    }

    pub unsafe fn check_number(&self, value: TNode<Object>) -> TNode<Number> {
        self.add_node_as::<Number>(self.graph().new_node_effect_t_node_control(
            self.simplified().check_number(self.feedback()),
            value,
            self.effect(),
            self.control(),
        ))
    }

    pub unsafe fn check_string(&self, value: TNode<Object>) -> TNode<String> {
        self.add_node_as::<String>(self.graph().new_node_effect_t_node_control(
            self.simplified().check_string(self.feedback()),
            value,
            self.effect(),
            self.control(),
        ))
    }

    pub unsafe fn check_bounds(
        &self,
        value: TNode<Object>,
        limit: TNode<Number>,
        flags: BytecodeGraphBuilderFlags,
    ) -> TNode<Number> {
        self.add_node_as::<Number>(self.graph().new_node_t_node_effect(
            self.simplified().check_bounds(self.feedback(), flags),
            value,
            limit,
            self.effect(),
            self.control(),
        ))
    }

    /// Common operators.
    pub unsafe fn type_guard_unsigned_small(&self, value: TNode<Object>) -> TNode<Smi> {
        TNode::unchecked_cast(self.type_guard::<Object>(Type::unsigned_small(), value).to_node_ptr())
    }

    pub unsafe fn type_guard_non_internal(&self, value: TNode<Object>) -> TNode<Object> {
        TNode::unchecked_cast(self.type_guard::<Object>(Type::non_internal(), value).to_node_ptr())
    }

    // DCHECK(TypeCache::Get()->kFixedDoubleArrayLengthType.Is(TypeCache::Get()->kFixedArrayLengthType));
    pub unsafe fn type_guard_fixed_array_length(&self, value: TNode<Object>) -> TNode<Number> {
        TNode::unchecked_cast(self.type_guard::<Object>(TypeCache::get().fixed_array_length_type, value).to_node_ptr())
    }

    pub unsafe fn call4(
        &self,
        callable: Ptr<Callable>,
        context: TNode<Context>,
        arg0: TNode<Object>,
        arg1: TNode<Object>,
        arg2: TNode<Object>,
        arg3: TNode<Object>,
    ) -> TNode<Object> {
        // TODO(jgruber): Make this more generic. Currently it's fitted to its single
        // callsite.
        let desc = Linkage::get_stub_call_descriptor(
            self.graph().zone(),
            Ptr::to(&mut callable.descriptor()),
            callable.descriptor().get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Eliminatable),
            StubCallMode::CallCodeObject,
        );
        TNode::unchecked_cast(
            self.call_object(
                desc,
                self.heap_constant(Handle_2::from_handle(callable.code())).to_node_ptr(),
                arg0,
                arg1,
                arg2,
                arg3,
                context,
            )
            .to_node_ptr(),
        )
    }

    /// Javascript operators.
    pub unsafe fn js_call2(
        &self,
        function: TNode<Object>,
        this_arg: TNode<Object>,
        arg0: TNode<Object>,
        arg1: TNode<Object>,
        frame_state: FrameState,
    ) -> TNode<Object> {
        let mut n = JSCallNode::new(self.node_ptr());
        let p = n.parameters();
        self.may_throw(Ptr::to(
            &mut rt::scoped::<function_3<TNode<Object>>>(rt::function!({
                let n = n.p();
                move || {
                    self.add_node_as::<Object>(self.graph().new_node_object_object(
                        self.javascript().call(
                            JSCallOrConstructNode::arity_for_argc(2) as usize,
                            p.frequency(),
                            p.feedback(),
                            ConvertReceiverMode::Any,
                            p.speculation_mode(),
                            CallFeedbackRelation::Unrelated,
                        ),
                        function,
                        this_arg,
                        arg0,
                        arg1,
                        JSCallOrConstructNode::feedback_vector(&*n),
                        self.context_input(),
                        frame_state,
                        self.effect(),
                        self.control(),
                    ))
                }
            }))
            .0,
        ))
    }

    pub unsafe fn js_call3(
        &self,
        function: TNode<Object>,
        this_arg: TNode<Object>,
        arg0: TNode<Object>,
        arg1: TNode<Object>,
        arg2: TNode<Object>,
        frame_state: FrameState,
    ) -> TNode<Object> {
        let mut n = JSCallNode::new(self.node_ptr());
        let p = n.parameters();
        self.may_throw(Ptr::to(
            &mut rt::scoped::<function_3<TNode<Object>>>(rt::function!({
                let n = n.p();
                move || {
                    self.add_node_as::<Object>(self.graph().new_node_object_operator(
                        self.javascript().call(
                            JSCallOrConstructNode::arity_for_argc(3) as usize,
                            p.frequency(),
                            p.feedback(),
                            ConvertReceiverMode::Any,
                            p.speculation_mode(),
                            CallFeedbackRelation::Unrelated,
                        ),
                        function,
                        this_arg,
                        arg0,
                        arg1,
                        arg2,
                        JSCallOrConstructNode::feedback_vector(&*n),
                        self.context_input(),
                        frame_state,
                        self.effect(),
                        self.control(),
                    ))
                }
            }))
            .0,
        ))
    }

    pub unsafe fn js_call4(
        &self,
        function: TNode<Object>,
        this_arg: TNode<Object>,
        arg0: TNode<Object>,
        arg1: TNode<Object>,
        arg2: TNode<Object>,
        arg3: TNode<Object>,
        frame_state: FrameState,
    ) -> TNode<Object> {
        let mut n = JSCallNode::new(self.node_ptr());
        let p = n.parameters();
        self.may_throw(Ptr::to(
            &mut rt::scoped::<function_3<TNode<Object>>>(rt::function!({
                let n = n.p();
                move || {
                    self.add_node_as::<Object>(self.graph().new_node_object_control(
                        self.javascript().call(
                            JSCallOrConstructNode::arity_for_argc(4) as usize,
                            p.frequency(),
                            p.feedback(),
                            ConvertReceiverMode::Any,
                            p.speculation_mode(),
                            CallFeedbackRelation::Unrelated,
                        ),
                        function,
                        this_arg,
                        arg0,
                        arg1,
                        arg2,
                        arg3,
                        JSCallOrConstructNode::feedback_vector(&*n),
                        self.context_input(),
                        frame_state,
                        self.effect(),
                        self.control(),
                    ))
                }
            }))
            .0,
        ))
    }

    /// Emplace a copy of the call node into the graph at current effect/control.
    pub unsafe fn copy_node(&self) -> TNode<Object> {
        self.may_throw(Ptr::to(
            &mut rt::scoped::<function_3<TNode<Object>>>(rt::function!(move || -> TNode<Object> {
                let copy = self.graph().clone_node(self.node_ptr());
                NodeProperties::replace_effect_input(copy, self.effect().to_node_ptr(), 0);
                NodeProperties::replace_control_input(copy, self.control().to_node_ptr(), 0);
                self.add_node_as::<Object>(copy)
            }))
            .0,
        ))
    }

    /// Used in special cases in which we are certain create_array does not throw.
    pub unsafe fn create_array_no_throw(
        &self,
        ctor: TNode<Object>,
        size: TNode<Number>,
        frame_state: FrameState,
    ) -> TNode<JSArray> {
        self.add_node_as::<JSArray>(self.graph().new_node_object_number(
            self.javascript().create_array(1, OptionalAllocationSiteRef::from_nullopt_t(NULLOPT), self.feedback()),
            ctor,
            ctor,
            size,
            self.context_input(),
            frame_state,
            self.effect(),
            self.control(),
        ))
    }

    pub unsafe fn allocate_empty_js_array(
        &self,
        kind: ElementsKind,
        native_context: NativeContextRef,
    ) -> TNode<JSArray> {
        // TODO(jgruber): Port AllocationBuilder to JSGraphAssembler.
        let map = native_context.get_initial_js_array_map(self.broker(), kind);
        let ab = AllocationBuilder::new(
            self.jsgraph(),
            self.broker(),
            self.effect().to_node_ptr(),
            self.control().to_node_ptr(),
        );
        ab.allocate(map.instance_size(), AllocationType::Young, Type::array());
        ab.store_object_ref(
            Ptr::to(&mut AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false))),
            map.base.base,
        );
        let empty_fixed_array = self.jsgraph().empty_fixed_array_constant().to_node_ptr();
        ab.store(Ptr::to(&mut AccessBuilder::for_js_object_properties_or_hash_known_pointer()), empty_fixed_array);
        ab.store(Ptr::to(&mut AccessBuilder::for_js_object_elements()), empty_fixed_array);
        ab.store(
            Ptr::to(&mut AccessBuilder::for_js_array_length_with_elements_kind(kind)),
            self.jsgraph().zero_constant().to_node_ptr(),
        );
        let mut i: i32 = 0;
        while i < map.get_in_object_properties() {
            ab.store(
                Ptr::to(&mut AccessBuilder::for_js_object_in_object_property(map, i, MachineType::AnyTagged())),
                self.jsgraph().undefined_constant().to_node_ptr(),
            );
            i += 1;
        }
        let result = ab.finish();
        self.initialize_effect_control(result, self.control().to_node_ptr());
        TNode::unchecked_cast(result)
    }

    pub unsafe fn load_map_elements_kind(&self, map: TNode<Map>) -> TNode<Number> {
        let bit_field2 =
            self.load_field::<Number>(Ptr::to(&mut AccessBuilder::for_map_bit_field2()), TNode::from_t_node_map(map));
        self.number_shift_right_logical(
            self.number_bitwise_and(
                bit_field2,
                self.number_constant(BitField::<ElementsKind, 2, 6, u8>::MASK_ELEMENTS_KIND as f64),
            ),
            self.number_constant(BIT_FIELD_SHIFT_2 as f64),
        )
    }

    pub unsafe fn reduce_math_unary(&self, op: Ptr<Operator>) -> TNode<Object> {
        let input = self.argument(0);
        let input_as_number = self.speculative_to_number(input, NumberOperationHint::NumberOrOddball);
        TNode::unchecked_cast(self.graph().new_node_operator_t_node(op, input_as_number))
    }

    pub unsafe fn reduce_math_binary(&self, op: Ptr<Operator>) -> TNode<Object> {
        let left = self.argument(0);
        let right = self.argument_or_nan(1);
        let left_number = self.speculative_to_number(left, NumberOperationHint::NumberOrOddball);
        let right_number = self.speculative_to_number(right, NumberOperationHint::NumberOrOddball);
        TNode::unchecked_cast(self.graph().new_node_t_node_operator(op, left_number, right_number))
    }

    pub unsafe fn reduce_string_prototype_substring(&self) -> TNode<String> {
        let receiver = self.receiver_input();
        let start = self.argument(0);
        let mut end = self.argument_or_undefined(1);
        let receiver_string = self.check_string(receiver);
        let start_smi = TNode::<Number>::from_t_node_smi(self.check_smi(start));
        let length = self.string_length(receiver_string);
        let end_smi: TNode<Number> = {
            rt::object!(IfBuilder1<Number, Boolean>, t = self.select_if::<Number>(self.is_undefined(end)));
            rt::temp!(t_3, function_3<TNode<Number>>);
            rt::temp!(t_2, function_3<TNode<Number>>);
            t.then({
                *t_3.p().m() = rt::function!(move || length);
                t_3.live()
            })
            .else_({
                t_2.p().construct(ReduceStringPrototypeSubstringClosure { this_: self.p(), end: end.p() });
                t_2.live()
            })
            .expect_false()
            .value::<{ PHI_MACHINE_REPRESENTATION_OF_NUMBER as u8 }>()
        };
        let zero = TNode::<Number>::unchecked_cast(self.zero_constant().to_node_ptr());
        let final_start = self.number_min(self.number_max(start_smi, zero), length);
        let final_end = self.number_min(self.number_max(end_smi, zero), length);
        let from = self.number_min(final_start, final_end);
        let to = self.number_max(final_start, final_end);
        self.string_substring(receiver_string, from, to)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceStringPrototypeSubstringClosure {
    pub this_: Ptr<JSCallReducerAssembler>,
    pub end: Ptr<TNode<Object>>,
}

impl ReduceStringPrototypeSubstringClosure {
    #[inline]
    pub unsafe fn call(&self) -> TNode<Smi> { self.this_.check_smi(*self.end) }
}

impl JSCallReducerAssembler {
    pub unsafe fn reduce_string_prototype_starts_with_with_search_element_string(
        &self,
        search_element_string: StringRef,
    ) -> TNode<Boolean> {
        rt::dcheck!(search_element_string.is_content_accessible());
        let receiver = self.receiver_input();
        let start = self.argument_or_zero_if_undefined(1);
        let receiver_string = self.check_string(receiver);
        let start_smi = self.check_smi(start);
        let length = self.string_length(receiver_string);
        let zero = self.zero_constant();
        let clamped_start = self.number_min(self.number_max(TNode::from_t_node_smi(start_smi), zero), length);
        let search_string_length = search_element_string.length() as i32;
        rt::dcheck!(search_string_length <= JSCallReducer::MAX_INLINE_MATCH_SEQUENCE);
        rt::local!(GraphAssemblerLabel<1>, mut out = self.make_label_with_rep(MachineRepresentation::Tagged));
        let search_string_too_long = self.number_less_than(
            self.number_subtract(length, clamped_start),
            self.number_constant(search_string_length as f64),
        );
        self.goto_if_with_hint::<TNode<Boolean>>(
            search_string_too_long.to_node_ptr(),
            out.p(),
            BranchHint::False,
            self.false_constant(),
        );
        const { assert!(String::MAX_LENGTH <= SMI_MAX_VALUE as u32) };
        for i in 0..search_string_length {
            let k = self.number_constant(i as f64);
            let receiver_string_position = TNode::<Number>::unchecked_cast(
                self.type_guard::<Number>(Type::unsigned_small(), self.number_add(k, clamped_start)).to_node_ptr(),
            );
            let receiver_string_char = self.string_char_code_at(receiver_string, receiver_string_position);
            let search_string_char = self.jsgraph().constant_no_hole(
                *Ptr::to(&mut search_element_string.get_char(self.broker(), i as u32)).value_move() as f64,
            );
            let is_equal = self.graph().new_node_with_2_nodes(
                self.simplified().number_equal(),
                search_string_char,
                receiver_string_char,
            );
            self.goto_if_not::<TNode<Boolean>>(is_equal, out.p(), self.false_constant());
        }
        self.goto::<TNode<Boolean>>(out.p(), self.true_constant());
        self.bind::<1>(out.p());
        out.phi_at_as::<Boolean>(0)
    }

    pub unsafe fn reduce_string_prototype_starts_with(&self) -> TNode<Boolean> {
        let receiver = self.receiver_input();
        let search_element = self.argument_or_undefined(0);
        let start = self.argument_or_zero_if_undefined(1);
        let receiver_string = self.check_string(receiver);
        let search_string = self.check_string(search_element);
        let start_smi = self.check_smi(start);
        let length = self.string_length(receiver_string);
        let zero = self.zero_constant();
        let clamped_start = self.number_min(self.number_max(TNode::from_t_node_smi(start_smi), zero), length);
        let search_string_length = self.string_length(search_string);
        rt::local!(GraphAssemblerLabel<1>, mut out = self.make_label_with_rep(MachineRepresentation::Tagged));
        let search_string_too_long =
            self.number_less_than(self.number_subtract(length, clamped_start), search_string_length);
        self.goto_if_with_hint::<TNode<Boolean>>(
            search_string_too_long.to_node_ptr(),
            out.p(),
            BranchHint::False,
            self.false_constant(),
        );
        const { assert!(String::MAX_LENGTH <= SMI_MAX_VALUE as u32) };
        {
            rt::object!(ForBuilder0, t = self.for_zero_until(search_string_length));
            rt::temp!(t_2, function<*const __policy_storage, *mut TNode<Number>>);
            t.do_({
                let out = out.p();
                *t_2.p().m() = rt::function!(move |k: *mut TNode<Number>| {
                    let mut k = *k;
                    let receiver_string_position = TNode::<Number>::unchecked_cast(
                        self.type_guard::<Number>(Type::unsigned_small(), self.number_add(k, clamped_start))
                            .to_node_ptr(),
                    );
                    let receiver_string_char = self.string_char_code_at(receiver_string, receiver_string_position);
                    if !V8_FLAGS.turbo_loop_variable.to_value() {
                        // Without loop variable analysis, Turbofan's typer is unable to derive a
                        // sufficiently precise type here. This is not a soundness problem, but
                        // triggers graph verification errors. So we only insert the type_guard if
                        // necessary.
                        k = self.type_guard::<Number>(Type::unsigned32(), k);
                    }
                    let search_string_char = self.string_char_code_at(search_string, k);
                    let is_equal = self.graph().new_node_with_2_nodes(
                        self.simplified().number_equal(),
                        receiver_string_char,
                        search_string_char,
                    );
                    self.goto_if_not::<TNode<Boolean>>(is_equal, out, self.false_constant());
                });
                t_2.live()
            });
        }
        self.goto::<TNode<Boolean>>(out.p(), self.true_constant());
        self.bind::<1>(out.p());
        out.phi_at_as::<Boolean>(0)
    }

    pub unsafe fn reduce_string_prototype_ends_with_with_search_element_string(
        &self,
        search_element_string: StringRef,
    ) -> TNode<Boolean> {
        rt::dcheck!(search_element_string.is_content_accessible());
        let receiver = self.receiver_input();
        let end_position = self.argument_or_undefined(1);
        let zero = self.zero_constant();
        let receiver_string = self.check_string(receiver);
        let length = self.string_length(receiver_string);
        let search_string_length = search_element_string.length() as i32;
        rt::dcheck!(search_string_length <= JSCallReducer::MAX_INLINE_MATCH_SEQUENCE);
        let clamped_end: TNode<Number> = {
            rt::object!(IfBuilder1<Number, Boolean>, t = self.select_if::<Number>(self.is_undefined(end_position)));
            rt::temp!(t_2, function_3<TNode<Number>>);
            rt::temp!(t_3, function_3<TNode<Number>>);
            t.then({
                *t_2.p().m() = rt::function!(move || length);
                t_2.live()
            })
            .else_({
                *t_3.p().m() = rt::function!(move || self
                    .number_min(self.number_max(TNode::from_t_node_smi(self.check_smi(end_position)), zero), length));
                t_3.live()
            })
            .expect_true()
            .value::<{ PHI_MACHINE_REPRESENTATION_OF_NUMBER as u8 }>()
        };
        let start = self.number_subtract(clamped_end, self.number_constant(search_string_length as f64));
        rt::local!(GraphAssemblerLabel<1>, mut out = self.make_label_with_rep(MachineRepresentation::Tagged));
        let search_string_too_long = self.number_less_than(start, zero);
        self.goto_if_with_hint::<TNode<Boolean>>(
            search_string_too_long.to_node_ptr(),
            out.p(),
            BranchHint::False,
            self.false_constant(),
        );
        for i in 0..search_string_length {
            let k = self.number_constant(i as f64);
            let receiver_string_position = TNode::<Number>::unchecked_cast(
                self.type_guard::<Number>(Type::unsigned_small(), self.number_add(k, start)).to_node_ptr(),
            );
            let receiver_string_char = self.string_char_code_at(receiver_string, receiver_string_position);
            let search_string_char = self.jsgraph().constant_no_hole(
                *Ptr::to(&mut search_element_string.get_char(self.broker(), i as u32)).value_move() as f64,
            );
            let is_equal = self.graph().new_node_with_2_nodes(
                self.simplified().number_equal(),
                receiver_string_char,
                search_string_char,
            );
            self.goto_if_not::<TNode<Boolean>>(is_equal, out.p(), self.false_constant());
        }
        self.goto::<TNode<Boolean>>(out.p(), self.true_constant());
        self.bind::<1>(out.p());
        out.phi_at_as::<Boolean>(0)
    }

    pub unsafe fn reduce_string_prototype_ends_with(&self) -> TNode<Boolean> {
        let receiver = self.receiver_input();
        let search_string = self.argument_or_undefined(0);
        let end_position = self.argument_or_undefined(1);
        let zero = self.zero_constant();
        let receiver_string = self.check_string(receiver);
        let length = self.string_length(receiver_string);
        let search_element_string = self.check_string(search_string);
        let search_string_length = self.string_length(search_element_string);
        let clamped_end: TNode<Number> = {
            rt::object!(IfBuilder1<Number, Boolean>, t = self.select_if::<Number>(self.is_undefined(end_position)));
            rt::temp!(t_2, function_3<TNode<Number>>);
            rt::temp!(t_3, function_3<TNode<Number>>);
            t.then({
                *t_2.p().m() = rt::function!(move || length);
                t_2.live()
            })
            .else_({
                *t_3.p().m() = rt::function!(move || self
                    .number_min(self.number_max(TNode::from_t_node_smi(self.check_smi(end_position)), zero), length));
                t_3.live()
            })
            .expect_true()
            .value::<{ PHI_MACHINE_REPRESENTATION_OF_NUMBER as u8 }>()
        };
        let start = self.number_subtract(clamped_end, search_string_length);
        rt::local!(GraphAssemblerLabel<1>, mut out = self.make_label_with_rep(MachineRepresentation::Tagged));
        let search_string_too_long = self.number_less_than(start, zero);
        self.goto_if_with_hint::<TNode<Boolean>>(
            search_string_too_long.to_node_ptr(),
            out.p(),
            BranchHint::False,
            self.false_constant(),
        );
        {
            rt::object!(ForBuilder0, t = self.for_zero_until(search_string_length));
            rt::temp!(t_2, function<*const __policy_storage, *mut TNode<Number>>);
            t.do_({
                let out = out.p();
                *t_2.p().m() = rt::function!(move |k: *mut TNode<Number>| {
                    let mut k = *k;
                    let receiver_string_position = TNode::<Number>::unchecked_cast(
                        self.type_guard::<Number>(Type::unsigned_small(), self.number_add(k, start)).to_node_ptr(),
                    );
                    let receiver_string_char = self.string_char_code_at(receiver_string, receiver_string_position);
                    if !V8_FLAGS.turbo_loop_variable.to_value() {
                        // Without loop variable analysis, Turbofan's typer is unable to derive a
                        // sufficiently precise type here. This is not a soundness problem, but
                        // triggers graph verification errors. So we only insert the type_guard if
                        // necessary.
                        k = self.type_guard::<Number>(Type::unsigned32(), k);
                    }
                    let search_string_char = self.string_char_code_at(search_element_string, k);
                    let is_equal = self.graph().new_node_with_2_nodes(
                        self.simplified().number_equal(),
                        receiver_string_char,
                        search_string_char,
                    );
                    self.goto_if_not::<TNode<Boolean>>(is_equal, out, self.false_constant());
                });
                t_2.live()
            });
        }
        self.goto::<TNode<Boolean>>(out.p(), self.true_constant());
        self.bind::<1>(out.p());
        out.phi_at_as::<Boolean>(0)
    }

    pub unsafe fn reduce_string_prototype_char_at_string_ref(&self, s: StringRef, index: u32) -> TNode<String> {
        rt::dcheck!(s.is_content_accessible());
        if s.is_one_byte_representation() {
            let elem = s.get_char_as_string_or_undefined(self.broker(), index);
            let elem_string: TNode<String> = if elem.has_value() {
                TNode::<String>::unchecked_cast(
                    self.jsgraph().constant_no_hole_object_ref(elem.value_object_ref(), self.broker()),
                )
            } else {
                self.empty_string_constant()
            };
            elem_string
        } else {
            let length = s.length();
            if index >= length {
                return self.empty_string_constant();
            }
            let flat = self.broker().canonical_persistent_handle_handle::<_, Tagged<SeqTwoByteString>>(
                self.broker()
                    .local_isolate_or_isolate()
                    .factory()
                    .new_raw_two_byte_string(1, AllocationType::Old, AllocationHint::new())
                    .to_handle_checked(),
            );
            flat.seq_two_byte_string_set(0, *Ptr::to(&mut s.get_char(self.broker(), index)).value_move());
            let two_byte_elem =
                TNode::<String>::unchecked_cast(self.jsgraph().heap_constant_no_hole(Handle_2::from_handle(flat)));
            two_byte_elem
        }
    }

    pub unsafe fn reduce_string_prototype_char_at(&self, speculation_mode: SpeculationMode) -> TNode<String> {
        let receiver = self.receiver_input();
        let index = self.argument_or_zero_if_undefined(0);
        let receiver_string = self.check_string(receiver);
        let length = self.string_length(receiver_string);
        if matches!(speculation_mode, SpeculationMode::DisallowBoundsCheckSpeculation) {
            let index_smi = TNode::<Number>::from_t_node_smi(self.check_smi(index));
            rt::object!(IfBuilder1<String, Boolean>, t = self.select_if::<String>(self.number_less_than(index_smi, self.zero_constant())));
            rt::temp!(t_5, function_3<TNode<String>>);
            rt::temp!(t_6, function_3<TNode<String>>);
            return t.then({
                *t_5.p().m() = rt::function!(move || self.empty_string_constant());
                t_5.live()
            }).else_({
                *t_6.p().m() = rt::function!(move || -> TNode<String> {
                    rt::object!(IfBuilder1<String, Boolean>, t_2 = self.select_if::<String>(self.number_less_than(index_smi, length)));
                    rt::temp!(t_3, function_3<TNode<String>>);
                    rt::temp!(t_4, function_3<TNode<String>>);
                    t_2.then({
                        *t_3.p().m() = rt::function!(move || self.string_from_single_char_code(TNode::unchecked_cast(self.string_char_code_at(receiver_string, self.type_guard::<Number>(Type::unsigned32(), index_smi)))));
                        t_3.live()
                    }).else_({
                        *t_4.p().m() = rt::function!(move || self.empty_string_constant());
                        t_4.live()
                    }).expect_true().value::<{ PHI_MACHINE_REPRESENTATION_OF_STRING as u8 }>()
                });
                t_6.live()
            }).expect_false().value::<{ PHI_MACHINE_REPRESENTATION_OF_STRING as u8 }>();
        }
        rt::dcheck!(matches!(speculation_mode, SpeculationMode::AllowSpeculation));
        let bounded_index = self.check_bounds(index, length, BytecodeGraphBuilderFlags::new());
        self.string_from_single_char_code(TNode::unchecked_cast(
            self.string_char_code_at(receiver_string, bounded_index),
        ))
    }

    pub unsafe fn reduce_string_prototype_char_code_at(&self, speculation_mode: SpeculationMode) -> TNode<Number> {
        let receiver = self.receiver_input();
        let index = self.argument_or_zero_if_undefined(0);
        let receiver_string = self.check_string(receiver);
        let length = self.string_length(receiver_string);
        if matches!(speculation_mode, SpeculationMode::DisallowBoundsCheckSpeculation) {
            let index_smi = TNode::<Number>::from_t_node_smi(self.check_smi(index));
            rt::object!(IfBuilder1<Number, Boolean>, t = self.select_if::<Number>(self.number_less_than(index_smi, self.zero_constant())));
            rt::temp!(t_5, function_3<TNode<Number>>);
            rt::temp!(t_6, function_3<TNode<Number>>);
            return t.then({
                *t_5.p().m() = rt::function!(move || self.nan_constant());
                t_5.live()
            }).else_({
                *t_6.p().m() = rt::function!(move || -> TNode<Number> {
                    rt::object!(IfBuilder1<Number, Boolean>, t_2 = self.select_if::<Number>(self.number_less_than(index_smi, length)));
                    rt::temp!(t_3, function_3<TNode<Number>>);
                    rt::temp!(t_4, function_3<TNode<Number>>);
                    t_2.then({
                        *t_3.p().m() = rt::function!(move || TNode::<Number>::unchecked_cast(self.string_char_code_at(receiver_string, self.type_guard::<Number>(Type::unsigned32(), index_smi))));
                        t_3.live()
                    }).else_({
                        *t_4.p().m() = rt::function!(move || self.nan_constant());
                        t_4.live()
                    }).expect_true().value::<{ PHI_MACHINE_REPRESENTATION_OF_NUMBER as u8 }>()
                });
                t_6.live()
            }).expect_false().value::<{ PHI_MACHINE_REPRESENTATION_OF_NUMBER as u8 }>();
        }
        rt::dcheck!(matches!(speculation_mode, SpeculationMode::AllowSpeculation));
        let bounded_index = self.check_bounds(index, length, BytecodeGraphBuilderFlags::new());
        TNode::unchecked_cast(self.string_char_code_at(receiver_string, bounded_index))
    }

    pub unsafe fn reduce_string_prototype_slice(&self) -> TNode<String> {
        let receiver = self.receiver_input();
        let receiver_string = self.check_string(receiver);
        let length = self.string_length(receiver_string);
        let start = self.argument(0);
        let mut end = self.argument_or_undefined(1);
        // Special case str.slice(-1) to str.charAt(str.length - 1).
        // This will not hit if the start offset is not known to be the -1 constant
        // during this reduction, nor if the end argument is explicitly rather than
        // implicitly undefined; hopefully in common cases the code will explicitly
        // use the -1 literal.
        if self.argument_count() == 1 {
            let m = NumberMatcher::new(start.to_node_ptr());
            if m.is(Ptr::to(&mut -1.0)) {
                rt::object!(IfBuilder1<String, Boolean>, t = self.select_if::<String>(self.reference_equal(TNode::from_t_node_string(receiver_string), TNode::from_t_node_string(self.empty_string_constant()))));
                rt::temp!(t_2, function_3<TNode<String>>);
                rt::temp!(t_3, function_3<TNode<String>>);
                return t
                    .then({
                        *t_2.p().m() = rt::function!(move || self.empty_string_constant());
                        t_2.live()
                    })
                    .else_({
                        let receiver_string = receiver_string.p();
                        let m = m.p();
                        *t_3.p().m() = rt::function!(move || self.string_from_single_char_code(TNode::unchecked_cast(
                            self.string_char_code_at(
                                *receiver_string,
                                self.type_guard::<Number>(
                                    Type::unsigned32(),
                                    self.number_add(length, TNode::unchecked_cast(m.base.base.node()))
                                )
                            )
                        )));
                        t_3.live()
                    })
                    .value::<{ PHI_MACHINE_REPRESENTATION_OF_STRING as u8 }>();
            }
        }
        let start_smi = TNode::<Number>::from_t_node_smi(self.check_smi(start));
        let end_smi: TNode<Number> = {
            rt::object!(IfBuilder1<Number, Boolean>, t = self.select_if::<Number>(self.is_undefined(end)));
            rt::temp!(t_2, function_3<TNode<Number>>);
            rt::temp!(t_3, function_3<TNode<Number>>);
            t.then({
                *t_2.p().m() = rt::function!(move || length);
                t_2.live()
            })
            .else_({
                t_3.p().construct(ReduceStringPrototypeSliceClosure { this_: self.p(), end: end.p() });
                t_3.live()
            })
            .expect_false()
            .value::<{ PHI_MACHINE_REPRESENTATION_OF_NUMBER as u8 }>()
        };
        let zero = self.zero_constant();
        let from_untyped: TNode<Number> = {
            rt::object!(IfBuilder1<Number, Boolean>, t = self.select_if::<Number>(self.number_less_than(start_smi, zero)));
            rt::temp!(t_2, function_3<TNode<Number>>);
            rt::temp!(t_3, function_3<TNode<Number>>);
            t.then({
                *t_2.p().m() = rt::function!(move || self.number_max(self.number_add(length, start_smi), zero));
                t_2.live()
            })
            .else_({
                *t_3.p().m() = rt::function!(move || self.number_min(start_smi, length));
                t_3.live()
            })
            .expect_false()
            .value::<{ PHI_MACHINE_REPRESENTATION_OF_NUMBER as u8 }>()
        };
        // {from} is always in non-negative Smi range, but our typer cannot figure
        // that out yet.
        let mut from = self.type_guard_unsigned_small(TNode::from_t_node_number(from_untyped));
        let to_untyped: TNode<Number> = {
            rt::object!(IfBuilder1<Number, Boolean>, t = self.select_if::<Number>(self.number_less_than(end_smi, zero)));
            rt::temp!(t_2, function_3<TNode<Number>>);
            rt::temp!(t_3, function_3<TNode<Number>>);
            t.then({
                *t_2.p().m() = rt::function!(move || self.number_max(self.number_add(length, end_smi), zero));
                t_2.live()
            })
            .else_({
                *t_3.p().m() = rt::function!(move || self.number_min(end_smi, length));
                t_3.live()
            })
            .expect_false()
            .value::<{ PHI_MACHINE_REPRESENTATION_OF_NUMBER as u8 }>()
        };
        // {to} is always in non-negative Smi range, but our typer cannot figure that
        // out yet.
        let mut to = self.type_guard_unsigned_small(TNode::from_t_node_number(to_untyped));
        rt::object!(IfBuilder1<String, Boolean>, t = self.select_if::<String>(self.number_less_than(TNode::from_t_node_smi(from), TNode::from_t_node_smi(to))));
        rt::temp!(t_2, function_3<TNode<String>>);
        rt::temp!(t_3, function_3<TNode<String>>);
        t.then({
            let receiver_string = receiver_string.p();
            let from = from.p();
            let to = to.p();
            *t_2.p().m() = rt::function!(move || self.string_substring(
                *receiver_string,
                TNode::from_t_node_smi(*from),
                TNode::from_t_node_smi(*to)
            ));
            t_2.live()
        })
        .else_({
            *t_3.p().m() = rt::function!(move || self.empty_string_constant());
            t_3.live()
        })
        .expect_true()
        .value::<{ PHI_MACHINE_REPRESENTATION_OF_STRING as u8 }>()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceStringPrototypeSliceClosure {
    pub this_: Ptr<JSCallReducerAssembler>,
    pub end: Ptr<TNode<Object>>,
}

impl ReduceStringPrototypeSliceClosure {
    #[inline]
    pub unsafe fn call(&self) -> TNode<Smi> { self.this_.check_smi(*self.end) }
}

impl JSCallReducerAssembler {
    pub unsafe fn reduce_js_call_math_min_max_with_array_like(&self, builtin: Builtin) -> TNode<Object> {
        let n = JSCallWithArrayLikeNode::new(self.node_ptr());
        let arguments_list = JSCallOrConstructNode::argument(&n, 0);
        rt::local!(GraphAssemblerLabel0, call_builtin = self.make_label());
        rt::local!(GraphAssemblerLabel<1>, mut done = self.make_label_with_rep(MachineRepresentation::Tagged));
        // Check if {arguments_list} is a JSArray.
        self.goto_if_2(self.object_is_smi(arguments_list).to_node_ptr(), call_builtin);
        let arguments_list_map = self.load_field::<Map>(
            Ptr::to(&mut AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false))),
            TNode::unchecked_cast(arguments_list.to_node_ptr()),
        );
        let arguments_list_instance_type = self.load_field::<Number>(
            Ptr::to(&mut AccessBuilder::for_map_instance_type()),
            TNode::from_t_node_map(arguments_list_map),
        );
        let check_instance_type =
            self.number_equal(arguments_list_instance_type, self.number_constant(instance_types::JS_ARRAY_TYPE as f64));
        self.goto_if_not_node(check_instance_type.to_node_ptr(), call_builtin);
        // Check if {arguments_list} has PACKED_DOUBLE_ELEMENTS.
        let arguments_list_elements_kind = self.load_map_elements_kind(arguments_list_map);
        let check_element_kind = self.number_equal(
            arguments_list_elements_kind,
            self.number_constant(ElementsKind::PACKED_DOUBLE_ELEMENTS as u8 as f64),
        );
        self.goto_if_not_node(check_element_kind.to_node_ptr(), call_builtin);
        // If {arguments_list} is a JSArray with PACKED_DOUBLE_ELEMENTS, calculate the
        // result with inlined loop.
        let array_arguments_list = TNode::<JSArray>::unchecked_cast(arguments_list.to_node_ptr());
        self.goto::<TNode<Object>>(
            done.p(),
            if builtin == builtin::MathMax {
                self.double_array_max(array_arguments_list)
            } else {
                self.double_array_min(array_arguments_list)
            },
        );
        // Otherwise, call BuiltinMathMin/Max as usual.
        self.bind_0(call_builtin);
        let call = self.copy_node();
        let p = n.parameters();
        // Set SpeculationMode to DisallowSpeculation to avoid infinite
        // recursion.
        NodeProperties::change_op(
            call.to_node_ptr(),
            self.javascript().call_with_array_like(
                p.frequency(),
                p.feedback(),
                SpeculationMode::DisallowSpeculation,
                p.feedback_relation(),
            ),
        );
        self.goto::<TNode<Object>>(done.p(), call);
        self.bind::<1>(done.p());
        done.phi_at_as::<Object>(0)
    }
}

impl IteratingArrayBuiltinReducerAssembler {
    pub unsafe fn reduce_array_prototype_at(
        &self,
        maps: Ptr<ZoneVector<MapRef>>,
        needs_fallback_builtin_call: bool,
    ) -> TNode<Object> {
        let receiver = self.receiver_input_as::<JSArray>();
        let index = self.argument_or_zero_if_undefined(0);
        let index_num = TNode::<Number>::from_t_node_smi(self.check_smi(index));
        let elements = self.load_elements(TNode::from_t_node_js_array(receiver));
        let receiver_map = TNode::<Map>::unchecked_cast(self.load_field_node(
            Ptr::to(&mut AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false))),
            receiver.to_node_ptr(),
        ));
        rt::local!(GraphAssemblerLabel<1>, mut out = self.make_label_with_rep(MachineRepresentation::Tagged));
        for map in rt::values(maps.begin_mut(), maps.end_mut()) {
            rt::dcheck!(map.supports_fast_array_iteration(JSGraphAssembler::broker(self)));
            rt::local!(GraphAssemblerLabel0, correct_map_label = self.make_label());
            rt::local!(GraphAssemblerLabel0, wrong_map_label = self.make_label());
            let is_map_equal = self.reference_equal(TNode::from_t_node_map(receiver_map), self.constant(map.base.base));
            self.branch(is_map_equal.to_node_ptr(), correct_map_label, wrong_map_label);
            self.bind_0(correct_map_label);
            let length = TNode::<Number>::from_t_node_smi(self.load_js_array_length(receiver, map.elements_kind()));
            // If index is less than 0, then subtract from length.
            let cond = self.number_less_than(index_num, self.zero_constant());
            // Most common usage should be .at(-1)
            let mut real_index_num: TNode<Number> = {
                rt::object!(IfBuilder1<Number, Boolean>, t = self.select_if::<Number>(cond));
                rt::temp!(t_2, function_3<TNode<Number>>);
                rt::temp!(t_3, function_3<TNode<Number>>);
                t.then({
                    *t_2.p().m() = rt::function!(move || self.number_add(length, index_num));
                    t_2.live()
                })
                .else_({
                    *t_3.p().m() = rt::function!(move || index_num);
                    t_3.live()
                })
                .expect_true()
                .value::<{ PHI_MACHINE_REPRESENTATION_OF_NUMBER as u8 }>()
            };
            // Bound checking.
            self.goto_if::<TNode<Undefined>>(
                self.number_less_than(real_index_num, self.zero_constant()).to_node_ptr(),
                out.p(),
                self.undefined_constant(),
            );
            self.goto_if_not::<TNode<Undefined>>(
                self.number_less_than(real_index_num, length).to_node_ptr(),
                out.p(),
                self.undefined_constant(),
            );
            if FlagValues::TURBO_TYPER_HARDENING.to_value() {
                real_index_num = self.check_bounds(
                    TNode::from_t_node_number(real_index_num),
                    length,
                    BytecodeGraphBuilderFlags::from_flag(check_bounds_flag::ABORT_ON_OUT_OF_BOUNDS),
                );
            }
            // Retrieving element at index.
            let mut element = self.load_element(
                Ptr::to(&mut AccessBuilder::for_fixed_array_element_with_kind(map.elements_kind())),
                TNode::from_t_node_fixed_array_base(elements),
                real_index_num,
            );
            if is_holey_elements_kind(map.elements_kind()) {
                // This case is needed in particular for HOLEY_DOUBLE_ELEMENTS: raw
                // doubles are stored in the FixedDoubleArray, and need to be converted to
                // HeapNumber or to Smi so that this function can return an Object. The
                // automatic converstion performed by
                // RepresentationChanger::get_tagged_representation_for does not handle
                // holes, so we convert manually a potential hole here.
                element = self.convert_hole_to_undefined(element, map.elements_kind());
            }
            self.goto::<TNode<Object>>(out.p(), element);
            self.bind_0(wrong_map_label);
        }
        if needs_fallback_builtin_call {
            let mut n = JSCallNode::new(self.node_ptr());
            let p = n.parameters();
            // We set SpeculationMode to DisallowSpeculation to avoid infinite
            // recursion on the node we're creating (since, after all, it's calling
            // Array.Prototype.at).
            let op = self.javascript().call(
                JSCallOrConstructNode::arity_for_argc(1) as usize,
                p.frequency(),
                p.feedback(),
                ConvertReceiverMode::NotNullOrUndefined,
                SpeculationMode::DisallowSpeculation,
                CallFeedbackRelation::Target,
            );
            let fallback_builtin = self.node_ptr().input_at(0);
            let res = self.may_throw(Ptr::to(
                &mut rt::scoped::<function_3<TNode<Object>>>(rt::function!({
                    let receiver = receiver.p();
                    let n = n.p();
                    move || {
                        self.add_node_as::<Object>(self.graph().new_node_js_array(
                            op,
                            fallback_builtin,
                            *receiver,
                            index,
                            JSCallOrConstructNode::feedback_vector(&*n),
                            self.context_input(),
                            n.base.base.frame_state(),
                            self.effect(),
                            self.control(),
                        ))
                    }
                }))
                .0,
            ));
            self.goto::<TNode<Object>>(out.p(), res);
        } else {
            self.goto::<TNode<Undefined>>(out.p(), self.undefined_constant());
        }
        self.bind::<1>(out.p());
        out.phi_at_as::<Object>(0)
    }

    pub unsafe fn reduce_array_prototype_push(&self, inference: Ptr<MapInference>) -> TNode<Number> {
        let num_push_arguments = self.argument_count();
        let receiver_maps = inference.get_maps();
        rt::object!(SmallVector<MachineRepresentation, 4>, argument_reps = <SmallVector<MachineRepresentation, 4>>::construct());
        rt::object!(SmallVector<Ptr<Node>, 4>, argument_nodes = <SmallVector<Ptr<Node>, 4>>::construct());
        for i in 0..num_push_arguments {
            argument_reps.push_back(MachineRepresentation::Tagged);
            argument_nodes.push_back(self.argument(i).to_node_ptr());
        }
        let mut receiver = self.receiver_input_as::<JSArray>();
        let receiver_map = self.load_map(TNode::from_t_node_js_array(receiver));
        let mut double_label = rt::room!(GraphAssemblerDynamicLabel);
        {
            rt::object!(SmallVector<MachineRepresentation, 4>, t = <SmallVector<MachineRepresentation, 4>>::construct_copy::<{ INLINE_SIZE_4 }>(argument_reps));
            self.make_label_machine_representation(double_label.p(), t);
        }
        let _double_label = rt::guard(double_label.p());
        let mut smi_label = rt::room!(GraphAssemblerDynamicLabel);
        {
            rt::object!(SmallVector<MachineRepresentation, 4>, t = <SmallVector<MachineRepresentation, 4>>::construct_copy::<{ INLINE_SIZE_4 }>(argument_reps));
            self.make_label_machine_representation(smi_label.p(), t);
        }
        let _smi_label = rt::guard(smi_label.p());
        let mut object_label = rt::room!(GraphAssemblerDynamicLabel);
        {
            rt::object!(SmallVector<MachineRepresentation, 4>, t = <SmallVector<MachineRepresentation, 4>>::construct_copy::<{ INLINE_SIZE_4 }>(argument_reps));
            self.make_label_machine_representation(object_label.p(), t);
        }
        let _object_label = rt::guard(object_label.p());
        let mut i: usize = 0;
        while i < receiver_maps.size() {
            let map = receiver_maps.index(i);
            let kind = map.elements_kind();
            if i < receiver_maps.size().wrapping_sub(1) {
                let is_map_equal =
                    self.reference_equal(TNode::from_t_node_map(receiver_map), self.constant(map.base.base));
                if is_double_elements_kind(kind) {
                    let a = is_map_equal.to_node_ptr();
                    rt::object!(
                        SmallVector<Ptr<Node>, 4>,
                        t = <SmallVector<Ptr<Node>, 4>>::construct_copy::<{ INLINE_SIZE_4 }>(argument_nodes)
                    );
                    self.goto_if_node_small_vector(a, double_label.p(), t);
                } else if is_smi_elements_kind(kind) {
                    let a = is_map_equal.to_node_ptr();
                    rt::object!(
                        SmallVector<Ptr<Node>, 4>,
                        t = <SmallVector<Ptr<Node>, 4>>::construct_copy::<{ INLINE_SIZE_4 }>(argument_nodes)
                    );
                    self.goto_if_node_small_vector(a, smi_label.p(), t);
                } else {
                    let a = is_map_equal.to_node_ptr();
                    rt::object!(
                        SmallVector<Ptr<Node>, 4>,
                        t = <SmallVector<Ptr<Node>, 4>>::construct_copy::<{ INLINE_SIZE_4 }>(argument_nodes)
                    );
                    self.goto_if_node_small_vector(a, object_label.p(), t);
                }
            } else if is_double_elements_kind(kind) {
                rt::object!(
                    SmallVector<Ptr<Node>, 4>,
                    t = <SmallVector<Ptr<Node>, 4>>::construct_copy::<{ INLINE_SIZE_4 }>(argument_nodes)
                );
                self.goto_node_small_vector(double_label.p(), t);
            } else if is_smi_elements_kind(kind) {
                rt::object!(
                    SmallVector<Ptr<Node>, 4>,
                    t = <SmallVector<Ptr<Node>, 4>>::construct_copy::<{ INLINE_SIZE_4 }>(argument_nodes)
                );
                self.goto_node_small_vector(smi_label.p(), t);
            } else {
                rt::object!(
                    SmallVector<Ptr<Node>, 4>,
                    t = <SmallVector<Ptr<Node>, 4>>::construct_copy::<{ INLINE_SIZE_4 }>(argument_nodes)
                );
                self.goto_node_small_vector(object_label.p(), t);
            }
            i += 1;
        }
        rt::local!(GraphAssemblerLabel<1>, mut return_label = self.make_label_with_rep(MachineRepresentation::Tagged));
        let build_array_push = {
            let receiver = receiver.p();
            let return_label = return_label.p();
            move |kind: ElementsKind, push_arguments: Ptr<SmallVector<Ptr<Node>, 1>>| {
                // Only support PACKED_ELEMENTS and PACKED_DOUBLE_ELEMENTS, as "markers" of
                // what the elements array is (a FixedArray or FixedDoubleArray).
                rt::dcheck!(matches!(kind, ElementsKind::PACKED_ELEMENTS | ElementsKind::PACKED_DOUBLE_ELEMENTS));
                // Load the "length" property of the {receiver}.
                let length = self.load_js_array_length(*receiver, kind);
                let mut return_value = TNode::<Number>::from_t_node_smi(length);
                // Check if we have any {values} to push.
                if num_push_arguments > 0 {
                    // Compute the resulting "length" of the {receiver}.
                    return_value = self
                        .number_add(TNode::from_t_node_smi(length), self.number_constant(num_push_arguments as f64));
                    let new_length = return_value;
                    // Load the elements backing store of the {receiver}.
                    let mut elements = self.load_elements(TNode::from_t_node_js_array(*receiver));
                    let elements_length = self.load_fixed_array_base_length(elements);
                    elements = self.maybe_grow_fast_elements(
                        kind,
                        self.feedback(),
                        *receiver,
                        elements,
                        self.number_add(
                            TNode::from_t_node_smi(length),
                            self.number_constant(num_push_arguments.wrapping_sub(1) as f64),
                        ),
                        TNode::from_t_node_smi(elements_length),
                    );
                    // Update the JSArray::length field. Since this is observable,
                    // there must be no other check after this.
                    self.store_js_array_length(*receiver, new_length, kind);
                    // Append the {values} to the {elements}.
                    for i in 0..num_push_arguments {
                        self.store_fixed_array_base_element(
                            elements,
                            self.number_add(TNode::from_t_node_smi(length), self.number_constant(i as f64)),
                            TNode::unchecked_cast(*push_arguments.index_mut(i as usize)),
                            kind,
                        );
                    }
                }
                self.goto::<TNode<Number>>(return_label, return_value);
            }
        };
        if double_label.is_used() {
            self.bind_4294967295(double_label.p());
            rt::object!(
                SmallVector<Ptr<Node>, 1>,
                push_arguments = <SmallVector<Ptr<Node>, 1>>::construct_with_size::<{ INLINE_SIZE_1 }>(
                    num_push_arguments as usize,
                    rt::zeroed!(allocator<Ptr<Node>>)
                )
            );
            for i in 0..num_push_arguments {
                let mut value = self.check_number(TNode::unchecked_cast(double_label.phi_at(i as usize))).to_node_ptr();
                // Make sure we do not store signaling NaNs into double arrays.
                value = self
                    .add_node_as::<Number>(self.graph().new_node_with_node(
                        self.simplified().number_silence_nan(SilenceNanMode::SilenceUndefined),
                        value,
                    ))
                    .to_node_ptr();
                *push_arguments.index_mut(i as usize).m() = value;
            }
            build_array_push(ElementsKind::PACKED_DOUBLE_ELEMENTS, push_arguments);
        }
        if smi_label.is_used() {
            self.bind_4294967295(smi_label.p());
            rt::object!(
                SmallVector<Ptr<Node>, 4>,
                push_arguments = <SmallVector<Ptr<Node>, 4>>::construct_with_size::<{ INLINE_SIZE_4 }>(
                    num_push_arguments as usize,
                    rt::zeroed!(allocator<Ptr<Node>>)
                )
            );
            for i in 0..num_push_arguments {
                let mut value = self.check_smi(TNode::unchecked_cast(smi_label.phi_at(i as usize))).to_node_ptr();
                *push_arguments.index_mut(i as usize).m() = value;
            }
            rt::object!(
                SmallVector<Ptr<Node>, 4>,
                t = <SmallVector<Ptr<Node>, 4>>::construct_copy::<{ INLINE_SIZE_4 }>(push_arguments)
            );
            self.goto_node_small_vector(object_label.p(), t);
        }
        if object_label.is_used() {
            self.bind_4294967295(object_label.p());
            rt::object!(
                SmallVector<Ptr<Node>, 1>,
                push_arguments = <SmallVector<Ptr<Node>, 1>>::construct_with_size::<{ INLINE_SIZE_1 }>(
                    num_push_arguments as usize,
                    rt::zeroed!(allocator<Ptr<Node>>)
                )
            );
            for i in 0..num_push_arguments {
                *push_arguments.index_mut(i as usize).m() = object_label.phi_at(i as usize);
            }
            build_array_push(ElementsKind::PACKED_ELEMENTS, push_arguments);
        }
        self.bind::<1>(return_label.p());
        TNode::unchecked_cast(return_label.phi_at(0))
    }
}

// ---- Array.prototype.sort inline insertion sort
// --------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SortFrameStateParams {
    pub jsgraph: Ptr<JSGraph>,
    pub shared: SharedFunctionInfoRef,
    pub context: TNode<Context>,
    pub target: TNode<Object>,
    pub outer_frame_state: FrameState,
    pub receiver: TNode<Object>,
    pub comparefn: TNode<Object>,
    pub temp_array: TNode<Object>,
    pub original_length: TNode<Object>,
}

/// Deopt frame states for the inlined sort.  Continuations feed the
/// temp_array snapshot to the generic PowerSort tail, preserving the spec's
/// _items_ snapshot semantics across deopts (ECMA-262 23.1.3.30).
pub unsafe fn sort_continue_from_snapshot_eager_frame_state(params: Ptr<SortFrameStateParams>) -> FrameState {
    let mut checkpoint_params: [Ptr<Node>; 4] = [
        params.receiver.to_node_ptr(),
        params.comparefn.to_node_ptr(),
        params.temp_array.to_node_ptr(),
        params.original_length.to_node_ptr(),
    ];
    create_java_script_builtin_continuation_frame_state(
        params.jsgraph,
        params.shared,
        builtin::ArraySortContinueFromSnapshotEagerDeoptContinuation,
        params.target.to_node_ptr(),
        params.context.to_node_ptr(),
        checkpoint_params.p().cast(),
        arraysize_2!(checkpoint_params),
        params.outer_frame_state.to_node_ptr(),
        ContinuationFrameStateMode::EAGER,
    )
}

pub unsafe fn sort_continue_from_snapshot_lazy_frame_state(params: Ptr<SortFrameStateParams>) -> FrameState {
    let mut checkpoint_params: [Ptr<Node>; 4] = [
        params.receiver.to_node_ptr(),
        params.comparefn.to_node_ptr(),
        params.temp_array.to_node_ptr(),
        params.original_length.to_node_ptr(),
    ];
    create_java_script_builtin_continuation_frame_state(
        params.jsgraph,
        params.shared,
        builtin::ArraySortContinueFromSnapshotLazyDeoptContinuation,
        params.target.to_node_ptr(),
        params.context.to_node_ptr(),
        checkpoint_params.p().cast(),
        arraysize_2!(checkpoint_params),
        params.outer_frame_state.to_node_ptr(),
        ContinuationFrameStateMode::LAZY,
    )
}

// ---- Array.prototype.forEach
// --------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForEachFrameStateParams {
    pub jsgraph: Ptr<JSGraph>,
    pub shared: SharedFunctionInfoRef,
    pub context: TNode<Context>,
    pub target: TNode<Object>,
    pub outer_frame_state: FrameState,
    pub receiver: TNode<Object>,
    pub callback: TNode<Object>,
    pub this_arg: TNode<Object>,
    pub original_length: TNode<Object>,
}

pub unsafe fn for_each_loop_lazy_frame_state(params: Ptr<ForEachFrameStateParams>, k: TNode<Object>) -> FrameState {
    let builtin = builtin::ArrayForEachLoopLazyDeoptContinuation;
    let mut checkpoint_params: [Ptr<Node>; 5] = [
        params.receiver.to_node_ptr(),
        params.callback.to_node_ptr(),
        params.this_arg.to_node_ptr(),
        k.to_node_ptr(),
        params.original_length.to_node_ptr(),
    ];
    create_java_script_builtin_continuation_frame_state(
        params.jsgraph,
        params.shared,
        builtin,
        params.target.to_node_ptr(),
        params.context.to_node_ptr(),
        checkpoint_params.p().cast(),
        arraysize_2!(checkpoint_params),
        params.outer_frame_state.to_node_ptr(),
        ContinuationFrameStateMode::LAZY,
    )
}

pub unsafe fn for_each_loop_eager_frame_state(params: Ptr<ForEachFrameStateParams>, k: TNode<Object>) -> FrameState {
    let builtin = builtin::ArrayForEachLoopEagerDeoptContinuation;
    let mut checkpoint_params: [Ptr<Node>; 5] = [
        params.receiver.to_node_ptr(),
        params.callback.to_node_ptr(),
        params.this_arg.to_node_ptr(),
        k.to_node_ptr(),
        params.original_length.to_node_ptr(),
    ];
    create_java_script_builtin_continuation_frame_state(
        params.jsgraph,
        params.shared,
        builtin,
        params.target.to_node_ptr(),
        params.context.to_node_ptr(),
        checkpoint_params.p().cast(),
        arraysize_2!(checkpoint_params),
        params.outer_frame_state.to_node_ptr(),
        ContinuationFrameStateMode::EAGER,
    )
}

impl IteratingArrayBuiltinReducerAssembler {
    pub unsafe fn reduce_array_prototype_for_each(
        &self,
        inference: Ptr<MapInference>,
        has_stability_dependency: bool,
        kind: ElementsKind,
        shared: SharedFunctionInfoRef,
    ) -> TNode<Object> {
        let outer_frame_state = self.frame_state_input();
        let context = self.context_input();
        let target = self.target_input();
        let mut receiver = self.receiver_input_as::<JSArray>();
        let fncallback = self.argument_or_undefined(0);
        let this_arg = self.argument_or_undefined(1);
        let original_length = TNode::<Number>::from_t_node_smi(self.load_js_array_length(receiver, kind));
        let mut frame_state_params = ForEachFrameStateParams {
            jsgraph: self.jsgraph(),
            shared,
            context,
            target,
            outer_frame_state,
            receiver: TNode::from_t_node_js_array(receiver),
            callback: fncallback,
            this_arg,
            original_length: TNode::from_t_node_number(original_length),
        };
        self.throw_if_not_callable(
            fncallback,
            for_each_loop_lazy_frame_state(frame_state_params.p(), TNode::from_t_node_number(self.zero_constant())),
        );
        {
            rt::object!(ForBuilder0, t = self.for_zero_until(original_length));
            rt::temp!(t_2, function<*const __policy_storage, *mut TNode<Number>>);
            t.do_({
                let frame_state_params = frame_state_params.p();
                let receiver = receiver.p();
                *t_2.p().m() = rt::function!(move |k: *mut TNode<Number>| {
                    let mut k = *k;
                    self.checkpoint(for_each_loop_eager_frame_state(frame_state_params, TNode::from_t_node_number(k)));
                    // Deopt if the map has changed during the iteration.
                    self.maybe_insert_map_checks(inference, has_stability_dependency);
                    let mut element = TNode::<Object>::new();
                    let mut t_3 = self.safe_load_element(kind, *receiver, k);
                    Ptr::to(&mut tie_with_2_args(k.p(), element.p())).assign_pair(t_3.p());
                    rt::local!(GraphAssemblerLabel0, continue_label = self.make_label());
                    element = self.maybe_skip_hole_object(element, kind, continue_label);
                    let next_k = self.number_add(k, self.one_constant());
                    self.js_call3(
                        fncallback,
                        this_arg,
                        element,
                        TNode::from_t_node_number(k),
                        TNode::from_t_node_js_array(*receiver),
                        for_each_loop_lazy_frame_state(frame_state_params, TNode::from_t_node_number(next_k)),
                    );
                    self.goto_graph_assembler_label(continue_label);
                    self.bind_0(continue_label);
                });
                t_2.live()
            });
        }
        TNode::from_t_node_undefined(self.undefined_constant())
    }

    pub unsafe fn reduce_array_prototype_sort(
        &self,
        inference: Ptr<MapInference>,
        has_stability_dependency: bool,
        kind: ElementsKind,
        shared: SharedFunctionInfoRef,
    ) -> TNode<Object> {
        // Inline a small insertion sort directly into the Turbofan graph.
        //
        // Fast path (length <= MAX_INLINE_SORT_LENGTH):
        //   1. Copy receiver's elements into a temporary FixedArray (the spec's
        //      _items_ snapshot per ECMA-262 23.1.3.30).
        //   2. Insertion-sort the temp array, calling comparefn for each
        //      comparison.  After each shift, restore the pivot to temp_array[j]
        //      so that the array remains a valid permutation of the original
        //      elements at every cmp call boundary.
        //   3. Copy sorted elements back into the receiver.
        //
        // Slow path (length > MAX_INLINE_SORT_LENGTH):
        //   Call Array.prototype.sort with DisallowSpeculation to prevent
        //   re-reduction.
        //
        // On any deopt the ArraySortContinueFromSnapshot{Eager,Lazy}DeoptContinuation
        // builtins hand temp_array + the original length to the generic PowerSort
        // tail.  This preserves the spec's snapshot semantics across deopts:
        // comparefn side effects on the receiver are overwritten by the writeback
        // and never leak into the final result.
        let outer_frame_state = self.frame_state_input();
        let context = self.context_input();
        let target = self.target_input();
        let receiver = self.receiver_input_as::<JSArray>();
        let comparefn = self.argument_or_undefined(0);
        let mut original_length = TNode::<Number>::from_t_node_smi(self.load_js_array_length(receiver, kind));
        // Branch: fast path vs slow path.
        rt::local!(GraphAssemblerLabel0, slow_label = self.make_deferred_label());
        rt::local!(GraphAssemblerLabel0, done_label = self.make_label());
        // length > MAX_INLINE_SORT_SIZE -> slow path.
        self.goto_if_2(
            self.number_less_than(self.number_constant(MAX_INLINE_SORT_SIZE as f64), original_length).to_node_ptr(),
            slow_label,
        );
        if FlagValues::TURBO_TYPER_HARDENING.to_value() {
            original_length = self.check_bounds(
                TNode::from_t_node_number(original_length),
                self.number_constant((JSArray::MAX_INLINE_SORT_LENGTH + 1) as f64),
                BytecodeGraphBuilderFlags::from_flag(check_bounds_flag::ABORT_ON_OUT_OF_BOUNDS),
            );
        }
        // Fast path: inline insertion sort on a temporary FixedArray.
        {
            // Allocate a temporary FixedArray of MAX_INLINE_SORT_SIZE.  We always
            // allocate the max size so that the allocation is constant-sized.
            let fixed_array_map = self.broker().fixed_array_map();
            let ab = AllocationBuilder::new(
                self.jsgraph(),
                self.broker(),
                self.effect().to_node_ptr(),
                self.control().to_node_ptr(),
            );
            check!(
                ab.can_allocate_array(MAX_INLINE_SORT_SIZE, fixed_array_map, AllocationType::Young),
                c"ab.CanAllocateArray(kMaxInlineSortSize, fixed_array_map)"
            );
            ab.allocate_array(MAX_INLINE_SORT_SIZE, fixed_array_map, AllocationType::Young);
            for k in 0..MAX_INLINE_SORT_SIZE {
                ab.store(
                    Ptr::to(&mut AccessBuilder::for_fixed_array_slot(k as usize, WriteBarrierKind::FullWriteBarrier)),
                    self.jsgraph().zero_constant().to_node_ptr(),
                );
            }
            let mut temp_array = TNode::<FixedArray>::unchecked_cast(ab.finish());
            self.initialize_effect_control(temp_array.to_node_ptr(), self.control().to_node_ptr());
            // Deopt frame state params: temp_array (the snapshot) and original_length
            // are threaded through every continuation point so the continuation
            // builtin can hand the snapshot to the generic PowerSort tail.
            let frame_state_params = SortFrameStateParams {
                jsgraph: self.jsgraph(),
                shared,
                context,
                target,
                outer_frame_state,
                receiver: TNode::from_t_node_js_array(receiver),
                comparefn,
                temp_array: TNode::from_t_node_fixed_array(temp_array),
                original_length: TNode::from_t_node_number(original_length),
            };
            // Copy-in: temp_array[k] = elements[k] for k in [0, length).
            // No CheckBounds needed: k in [0, length) and the receiver's length is
            // original_length (no callbacks have run yet).
            let mut element_access = AccessBuilder::for_fixed_array_element_with_kind(kind);
            let mut elements = self.load_elements(TNode::from_t_node_js_array(receiver));
            // For PACKED_ELEMENTS the receiver may contain Undefined values, which
            // CompareArrayElements (ECMA-262 23.1.3.30) special-cases by sorting to
            // the end without invoking the comparator -- semantics the inlined
            // insertion sort cannot implement.  Deopt during the copy-in if we see
            // any; the deopt resumes at the .sort call site and the generic builtin
            // (which compacts Undefineds before sorting) handles it correctly.
            // PACKED_SMI_ELEMENTS cannot hold Undefined, so the check is omitted.
            let check_undefined = !is_smi_elements_kind(kind);
            {
                rt::object!(ForBuilder0, t = self.for_zero_until(original_length));
                rt::temp!(t_2, function<*const __policy_storage, *mut TNode<Number>>);
                t.do_({
                    let element_access = element_access.p();
                    let elements = elements.p();
                    let temp_array = temp_array.p();
                    *t_2.p().m() = rt::function!(move |k: *mut TNode<Number>| {
                        let mut k = *k;
                        if !V8_FLAGS.turbo_loop_variable.to_value() {
                            // Without loop variable analysis, Turbofan's typer is unable to
                            // derive a sufficiently precise type here. This is not a soundness
                            // problem, but triggers graph verification errors. So we only
                            // insert the type_guard if necessary.
                            k = TNode::<Number>::unchecked_cast(
                                self.type_guard::<Number>(Type::unsigned_small(), k).to_node_ptr(),
                            );
                        }
                        let element =
                            self.load_element(element_access, TNode::from_t_node_fixed_array_base(*elements), k);
                        if check_undefined {
                            self.check_if(
                                self.boolean_not(self.is_undefined(element).to_node_ptr()),
                                DeoptimizeReason::HoleOrUndefined,
                                self.feedback(),
                            );
                        }
                        self.store_element(
                            element_access,
                            temp_array.to_node_ptr(),
                            k.to_node_ptr(),
                            element.to_node_ptr(),
                        );
                    });
                    t_2.live()
                });
            }
            // Outer loop: for (i = 1; i < length; i++).
            rt::local!(GraphAssemblerLabel0, outer_exit = self.make_label());
            {
                rt::object!(outer_scope = GraphAssemblerLoopScope::<LoopScopeInternal, 1>::construct(self.p().cast()));
                let outer_header = outer_scope.loop_header_label();
                rt::local!(GraphAssemblerLabel0, outer_body = self.make_label());
                self.goto::<TNode<Number>>(outer_header, self.one_constant());
                self.bind::<1>(outer_header);
                let mut i = outer_header.phi_at_as::<Number>(0);
                if !V8_FLAGS.turbo_loop_variable.to_value() {
                    // Without loop variable analysis, Turbofan's typer is unable to
                    // derive a sufficiently precise type here. This is not a soundness
                    // problem, but triggers graph verification errors. So we only
                    // insert the type_guard if necessary.
                    i = TNode::<Number>::unchecked_cast(
                        self.type_guard::<Number>(Type::unsigned_small(), i).to_node_ptr(),
                    );
                }
                self.branch_with_hint_node(
                    self.number_less_than(i, original_length).to_node_ptr(),
                    outer_body,
                    outer_exit,
                    BranchHint::None,
                );
                self.bind_0(outer_body);
                // Load pivot = temp_array[i].
                let pivot = self.load_element(element_access.p(), TNode::from_t_node_fixed_array(temp_array), i);
                // Inner loop: j = i-1 downto 0.
                rt::local!(GraphAssemblerLabel0, inner_exit = self.make_deferred_label());
                {
                    rt::object!(
                        inner_scope = GraphAssemblerLoopScope::<LoopScopeInternal, 1>::construct(self.p().cast())
                    );
                    let inner_header = inner_scope.loop_header_label();
                    let j_init = self.number_add(i, self.number_constant(-1.0));
                    self.goto::<TNode<Number>>(inner_header, j_init);
                    self.bind::<1>(inner_header);
                    let mut j = inner_header.phi_at_as::<Number>(0);
                    if !V8_FLAGS.turbo_loop_variable.to_value() {
                        // Without loop variable analysis, Turbofan's typer is unable to
                        // derive a sufficiently precise type here. This is not a
                        // soundness problem, but triggers graph verification errors. So
                        // we only insert the type_guard if necessary.  signed_small (not
                        // unsigned_small) because j can be -1 transiently before the
                        // j < 0 exit below.
                        j = TNode::<Number>::unchecked_cast(
                            self.type_guard::<Number>(Type::signed_small(), j).to_node_ptr(),
                        );
                    }
                    // Exit when j < 0 (pivot belongs at index 0).
                    self.goto_if_with_hint_2(
                        self.number_less_than(j, self.zero_constant()).to_node_ptr(),
                        inner_exit,
                        BranchHint::None,
                    );
                    // Load elem = temp_array[j].
                    let elem = self.load_element(element_access.p(), TNode::from_t_node_fixed_array(temp_array), j);
                    // Lowering the call can add eager deopts on its inputs, e.g. argument
                    // conversions for an inlined Wasm comparefn.  Earlier comparefn calls
                    // may have had side effects, so these deopts must not resume before
                    // the sort.
                    self.checkpoint(sort_continue_from_snapshot_eager_frame_state(frame_state_params.p()));
                    let comparefn_this = TNode::<Object>::from_t_node_undefined(self.undefined_constant());
                    let cmp_result = self.js_call2(
                        comparefn,
                        comparefn_this,
                        pivot,
                        elem,
                        sort_continue_from_snapshot_lazy_frame_state(frame_state_params.p()),
                    );
                    // Re-establish dominating frame state after js_call for
                    // speculative_to_number below.  Hoisting this Checkpoint out of the
                    // loop is unsafe: the js_call's effect chain wipes the dominating
                    // frame state, and Turboshaft's graph builder DCHECKs that a
                    // dominating frame state exists for speculative_to_number.
                    self.checkpoint(sort_continue_from_snapshot_eager_frame_state(frame_state_params.p()));
                    // Convert comparefn result to a number.
                    let cmp_num = self.speculative_to_number(cmp_result, NumberOperationHint::NumberOrOddball);
                    // If cmp >= 0: insertion point found; exit.
                    self.goto_if_not_node(
                        self.number_less_than(cmp_num, self.zero_constant()).to_node_ptr(),
                        inner_exit,
                    );
                    // cmp < 0: shift elem right: temp_array[j+1] = elem.
                    let gap = self.number_add(j, self.one_constant());
                    self.store_element(
                        element_access.p(),
                        temp_array.to_node_ptr(),
                        gap.to_node_ptr(),
                        elem.to_node_ptr(),
                    );
                    // Store pivot at temp_array[j] to keep temp_array a valid
                    // permutation of the original elements at every cmp call boundary.
                    // The next iteration reads temp_array[j-1], so overwriting [j] is
                    // benign; on inner-loop exit pivot is at temp_array[j_exit + 1].
                    self.store_element(
                        element_access.p(),
                        temp_array.to_node_ptr(),
                        j.to_node_ptr(),
                        pivot.to_node_ptr(),
                    );
                    // j--
                    self.goto::<TNode<Number>>(inner_header, self.number_add(j, self.number_constant(-1.0)));
                }
                self.bind_0(inner_exit);
                // i++
                self.goto::<TNode<Number>>(outer_header, self.number_add(i, self.one_constant()));
            }
            self.bind_0(outer_exit);
            // Guard: comparefn side effects may have changed the receiver's map or
            // length.  Check once here before the copy-back (the sort loop only
            // touches the temp array, so in-loop checks are unnecessary).
            self.checkpoint(sort_continue_from_snapshot_eager_frame_state(frame_state_params.p()));
            self.maybe_insert_map_checks(inference, has_stability_dependency);
            let current_length = TNode::<Number>::from_t_node_smi(self.load_js_array_length(receiver, kind));
            self.check_if(
                self.number_equal(current_length, original_length).to_node_ptr(),
                DeoptimizeReason::ArrayLengthChanged,
                self.feedback(),
            );
            // Re-load the elements pointer: comparefn may have grown/shrunk the
            // backing store via push/pop, replacing receiver.elements.  The map and
            // length checks above don't catch a same-length push-then-pop sequence.
            let mut writable_elements = self.load_elements(TNode::from_t_node_js_array(receiver));
            // Ensure the elements backing store isn't COW before we write into it.
            // Array literals share a COW FixedArray; writing back without copying it
            // first would corrupt every other invocation of the literal site.
            // FixedDoubleArray has no COW form, so PACKED_DOUBLE is exempt.
            if is_smi_or_object_elements_kind(kind) {
                writable_elements = self.add_node_as::<FixedArrayBase>(self.graph().new_node_t_node_effect(
                    self.simplified().ensure_writable_fast_elements(),
                    receiver,
                    writable_elements,
                    self.effect(),
                    self.control(),
                ));
            }
            // Copy-back: elements[k] = temp_array[k] for k in [0, length).
            {
                rt::object!(ForBuilder0, t = self.for_zero_until(original_length));
                rt::temp!(t_2, function<*const __policy_storage, *mut TNode<Number>>);
                t.do_({
                    let element_access = element_access.p();
                    let temp_array = temp_array.p();
                    let writable_elements = writable_elements.p();
                    *t_2.p().m() = rt::function!(move |k: *mut TNode<Number>| {
                        let mut k = *k;
                        if !V8_FLAGS.turbo_loop_variable.to_value() {
                            // Without loop variable analysis, Turbofan's typer is unable to
                            // derive a sufficiently precise type here. This is not a soundness
                            // problem, but triggers graph verification errors. So we only
                            // insert the type_guard if necessary.
                            k = TNode::<Number>::unchecked_cast(
                                self.type_guard::<Number>(Type::unsigned_small(), k).to_node_ptr(),
                            );
                        }
                        let val = self.load_element(element_access, TNode::from_t_node_fixed_array(*temp_array), k);
                        self.store_fixed_array_base_element(*writable_elements, k, val, kind);
                    });
                    t_2.live()
                });
            }
            self.goto_graph_assembler_label(done_label);
        }
        // Slow path: call the generic sort builtin.
        self.bind_0(slow_label);
        let mut n = JSCallNode::new(self.node_ptr());
        let p = n.parameters();
        // Use DisallowSpeculation so JSCallReducer does not re-reduce this
        // call, avoiding infinite recursion.
        let op = self.javascript().call(
            JSCallOrConstructNode::arity_for_argc(1) as usize,
            p.frequency(),
            p.feedback(),
            ConvertReceiverMode::NotNullOrUndefined,
            SpeculationMode::DisallowSpeculation,
            CallFeedbackRelation::Target,
        );
        let sort_builtin = self.node_ptr().input_at(0);
        self.may_throw(Ptr::to(
            &mut rt::scoped::<function_3<TNode<Object>>>(rt::function!({
                let receiver = receiver.p();
                let n = n.p();
                move || {
                    self.add_node_as::<Object>(self.graph().new_node_js_array(
                        op,
                        sort_builtin,
                        *receiver,
                        comparefn,
                        JSCallOrConstructNode::feedback_vector(&*n),
                        self.context_input(),
                        outer_frame_state,
                        self.effect(),
                        self.control(),
                    ))
                }
            }))
            .0,
        ));
        self.goto_graph_assembler_label(done_label);
        self.bind_0(done_label);
        TNode::from_t_node_js_array(receiver)
    }
}

/// Inline a small insertion sort directly into the Turbofan graph.
///
/// Fast path (length <= MAX_INLINE_SORT_LENGTH):
///   1. Copy receiver's elements into a temporary FixedArray (the spec's
///      _items_ snapshot per ECMA-262 23.1.3.30).
///   2. Insertion-sort the temp array, calling comparefn for each
///      comparison.  After each shift, restore the pivot to temp_array[j]
///      so that the array remains a valid permutation of the original
///      elements at every cmp call boundary.
///   3. Copy sorted elements back into the receiver.
///
/// Slow path (length > MAX_INLINE_SORT_LENGTH):
///   Call Array.prototype.sort with DisallowSpeculation to prevent
///   re-reduction.
///
/// On any deopt the ArraySortContinueFromSnapshot{Eager,Lazy}DeoptContinuation
/// builtins hand temp_array + the original length to the generic PowerSort
/// tail.  This preserves the spec's snapshot semantics across deopts:
/// comparefn side effects on the receiver are overwritten by the writeback
/// and never leak into the final result.
pub const MAX_INLINE_SORT_SIZE: i32 = JSArray::MAX_INLINE_SORT_LENGTH;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceFrameStateParams {
    pub jsgraph: Ptr<JSGraph>,
    pub shared: SharedFunctionInfoRef,
    pub direction: ArrayReduceDirection,
    pub context: TNode<Context>,
    pub target: TNode<Object>,
    pub outer_frame_state: FrameState,
}

pub unsafe fn reduce_pre_loop_lazy_frame_state(
    params: Ptr<ReduceFrameStateParams>,
    receiver: TNode<Object>,
    callback: TNode<Object>,
    k: TNode<Object>,
    original_length: TNode<Number>,
) -> FrameState {
    let builtin: Builtin = if matches!(params.direction, ArrayReduceDirection::Left) {
        builtin::ArrayReduceLoopLazyDeoptContinuation
    } else {
        builtin::ArrayReduceRightLoopLazyDeoptContinuation
    };
    let mut checkpoint_params: [Ptr<Node>; 4] =
        [receiver.to_node_ptr(), callback.to_node_ptr(), k.to_node_ptr(), original_length.to_node_ptr()];
    create_java_script_builtin_continuation_frame_state(
        params.jsgraph,
        params.shared,
        builtin,
        params.target.to_node_ptr(),
        params.context.to_node_ptr(),
        checkpoint_params.p().cast(),
        arraysize_2!(checkpoint_params),
        params.outer_frame_state.to_node_ptr(),
        ContinuationFrameStateMode::LAZY,
    )
}

pub unsafe fn reduce_pre_loop_eager_frame_state(
    params: Ptr<ReduceFrameStateParams>,
    receiver: TNode<Object>,
    callback: TNode<Object>,
    original_length: TNode<Number>,
) -> FrameState {
    let builtin: Builtin = if matches!(params.direction, ArrayReduceDirection::Left) {
        builtin::ArrayReducePreLoopEagerDeoptContinuation
    } else {
        builtin::ArrayReduceRightPreLoopEagerDeoptContinuation
    };
    let mut checkpoint_params: [Ptr<Node>; 3] =
        [receiver.to_node_ptr(), callback.to_node_ptr(), original_length.to_node_ptr()];
    create_java_script_builtin_continuation_frame_state(
        params.jsgraph,
        params.shared,
        builtin,
        params.target.to_node_ptr(),
        params.context.to_node_ptr(),
        checkpoint_params.p().cast(),
        arraysize_2!(checkpoint_params),
        params.outer_frame_state.to_node_ptr(),
        ContinuationFrameStateMode::EAGER,
    )
}

pub unsafe fn reduce_loop_lazy_frame_state(
    params: Ptr<ReduceFrameStateParams>,
    receiver: TNode<Object>,
    callback: TNode<Object>,
    k: TNode<Object>,
    original_length: TNode<Number>,
) -> FrameState {
    let builtin: Builtin = if matches!(params.direction, ArrayReduceDirection::Left) {
        builtin::ArrayReduceLoopLazyDeoptContinuation
    } else {
        builtin::ArrayReduceRightLoopLazyDeoptContinuation
    };
    let mut checkpoint_params: [Ptr<Node>; 4] =
        [receiver.to_node_ptr(), callback.to_node_ptr(), k.to_node_ptr(), original_length.to_node_ptr()];
    create_java_script_builtin_continuation_frame_state(
        params.jsgraph,
        params.shared,
        builtin,
        params.target.to_node_ptr(),
        params.context.to_node_ptr(),
        checkpoint_params.p().cast(),
        arraysize_2!(checkpoint_params),
        params.outer_frame_state.to_node_ptr(),
        ContinuationFrameStateMode::LAZY,
    )
}

pub unsafe fn reduce_loop_eager_frame_state(
    params: Ptr<ReduceFrameStateParams>,
    receiver: TNode<Object>,
    callback: TNode<Object>,
    k: TNode<Object>,
    original_length: TNode<Number>,
    accumulator: TNode<Object>,
) -> FrameState {
    let builtin: Builtin = if matches!(params.direction, ArrayReduceDirection::Left) {
        builtin::ArrayReduceLoopEagerDeoptContinuation
    } else {
        builtin::ArrayReduceRightLoopEagerDeoptContinuation
    };
    let mut checkpoint_params: [Ptr<Node>; 5] = [
        receiver.to_node_ptr(),
        callback.to_node_ptr(),
        k.to_node_ptr(),
        original_length.to_node_ptr(),
        accumulator.to_node_ptr(),
    ];
    create_java_script_builtin_continuation_frame_state(
        params.jsgraph,
        params.shared,
        builtin,
        params.target.to_node_ptr(),
        params.context.to_node_ptr(),
        checkpoint_params.p().cast(),
        arraysize_2!(checkpoint_params),
        params.outer_frame_state.to_node_ptr(),
        ContinuationFrameStateMode::EAGER,
    )
}

impl IteratingArrayBuiltinReducerAssembler {
    pub unsafe fn reduce_array_prototype_reduce(
        &self,
        inference: Ptr<MapInference>,
        has_stability_dependency: bool,
        kind: ElementsKind,
        direction: ArrayReduceDirection,
        shared: SharedFunctionInfoRef,
    ) -> TNode<Object> {
        let outer_frame_state = self.frame_state_input();
        let context = self.context_input();
        let target = self.target_input();
        let mut receiver = self.receiver_input_as::<JSArray>();
        let fncallback = self.argument_or_undefined(0);
        let mut frame_state_params =
            ReduceFrameStateParams { jsgraph: self.jsgraph(), shared, direction, context, target, outer_frame_state };
        let mut original_length = TNode::<Number>::from_t_node_smi(self.load_js_array_length(receiver, kind));
        // Set up variable behavior depending on the reduction kind (left/right).
        rt::scoped!(
            function_2<*mut TNode<Number>, TNode<Number>>,
            step = function_2::<*mut TNode<Number>, TNode<Number>>::new()
        );
        rt::scoped!(
            function_2<*mut TNode<Number>, TNode<Boolean>>,
            cond = function_2::<*mut TNode<Number>, TNode<Boolean>>::new()
        );
        let mut zero = self.zero_constant();
        let mut one = self.one_constant();
        let mut k: TNode<Number>;
        if matches!(direction, ArrayReduceDirection::Left) {
            k = zero;
            step.assign_move_(Ptr::to(&mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure {
                this_: self.p(),
                one: one.p(),
            }));
            cond.assign_move_(Ptr::to(&mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_2 {
                this_: self.p(),
                original_length: original_length.p(),
            }));
        } else {
            k = self.number_subtract(original_length, one);
            step.assign_move_(Ptr::to(&mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_3 {
                this_: self.p(),
                one: one.p(),
            }));
            cond.assign_move_(Ptr::to(&mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_4 {
                this_: self.p(),
                zero: zero.p(),
            }));
        }
        self.throw_if_not_callable(
            fncallback,
            reduce_pre_loop_lazy_frame_state(
                frame_state_params.p(),
                TNode::from_t_node_js_array(receiver),
                fncallback,
                TNode::from_t_node_number(k),
                original_length,
            ),
        );
        // Set initial accumulator value.
        let accumulator: TNode<Object> = if self.argument_count() > 1 {
            self.argument(1)
        } else {
            // The initial value was not specified by the user. In this case, the first
            // (or last in the case of reduceRight) non-holey value of the array is
            // used. Loop until we find it. If not found, trigger a deopt.
            // TODO(jgruber): The deopt does not seem necessary. Instead we could simply
            // throw the type_error here from optimized code.
            rt::local!(GraphAssemblerLabel<2>, mut found_initial_element = self.make_label_with_2_reps(MachineRepresentation::Tagged, MachineRepresentation::Tagged));
            {
                rt::object!(ForBuilder0, t = self.forever(k, step.p()));
                rt::temp!(t_2, function<*const __policy_storage, *mut TNode<Number>>);
                t.do_({
                    let frame_state_params = frame_state_params.p();
                    let receiver = receiver.p();
                    let original_length = original_length.p();
                    let cond = cond.p();
                    let found_initial_element = found_initial_element.p();
                    *t_2.p().m() = rt::function!(move |k: *mut TNode<Number>| {
                        let mut k = *k;
                        self.checkpoint(reduce_pre_loop_eager_frame_state(
                            frame_state_params,
                            TNode::from_t_node_js_array(*receiver),
                            fncallback,
                            *original_length,
                        ));
                        self.check_if(
                            cond.call(k).to_node_ptr(),
                            DeoptimizeReason::NoInitialElement,
                            Ptr::to(&mut FeedbackSource::new()),
                        );
                        let mut element = TNode::<Object>::new();
                        let mut t_3 = self.safe_load_element(kind, *receiver, k);
                        Ptr::to(&mut tie_with_2_args(k.p(), element.p())).assign_pair(t_3.p());
                        rt::local!(GraphAssemblerLabel0, continue_label = self.make_label());
                        self.goto_if_2(self.hole_check(kind, element).to_node_ptr(), continue_label);
                        self.goto_t_node::<Number, Object>(
                            found_initial_element,
                            k,
                            self.type_guard_non_internal(element),
                        );
                        self.bind_0(continue_label);
                    });
                    t_2.live()
                });
            }
            self.unreachable(); // The loop is exited either by deopt or a jump to below.
            // TODO(jgruber): This manual fiddling with blocks could be avoided by
            // implementing a `break` mechanic for loop builders.
            self.bind::<2>(found_initial_element.p());
            k = step.call(found_initial_element.phi_at_as::<Number>(0));
            found_initial_element.phi_at_as::<Object>(1)
        };
        let result: TNode<Object> = {
            rt::object!(ForBuilder1, t = self.for1(k, cond.p(), step.p(), accumulator));
            rt::temp!(t_2, function_40);
            t.do_({
                let frame_state_params = frame_state_params.p();
                let receiver = receiver.p();
                let original_length = original_length.p();
                let step = step.p();
                *t_2.p().m() = rt::function!(move |k: *mut TNode<Number>, accumulator: Ptr<TNode<Object>>| {
                    let mut k = *k;
                    self.checkpoint(reduce_loop_eager_frame_state(frame_state_params, TNode::from_t_node_js_array(*receiver), fncallback, TNode::from_t_node_number(k), *original_length, *accumulator));
                    // Deopt if the map has changed during the iteration.
                    self.maybe_insert_map_checks(inference, has_stability_dependency);
                    let mut element = TNode::<Object>::new();
                    let mut t_3 = self.safe_load_element(kind, *receiver, k);
                    Ptr::to(&mut tie_with_2_args(k.p(), element.p())).assign_pair(t_3.p());
                    rt::local!(GraphAssemblerLabel<1>, mut continue_label = self.make_label_with_rep(MachineRepresentation::Tagged));
                    element = self.maybe_skip_hole(element, kind, continue_label.p(), *accumulator);
                    let next_k = step.call(k);
                    let next_accumulator = self.js_call4(fncallback, TNode::from_t_node_undefined(self.undefined_constant()), *accumulator, element, TNode::from_t_node_number(k), TNode::from_t_node_js_array(*receiver), reduce_loop_lazy_frame_state(frame_state_params, TNode::from_t_node_js_array(*receiver), fncallback, TNode::from_t_node_number(next_k), *original_length));
                    self.goto::<TNode<Object>>(continue_label.p(), next_accumulator);
                    self.bind::<1>(continue_label.p());
                    *accumulator.m() = continue_label.phi_at_as::<Object>(0);
                });
                t_2.live()
            }).value()
        };
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure {
    pub this_: Ptr<IteratingArrayBuiltinReducerAssembler>,
    pub one: Ptr<TNode<Number>>,
}

impl IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure {
    #[inline]
    pub unsafe fn call(&self, i: TNode<Number>) -> TNode<Number> { self.this_.number_add(i, *self.one) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_2 {
    pub this_: Ptr<IteratingArrayBuiltinReducerAssembler>,
    pub original_length: Ptr<TNode<Number>>,
}

impl IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_2 {
    #[inline]
    pub unsafe fn call(&self, i: TNode<Number>) -> TNode<Boolean> {
        self.this_.number_less_than(i, *self.original_length)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_3 {
    pub this_: Ptr<IteratingArrayBuiltinReducerAssembler>,
    pub one: Ptr<TNode<Number>>,
}

impl IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_3 {
    #[inline]
    pub unsafe fn call(&self, i: TNode<Number>) -> TNode<Number> { self.this_.number_subtract(i, *self.one) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_4 {
    pub this_: Ptr<IteratingArrayBuiltinReducerAssembler>,
    pub zero: Ptr<TNode<Number>>,
}

impl IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_4 {
    #[inline]
    pub unsafe fn call(&self, i: TNode<Number>) -> TNode<Boolean> {
        self.this_.number_less_than_or_equal(*self.zero, i)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapFrameStateParams {
    pub jsgraph: Ptr<JSGraph>,
    pub shared: SharedFunctionInfoRef,
    pub context: TNode<Context>,
    pub target: TNode<Object>,
    pub outer_frame_state: FrameState,
    pub receiver: TNode<Object>,
    pub callback: TNode<Object>,
    pub this_arg: TNode<Object>,
    pub a: optional_3<TNode<JSArray>>,
    pub original_length: TNode<Object>,
}

pub unsafe fn map_pre_loop_lazy_frame_state(params: Ptr<MapFrameStateParams>) -> FrameState {
    // DCHECK(!params.a);
    let mut checkpoint_params: [Ptr<Node>; 4] = [
        params.receiver.to_node_ptr(),
        params.callback.to_node_ptr(),
        params.this_arg.to_node_ptr(),
        params.original_length.to_node_ptr(),
    ];
    create_java_script_builtin_continuation_frame_state(
        params.jsgraph,
        params.shared,
        builtin::ArrayMapPreLoopLazyDeoptContinuation,
        params.target.to_node_ptr(),
        params.context.to_node_ptr(),
        checkpoint_params.p().cast(),
        arraysize_2!(checkpoint_params),
        params.outer_frame_state.to_node_ptr(),
        ContinuationFrameStateMode::LAZY,
    )
}

pub unsafe fn map_loop_lazy_frame_state(params: Ptr<MapFrameStateParams>, k: TNode<Number>) -> FrameState {
    let mut checkpoint_params: [Ptr<Node>; 6] = [
        params.receiver.to_node_ptr(),
        params.callback.to_node_ptr(),
        params.this_arg.to_node_ptr(),
        params.a.deref().to_node_ptr(),
        k.to_node_ptr(),
        params.original_length.to_node_ptr(),
    ];
    create_java_script_builtin_continuation_frame_state(
        params.jsgraph,
        params.shared,
        builtin::ArrayMapLoopLazyDeoptContinuation,
        params.target.to_node_ptr(),
        params.context.to_node_ptr(),
        checkpoint_params.p().cast(),
        arraysize_2!(checkpoint_params),
        params.outer_frame_state.to_node_ptr(),
        ContinuationFrameStateMode::LAZY,
    )
}

pub unsafe fn map_loop_eager_frame_state(params: Ptr<MapFrameStateParams>, k: TNode<Number>) -> FrameState {
    let mut checkpoint_params: [Ptr<Node>; 6] = [
        params.receiver.to_node_ptr(),
        params.callback.to_node_ptr(),
        params.this_arg.to_node_ptr(),
        params.a.deref().to_node_ptr(),
        k.to_node_ptr(),
        params.original_length.to_node_ptr(),
    ];
    create_java_script_builtin_continuation_frame_state(
        params.jsgraph,
        params.shared,
        builtin::ArrayMapLoopEagerDeoptContinuation,
        params.target.to_node_ptr(),
        params.context.to_node_ptr(),
        checkpoint_params.p().cast(),
        arraysize_2!(checkpoint_params),
        params.outer_frame_state.to_node_ptr(),
        ContinuationFrameStateMode::EAGER,
    )
}

impl IteratingArrayBuiltinReducerAssembler {
    pub unsafe fn reduce_array_prototype_map(
        &self,
        inference: Ptr<MapInference>,
        has_stability_dependency: bool,
        kind: ElementsKind,
        shared: SharedFunctionInfoRef,
        mut native_context: NativeContextRef,
        array_ctor: ObjectRef,
    ) -> TNode<JSArray> {
        let outer_frame_state = self.frame_state_input();
        let context = self.context_input();
        let target = self.target_input();
        let mut receiver = self.receiver_input_as::<JSArray>();
        let fncallback = self.argument_or_undefined(0);
        let this_arg = self.argument_or_undefined(1);
        let mut original_length = TNode::<Number>::from_t_node_smi(self.load_js_array_length(receiver, kind));
        // If the array length >= MAX_FAST_ARRAY_LENGTH, then create_array
        // will create a dictionary. We should deopt in this case, and make sure
        // not to attempt inlining again.
        original_length = self.check_bounds(
            TNode::from_t_node_number(original_length),
            self.number_constant(JSArray::MAX_FAST_ARRAY_LENGTH as f64),
            BytecodeGraphBuilderFlags::new(),
        );
        // Even though {JSCreateArray} is not marked as {NoThrow}, we can elide the
        // exceptional projections because it cannot throw with the given
        // parameters.

        // TBD
        let mut frame_state_params = MapFrameStateParams {
            jsgraph: self.jsgraph(),
            shared,
            context,
            target,
            outer_frame_state,
            receiver: TNode::from_t_node_js_array(receiver),
            callback: fncallback,
            this_arg,
            a: optional_3::new(),
            original_length: TNode::from_t_node_number(original_length),
        };
        let mut a = self.create_array_no_throw(
            self.constant(array_ctor),
            original_length,
            map_pre_loop_lazy_frame_state(frame_state_params.p()),
        );
        frame_state_params.a.assign_value_3(a);
        self.throw_if_not_callable(fncallback, map_loop_lazy_frame_state(frame_state_params.p(), self.zero_constant()));
        {
            rt::object!(ForBuilder0, t = self.for_zero_until(original_length));
            rt::temp!(t_2, function<*const __policy_storage, *mut TNode<Number>>);
            t.do_({
                let frame_state_params = frame_state_params.p();
                let receiver = receiver.p();
                let native_context = native_context.p();
                let a = a.p();
                *t_2.p().m() = rt::function!(move |k: *mut TNode<Number>| {
                    let mut k = *k;
                    self.checkpoint(map_loop_eager_frame_state(frame_state_params, k));
                    self.maybe_insert_map_checks(inference, has_stability_dependency);
                    let mut element = TNode::<Object>::new();
                    let mut t_3 = self.safe_load_element(kind, *receiver, k);
                    Ptr::to(&mut tie_with_2_args(k.p(), element.p())).assign_pair(t_3.p());
                    rt::local!(GraphAssemblerLabel0, continue_label = self.make_label());
                    element = self.maybe_skip_hole_object(element, kind, continue_label);
                    let v = self.js_call3(
                        fncallback,
                        this_arg,
                        element,
                        TNode::from_t_node_number(k),
                        TNode::from_t_node_js_array(*receiver),
                        map_loop_lazy_frame_state(frame_state_params, k),
                    );
                    // The array {a} should be HOLEY_SMI_ELEMENTS because we'd only come into
                    // this loop if the input array length is non-zero, and "new Array({x > 0})"
                    // always produces a HOLEY array.
                    let holey_double_map =
                        native_context.get_initial_js_array_map(self.broker(), ElementsKind::HOLEY_DOUBLE_ELEMENTS);
                    let holey_map =
                        native_context.get_initial_js_array_map(self.broker(), ElementsKind::HOLEY_ELEMENTS);
                    self.transition_and_store_element(
                        holey_double_map,
                        holey_map,
                        TNode::from_t_node_js_array(*a),
                        k,
                        v,
                    );
                    self.goto_graph_assembler_label(continue_label);
                    self.bind_0(continue_label);
                });
                t_2.live()
            });
        }
        a
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FilterFrameStateParams {
    pub jsgraph: Ptr<JSGraph>,
    pub shared: SharedFunctionInfoRef,
    pub context: TNode<Context>,
    pub target: TNode<Object>,
    pub outer_frame_state: FrameState,
    pub receiver: TNode<Object>,
    pub callback: TNode<Object>,
    pub this_arg: TNode<Object>,
    pub a: TNode<JSArray>,
    pub original_length: TNode<Object>,
}

pub unsafe fn filter_loop_lazy_frame_state(
    params: Ptr<FilterFrameStateParams>,
    k: TNode<Number>,
    to: TNode<Number>,
    element: TNode<Object>,
) -> FrameState {
    let mut checkpoint_params: [Ptr<Node>; 8] = [
        params.receiver.to_node_ptr(),
        params.callback.to_node_ptr(),
        params.this_arg.to_node_ptr(),
        params.a.to_node_ptr(),
        k.to_node_ptr(),
        params.original_length.to_node_ptr(),
        element.to_node_ptr(),
        to.to_node_ptr(),
    ];
    create_java_script_builtin_continuation_frame_state(
        params.jsgraph,
        params.shared,
        builtin::ArrayFilterLoopLazyDeoptContinuation,
        params.target.to_node_ptr(),
        params.context.to_node_ptr(),
        checkpoint_params.p().cast(),
        arraysize_2!(checkpoint_params),
        params.outer_frame_state.to_node_ptr(),
        ContinuationFrameStateMode::LAZY,
    )
}

pub unsafe fn filter_loop_eager_post_callback_frame_state(
    params: Ptr<FilterFrameStateParams>,
    k: TNode<Number>,
    to: TNode<Number>,
    element: TNode<Object>,
    callback_value: TNode<Object>,
) -> FrameState {
    // Note that we are intentionally reusing the
    // Builtin::kArrayFilterLoopLazyDeoptContinuation as an *eager* entry
    // point in this case. This is safe, because re-evaluating a [ToBoolean]
    // coercion is safe.
    let mut checkpoint_params: [Ptr<Node>; 9] = [
        params.receiver.to_node_ptr(),
        params.callback.to_node_ptr(),
        params.this_arg.to_node_ptr(),
        params.a.to_node_ptr(),
        k.to_node_ptr(),
        params.original_length.to_node_ptr(),
        element.to_node_ptr(),
        to.to_node_ptr(),
        callback_value.to_node_ptr(),
    ];
    create_java_script_builtin_continuation_frame_state(
        params.jsgraph,
        params.shared,
        builtin::ArrayFilterLoopLazyDeoptContinuation,
        params.target.to_node_ptr(),
        params.context.to_node_ptr(),
        checkpoint_params.p().cast(),
        arraysize_2!(checkpoint_params),
        params.outer_frame_state.to_node_ptr(),
        ContinuationFrameStateMode::EAGER,
    )
}

pub unsafe fn filter_loop_eager_frame_state(
    params: Ptr<FilterFrameStateParams>,
    k: TNode<Number>,
    to: TNode<Number>,
) -> FrameState {
    let mut checkpoint_params: [Ptr<Node>; 7] = [
        params.receiver.to_node_ptr(),
        params.callback.to_node_ptr(),
        params.this_arg.to_node_ptr(),
        params.a.to_node_ptr(),
        k.to_node_ptr(),
        params.original_length.to_node_ptr(),
        to.to_node_ptr(),
    ];
    create_java_script_builtin_continuation_frame_state(
        params.jsgraph,
        params.shared,
        builtin::ArrayFilterLoopEagerDeoptContinuation,
        params.target.to_node_ptr(),
        params.context.to_node_ptr(),
        checkpoint_params.p().cast(),
        arraysize_2!(checkpoint_params),
        params.outer_frame_state.to_node_ptr(),
        ContinuationFrameStateMode::EAGER,
    )
}

impl IteratingArrayBuiltinReducerAssembler {
    pub unsafe fn reduce_array_prototype_filter(
        &self,
        inference: Ptr<MapInference>,
        has_stability_dependency: bool,
        kind: ElementsKind,
        shared: SharedFunctionInfoRef,
        native_context: NativeContextRef,
    ) -> TNode<JSArray> {
        let outer_frame_state = self.frame_state_input();
        let context = self.context_input();
        let target = self.target_input();
        let mut receiver = self.receiver_input_as::<JSArray>();
        let fncallback = self.argument_or_undefined(0);
        let this_arg = self.argument_or_undefined(1);
        // The output array is packed (filter doesn't visit holes).
        let mut filtered_kind = get_packed_elements_kind(kind);
        if matches!(kind, ElementsKind::HOLEY_DOUBLE_ELEMENTS) {
            // Array may contain double-encoded undefineds that may be preserved by
            // the filter operation, so the output has to be holey, too.
            // TODO(nicohartmann, 385155404): We can consider starting with a
            // PACKED_DOUBLE_ELEMENTS and only transition to holey, when we actually
            // encounter an undefined.
            filtered_kind = ElementsKind::HOLEY_DOUBLE_ELEMENTS;
        }
        let mut a = self.allocate_empty_js_array(filtered_kind, native_context);
        let original_length = TNode::<Number>::from_t_node_smi(self.load_js_array_length(receiver, kind));
        let mut frame_state_params = FilterFrameStateParams {
            jsgraph: self.jsgraph(),
            shared,
            context,
            target,
            outer_frame_state,
            receiver: TNode::from_t_node_js_array(receiver),
            callback: fncallback,
            this_arg,
            a,
            original_length: TNode::from_t_node_number(original_length),
        };
        // This frame state doesn't ever call the deopt continuation, it's only
        // necessary to specify a continuation in order to handle the exceptional
        // case. We don't have all the values available to completely fill out
        // the checkpoint parameters yet, but that's okay because it'll never be
        // called.
        let zero = self.zero_constant();
        self.throw_if_not_callable(
            fncallback,
            filter_loop_lazy_frame_state(frame_state_params.p(), zero, zero, TNode::from_t_node_number(zero)),
        );
        let initial_a_length = zero;
        {
            rt::object!(
                ForBuilder1,
                t = self.for1_zero_until(original_length, TNode::<Object>::from_t_node_number(initial_a_length))
            );
            rt::temp!(t_2, function_40);
            t.do_({
                let frame_state_params = frame_state_params.p();
                let receiver = receiver.p();
                let a = a.p();
                *t_2.p().m() = rt::function!(move |k: *mut TNode<Number>, a_length_object: Ptr<TNode<Object>>| {
                    let mut k = *k;
                    let a_length = TNode::<Number>::unchecked_cast(a_length_object.to_node_ptr());
                    self.checkpoint(filter_loop_eager_frame_state(frame_state_params, k, a_length));
                    self.maybe_insert_map_checks(inference, has_stability_dependency);
                    let mut element = TNode::<Object>::new();
                    let mut t_3 = self.safe_load_element(kind, *receiver, k);
                    Ptr::to(&mut tie_with_2_args(k.p(), element.p())).assign_pair(t_3.p());
                    rt::local!(GraphAssemblerLabel<1>, mut continue_label = self.make_label_with_rep(MachineRepresentation::TaggedSigned));
                    element = self.maybe_skip_hole(element, kind, continue_label.p(), a_length);
                    let v = self.js_call3(fncallback, this_arg, element, TNode::from_t_node_number(k), TNode::from_t_node_js_array(*receiver), filter_loop_lazy_frame_state(frame_state_params, k, a_length, element));
                    // We need an eager frame state for right after the callback function
                    // returned, just in case an attempt to grow the output array fails.
                    self.checkpoint(filter_loop_eager_post_callback_frame_state(frame_state_params, k, a_length, element, v));
                    self.goto_if_not::<TNode<Number>>(self.to_boolean(v).to_node_ptr(), continue_label.p(), a_length);
                    // Since the callback returned a trueish value, store the element in a.
                    let a_length1 = self.type_guard_fixed_array_length(TNode::from_t_node_number(a_length));
                    let mut elements = self.load_elements(TNode::from_t_node_js_array(*a));
                    elements = self.maybe_grow_fast_elements(kind, Ptr::to(&mut FeedbackSource::new()), *a, elements, a_length1, TNode::from_t_node_smi(self.load_fixed_array_base_length(elements)));
                    let new_a_length = self.number_inc(a_length1);
                    self.store_js_array_length(*a, new_a_length, kind);
                    self.store_fixed_array_base_element(elements, a_length1, element, kind);
                    self.goto::<TNode<Number>>(continue_label.p(), new_a_length);
                    self.bind::<1>(continue_label.p());
                    *a_length_object.m() = TNode::unchecked_cast(continue_label.phi_at(0));
                });
                t_2.live()
            }).value_is_unused();
        }
        a
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindFrameStateParams {
    pub jsgraph: Ptr<JSGraph>,
    pub shared: SharedFunctionInfoRef,
    pub context: TNode<Context>,
    pub target: TNode<Object>,
    pub outer_frame_state: FrameState,
    pub receiver: TNode<Object>,
    pub callback: TNode<Object>,
    pub this_arg: TNode<Object>,
    pub original_length: TNode<Object>,
}

pub unsafe fn find_loop_lazy_frame_state(
    params: Ptr<FindFrameStateParams>,
    k: TNode<Number>,
    variant: ArrayFindVariant,
) -> FrameState {
    let builtin: Builtin = if matches!(variant, ArrayFindVariant::Find) {
        builtin::ArrayFindLoopLazyDeoptContinuation
    } else {
        builtin::ArrayFindIndexLoopLazyDeoptContinuation
    };
    let mut checkpoint_params: [Ptr<Node>; 5] = [
        params.receiver.to_node_ptr(),
        params.callback.to_node_ptr(),
        params.this_arg.to_node_ptr(),
        k.to_node_ptr(),
        params.original_length.to_node_ptr(),
    ];
    create_java_script_builtin_continuation_frame_state(
        params.jsgraph,
        params.shared,
        builtin,
        params.target.to_node_ptr(),
        params.context.to_node_ptr(),
        checkpoint_params.p().cast(),
        arraysize_2!(checkpoint_params),
        params.outer_frame_state.to_node_ptr(),
        ContinuationFrameStateMode::LAZY,
    )
}

pub unsafe fn find_loop_eager_frame_state(
    params: Ptr<FindFrameStateParams>,
    k: TNode<Number>,
    variant: ArrayFindVariant,
) -> FrameState {
    let builtin: Builtin = if matches!(variant, ArrayFindVariant::Find) {
        builtin::ArrayFindLoopEagerDeoptContinuation
    } else {
        builtin::ArrayFindIndexLoopEagerDeoptContinuation
    };
    let mut checkpoint_params: [Ptr<Node>; 5] = [
        params.receiver.to_node_ptr(),
        params.callback.to_node_ptr(),
        params.this_arg.to_node_ptr(),
        k.to_node_ptr(),
        params.original_length.to_node_ptr(),
    ];
    create_java_script_builtin_continuation_frame_state(
        params.jsgraph,
        params.shared,
        builtin,
        params.target.to_node_ptr(),
        params.context.to_node_ptr(),
        checkpoint_params.p().cast(),
        arraysize_2!(checkpoint_params),
        params.outer_frame_state.to_node_ptr(),
        ContinuationFrameStateMode::EAGER,
    )
}

pub unsafe fn find_loop_after_callback_lazy_frame_state(
    params: Ptr<FindFrameStateParams>,
    next_k: TNode<Number>,
    if_found_value: TNode<Object>,
    variant: ArrayFindVariant,
) -> FrameState {
    let builtin: Builtin = if matches!(variant, ArrayFindVariant::Find) {
        builtin::ArrayFindLoopAfterCallbackLazyDeoptContinuation
    } else {
        builtin::ArrayFindIndexLoopAfterCallbackLazyDeoptContinuation
    };
    let mut checkpoint_params: [Ptr<Node>; 6] = [
        params.receiver.to_node_ptr(),
        params.callback.to_node_ptr(),
        params.this_arg.to_node_ptr(),
        next_k.to_node_ptr(),
        params.original_length.to_node_ptr(),
        if_found_value.to_node_ptr(),
    ];
    create_java_script_builtin_continuation_frame_state(
        params.jsgraph,
        params.shared,
        builtin,
        params.target.to_node_ptr(),
        params.context.to_node_ptr(),
        checkpoint_params.p().cast(),
        arraysize_2!(checkpoint_params),
        params.outer_frame_state.to_node_ptr(),
        ContinuationFrameStateMode::LAZY,
    )
}

impl IteratingArrayBuiltinReducerAssembler {
    pub unsafe fn reduce_array_prototype_find(
        &self,
        inference: Ptr<MapInference>,
        has_stability_dependency: bool,
        kind: ElementsKind,
        shared: SharedFunctionInfoRef,
        native_context: NativeContextRef,
        variant: ArrayFindVariant,
    ) -> TNode<Object> {
        let outer_frame_state = self.frame_state_input();
        let context = self.context_input();
        let target = self.target_input();
        let mut receiver = self.receiver_input_as::<JSArray>();
        let fncallback = self.argument_or_undefined(0);
        let this_arg = self.argument_or_undefined(1);
        let original_length = TNode::<Number>::from_t_node_smi(self.load_js_array_length(receiver, kind));
        let mut frame_state_params = FindFrameStateParams {
            jsgraph: self.jsgraph(),
            shared,
            context,
            target,
            outer_frame_state,
            receiver: TNode::from_t_node_js_array(receiver),
            callback: fncallback,
            this_arg,
            original_length: TNode::from_t_node_number(original_length),
        };
        self.throw_if_not_callable(
            fncallback,
            find_loop_lazy_frame_state(frame_state_params.p(), self.zero_constant(), variant),
        );
        let is_find_variant = matches!(variant, ArrayFindVariant::Find);
        rt::local!(GraphAssemblerLabel<1>, mut out = self.make_label_with_rep(MachineRepresentation::Tagged));
        {
            rt::object!(ForBuilder0, t = self.for_zero_until(original_length));
            rt::temp!(t_2, function<*const __policy_storage, *mut TNode<Number>>);
            t.do_({
                let frame_state_params = frame_state_params.p();
                let receiver = receiver.p();
                let out = out.p();
                *t_2.p().m() = rt::function!(move |k: *mut TNode<Number>| {
                    let mut k = *k;
                    self.checkpoint(find_loop_eager_frame_state(frame_state_params, k, variant));
                    self.maybe_insert_map_checks(inference, has_stability_dependency);
                    let mut element = TNode::<Object>::new();
                    let mut t_3 = self.safe_load_element(kind, *receiver, k);
                    Ptr::to(&mut tie_with_2_args(k.p(), element.p())).assign_pair(t_3.p());
                    if is_holey_elements_kind(kind) {
                        element = self.convert_hole_to_undefined(element, kind);
                    }
                    let if_found_value: TNode<Object> =
                        if is_find_variant { element } else { TNode::<Object>::from_t_node_number(k) };
                    let next_k = self.number_inc(k);
                    // The callback result states whether the desired element was found.
                    let v = self.js_call3(
                        fncallback,
                        this_arg,
                        element,
                        TNode::from_t_node_number(k),
                        TNode::from_t_node_js_array(*receiver),
                        find_loop_after_callback_lazy_frame_state(frame_state_params, next_k, if_found_value, variant),
                    );
                    self.goto_if::<TNode<Object>>(self.to_boolean(v).to_node_ptr(), out, if_found_value);
                });
                t_2.live()
            });
        }
        // If the loop completed, the element was not found.
        let if_not_found_value: TNode<Object> = if is_find_variant {
            TNode::<Object>::unchecked_cast(self.undefined_constant().to_node_ptr())
        } else {
            TNode::<Object>::unchecked_cast(self.minus_one_constant().to_node_ptr())
        };
        self.goto::<TNode<Object>>(out.p(), if_not_found_value);
        self.bind::<1>(out.p());
        out.phi_at_as::<Object>(0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EverySomeFrameStateParams {
    pub jsgraph: Ptr<JSGraph>,
    pub shared: SharedFunctionInfoRef,
    pub context: TNode<Context>,
    pub target: TNode<Object>,
    pub outer_frame_state: FrameState,
    pub receiver: TNode<Object>,
    pub callback: TNode<Object>,
    pub this_arg: TNode<Object>,
    pub original_length: TNode<Object>,
}

pub unsafe fn every_some_loop_lazy_frame_state(
    params: Ptr<EverySomeFrameStateParams>,
    k: TNode<Number>,
    variant: ArrayEverySomeVariant,
) -> FrameState {
    let builtin: Builtin = if matches!(variant, ArrayEverySomeVariant::Every) {
        builtin::ArrayEveryLoopLazyDeoptContinuation
    } else {
        builtin::ArraySomeLoopLazyDeoptContinuation
    };
    let mut checkpoint_params: [Ptr<Node>; 5] = [
        params.receiver.to_node_ptr(),
        params.callback.to_node_ptr(),
        params.this_arg.to_node_ptr(),
        k.to_node_ptr(),
        params.original_length.to_node_ptr(),
    ];
    create_java_script_builtin_continuation_frame_state(
        params.jsgraph,
        params.shared,
        builtin,
        params.target.to_node_ptr(),
        params.context.to_node_ptr(),
        checkpoint_params.p().cast(),
        arraysize_2!(checkpoint_params),
        params.outer_frame_state.to_node_ptr(),
        ContinuationFrameStateMode::LAZY,
    )
}

pub unsafe fn every_some_loop_eager_frame_state(
    params: Ptr<EverySomeFrameStateParams>,
    k: TNode<Number>,
    variant: ArrayEverySomeVariant,
) -> FrameState {
    let builtin: Builtin = if matches!(variant, ArrayEverySomeVariant::Every) {
        builtin::ArrayEveryLoopEagerDeoptContinuation
    } else {
        builtin::ArraySomeLoopEagerDeoptContinuation
    };
    let mut checkpoint_params: [Ptr<Node>; 5] = [
        params.receiver.to_node_ptr(),
        params.callback.to_node_ptr(),
        params.this_arg.to_node_ptr(),
        k.to_node_ptr(),
        params.original_length.to_node_ptr(),
    ];
    create_java_script_builtin_continuation_frame_state(
        params.jsgraph,
        params.shared,
        builtin,
        params.target.to_node_ptr(),
        params.context.to_node_ptr(),
        checkpoint_params.p().cast(),
        arraysize_2!(checkpoint_params),
        params.outer_frame_state.to_node_ptr(),
        ContinuationFrameStateMode::EAGER,
    )
}

impl IteratingArrayBuiltinReducerAssembler {
    pub unsafe fn reduce_array_prototype_every_some(
        &self,
        inference: Ptr<MapInference>,
        has_stability_dependency: bool,
        kind: ElementsKind,
        shared: SharedFunctionInfoRef,
        native_context: NativeContextRef,
        variant: ArrayEverySomeVariant,
    ) -> TNode<Boolean> {
        let outer_frame_state = self.frame_state_input();
        let context = self.context_input();
        let target = self.target_input();
        let mut receiver = self.receiver_input_as::<JSArray>();
        let fncallback = self.argument_or_undefined(0);
        let this_arg = self.argument_or_undefined(1);
        let original_length = TNode::<Number>::from_t_node_smi(self.load_js_array_length(receiver, kind));
        let mut frame_state_params = EverySomeFrameStateParams {
            jsgraph: self.jsgraph(),
            shared,
            context,
            target,
            outer_frame_state,
            receiver: TNode::from_t_node_js_array(receiver),
            callback: fncallback,
            this_arg,
            original_length: TNode::from_t_node_number(original_length),
        };
        self.throw_if_not_callable(
            fncallback,
            every_some_loop_lazy_frame_state(frame_state_params.p(), self.zero_constant(), variant),
        );
        rt::local!(GraphAssemblerLabel<1>, mut out = self.make_label_with_rep(MachineRepresentation::Tagged));
        {
            rt::object!(ForBuilder0, t = self.for_zero_until(original_length));
            rt::temp!(t_2, function<*const __policy_storage, *mut TNode<Number>>);
            t.do_({
                let frame_state_params = frame_state_params.p();
                let receiver = receiver.p();
                let out = out.p();
                *t_2.p().m() = rt::function!(move |k: *mut TNode<Number>| {
                    let mut k = *k;
                    self.checkpoint(every_some_loop_eager_frame_state(frame_state_params, k, variant));
                    self.maybe_insert_map_checks(inference, has_stability_dependency);
                    let mut element = TNode::<Object>::new();
                    let mut t_3 = self.safe_load_element(kind, *receiver, k);
                    Ptr::to(&mut tie_with_2_args(k.p(), element.p())).assign_pair(t_3.p());
                    rt::local!(GraphAssemblerLabel0, continue_label = self.make_label());
                    element = self.maybe_skip_hole_object(element, kind, continue_label);
                    let v = self.js_call3(
                        fncallback,
                        this_arg,
                        element,
                        TNode::from_t_node_number(k),
                        TNode::from_t_node_js_array(*receiver),
                        every_some_loop_lazy_frame_state(frame_state_params, k, variant),
                    );
                    if matches!(variant, ArrayEverySomeVariant::Every) {
                        self.goto_if_not::<TNode<Boolean>>(
                            self.to_boolean(v).to_node_ptr(),
                            out,
                            self.false_constant(),
                        );
                    } else {
                        rt::dcheck!(matches!(variant, ArrayEverySomeVariant::Some));
                        self.goto_if::<TNode<Boolean>>(self.to_boolean(v).to_node_ptr(), out, self.true_constant());
                    }
                    self.goto_graph_assembler_label(continue_label);
                    self.bind_0(continue_label);
                });
                t_2.live()
            });
        }
        self.goto::<TNode<Boolean>>(
            out.p(),
            if matches!(variant, ArrayEverySomeVariant::Every) { self.true_constant() } else { self.false_constant() },
        );
        self.bind::<1>(out.p());
        out.phi_at_as::<Boolean>(0)
    }
}

pub unsafe fn get_callable_for_array_index_of_includes(
    variant: ArrayIndexOfIncludesVariant,
    elements_kind: ElementsKind,
    isolate: Ptr<Isolate>,
) -> Callable {
    if matches!(variant, ArrayIndexOfIncludesVariant::IndexOf) {
        match elements_kind {
            ElementsKind::PACKED_SMI_ELEMENTS | ElementsKind::HOLEY_SMI_ELEMENTS => {
                Builtins::CallableFor(isolate, builtin::ArrayIndexOfSmi)
            }
            ElementsKind::PACKED_ELEMENTS | ElementsKind::HOLEY_ELEMENTS => {
                Builtins::CallableFor(isolate, builtin::ArrayIndexOfSmiOrObject)
            }
            ElementsKind::PACKED_DOUBLE_ELEMENTS => Builtins::CallableFor(isolate, builtin::ArrayIndexOfPackedDoubles),
            // DCHECK_EQ(HOLEY_DOUBLE_ELEMENTS, elements_kind);
            _ => Builtins::CallableFor(isolate, builtin::ArrayIndexOfHoleyDoubles),
        }
    } else {
        rt::dcheck!(matches!(variant, ArrayIndexOfIncludesVariant::Includes));
        match elements_kind {
            ElementsKind::PACKED_SMI_ELEMENTS | ElementsKind::HOLEY_SMI_ELEMENTS => {
                Builtins::CallableFor(isolate, builtin::ArrayIncludesSmi)
            }
            ElementsKind::PACKED_ELEMENTS | ElementsKind::HOLEY_ELEMENTS => {
                Builtins::CallableFor(isolate, builtin::ArrayIncludesSmiOrObject)
            }
            ElementsKind::PACKED_DOUBLE_ELEMENTS => Builtins::CallableFor(isolate, builtin::ArrayIncludesPackedDoubles),
            // DCHECK_EQ(HOLEY_DOUBLE_ELEMENTS, elements_kind);
            _ => Builtins::CallableFor(isolate, builtin::ArrayIncludesHoleyDoubles),
        }
    }
}

impl IteratingArrayBuiltinReducerAssembler {
    pub unsafe fn reduce_array_prototype_index_of_includes(
        &self,
        kind: ElementsKind,
        variant: ArrayIndexOfIncludesVariant,
    ) -> TNode<Object> {
        let context = self.context_input();
        let receiver = self.receiver_input_as::<JSArray>();
        let search_element = self.argument_or_undefined(0);
        let mut from_index = self.argument_or_zero_if_undefined(1);
        // TODO(jgruber): This currently only reduces to a stub call. Create a full
        // reduction (similar to other higher-order array builtins) instead of
        // lowering to a builtin call. E.g. Array.p.every and Array.p.some have almost
        // identical functionality.

        let length = TNode::<Number>::from_t_node_smi(self.load_js_array_length(receiver, kind));
        let elements = self.load_elements(TNode::from_t_node_js_array(receiver));
        let have_from_index = self.argument_count() > 1;
        if have_from_index {
            let mut from_index_smi = self.check_smi(from_index);
            // If the index is negative, it means the offset from the end and
            // therefore needs to be added to the length. If the result is still
            // negative, it needs to be clamped to 0.
            let cond = self.number_less_than(TNode::from_t_node_smi(from_index_smi), self.zero_constant());
            rt::object!(IfBuilder1<Number, Boolean>, t = self.select_if::<Number>(cond));
            rt::temp!(t_3, function_3<TNode<Number>>);
            rt::temp!(t_2, function_3<TNode<Number>>);
            from_index = TNode::<Object>::from_t_node_number(
                t.then({
                    let length = length.p();
                    let from_index_smi = from_index_smi.p();
                    *t_3.p().m() = rt::function!(move || self.number_max(
                        self.number_add(*length, TNode::from_t_node_smi(*from_index_smi)),
                        self.zero_constant()
                    ));
                    t_3.live()
                })
                .else_({
                    t_2.p()
                        .construct(ReduceArrayPrototypeIndexOfIncludesClosure { from_index_smi: from_index_smi.p() });
                    t_2.live()
                })
                .expect_false()
                .value::<{ PHI_MACHINE_REPRESENTATION_OF_NUMBER as u8 }>(),
            );
        }
        self.call4(
            Ptr::to(&mut get_callable_for_array_index_of_includes(variant, kind, self.isolate())),
            context,
            TNode::from_t_node_fixed_array_base(elements),
            search_element,
            TNode::from_t_node_number(length),
            from_index,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceArrayPrototypeIndexOfIncludesClosure {
    pub from_index_smi: Ptr<TNode<Smi>>,
}

impl ReduceArrayPrototypeIndexOfIncludesClosure {
    #[inline]
    pub unsafe fn call(&self) -> TNode<Smi> { *self.from_index_smi }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromiseCtorFrameStateParams {
    pub jsgraph: Ptr<JSGraph>,
    pub shared: SharedFunctionInfoRef,
    pub node_ptr: Ptr<Node>,
    pub context: TNode<Context>,
    pub target: TNode<Object>,
    pub outer_frame_state: FrameState,
}

/// Remnant of old-style JSCallReducer code. Could be ported to graph assembler,
/// but probably not worth the effort.
pub unsafe fn create_construct_invoke_stub_frame_state(
    node: Ptr<Node>,
    outer_frame_state: Ptr<Node>,
    shared: SharedFunctionInfoRef,
    context: Ptr<Node>,
    common: Ptr<CommonOperatorBuilder>,
    graph: Ptr<TFGraph>,
) -> FrameState {
    let state_info = common.create_frame_state_function_info(
        FrameStateType::ConstructInvokeStub,
        1,
        0,
        0,
        shared.object(),
        Handle_2::new(),
    );
    let op = common.frame_state(BytecodeOffset::none(), OutputFrameStateCombine::ignore(), state_info);
    let op0 = common.state_values(0, SparseInputMask::dense());
    let node0 = graph.new_node_2(op0);
    rt::scoped!(vector<Ptr<Node>, allocator<Ptr<Node>>>, params = vector::<Ptr<Node>, allocator<Ptr<Node>>>::new());
    params.push_back_move(node.input_at(RECEIVER_INPUT_INDEX));
    let op_param = common.state_values(params.size() as i32, SparseInputMask::dense());
    let params_node = graph.new_node_with_input_count(op_param, params.size() as i32, params.front_mut(), false);
    rt::dcheck!(!context.is_null());
    FrameState::new(graph.new_node_with_6_nodes(
        op,
        params_node,
        node0,
        node0,
        context,
        node.input_at(TARGET_INPUT_INDEX),
        outer_frame_state,
    ))
}

pub const TARGET_INPUT_INDEX: i32 = 0;

pub const RECEIVER_INPUT_INDEX: i32 = 1;

pub unsafe fn promise_constructor_frame_state(
    params: Ptr<PromiseCtorFrameStateParams>,
    common: Ptr<CommonOperatorBuilder>,
    graph: Ptr<TFGraph>,
) -> FrameState {
    rt::dcheck!(1 == params.shared.internal_formal_parameter_count_without_receiver_deprecated());
    create_construct_invoke_stub_frame_state(
        params.node_ptr,
        params.outer_frame_state.to_node_ptr(),
        params.shared,
        params.context.to_node_ptr(),
        common,
        graph,
    )
}

pub unsafe fn promise_constructor_lazy_frame_state(
    params: Ptr<PromiseCtorFrameStateParams>,
    constructor_frame_state: FrameState,
) -> FrameState {
    // The deopt continuation of this frame state is never called; the frame state
    // is only necessary to obtain the right stack trace.
    let jsgraph = params.jsgraph;
    let mut checkpoint_params: [Ptr<Node>; 4] = [
        /* receiver */ jsgraph.undefined_constant().to_node_ptr(),
        /* promise */ jsgraph.undefined_constant().to_node_ptr(),
        /* reject function */ jsgraph.undefined_constant().to_node_ptr(),
        /* exception */ jsgraph.the_hole_constant().to_node_ptr(),
    ];
    create_java_script_builtin_continuation_frame_state(
        jsgraph,
        params.shared,
        builtin::PromiseConstructorLazyDeoptContinuation,
        params.target.to_node_ptr(),
        params.context.to_node_ptr(),
        checkpoint_params.p().cast(),
        arraysize_2!(checkpoint_params),
        constructor_frame_state.to_node_ptr(),
        ContinuationFrameStateMode::LAZY,
    )
}

pub unsafe fn promise_constructor_lazy_with_catch_frame_state(
    params: Ptr<PromiseCtorFrameStateParams>,
    constructor_frame_state: FrameState,
    promise: TNode<JSPromise>,
    reject: TNode<JSFunction>,
) -> FrameState {
    // This continuation just returns the created promise and takes care of
    // exceptions thrown by the executor.
    let mut checkpoint_params: [Ptr<Node>; 3] = [
        /* receiver */ params.jsgraph.undefined_constant().to_node_ptr(),
        promise.to_node_ptr(),
        reject.to_node_ptr(),
    ];
    create_java_script_builtin_continuation_frame_state(
        params.jsgraph,
        params.shared,
        builtin::PromiseConstructorLazyDeoptContinuation,
        params.target.to_node_ptr(),
        params.context.to_node_ptr(),
        checkpoint_params.p().cast(),
        arraysize_2!(checkpoint_params),
        constructor_frame_state.to_node_ptr(),
        ContinuationFrameStateMode::LAZY_WITH_CATCH,
    )
}

impl PromiseBuiltinReducerAssembler {
    pub unsafe fn reduce_promise_constructor(&self, native_context: NativeContextRef) -> TNode<Object> {
        rt::dcheck!(self.construct_arity() >= 1);
        let n = JSConstructNode::new(self.node_ptr());
        let outer_frame_state = self.frame_state_input();
        let context = self.context_input();
        let target = self.target_input();
        let executor = JSCallOrConstructNode::argument(&n, 0);
        // DCHECK_EQ(target, new_target_input());
        let promise_shared = native_context.promise_function(self.broker()).shared(self.broker());
        let mut frame_state_params = PromiseCtorFrameStateParams {
            jsgraph: self.jsgraph(),
            shared: promise_shared,
            node_ptr: self.node_ptr(),
            context,
            target,
            outer_frame_state,
        };
        // Insert a construct stub frame into the chain of frame states. This will
        // reconstruct the proper frame when deoptimizing within the constructor.
        // For the frame state, we only provide the executor parameter, even if more
        // arguments were passed. This is not observable from JS.
        let constructor_frame_state =
            promise_constructor_frame_state(frame_state_params.p(), self.common(), self.graph());
        {
            rt::object!(IfBuilder0, t = self.if_not(self.object_is_callable(executor)));
            rt::temp!(t_2, function_6);
            t.then({
                let frame_state_params = frame_state_params.p();
                *t_2.p().m() = rt::function!(move || {
                    self.js_call_runtime2(
                        FunctionId::ThrowTypeError,
                        TNode::from_t_node_smi(self.smi_constant(
                            Smi::from_enum_message_template(MessageTemplate::ResolverNotAFunction).value(),
                        )),
                        executor,
                        context,
                        promise_constructor_lazy_frame_state(frame_state_params, constructor_frame_state),
                    );
                });
                t_2.live()
            })
            .expect_true();
        }
        let promise = self.create_promise(context);
        // 8. CreatePromiseResolvingFunctions
        // Allocate a promise context for the closures below.
        let promise_context =
            self.create_function_context(native_context, context, PromiseBuiltins::PROMISE_CONTEXT_LENGTH as i32);
        self.store_context_no_cell_slot(
            promise_context,
            PromiseBuiltins::PROMISE_IF_NOT_RESOLVED_SLOT as usize,
            TNode::from_t_node_js_promise(promise),
        );
        self.store_context_no_cell_slot(
            promise_context,
            PromiseBuiltins::DEBUG_EVENT_SLOT as usize,
            TNode::from_t_node_boolean(self.true_constant()),
        );
        // Allocate closures for the resolve and reject cases.
        let resolve_sfi = make_ref_handle::<_, SharedFunctionInfoRef>(
            self.broker(),
            self.broker().isolate().factory().promise_capability_default_resolve_shared_fun(),
        );
        let resolve = self.create_closure_from_builtin_shared_function_info(resolve_sfi, promise_context);
        let reject_sfi = make_ref_handle::<_, SharedFunctionInfoRef>(
            self.broker(),
            self.broker().isolate().factory().promise_capability_default_reject_shared_fun(),
        );
        let reject = self.create_closure_from_builtin_shared_function_info(reject_sfi, promise_context);
        let lazy_with_catch_frame_state = promise_constructor_lazy_with_catch_frame_state(
            frame_state_params.p(),
            constructor_frame_state,
            promise,
            reject,
        );
        // 9. Call executor with both resolving functions.
        // 10a. Call reject if the call to executor threw.
        {
            rt::scoped!(
                function_6,
                t = rt::function!(move || {
                    self.call_promise_executor(executor, resolve, reject, lazy_with_catch_frame_state);
                })
            );
            rt::object!(TryCatchBuilder0, t_2 = self.try_(t.p()));
            rt::temp!(t_3, function<*const __policy_storage, *mut TNode<Object>>);
            t_2.catch({
                *t_3.p().m() = rt::function!(move |exception: *mut TNode<Object>| {
                    let exception = *exception;
                    // Clear pending message since the exception is not going to be rethrown.
                    self.clear_pending_message();
                    self.call_promise_reject(reject, exception, lazy_with_catch_frame_state);
                });
                t_3.live()
            });
        }
        TNode::from_t_node_js_promise(promise)
    }
}

impl JSCallReducerAssembler {
    pub unsafe fn reduce_unknown_array_iterator_prototype_next(&self) -> TNode<Object> {
        let mut native_context = self.broker().target_native_context();
        let iterator = self.receiver_input_as::<HeapObject>();
        self.add_node(self.graph().new_node_effect_t_node_control(
            self.simplified().check_maps(
                CheckMapsFlags::from_flag_check_maps_flag(CheckMapsFlag::None),
                ZoneCompactSet::<MapRef>::with_handle(native_context.initial_array_iterator_map(self.broker())),
                self.feedback(),
            ),
            iterator,
            self.effect(),
            self.control(),
        ));
        let array = self
            .load_field::<HeapObject>(Ptr::to(&mut AccessBuilder::for_js_array_iterator_iterated_object()), iterator);
        rt::local!(GraphAssemblerLabel0, if_array = self.make_label());
        rt::local!(GraphAssemblerLabel0, call_builtin = self.make_deferred_label());
        rt::local!(GraphAssemblerLabel<2>, mut done = self.make_label_with_2_reps(MachineRepresentation::Tagged, MachineRepresentation::Tagged));
        let mut array_map = self.load_map(array);
        let native_context = native_context.p();
        let array_map = array_map.p();
        let is_array_of = move |kind: ElementsKind| -> TNode<Boolean> {
            let map = native_context.get_initial_js_array_map(self.broker(), kind);
            self.reference_equal(
                TNode::from_t_node_map(*array_map),
                TNode::from_t_node_heap_object(self.heap_constant(Handle_2::from_handle(map.object()))),
            )
        };
        self.goto_if_2(is_array_of(ElementsKind::PACKED_ELEMENTS).to_node_ptr(), if_array);
        self.goto_if_2(is_array_of(ElementsKind::PACKED_SMI_ELEMENTS).to_node_ptr(), if_array);
        self.goto_if_2(is_array_of(ElementsKind::HOLEY_ELEMENTS).to_node_ptr(), if_array);
        self.goto_if_2(is_array_of(ElementsKind::HOLEY_SMI_ELEMENTS).to_node_ptr(), if_array);
        self.goto_if_2(is_array_of(ElementsKind::PACKED_DOUBLE_ELEMENTS).to_node_ptr(), if_array);
        self.branch(is_array_of(ElementsKind::HOLEY_DOUBLE_ELEMENTS).to_node_ptr(), if_array, call_builtin);
        // Typed arrays, arguments and whatever else has elements.
        self.bind_0(call_builtin);
        {
            let result = TNode::<HeapObject>::unchecked_cast(self.copy_node().to_node_ptr());
            let p = JSCallNode::new(self.node_ptr()).parameters();
            // Without speculation the copy isn't reduced again.
            NodeProperties::change_op(
                result.to_node_ptr(),
                self.javascript().call(
                    p.arity(),
                    p.frequency(),
                    p.feedback(),
                    p.convert_mode(),
                    SpeculationMode::DisallowSpeculation,
                    p.feedback_relation(),
                ),
            );
            let value = self.load_field::<Object>(Ptr::to(&mut AccessBuilder::for_js_iterator_result_value()), result);
            let is_done = self.load_field::<Object>(Ptr::to(&mut AccessBuilder::for_js_iterator_result_done()), result);
            // The branch is here so that the loop needs none for what {done} is.
            self.goto_if_graph_assembler_label(
                self.reference_equal(is_done, TNode::from_t_node_boolean(self.true_constant())).to_node_ptr(),
                done.p(),
                value,
                self.true_constant(),
            );
            self.goto_t_node::<Object, Boolean>(done.p(), value, self.false_constant());
        }
        self.bind_0(if_array);
        // The index of an iterator over an array is always in this range.
        let mut index_access = AccessBuilder::for_js_array_iterator_next_index();
        index_access.type_ = TypeCache::get().js_array_length_type;
        let mut index = self.load_field::<Number>(index_access.p(), iterator);
        let length = self.load_field::<Number>(
            Ptr::to(&mut AccessBuilder::for_js_array_length_with_elements_kind(ElementsKind::HOLEY_ELEMENTS)),
            array,
        );
        rt::local!(GraphAssemblerLabel0, if_exhausted = self.make_label());
        self.goto_if_not_node(self.number_less_than(index, length).to_node_ptr(), if_exhausted);
        {
            if FlagValues::TURBO_TYPER_HARDENING.to_value() {
                index = self.check_bounds(
                    TNode::from_t_node_number(index),
                    length,
                    BytecodeGraphBuilderFlags::from_flag(check_bounds_flag::ABORT_ON_OUT_OF_BOUNDS),
                );
            }
            self.store_field(index_access.p(), iterator.to_node_ptr(), self.number_inc(index).to_node_ptr());
            let elements = self.load_field::<HeapObject>(Ptr::to(&mut AccessBuilder::for_js_object_elements()), array);
            let element: TNode<Object> = {
                rt::object!(IfBuilder1<Object, Boolean>, t = self.select_if::<Object>(self.reference_equal(TNode::from_t_node_map(self.load_map(elements)), TNode::from_t_node_map(self.fixed_double_array_map_constant()))));
                rt::temp!(t_2, function_3<TNode<Object>>);
                rt::temp!(t_3, function_3<TNode<Object>>);
                t.then({
                    let index = index.p();
                    *t_2.p().m() = rt::function!(move || self.convert_hole_to_undefined(
                        self.load_element(
                            Ptr::to(&mut AccessBuilder::for_fixed_array_element_with_kind(
                                ElementsKind::HOLEY_DOUBLE_ELEMENTS
                            )),
                            elements,
                            *index
                        ),
                        ElementsKind::HOLEY_DOUBLE_ELEMENTS
                    ));
                    t_2.live()
                })
                .else_({
                    let index = index.p();
                    *t_3.p().m() = rt::function!(move || self.convert_hole_to_undefined(
                        self.load_element(
                            Ptr::to(&mut AccessBuilder::for_fixed_array_element_with_kind(
                                ElementsKind::HOLEY_ELEMENTS
                            )),
                            elements,
                            *index
                        ),
                        ElementsKind::HOLEY_ELEMENTS
                    ));
                    t_3.live()
                })
                .expect_false()
                .value::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>()
            };
            let kind = self.load_field::<Number>(Ptr::to(&mut AccessBuilder::for_js_array_iterator_kind()), iterator);
            let is = move |value: IterationKind| self.number_equal(kind, self.number_constant(value as i32 as f64));
            let value: TNode<Object> = {
                rt::object!(IfBuilder1<Object, Boolean>, t = self.select_if::<Object>(is(IterationKind::Values)));
                rt::temp!(t_2, function_3<TNode<Object>>);
                rt::temp!(t_3, function_3<TNode<Object>>);
                t.then({
                    *t_2.p().m() = rt::function!(move || element);
                    t_2.live()
                }).else_({
                    let index = index.p();
                    *t_3.p().m() = rt::function!(move || -> TNode<Object> {
                        rt::object!(IfBuilder1<Object, Boolean>, t_4 = self.select_if::<Object>(is(IterationKind::Entries)));
                        rt::temp!(t_5, function_3<TNode<Object>>);
                        rt::temp!(t_6, function_3<TNode<Object>>);
                        t_4.then({
                            *t_5.p().m() = rt::function!(move || self.add_node_as::<Object>(self.graph().new_node_object_t_node(self.javascript().create_key_value_array(), *index, element, self.context_input(), self.effect())));
                            t_5.live()
                        }).else_({
                            *t_6.p().m() = rt::function!(move || TNode::<Object>::unchecked_cast(index.to_node_ptr()));
                            t_6.live()
                        }).value::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>()
                    });
                    t_3.live()
                }).expect_true().value::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>()
            };
            self.goto_t_node::<Object, Boolean>(done.p(), value, self.false_constant());
        }
        self.bind_0(if_exhausted);
        // See reduce_array_iterator_prototype_next for why it's not {array} that is
        // cleared.
        self.store_field(
            index_access.p(),
            iterator.to_node_ptr(),
            self.number_constant(index_access.type_.max()).to_node_ptr(),
        );
        self.goto_t_node::<Undefined, Boolean>(done.p(), self.undefined_constant(), self.true_constant());
        self.bind::<2>(done.p());
        self.add_node_as::<Object>(self.graph().new_node_object_t_node(
            self.javascript().create_iter_result_object(),
            done.phi_at_as::<Object>(0),
            done.phi_at_as::<Object>(1),
            self.context_input(),
            self.effect(),
        ))
    }
}

impl JSCallReducer {
    pub unsafe fn release_effect_and_control_from_assembler(
        &self,
        gasm: Ptr<JSCallReducerAssembler>,
    ) -> pair<Ptr<Node>, Ptr<Node>> {
        let catch_scope = gasm.catch_scope();
        // DCHECK(catch_scope->is_outermost());
        if catch_scope.has_handler() && catch_scope.has_exceptional_control_flow() {
            let mut handler_exception = TNode::<Object>::new();
            let mut handler_effect = Effect::new(Ptr::null());
            let mut handler_control = Control::new(Ptr::null());
            gasm.catch_scope().merge_exceptional_paths(handler_exception.p(), handler_effect.p(), handler_control.p());
            self.replace_with_value(
                gasm.outermost_handler(),
                handler_exception.to_node_ptr(),
                handler_effect.to_node_ptr(),
                handler_control.to_node_ptr(),
            );
        }
        pair::<Ptr<Node>, Ptr<Node>>::with_u1_node(gasm.effect(), gasm.control())
    }

    /// The pendant to replace_with_value when using GraphAssembler-based reductions.
    pub unsafe fn replace_with_subgraph(&self, gasm: Ptr<JSCallReducerAssembler>, subgraph: Ptr<Node>) -> Reduction {
        // TODO(jgruber): Consider a less fiddly way of integrating the new subgraph
        // into the outer graph. For instance, the subgraph could be created in
        // complete isolation, and then plugged into the outer graph in one go.
        // Instead of manually tracking if_exception nodes, we could iterate the
        // subgraph.

        // Replace the Call node with the newly-produced subgraph.
        self.replace_with_value(gasm.node_ptr(), subgraph, gasm.effect().to_node_ptr(), gasm.control().to_node_ptr());
        // Wire exception edges contained in the newly-produced subgraph into the
        // outer graph.
        let catch_scope = gasm.catch_scope();
        // DCHECK(catch_scope->is_outermost());
        if catch_scope.has_handler() && catch_scope.has_exceptional_control_flow() {
            let mut handler_exception = TNode::<Object>::new();
            let mut handler_effect = Effect::new(Ptr::null());
            let mut handler_control = Control::new(Ptr::null());
            gasm.catch_scope().merge_exceptional_paths(handler_exception.p(), handler_effect.p(), handler_control.p());
            self.replace_with_value(
                gasm.outermost_handler(),
                handler_exception.to_node_ptr(),
                handler_effect.to_node_ptr(),
                handler_control.to_node_ptr(),
            );
        }
        AdvancedReducer::replace(subgraph)
    }

    pub unsafe fn reduce_math_unary(&self, node: Ptr<Node>, op: Ptr<Operator>) -> Reduction {
        let n = JSCallNode::new(node);
        let p = n.parameters();
        if !matches!(p.speculation_mode(), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        if n.argument_count() < 1 {
            let value = self.jsgraph().nan_constant().to_node_ptr();
            self.replace_with_value(node, value, Ptr::null(), Ptr::null());
            return AdvancedReducer::replace(value);
        }
        rt::object!(a = JSCallReducerAssembler::construct(self.p(), node, Ptr::null(), Ptr::null()));
        let subgraph = a.reduce_math_unary(op).to_node_ptr();
        self.replace_with_subgraph(a, subgraph)
    }

    pub unsafe fn reduce_math_binary(&self, node: Ptr<Node>, op: Ptr<Operator>) -> Reduction {
        let n = JSCallNode::new(node);
        let p = n.parameters();
        if !matches!(p.speculation_mode(), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        if n.argument_count() < 1 {
            let value = self.jsgraph().nan_constant().to_node_ptr();
            self.replace_with_value(node, value, Ptr::null(), Ptr::null());
            return AdvancedReducer::replace(value);
        }
        rt::object!(a = JSCallReducerAssembler::construct(self.p(), node, Ptr::null(), Ptr::null()));
        let subgraph = a.reduce_math_binary(op).to_node_ptr();
        self.replace_with_subgraph(a, subgraph)
    }

    /// ES6 section 20.2.2.19 Math.imul ( x, y )
    pub unsafe fn reduce_math_imul(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        let p = n.parameters();
        if !matches!(p.speculation_mode(), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        if n.argument_count() < 1 {
            let value = self.jsgraph().zero_constant().to_node_ptr();
            self.replace_with_value(node, value, Ptr::null(), Ptr::null());
            return AdvancedReducer::replace(value);
        }
        let mut left = JSCallOrConstructNode::argument(&n, 0).to_node_ptr();
        let mut right =
            JSCallOrConstructNode::argument_or(&n, 1, TNode::from_t_node_number(self.jsgraph().zero_constant()))
                .to_node_ptr();
        let effect = n.base.base.effect();
        let control = n.base.base.control();
        left = effect.assign(self.graph().new_node_effect_node_control(
            self.simplified().speculative_to_number(NumberOperationHint::NumberOrOddball, p.feedback()),
            left,
            effect,
            control,
        ));
        right = effect.assign(self.graph().new_node_effect_node_control(
            self.simplified().speculative_to_number(NumberOperationHint::NumberOrOddball, p.feedback()),
            right,
            effect,
            control,
        ));
        left = self.graph().new_node_with_node(self.simplified().number_to_uint32(), left);
        right = self.graph().new_node_with_node(self.simplified().number_to_uint32(), right);
        let value = self.graph().new_node_with_2_nodes(self.simplified().number_imul(), left, right);
        self.replace_with_value(node, value, effect.to_node_ptr(), Ptr::null());
        AdvancedReducer::replace(value)
    }

    /// ES6 section 20.2.2.11 Math.clz32 ( x )
    pub unsafe fn reduce_math_clz32(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        let p = n.parameters();
        if !matches!(p.speculation_mode(), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        if n.argument_count() < 1 {
            let value = self.jsgraph().constant_no_hole(32.0);
            self.replace_with_value(node, value, Ptr::null(), Ptr::null());
            return AdvancedReducer::replace(value);
        }
        let mut input = JSCallOrConstructNode::argument(&n, 0).to_node_ptr();
        let effect = n.base.base.effect();
        let control = n.base.base.control();
        input = effect.assign(self.graph().new_node_effect_node_control(
            self.simplified().speculative_to_number(NumberOperationHint::NumberOrOddball, p.feedback()),
            input,
            effect,
            control,
        ));
        input = self.graph().new_node_with_node(self.simplified().number_to_uint32(), input);
        let value = self.graph().new_node_with_node(self.simplified().number_clz32(), input);
        self.replace_with_value(node, value, effect.to_node_ptr(), Ptr::null());
        AdvancedReducer::replace(value)
    }

    /// ES6 section 20.2.2.24 Math.max ( value1, value2, ...values )
    /// ES6 section 20.2.2.25 Math.min ( value1, value2, ...values )
    pub unsafe fn reduce_math_min_max(&self, node: Ptr<Node>, op: Ptr<Operator>, empty_value: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        let p = n.parameters();
        if !matches!(p.speculation_mode(), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        if n.argument_count() < 1 {
            self.replace_with_value(node, empty_value, Ptr::null(), Ptr::null());
            return AdvancedReducer::replace(empty_value);
        }
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        effect = self.graph().new_node_node_node_operator(
            self.simplified().speculative_to_number(NumberOperationHint::NumberOrOddball, p.feedback()),
            JSCallOrConstructNode::argument(&n, 0),
            effect,
            control,
        );
        let mut value = effect;
        let mut i: i32 = 1;
        while i < n.argument_count() {
            effect = self.graph().new_node_node_node_operator(
                self.simplified().speculative_to_number(NumberOperationHint::NumberOrOddball, p.feedback()),
                JSCallOrConstructNode::argument(&n, i),
                effect,
                control,
            );
            let input = effect;
            value = self.graph().new_node_with_2_nodes(op, value, input);
            i += 1;
        }
        self.replace_with_value(node, value, effect, Ptr::null());
        AdvancedReducer::replace(value)
    }

    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Reduction {
        match node.opcode() {
            IrOpcodeValue::JSConstruct => return self.reduce_js_construct(node),
            IrOpcodeValue::JSConstructWithArrayLike => return self.reduce_js_construct_with_array_like(node),
            IrOpcodeValue::JSConstructWithSpread => return self.reduce_js_construct_with_spread(node),
            IrOpcodeValue::JSConstructForwardAllArgs => return self.reduce_js_construct_forward_all_args(node),
            IrOpcodeValue::JSCall => return self.reduce_js_call(node),
            IrOpcodeValue::JSCallWithArrayLike => return self.reduce_js_call_with_array_like(node),
            IrOpcodeValue::JSCallWithSpread => return self.reduce_js_call_with_spread(node),
            _ => {}
        }
        Reducer::no_change()
    }

    /// Processes the waitlist gathered while the reducer was running,
    /// and does a final attempt to reduce the nodes in the waitlist.
    pub unsafe fn finalize(&self) {
        // TODO(turbofan): This is not the best solution; ideally we would be able
        // to teach the GraphReducer about arbitrary dependencies between different
        // nodes, even if they don't show up in the use list of the other node.
        rt::object!(waitlist = SetNodeAllocator::construct_move(self.waitlist.p()));
        self.m().finalizing = true;
        let begin = waitlist.begin();
        let end = waitlist.end();
        while ne_tree_const_iterator(begin, end) {
            let node = *begin.deref();
            if !node.is_dead() {
                // Remember the max node id before reduction.
                let max_id = self.graph().node_count().wrapping_sub(1) as u32;
                let reduction = self.reduce(node);
                if reduction.changed() {
                    let replacement = reduction.replacement();
                    if replacement == node {
                        self.revisit(node);
                    } else {
                        self.replace_with_replacement_and_max_id(node, replacement, max_id);
                    }
                }
            }
            begin.inc();
        }
        self.m().finalizing = false;
    }

    /// ES6 section 22.1.1 The Array Constructor
    pub unsafe fn reduce_array_constructor(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        let p = n.parameters();
        if matches!(p.speculation_mode(), SpeculationMode::DisallowSpeculation) {
            return Reducer::no_change();
        }
        // Turn the {node} into a {JSCreateArray} call.
        let target = n.target().to_node_ptr();
        let arity = p.arity_without_implicit_args() as usize;
        node.remove_input(JSCallOrConstructNode::feedback_vector_index(&n));
        NodeProperties::replace_value_input(node, target, 0);
        NodeProperties::replace_value_input(node, target, 1);
        NodeProperties::change_op(
            node,
            self.javascript().create_array(
                arity,
                OptionalAllocationSiteRef::from_nullopt_t(NULLOPT),
                n.parameters().feedback(),
            ),
        );
        Reducer::changed(node)
    }

    /// ES6 section 19.3.1.1 Boolean ( value )
    pub unsafe fn reduce_boolean_constructor(&self, node: Ptr<Node>) -> Reduction {
        // Replace the {node} with a proper {ToBoolean} operator.
        let n = JSCallNode::new(node);
        let mut value = JSCallOrConstructNode::argument_or_undefined(&n, 0, self.jsgraph()).to_node_ptr();
        value = self.graph().new_node_with_node(self.simplified().to_boolean(), value);
        self.replace_with_value(node, value, Ptr::null(), Ptr::null());
        AdvancedReducer::replace(value)
    }

    /// https://tc39.es/ecma262/#sec-object-constructor
    pub unsafe fn reduce_object_constructor(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        if n.argument_count() < 1 {
            return Reducer::no_change();
        }
        let value = JSCallOrConstructNode::argument(&n, 0).to_node_ptr();
        let effect = n.base.base.effect();
        // We can fold away the Tagged<Object>(x) call if |x| is definitely not a
        // primitive.
        if NodeProperties::can_be_primitive(self.broker(), value, effect) {
            if !NodeProperties::can_be_null_or_undefined(self.broker(), value, effect) {
                // Turn the {node} into a {JSToObject} call if we know that
                // the {value} cannot be null or undefined.
                NodeProperties::replace_value_inputs(node, value);
                NodeProperties::change_op(node, self.javascript().to_object());
                return Reducer::changed(node);
            }
        } else {
            self.replace_with_value(node, value, Ptr::null(), Ptr::null());
            return AdvancedReducer::replace(value);
        }
        Reducer::no_change()
    }

    /// ES6 section 19.2.3.1 Function.prototype.apply ( thisArg, argArray )
    pub unsafe fn reduce_function_prototype_apply(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        let p = n.parameters();
        let new_feedback_relation: CallFeedbackRelation =
            if matches!(p.feedback_relation(), CallFeedbackRelation::Receiver) {
                CallFeedbackRelation::Target
            } else {
                CallFeedbackRelation::Unrelated
            };
        let mut arity = p.arity_without_implicit_args();
        if arity < 2 {
            // Degenerate cases.
            let mut convert_mode = ConvertReceiverMode::NullOrUndefined;
            if arity == 0 {
                // Neither thisArg nor argArray was provided.
                convert_mode = ConvertReceiverMode::NullOrUndefined;
                node.replace_input(JSCallNode::target_index(), n.receiver().to_node_ptr());
                node.replace_input(JSCallNode::receiver_index(), self.jsgraph().undefined_constant().to_node_ptr());
            } else {
                rt::dcheck!(arity == 1);
                // The argArray was not provided, just remove the {target}.
                convert_mode = ConvertReceiverMode::Any;
                node.remove_input(JSCallNode::target_index());
                arity = arity.wrapping_sub(1);
            }
            // Change {node} to a {js_call} and try to reduce further.
            NodeProperties::change_op(
                node,
                self.javascript().call(
                    JSCallOrConstructNode::arity_for_argc(arity) as usize,
                    p.frequency(),
                    p.feedback(),
                    convert_mode,
                    p.speculation_mode(),
                    new_feedback_relation,
                ),
            );
            return Reducer::changed(node).followed_by(self.reduce_js_call(node));
        }
        // Turn the js_call into a JSCallWithArrayLike.
        // If {argArray} can be null or undefined, we have to generate branches since
        // JSCallWithArrayLike would throw for null or undefined.

        let target = n.receiver().to_node_ptr();
        let this_argument = JSCallOrConstructNode::argument(&n, 0).to_node_ptr();
        let arguments_list = JSCallOrConstructNode::argument(&n, 1).to_node_ptr();
        let context = n.base.base.context().to_node_ptr();
        let frame_state = n.base.base.frame_state();
        let effect = n.base.base.effect();
        let control = n.base.base.control();
        // If {arguments_list} cannot be null or undefined, we don't need
        // to expand this {node} to control-flow.
        if !NodeProperties::can_be_null_or_undefined(self.broker(), arguments_list, effect) {
            // Massage the value inputs appropriately.
            node.replace_input(JSCallNode::target_index(), target);
            node.replace_input(JSCallNode::receiver_index(), this_argument);
            node.replace_input(JSCallOrConstructNode::argument_index(0), arguments_list);
            while {
                let v = arity;
                arity = v.wrapping_sub(1);
                v
            } > 1
            {
                node.remove_input(JSCallOrConstructNode::argument_index(1));
            }
            // Morph the {node} to a {JSCallWithArrayLike}.
            NodeProperties::change_op(
                node,
                self.javascript().call_with_array_like(
                    p.frequency(),
                    p.feedback(),
                    p.speculation_mode(),
                    new_feedback_relation,
                ),
            );
            return Reducer::changed(node).followed_by(self.reduce_js_call_with_array_like(node));
        }
        // Check whether {arguments_list} is null.
        let check_null =
            self.graph().new_node(self.simplified().reference_equal(), arguments_list, self.jsgraph().null_constant());
        control.assign(self.graph().new_node_control_node(
            self.common().branch(BranchHint::False, BranchSemantics::Unspecified),
            check_null,
            control,
        ));
        let if_null = self.graph().new_node_operator_control(self.common().if_true(), control);
        control.assign(self.graph().new_node_operator_control(self.common().if_false(), control));
        // Check whether {arguments_list} is undefined.
        let check_undefined = self.graph().new_node(
            self.simplified().reference_equal(),
            arguments_list,
            self.jsgraph().undefined_constant(),
        );
        control.assign(self.graph().new_node_control_node(
            self.common().branch(BranchHint::False, BranchSemantics::Unspecified),
            check_undefined,
            control,
        ));
        let if_undefined = self.graph().new_node_operator_control(self.common().if_true(), control);
        control.assign(self.graph().new_node_operator_control(self.common().if_false(), control));
        // Lower to {JSCallWithArrayLike} if {arguments_list} is neither null
        // nor undefined.
        let mut effect0 = effect.to_node_ptr();
        let mut control0 = control.to_node_ptr();
        control0 = self.graph().new_node_node_node_heap_object(
            self.javascript().call_with_array_like(
                p.frequency(),
                p.feedback(),
                p.speculation_mode(),
                new_feedback_relation,
            ),
            target,
            this_argument,
            arguments_list,
            JSCallOrConstructNode::feedback_vector(&n),
            context,
            frame_state,
            effect0,
            control0,
        );
        effect0 = control0;
        let value0 = effect0;
        // Lower to {js_call} if {arguments_list} is either null or undefined.
        let mut effect1 = effect.to_node_ptr();
        let mut control1 = self.graph().new_node_with_2_nodes(self.common().merge(2), if_null, if_undefined);
        control1 = self.graph().new_node_node_t_node_node(
            self.javascript().call(
                JSCallOrConstructNode::arity_for_argc(0) as usize,
                Ptr::to(&mut CallFrequency::new()),
                Ptr::to(&mut FeedbackSource::new()),
                ConvertReceiverMode::Any,
                SpeculationMode::DisallowSpeculation,
                CallFeedbackRelation::Unrelated,
            ),
            target,
            this_argument,
            JSCallOrConstructNode::feedback_vector(&n),
            context,
            frame_state,
            effect1,
            control1,
        );
        effect1 = control1;
        let value1 = effect1;
        // Rewire potential exception edges.
        let mut if_exception: Ptr<Node> = Ptr::null();
        if NodeProperties::is_exceptional_call(node, if_exception.p()) {
            // Create appropriate {if_exception} and {if_success} nodes.
            let if_exception0 = self.graph().new_node_with_2_nodes(self.common().if_exception(), control0, effect0);
            control0 = self.graph().new_node_with_node(self.common().if_success(), control0);
            let if_exception1 = self.graph().new_node_with_2_nodes(self.common().if_exception(), control1, effect1);
            control1 = self.graph().new_node_with_node(self.common().if_success(), control1);
            // Join the exception edges.
            let merge = self.graph().new_node_with_2_nodes(self.common().merge(2), if_exception0, if_exception1);
            let ephi =
                self.graph().new_node_with_3_nodes(self.common().effect_phi(2), if_exception0, if_exception1, merge);
            let phi = self.graph().new_node_with_3_nodes(
                self.common().phi(MachineRepresentation::Tagged, 2),
                if_exception0,
                if_exception1,
                merge,
            );
            self.replace_with_value(if_exception, phi, ephi, merge);
        }
        // Join control paths.
        control.assign(self.graph().new_node_with_2_nodes(self.common().merge(2), control0, control1));
        effect.assign(self.graph().new_node_node_control_node(self.common().effect_phi(2), effect0, effect1, control));
        let value = self.graph().new_node_node_control_node(
            self.common().phi(MachineRepresentation::Tagged, 2),
            value0,
            value1,
            control,
        );
        self.replace_with_value(node, value, effect.to_node_ptr(), control.to_node_ptr());
        AdvancedReducer::replace(value)
    }

    /// https://tc39.es/ecma262/#sec-function.prototype.bind
    pub unsafe fn reduce_function_prototype_bind(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        let p = n.parameters();
        if !matches!(p.speculation_mode(), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        // Value inputs to the {node} are as follows:
        //
        //  - target, which is Function.prototype.bind JSFunction
        //  - receiver, which is the [[BoundTargetFunction]]
        //  - bound_this (optional), which is the [[BoundThis]]
        //  - and all the remaining value inputs are [[BoundArguments]]
        let receiver = n.receiver().to_node_ptr();
        let context = n.base.base.context().to_node_ptr();
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        // Ensure that the {receiver} is known to be a JSBoundFunction or
        // a JSFunction with the same [[Prototype]], and all maps we've
        // seen for the {receiver} so far indicate that {receiver} is
        // definitely a constructor or not a constructor.
        rt::object!(inference = MapInference::construct(self.broker(), receiver, effect));
        if !inference.have_maps() {
            return Reducer::no_change();
        }
        let receiver_maps = inference.get_maps();
        let first_receiver_map = receiver_maps.index(0);
        let is_constructor = first_receiver_map.is_constructor();
        let prototype = first_receiver_map.prototype(self.broker());
        let begin = receiver_maps.begin();
        let end = receiver_maps.end();
        while begin.ne(end) {
            let receiver_map = begin.deref();
            let map_prototype = receiver_map.prototype(self.broker());
            // Check for consistency among the {receiver_maps}.
            if !map_prototype.equals(prototype.base)
                || receiver_map.is_constructor() != is_constructor
                || !is_js_function_or_bound_function_or_wrapped_function(receiver_map.instance_type())
            {
                return inference.no_change();
            }
            // Disallow binding of slow-mode functions. We need to figure out
            // whether the length and name property are in the original state.
            if receiver_map.is_dictionary_map() {
                return inference.no_change();
            }
            // Check whether the length and name properties are still present
            // as AccessorInfo objects. In that case, their values can be
            // recomputed even if the actual value of the object changes.
            // This mirrors the checks done in builtins-function-gen.cc at
            // runtime otherwise.
            let minimum_nof_descriptors = JSFunctionOrBoundFunctionOrWrappedFunction::LENGTH_DESCRIPTOR_INDEX
                .max(JSFunctionOrBoundFunctionOrWrappedFunction::NAME_DESCRIPTOR_INDEX)
                .wrapping_add(1);
            if receiver_map.number_of_own_descriptors() < minimum_nof_descriptors {
                return inference.no_change();
            }
            let length_index =
                InternalIndex::new(JSFunctionOrBoundFunctionOrWrappedFunction::LENGTH_DESCRIPTOR_INDEX as usize);
            let name_index =
                InternalIndex::new(JSFunctionOrBoundFunctionOrWrappedFunction::NAME_DESCRIPTOR_INDEX as usize);
            let length_string = self.broker().length_string().base;
            let name_string = self.broker().name_string().base;
            let length_value = receiver_map.get_strong_value(self.broker(), length_index);
            let name_value = receiver_map.get_strong_value(self.broker(), name_index);
            if !length_value.to_bool() || !name_value.to_bool() {
                if self.broker().tracing_enabled() {
                    rt::object!(t = StdoutStream::construct());
                    rt::object!(string, t_2 = self.broker().trace());
                    shl::<_, 2>(
                        shl_2(
                            shl::<_, 2>(
                                shl::<_, 38>(
                                    shl::<_, 3>(
                                        shl_map_ref(
                                            shl::<_, 35>(
                                                shl::<_, 9>(shl_string_2(t, t_2), Ptr::new(rt::literal(b"Missing \0"))),
                                                Ptr::new(rt::literal(b"name or length descriptors on map \0")),
                                            ),
                                            receiver_map,
                                        ),
                                        Ptr::new(rt::literal(b" (\0")),
                                    ),
                                    Ptr::new(rt::literal(b"../../src/compiler/js-call-reducer.cc\0")),
                                ),
                                Ptr::new(rt::literal(b":\0")),
                            ),
                            3549,
                        ),
                        Ptr::new(rt::literal(b")\0")),
                    )
                    .cast::<ostream>()
                    .shl(Some(endl_plain));
                }
                return inference.no_change();
            }
            if !receiver_map.get_property_key(self.broker(), length_index).equals(length_string.base.base.base)
                || !Ptr::to(&mut length_value.arrow_object_ref()).arrow().is_accessor_info()
                || !receiver_map.get_property_key(self.broker(), name_index).equals(name_string.base.base.base)
                || !Ptr::to(&mut name_value.arrow_object_ref()).arrow().is_accessor_info()
            {
                return inference.no_change();
            }
            begin.inc();
        }
        // Choose the map for the resulting JSBoundFunction (but bail out in case of a
        // custom prototype).
        let map: MapRef = if is_constructor {
            self.native_context().bound_function_with_constructor_map(self.broker())
        } else {
            self.native_context().bound_function_without_constructor_map(self.broker())
        };
        if !map.prototype(self.broker()).equals(prototype.base) {
            return inference.no_change();
        }
        inference.rely_on_maps_prefer_stability(self.dependencies(), self.jsgraph(), effect.p(), control, p.feedback());
        // Replace the {node} with a JSCreateBoundFunction.
        let arity = n.argument_count();
        if arity > 0 {
            let fixed_array_map = self.broker().fixed_array_map();
            let ab = AllocationBuilder::new(self.jsgraph(), self.broker(), effect.to_node_ptr(), control.to_node_ptr());
            if !ab.can_allocate_array(arity, fixed_array_map, AllocationType::Young) {
                return Reducer::no_change();
            }
        }
        let arity_with_bound_this = arity.max(BOUND_THIS);
        let input_count = arity_with_bound_this.wrapping_add(RECEIVER_CONTEXT_EFFECT_AND_CONTROL);
        let inputs = self.graph().zone().allocate_array::<Ptr<Node>>(input_count as usize);
        let mut cursor: i32 = 0;
        let v = cursor;
        cursor = v.wrapping_add(1);
        *inputs.offset(v as isize).m() = receiver;
        *inputs
            .offset({
                let v_2 = cursor;
                cursor = v_2.wrapping_add(1);
                v_2
            } as isize)
            .m() = JSCallOrConstructNode::argument_or_undefined(&n, 0, self.jsgraph()).to_node_ptr(); // bound_this.
        for i in 1..arity {
            let v_2 = cursor;
            cursor = v_2.wrapping_add(1);
            *inputs.offset(v_2 as isize).m() = JSCallOrConstructNode::argument(&n, i).to_node_ptr();
        }
        let v_2 = cursor;
        cursor = v_2.wrapping_add(1);
        *inputs.offset(v_2 as isize).m() = context;
        let v_3 = cursor;
        cursor = v_3.wrapping_add(1);
        *inputs.offset(v_3 as isize).m() = effect.to_node_ptr();
        let v_4 = cursor;
        cursor = v_4.wrapping_add(1);
        *inputs.offset(v_4 as isize).m() = control.to_node_ptr();
        rt::dcheck!(cursor == input_count);
        let value = effect.assign(self.graph().new_node_with_input_count(
            self.javascript().create_bound_function(arity_with_bound_this.wrapping_sub(BOUND_THIS) as usize, map),
            input_count,
            inputs,
            false,
        ));
        self.replace_with_value(node, value, effect.to_node_ptr(), control.to_node_ptr());
        AdvancedReducer::replace(value)
    }
}

/// Replace the {node} with a JSCreateBoundFunction.
pub const BOUND_THIS: i32 = 1;

pub const RECEIVER_CONTEXT_EFFECT_AND_CONTROL: i32 = 4;

impl JSCallReducer {
    /// ES6 section 19.2.3.3 Function.prototype.call (thisArg, ...args)
    pub unsafe fn reduce_function_prototype_call(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        let p = n.parameters();
        let target = n.target().to_node_ptr();
        let effect = n.base.base.effect();
        let control = n.base.base.control();
        // Change context of {node} to the Function.prototype.call context,
        // to ensure any exception is thrown in the correct context.
        let m = HeapObjectMatcher::new(target);
        let context: Ptr<Node> = if m.has_resolved_value() && m.ref_(self.broker()).is_js_function() {
            let function = m.ref_(self.broker()).as_js_function();
            self.jsgraph().constant_no_hole_object_ref(function.context(self.broker()).base.base, self.broker())
        } else {
            effect.assign(self.graph().new_node_effect_node_control(
                self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_js_function_context())),
                target,
                effect,
                control,
            ))
        };
        NodeProperties::replace_context_input(node, context);
        NodeProperties::replace_effect_input(node, effect.to_node_ptr(), 0);
        // Remove the target from {node} and use the receiver as target instead, and
        // the thisArg becomes the new target.  If thisArg was not provided, insert
        // undefined instead.
        let mut arity = p.arity_without_implicit_args();
        let mut convert_mode = ConvertReceiverMode::NullOrUndefined;
        if arity == 0 {
            // The thisArg was not provided, use undefined as receiver.
            convert_mode = ConvertReceiverMode::NullOrUndefined;
            node.replace_input(JSCallNode::target_index(), n.receiver().to_node_ptr());
            node.replace_input(JSCallNode::receiver_index(), self.jsgraph().undefined_constant().to_node_ptr());
        } else {
            // Just remove the target, which is the first value input.
            convert_mode = ConvertReceiverMode::Any;
            node.remove_input(JSCallNode::target_index());
            arity = arity.wrapping_sub(1);
        }
        NodeProperties::change_op(
            node,
            self.javascript().call(
                JSCallOrConstructNode::arity_for_argc(arity) as usize,
                p.frequency(),
                p.feedback(),
                convert_mode,
                p.speculation_mode(),
                CallFeedbackRelation::Unrelated,
            ),
        );
        // Try to further reduce the js_call {node}.
        Reducer::changed(node).followed_by(self.reduce_js_call(node))
    }

    /// ES6 section 19.2.3.6 Function.prototype [ @@hasInstance ] (V)
    pub unsafe fn reduce_function_prototype_has_instance(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        let receiver = n.receiver().to_node_ptr();
        let object = JSCallOrConstructNode::argument_or_undefined(&n, 0, self.jsgraph()).to_node_ptr();
        let context = n.base.base.context().to_node_ptr();
        let frame_state = n.base.base.frame_state();
        let effect = n.base.base.effect();
        let control = n.base.base.control();
        // TODO(turbofan): If JSOrdinaryToInstance raises an exception, the
        // stack trace doesn't contain the @@hasInstance call; we have the
        // corresponding bug in the baseline case. Some massaging of the frame
        // state would be necessary here.

        // Morph this {node} into a JSOrdinaryHasInstance node.
        node.replace_input(0, receiver);
        node.replace_input(1, object);
        node.replace_input(2, context);
        node.replace_input(3, frame_state.to_node_ptr());
        node.replace_input(4, effect.to_node_ptr());
        node.replace_input(5, control.to_node_ptr());
        node.trim_input_count(6);
        NodeProperties::change_op(node, self.javascript().ordinary_has_instance());
        Reducer::changed(node)
    }

    pub unsafe fn reduce_object_get_prototype(&self, node: Ptr<Node>, object: Ptr<Node>) -> Reduction {
        let effect = Effect::new(NodeProperties::get_effect_input(node, 0));
        // Try to determine the {object} map.
        rt::object!(inference = MapInference::construct(self.broker(), object, effect));
        if !inference.have_maps() {
            return Reducer::no_change();
        }
        let object_maps = inference.get_maps();
        let candidate_map = object_maps.index(0);
        let candidate_prototype = candidate_map.prototype(self.broker());
        // Check if we can constant-fold the {candidate_prototype}.
        let mut i: usize = 0;
        while i < object_maps.size() {
            let object_map = object_maps.index(i);
            let map_prototype = object_map.prototype(self.broker());
            if is_special_receiver_instance_type(object_map.instance_type())
                || !map_prototype.equals(candidate_prototype.base)
            {
                // We exclude special receivers, like JSProxy or API objects that
                // might require access checks here; we also don't want to deal
                // with hidden prototypes at this point.
                return inference.no_change();
            }
            // The above check also excludes maps for primitive values, which is
            // important because we are not applying [[ToObject]] here as expected.
            rt::dcheck!(!object_map.is_primitive_map() && object_map.is_js_receiver_map());
            i += 1;
        }
        if !inference.rely_on_maps_via_stability(self.dependencies()) {
            return inference.no_change();
        }
        let value = self.jsgraph().constant_no_hole_object_ref(candidate_prototype.base, self.broker());
        self.replace_with_value(node, value, Ptr::null(), Ptr::null());
        AdvancedReducer::replace(value)
    }

    /// ES6 section 19.1.2.11 Object.getPrototypeOf ( O )
    pub unsafe fn reduce_object_get_prototype_of(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        let object = JSCallOrConstructNode::argument_or_undefined(&n, 0, self.jsgraph()).to_node_ptr();
        self.reduce_object_get_prototype(node, object)
    }

    /// https://tc39.es/ecma262/#sec-object.is
    pub unsafe fn reduce_object_is(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        let lhs = JSCallOrConstructNode::argument_or_undefined(&n, 0, self.jsgraph()).to_node_ptr();
        let rhs = JSCallOrConstructNode::argument_or_undefined(&n, 1, self.jsgraph()).to_node_ptr();
        let value = self.graph().new_node_with_2_nodes(self.simplified().same_value(), lhs, rhs);
        self.replace_with_value(node, value, Ptr::null(), Ptr::null());
        AdvancedReducer::replace(value)
    }

    /// ES6 section B.2.2.1.1 get Object.prototype.__proto__
    pub unsafe fn reduce_object_prototype_get_proto(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        self.reduce_object_get_prototype(node, n.receiver().to_node_ptr())
    }

    /// https://tc39.es/ecma262/#sec-object.prototype.hasownproperty
    pub unsafe fn reduce_object_prototype_has_own_property(&self, node: Ptr<Node>) -> Reduction {
        let call_node = JSCallNode::new(node);
        let mut receiver = call_node.receiver().to_node_ptr();
        let name = JSCallOrConstructNode::argument_or_undefined(&call_node, 0, self.jsgraph()).to_node_ptr();
        let mut effect = call_node.base.base.effect();
        let control = call_node.base.base.control();
        // We can optimize a call to Object.prototype.hasOwnProperty if it's being
        // used inside a fast-mode for..in, so for code like this:
        //
        //   for (name in receiver) {
        //     if (receiver.hasOwnProperty(name)) {
        //        ...
        //     }
        //   }
        //
        // If the for..in is in fast-mode, we know that the {receiver} has {name}
        // as own property, otherwise the enumeration wouldn't include it. The graph
        // constructed by the BytecodeGraphBuilder in this case looks like this:

        // receiver
        //  ^    ^
        //  |    |
        //  |    +-+
        //  |      |
        //  |   JSToObject
        //  |      ^
        //  |      |
        //  |   JSForInNext
        //  |      ^
        //  +----+ |
        //       | |
        //  js_call[hasOwnProperty]

        // We can constant-fold the {node} to True in this case, and insert
        // a (potentially redundant) map check to guard the fact that the
        // {receiver} map didn't change since the dominating JSForInNext. This
        // map check is only necessary when TurboFan cannot prove that there
        // is no observable side effect between the {JSForInNext} and the
        // {js_call} to Object.prototype.hasOwnProperty.
        //
        // Looking through {JSToObject(receiver)} is only valid when {receiver} is a
        // JSReceiver; for primitives, {JSToObject} allocates a distinct wrapper.
        if matches!(name.opcode(), IrOpcodeValue::JSForInNext) {
            let n = JSForInNextNode::new(name);
            if !matches!(n.parameters().mode(), ForInMode::Generic) {
                let mut object = n.receiver().to_node_ptr();
                let cache_type = n.cache_type().to_node_ptr();
                let mut check_receiver = false;
                if matches!(object.opcode(), IrOpcodeValue::JSToObject)
                    && NodeProperties::get_value_input(object, 0) == receiver
                {
                    if !NodeProperties::can_be_primitive(self.broker(), receiver, effect) {
                        object = receiver;
                    } else if matches!(to_object_mode_of(object.op()), ToObjectMode::ForInOrWith) {
                        object = receiver;
                        check_receiver = true;
                    }
                }
                if object == receiver {
                    if check_receiver {
                        receiver = effect.assign(self.graph().new_node_effect_node_control(
                            self.simplified().check_receiver(),
                            receiver,
                            effect,
                            control,
                        ));
                    }
                    // No need to repeat the map check if we can prove that there's no
                    // observable side effect between {effect} and {name].
                    if !NodeProperties::no_observable_side_effect_between(effect.to_node_ptr(), name) {
                        let receiver_map = effect.assign(self.graph().new_node_effect_node_control(
                            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_map(
                                WriteBarrierKind::MapWriteBarrier,
                                SharedFlag::new(false),
                            ))),
                            receiver,
                            effect,
                            control,
                        ));
                        let check = self.graph().new_node_with_2_nodes(
                            self.simplified().reference_equal(),
                            receiver_map,
                            cache_type,
                        );
                        effect.assign(self.graph().new_node_effect_node_control(
                            self.simplified().check_if(DeoptimizeReason::WrongMap, Ptr::to(&mut FeedbackSource::new())),
                            check,
                            effect,
                            control,
                        ));
                    }
                    let value = self.jsgraph().true_constant().to_node_ptr();
                    self.replace_with_value(node, value, effect.to_node_ptr(), control.to_node_ptr());
                    return AdvancedReducer::replace(value);
                }
                // We can also optimize for this case below:

                // receiver(is a heap constant with fast map)
                //  ^
                //  |    object(all keys are enumerable)
                //  |      ^
                //  |      |
                //  |   JSForInNext
                //  |      ^
                //  +----+ |
                //       | |
                //  js_call[hasOwnProperty]

                // We can replace the {js_call} with several internalized string
                // comparisons.

                if matches!(receiver.opcode(), IrOpcodeValue::HeapConstant) {
                    rt::object!(inference = MapInference::construct(self.broker(), receiver, effect));
                    if !inference.have_maps() {
                        return inference.no_change();
                    }
                    let receiver_maps = inference.get_maps();
                    if receiver_maps.size() == 1 {
                        let receiver_map = receiver_maps.begin().deref();
                        let instance_type = receiver_map.instance_type();
                        let nof = receiver_map.number_of_own_descriptors();
                        // We set a heuristic value to limit the compare instructions number.
                        if nof > 4
                            || instance_type <= instance_types::LAST_SPECIAL_RECEIVER_TYPE
                            || receiver_map.is_dictionary_map()
                        {
                            return inference.no_change();
                        }
                        // Replace builtin call with several internalized string comparisons.
                        let p = call_node.parameters();
                        inference.rely_on_maps_prefer_stability(
                            self.dependencies(),
                            self.jsgraph(),
                            effect.p(),
                            control,
                            p.feedback(),
                        );
                        rt::object!(
                            gasm = JSGraphAssembler::construct(
                                self.broker(),
                                self.jsgraph(),
                                self.jsgraph().zone(),
                                BranchSemantics::JS,
                                Ptr::to(
                                    &mut rt::scoped(optional::<
                                        function<*const __policy_storage, *mut Node>,
                                        OptionalMoveBaseFnFunction_21,
                                    >::from_nullopt_t(NULLOPT))
                                    .0
                                ),
                                false
                            )
                        );
                        gasm.initialize_effect_control(effect.to_node_ptr(), control.to_node_ptr());
                        rt::local!(GraphAssemblerLabel<1>, mut done = gasm.make_label_with_rep(MachineRepresentation::Tagged));
                        let descriptor_array = receiver_map.instance_descriptors(self.broker());
                        let range = InternalIndexRange::new(nof as usize);
                        let begin = range.begin();
                        let end = range.end();
                        while begin.ne(end) {
                            let key_index = begin.deref();
                            let receiver_key = descriptor_array.get_property_key(self.broker(), key_index);
                            let lhs =
                                self.jsgraph().heap_constant_no_hole(Handle_2::from_handle(receiver_key.object()));
                            gasm.goto_if::<TNode<Boolean>>(
                                gasm.reference_equal(TNode::unchecked_cast(lhs), TNode::unchecked_cast(name))
                                    .to_node_ptr(),
                                done.p(),
                                gasm.true_constant(),
                            );
                            begin.inc();
                        }
                        gasm.goto::<TNode<Boolean>>(done.p(), gasm.false_constant());
                        gasm.bind::<1>(done.p());
                        let value = done.phi_at(0);
                        self.replace_with_value(node, value, gasm.effect().to_node_ptr(), gasm.control().to_node_ptr());
                        return AdvancedReducer::replace(value);
                    }
                    return inference.no_change();
                }
            }
        }
        Reducer::no_change()
    }

    /// https://tc39.es/ecma262/#sec-object.prototype.isprototypeof
    pub unsafe fn reduce_object_prototype_is_prototype_of(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        let receiver = n.receiver().to_node_ptr();
        let value = JSCallOrConstructNode::argument_or_undefined(&n, 0, self.jsgraph()).to_node_ptr();
        let effect = n.base.base.effect();
        // Ensure that the {receiver} is known to be a JSReceiver (so that
        // the ToObject step of Object.prototype.isPrototypeOf is a no-op).
        rt::object!(inference = MapInference::construct(self.broker(), receiver, effect));
        if !inference.have_maps() || !inference.all_of_instance_types_are_js_receiver() {
            return Reducer::no_change();
        }
        // We don't check whether {value} is a proper JSReceiver here explicitly,
        // and don't explicitly rule out Primitive {value}s, since all of them
        // have null as their prototype, so the prototype chain walk inside the
        // JSHasInPrototypeChain operator immediately aborts and yields false.
        NodeProperties::replace_value_input(node, value, JSCallNode::target_index());
        let mut i = node.op().value_input_count();
        while i > 2 {
            node.remove_input(2);
            i -= 1;
        }
        NodeProperties::change_op(node, self.javascript().has_in_prototype_chain());
        Reducer::changed(node)
    }

    /// ES6 section 26.1.1 Reflect.apply ( target, thisArgument, argumentsList )
    pub unsafe fn reduce_reflect_apply(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        let p = n.parameters();
        let mut arity = p.arity_without_implicit_args();
        // Massage value inputs appropriately.
        node.remove_input(JSCallNode::receiver_index());
        node.remove_input(JSCallNode::target_index());
        while arity < 3 {
            node.insert_input(self.graph().zone(), arity, self.jsgraph().undefined_constant().to_node_ptr());
            arity += 1;
        }
        while {
            let v = arity;
            arity = v.wrapping_sub(1);
            v
        } > 3
        {
            node.remove_input(arity);
        }
        NodeProperties::change_op(
            node,
            self.javascript().call_with_array_like(
                p.frequency(),
                p.feedback(),
                p.speculation_mode(),
                CallFeedbackRelation::Unrelated,
            ),
        );
        Reducer::changed(node).followed_by(self.reduce_js_call_with_array_like(node))
    }

    /// ES6 section 26.1.2 Reflect.construct ( target, argumentsList [, newTarget] )
    pub unsafe fn reduce_reflect_construct(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        let p = n.parameters();
        let mut arity = p.arity_without_implicit_args();
        // Massage value inputs appropriately.
        let arg_target = JSCallOrConstructNode::argument_or_undefined(&n, 0, self.jsgraph());
        let arg_argument_list = JSCallOrConstructNode::argument_or_undefined(&n, 1, self.jsgraph());
        let arg_new_target = JSCallOrConstructNode::argument_or(&n, 2, arg_target);
        node.remove_input(JSCallNode::receiver_index());
        node.remove_input(JSCallNode::target_index());
        // TODO(jgruber): This pattern essentially ensures that we have the correct
        // number of inputs for a given argument count. Wrap it in a helper function.
        while arity < 3 {
            node.insert_input(self.graph().zone(), arity, self.jsgraph().undefined_constant().to_node_ptr());
            arity += 1;
        }
        while {
            let v = arity;
            arity = v.wrapping_sub(1);
            v
        } > 3
        {
            node.remove_input(arity);
        }
        node.replace_input(JSConstructNode::target_index(), arg_target.to_node_ptr());
        node.replace_input(JSConstructNode::new_target_index(), arg_new_target.to_node_ptr());
        node.replace_input(JSCallOrConstructNode::argument_index(0), arg_argument_list.to_node_ptr());
        NodeProperties::change_op(node, self.javascript().construct_with_array_like(p.frequency(), p.feedback()));
        Reducer::changed(node).followed_by(self.reduce_js_construct_with_array_like(node))
    }

    /// ES6 section 26.1.7 Reflect.getPrototypeOf ( target )
    pub unsafe fn reduce_reflect_get_prototype_of(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        let target = JSCallOrConstructNode::argument_or_undefined(&n, 0, self.jsgraph()).to_node_ptr();
        self.reduce_object_get_prototype(node, target)
    }

    /// ES6 section https://tc39.es/ecma262/#sec-object.create Object.create(proto,
    /// properties)
    pub unsafe fn reduce_object_create(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        let properties = JSCallOrConstructNode::argument_or_undefined(&n, 1, self.jsgraph()).to_node_ptr();
        if properties != self.jsgraph().undefined_constant().to_node_ptr() {
            return Reducer::no_change();
        }
        let context = n.base.base.context().to_node_ptr();
        let frame_state = n.base.base.frame_state();
        let effect = n.base.base.effect();
        let control = n.base.base.control();
        let prototype = JSCallOrConstructNode::argument_or_undefined(&n, 0, self.jsgraph()).to_node_ptr();
        node.replace_input(0, prototype);
        node.replace_input(1, context);
        node.replace_input(2, frame_state.to_node_ptr());
        node.replace_input(3, effect.to_node_ptr());
        node.replace_input(4, control.to_node_ptr());
        node.trim_input_count(5);
        NodeProperties::change_op(node, self.javascript().create_object());
        Reducer::changed(node)
    }

    /// https://tc39.es/ecma262/#sec-reflect.get
    pub unsafe fn reduce_reflect_get(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        let p = n.parameters();
        let arity = p.arity_without_implicit_args();
        if arity != 2 && arity != 3 {
            return Reducer::no_change();
        }
        let target = JSCallOrConstructNode::argument(&n, 0).to_node_ptr();
        let key = JSCallOrConstructNode::argument(&n, 1).to_node_ptr();
        let mut receiver: Ptr<Node> = Ptr::null();
        if arity == 3 {
            receiver = JSCallOrConstructNode::argument(&n, 2).to_node_ptr();
        }
        let context = n.base.base.context().to_node_ptr();
        let frame_state = n.base.base.frame_state();
        let effect = n.base.base.effect();
        let control = n.base.base.control();
        // Check whether {target} is a JSReceiver.
        let check = self.graph().new_node_with_node(self.simplified().object_is_receiver(), target);
        let branch = self.graph().new_node_control_node(
            self.common().branch(BranchHint::True, BranchSemantics::Unspecified),
            check,
            control,
        );
        // Throw an appropriate type_error if the {target} is not a JSReceiver.
        let mut if_false = self.graph().new_node_with_node(self.common().if_false(), branch);
        let mut efalse = effect.to_node_ptr();
        efalse = self.graph().new_node_node_node_frame_state_2(
            self.javascript().call_runtime_with_arity(
                FunctionId::ThrowTypeError,
                2,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            ),
            self.jsgraph().constant_no_hole(MessageTemplate::CalledOnNonObject as i32 as f64),
            self.jsgraph().heap_constant_no_hole(Handle_2::from_handle(self.factory().reflect_get_string())),
            context,
            frame_state,
            efalse,
            if_false,
        );
        if_false = efalse;
        // Otherwise just use the existing GetPropertyStub or GetPropertyWithReceiver.
        let mut if_true = self.graph().new_node_with_node(self.common().if_true(), branch);
        let mut etrue = effect.to_node_ptr();
        let vtrue: Ptr<Node> = if arity == 3 {
            let callable = Builtins::CallableFor(self.isolate(), builtin::GetPropertyWithReceiver);
            let call_descriptor = Linkage::get_stub_call_descriptor(
                self.graph().zone(),
                Ptr::to(&mut callable.descriptor()),
                callable.descriptor().get_stack_parameter_count(),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NeedsFrameState),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                StubCallMode::CallCodeObject,
            );
            let stub_code = self.jsgraph().heap_constant_no_hole(Handle_2::from_handle(callable.code()));
            let on_non_existent = self.jsgraph().smi_constant(1); // ReturnUndefined
            if_true = self.graph().new_node_node_node_node_7(
                self.common().call(call_descriptor),
                stub_code,
                target,
                key,
                receiver,
                on_non_existent,
                context,
                frame_state,
                etrue,
                if_true,
            );
            etrue = if_true;
            etrue
        } else {
            let callable = Builtins::CallableFor(self.isolate(), builtin::GetProperty);
            let call_descriptor = Linkage::get_stub_call_descriptor(
                self.graph().zone(),
                Ptr::to(&mut callable.descriptor()),
                callable.descriptor().get_stack_parameter_count(),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NeedsFrameState),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                StubCallMode::CallCodeObject,
            );
            let stub_code = self.jsgraph().heap_constant_no_hole(Handle_2::from_handle(callable.code()));
            if_true = self.graph().new_node_node_node_node_3(
                self.common().call(call_descriptor),
                stub_code,
                target,
                key,
                context,
                frame_state,
                etrue,
                if_true,
            );
            etrue = if_true;
            etrue
        };
        // Rewire potential exception edges.
        let mut on_exception: Ptr<Node> = Ptr::null();
        if NodeProperties::is_exceptional_call(node, on_exception.p()) {
            // Create appropriate {if_exception} and {if_success} nodes.
            let extrue = self.graph().new_node_with_2_nodes(self.common().if_exception(), etrue, if_true);
            if_true = self.graph().new_node_with_node(self.common().if_success(), if_true);
            let exfalse = self.graph().new_node_with_2_nodes(self.common().if_exception(), efalse, if_false);
            if_false = self.graph().new_node_with_node(self.common().if_success(), if_false);
            // Join the exception edges.
            let merge = self.graph().new_node_with_2_nodes(self.common().merge(2), extrue, exfalse);
            let ephi = self.graph().new_node_with_3_nodes(self.common().effect_phi(2), extrue, exfalse, merge);
            let phi = self.graph().new_node_with_3_nodes(
                self.common().phi(MachineRepresentation::Tagged, 2),
                extrue,
                exfalse,
                merge,
            );
            self.replace_with_value(on_exception, phi, ephi, merge);
        }
        // Connect the throwing path to end.
        if_false = self.graph().new_node_with_2_nodes(self.common().throw(), efalse, if_false);
        self.merge_control_to_end(self.graph(), self.common(), if_false);
        // Continue on the regular path.
        self.replace_with_value(node, vtrue, etrue, if_true);
        Reducer::changed(vtrue)
    }

    /// https://tc39.es/ecma262/#sec-reflect.has
    pub unsafe fn reduce_reflect_has(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        let target = JSCallOrConstructNode::argument_or_undefined(&n, 0, self.jsgraph()).to_node_ptr();
        let key = JSCallOrConstructNode::argument_or_undefined(&n, 1, self.jsgraph()).to_node_ptr();
        let context = n.base.base.context().to_node_ptr();
        let effect = n.base.base.effect();
        let control = n.base.base.control();
        let frame_state = n.base.base.frame_state();
        // Check whether {target} is a JSReceiver.
        let check = self.graph().new_node_with_node(self.simplified().object_is_receiver(), target);
        let branch = self.graph().new_node_control_node(
            self.common().branch(BranchHint::True, BranchSemantics::Unspecified),
            check,
            control,
        );
        // Throw an appropriate type_error if the {target} is not a JSReceiver.
        let mut if_false = self.graph().new_node_with_node(self.common().if_false(), branch);
        let mut efalse = effect.to_node_ptr();
        efalse = self.graph().new_node_node_node_frame_state_2(
            self.javascript().call_runtime_with_arity(
                FunctionId::ThrowTypeError,
                2,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            ),
            self.jsgraph().constant_no_hole(MessageTemplate::CalledOnNonObject as i32 as f64),
            self.jsgraph().heap_constant_no_hole(Handle_2::from_handle(self.factory().reflect_has_string())),
            context,
            frame_state,
            efalse,
            if_false,
        );
        if_false = efalse;
        // Otherwise just use the existing {JSHasProperty} logic.
        let mut if_true = self.graph().new_node_with_node(self.common().if_true(), branch);
        let mut etrue = effect.to_node_ptr();
        // TODO(magardn): collect feedback so this can be optimized
        if_true = self.graph().new_node_node_t_node_node(
            self.javascript().has_property(Ptr::to(&mut FeedbackSource::new())),
            target,
            key,
            self.jsgraph().undefined_constant(),
            context,
            frame_state,
            etrue,
            if_true,
        );
        etrue = if_true;
        let vtrue = etrue;
        // Rewire potential exception edges.
        let mut on_exception: Ptr<Node> = Ptr::null();
        if NodeProperties::is_exceptional_call(node, on_exception.p()) {
            // Create appropriate {if_exception} and {if_success} nodes.
            let extrue = self.graph().new_node_with_2_nodes(self.common().if_exception(), etrue, if_true);
            if_true = self.graph().new_node_with_node(self.common().if_success(), if_true);
            let exfalse = self.graph().new_node_with_2_nodes(self.common().if_exception(), efalse, if_false);
            if_false = self.graph().new_node_with_node(self.common().if_success(), if_false);
            // Join the exception edges.
            let merge = self.graph().new_node_with_2_nodes(self.common().merge(2), extrue, exfalse);
            let ephi = self.graph().new_node_with_3_nodes(self.common().effect_phi(2), extrue, exfalse, merge);
            let phi = self.graph().new_node_with_3_nodes(
                self.common().phi(MachineRepresentation::Tagged, 2),
                extrue,
                exfalse,
                merge,
            );
            self.replace_with_value(on_exception, phi, ephi, merge);
        }
        // Connect the throwing path to end.
        if_false = self.graph().new_node_with_2_nodes(self.common().throw(), efalse, if_false);
        self.merge_control_to_end(self.graph(), self.common(), if_false);
        // Continue on the regular path.
        self.replace_with_value(node, vtrue, etrue, if_true);
        Reducer::changed(vtrue)
    }
}

pub unsafe fn can_inline_array_iterating_builtin(
    broker: Ptr<JSHeapBroker>,
    receiver_maps: Ptr<ZoneCompactSet<MapRef>>,
    kind_return: Ptr<ElementsKind>,
) -> bool {
    rt::dcheck!(0 != receiver_maps.size());
    *kind_return.m() = receiver_maps.index(0).elements_kind();
    let begin = receiver_maps.begin();
    let end = receiver_maps.end();
    while begin.ne(end) {
        let map = begin.deref();
        if !map.supports_fast_array_iteration(broker)
            || !union_elements_kind_upto_size(kind_return, map.elements_kind())
        {
            return false;
        }
        begin.inc();
    }
    true
}

pub unsafe fn can_inline_array_resizing_builtin(
    broker: Ptr<JSHeapBroker>,
    receiver_maps: Ptr<ZoneCompactSet<MapRef>>,
    kinds: Ptr<vector<ElementsKind, allocator<ElementsKind>>>,
    builtin_is_push: bool,
) -> bool {
    rt::dcheck!(0 != receiver_maps.size());
    let begin = receiver_maps.begin();
    let end = receiver_maps.end();
    while begin.ne(end) {
        let map = begin.deref();
        if !map.supports_fast_array_resize(broker) {
            return false;
        }
        // TODO(turbofan): We should also handle fast holey double elements once
        // we got the hole NaN mess sorted out in TurboFan/V8.
        if matches!(map.elements_kind(), ElementsKind::HOLEY_DOUBLE_ELEMENTS) && !builtin_is_push {
            return false;
        }
        let current_kind = map.elements_kind();
        let mut kind_ptr = kinds.data_mut();
        let mut i: usize = 0;
        while i < kinds.size() {
            if union_elements_kind_upto_packedness(kind_ptr, current_kind) {
                break;
            }
            i += 1;
            kind_ptr = kind_ptr.add(1);
        }
        if i == kinds.size() {
            kinds.push_back_copy(current_kind);
        }
        begin.inc();
    }
    true
}

/// Wraps common setup code for iterating array builtins.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratingArrayBuiltinHelper {
    pub can_reduce: bool,
    pub has_stability_dependency: bool,
    pub all_elements_kinds_equal: bool,
    pub receiver: Ptr<Node>,
    pub effect: Effect,
    pub control: Control,
    pub inference: MapInference,
    pub elements_kind: ElementsKind,
}

impl IteratingArrayBuiltinHelper {
    #[inline]
    pub unsafe fn destroy(&self) { self.inference.destroy(); }

    #[inline]
    pub unsafe fn construct(
        &self,
        node: Ptr<Node>,
        broker: Ptr<JSHeapBroker>,
        jsgraph: Ptr<JSGraph>,
        dependencies: Ptr<CompilationDependencies>,
    ) {
        self.m().can_reduce = false;
        self.m().has_stability_dependency = false;
        self.m().all_elements_kinds_equal = false;
        self.m().receiver = NodeProperties::get_value_input(node, 1);
        self.m().effect = Effect::new(NodeProperties::get_effect_input(node, 0));
        self.m().control = Control::new(NodeProperties::get_control_input(node, 0));
        self.inference.construct(broker, self.receiver, self.effect);
        if !V8_FLAGS.turbo_inline_array_builtins.to_value() {
            return;
        }
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSCall));
        let p = call_parameters_of(node.op());
        if !matches!(p.speculation_mode(), SpeculationMode::AllowSpeculation) {
            return;
        }
        // Try to determine the {receiver} map.
        if !self.inference.have_maps() {
            return;
        }
        let receiver_maps = self.inference.get_maps();
        if !can_inline_array_iterating_builtin(broker, receiver_maps, self.elements_kind.p()) {
            return;
        }
        self.m().all_elements_kinds_equal =
            all_of_3::<_, _, _, MapRef>(receiver_maps.begin(), receiver_maps.end(), move |map: MapRef| {
                map.elements_kind() == self.elements_kind
            });
        // TODO(jgruber): May only be needed for holey elements kinds.
        if !dependencies.depend_on_no_elements_protector() {
            return;
        }
        self.m().has_stability_dependency = self.inference.rely_on_maps_prefer_stability(
            dependencies,
            jsgraph,
            self.effect.p(),
            self.control,
            p.feedback(),
        );
        self.m().can_reduce = true;
    }

    #[inline]
    pub unsafe fn can_reduce(&self) -> bool { self.can_reduce }

    #[inline]
    pub unsafe fn has_stability_dependency(&self) -> bool { self.has_stability_dependency }

    #[inline]
    pub unsafe fn effect(&self) -> Effect { self.effect }

    #[inline]
    pub unsafe fn control(&self) -> Control { self.control }

    #[inline]
    pub unsafe fn inference(&self) -> Ptr<MapInference> { self.inference.p() }

    #[inline]
    pub unsafe fn elements_kind(&self) -> ElementsKind { self.elements_kind }

    /// False when elements_kind() is a union over differing receiver kinds.
    #[inline]
    pub unsafe fn all_elements_kinds_equal(&self) -> bool { self.all_elements_kinds_equal }
}

impl rt::Destroy for IteratingArrayBuiltinHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut IteratingArrayBuiltinHelper) { IteratingArrayBuiltinHelper::destroy(&*this) }
}

impl JSCallReducer {
    pub unsafe fn reduce_array_for_each(&self, node: Ptr<Node>, shared: SharedFunctionInfoRef) -> Reduction {
        rt::object!(
            h = IteratingArrayBuiltinHelper::construct(node, self.broker(), self.jsgraph(), self.dependencies())
        );
        if !h.can_reduce() {
            return h.inference().no_change();
        }
        rt::object!(a = IteratingArrayBuiltinReducerAssembler::construct(self.p(), node));
        a.initialize_effect_control(h.effect().to_node_ptr(), h.control().to_node_ptr());
        let subgraph =
            a.reduce_array_prototype_for_each(h.inference(), h.has_stability_dependency(), h.elements_kind(), shared);
        self.replace_with_subgraph(a.cast(), subgraph.to_node_ptr())
    }

    pub unsafe fn reduce_array_sort(&self, node: Ptr<Node>, shared: SharedFunctionInfoRef) -> Reduction {
        // Suppress for correctness fuzzing (different behavior vs. builtin).
        if V8_FLAGS.correctness_fuzzer_suppressions.to_value() {
            return Reducer::no_change();
        }
        let n = JSCallNode::new(node);
        if n.argument_count() < 1 {
            return Reducer::no_change();
        }
        // Only reduce when comparefn is statically known to be callable.
        let m = HeapObjectMatcher::new(JSCallOrConstructNode::argument(&n, 0).to_node_ptr());
        let comparefn_is_callable = (m.has_resolved_value() && m.ref_(self.broker()).map(self.broker()).is_callable())
            || m.is_js_create_closure()
            || m.is_check_closure();
        if !comparefn_is_callable {
            return Reducer::no_change();
        }
        rt::object!(
            h = IteratingArrayBuiltinHelper::construct(node, self.broker(), self.jsgraph(), self.dependencies())
        );
        if !h.can_reduce() {
            return h.inference().no_change();
        }
        // The union kind is only an upper bound on each receiver's own kind. Loads
        // through it widen and are sound; stores narrow and are not. Unlike the
        // iterating builtins, sort writes its snapshot back into the receiver.
        if !h.all_elements_kinds_equal() {
            return h.inference().no_change();
        }
        // Only non-holey, non-double PACKED kinds are supported.  Holey arrays need
        // hole handling; double arrays need a FixedDoubleArray temp copy.
        if is_holey_elements_kind(h.elements_kind()) {
            return h.inference().no_change();
        }
        if is_double_elements_kind(h.elements_kind()) {
            return h.inference().no_change();
        }
        rt::object!(a = IteratingArrayBuiltinReducerAssembler::construct(self.p(), node));
        a.initialize_effect_control(h.effect().to_node_ptr(), h.control().to_node_ptr());
        let subgraph =
            a.reduce_array_prototype_sort(h.inference(), h.has_stability_dependency(), h.elements_kind(), shared);
        self.replace_with_subgraph(a.cast(), subgraph.to_node_ptr())
    }

    pub unsafe fn reduce_array_reduce(&self, node: Ptr<Node>, shared: SharedFunctionInfoRef) -> Reduction {
        rt::object!(
            h = IteratingArrayBuiltinHelper::construct(node, self.broker(), self.jsgraph(), self.dependencies())
        );
        if !h.can_reduce() {
            return h.inference().no_change();
        }
        rt::object!(a = IteratingArrayBuiltinReducerAssembler::construct(self.p(), node));
        a.initialize_effect_control(h.effect().to_node_ptr(), h.control().to_node_ptr());
        let subgraph = a.reduce_array_prototype_reduce(
            h.inference(),
            h.has_stability_dependency(),
            h.elements_kind(),
            ArrayReduceDirection::Left,
            shared,
        );
        self.replace_with_subgraph(a.cast(), subgraph.to_node_ptr())
    }

    pub unsafe fn reduce_array_reduce_right(&self, node: Ptr<Node>, shared: SharedFunctionInfoRef) -> Reduction {
        rt::object!(
            h = IteratingArrayBuiltinHelper::construct(node, self.broker(), self.jsgraph(), self.dependencies())
        );
        if !h.can_reduce() {
            return h.inference().no_change();
        }
        rt::object!(a = IteratingArrayBuiltinReducerAssembler::construct(self.p(), node));
        a.initialize_effect_control(h.effect().to_node_ptr(), h.control().to_node_ptr());
        let subgraph = a.reduce_array_prototype_reduce(
            h.inference(),
            h.has_stability_dependency(),
            h.elements_kind(),
            ArrayReduceDirection::Right,
            shared,
        );
        self.replace_with_subgraph(a.cast(), subgraph.to_node_ptr())
    }

    pub unsafe fn reduce_array_map(&self, node: Ptr<Node>, shared: SharedFunctionInfoRef) -> Reduction {
        rt::object!(
            h = IteratingArrayBuiltinHelper::construct(node, self.broker(), self.jsgraph(), self.dependencies())
        );
        if !h.can_reduce() {
            return h.inference().no_change();
        }
        // Calls create_array and thus requires this additional protector dependency.
        if !self.dependencies().depend_on_array_species_protector() {
            return h.inference().no_change();
        }
        let array_ctor = self
            .native_context()
            .get_initial_js_array_map(self.broker(), h.elements_kind())
            .get_constructor(self.broker());
        if !array_ctor.has_value() {
            return h.inference().no_change();
        }
        rt::object!(a = IteratingArrayBuiltinReducerAssembler::construct(self.p(), node));
        a.initialize_effect_control(h.effect().to_node_ptr(), h.control().to_node_ptr());
        let subgraph = TNode::<Object>::from_t_node_js_array(a.reduce_array_prototype_map(
            h.inference(),
            h.has_stability_dependency(),
            h.elements_kind(),
            shared,
            self.native_context(),
            array_ctor.value_object_ref(),
        ));
        self.replace_with_subgraph(a.cast(), subgraph.to_node_ptr())
    }

    pub unsafe fn reduce_array_filter(&self, node: Ptr<Node>, shared: SharedFunctionInfoRef) -> Reduction {
        rt::object!(
            h = IteratingArrayBuiltinHelper::construct(node, self.broker(), self.jsgraph(), self.dependencies())
        );
        if !h.can_reduce() {
            return h.inference().no_change();
        }
        // Calls create_array and thus requires this additional protector dependency.
        if !self.dependencies().depend_on_array_species_protector() {
            return h.inference().no_change();
        }
        rt::object!(a = IteratingArrayBuiltinReducerAssembler::construct(self.p(), node));
        a.initialize_effect_control(h.effect().to_node_ptr(), h.control().to_node_ptr());
        let subgraph = TNode::<Object>::from_t_node_js_array(a.reduce_array_prototype_filter(
            h.inference(),
            h.has_stability_dependency(),
            h.elements_kind(),
            shared,
            self.native_context(),
        ));
        self.replace_with_subgraph(a.cast(), subgraph.to_node_ptr())
    }

    pub unsafe fn reduce_array_find(&self, node: Ptr<Node>, shared: SharedFunctionInfoRef) -> Reduction {
        rt::object!(
            h = IteratingArrayBuiltinHelper::construct(node, self.broker(), self.jsgraph(), self.dependencies())
        );
        if !h.can_reduce() {
            return h.inference().no_change();
        }
        rt::object!(a = IteratingArrayBuiltinReducerAssembler::construct(self.p(), node));
        a.initialize_effect_control(h.effect().to_node_ptr(), h.control().to_node_ptr());
        let subgraph = a.reduce_array_prototype_find(
            h.inference(),
            h.has_stability_dependency(),
            h.elements_kind(),
            shared,
            self.native_context(),
            ArrayFindVariant::Find,
        );
        self.replace_with_subgraph(a.cast(), subgraph.to_node_ptr())
    }

    pub unsafe fn reduce_array_find_index(&self, node: Ptr<Node>, shared: SharedFunctionInfoRef) -> Reduction {
        rt::object!(
            h = IteratingArrayBuiltinHelper::construct(node, self.broker(), self.jsgraph(), self.dependencies())
        );
        if !h.can_reduce() {
            return h.inference().no_change();
        }
        rt::object!(a = IteratingArrayBuiltinReducerAssembler::construct(self.p(), node));
        a.initialize_effect_control(h.effect().to_node_ptr(), h.control().to_node_ptr());
        let subgraph = a.reduce_array_prototype_find(
            h.inference(),
            h.has_stability_dependency(),
            h.elements_kind(),
            shared,
            self.native_context(),
            ArrayFindVariant::FindIndex,
        );
        self.replace_with_subgraph(a.cast(), subgraph.to_node_ptr())
    }

    pub unsafe fn reduce_array_every(&self, node: Ptr<Node>, shared: SharedFunctionInfoRef) -> Reduction {
        rt::object!(
            h = IteratingArrayBuiltinHelper::construct(node, self.broker(), self.jsgraph(), self.dependencies())
        );
        if !h.can_reduce() {
            return h.inference().no_change();
        }
        rt::object!(a = IteratingArrayBuiltinReducerAssembler::construct(self.p(), node));
        a.initialize_effect_control(h.effect().to_node_ptr(), h.control().to_node_ptr());
        let subgraph = TNode::<Object>::from_t_node_boolean(a.reduce_array_prototype_every_some(
            h.inference(),
            h.has_stability_dependency(),
            h.elements_kind(),
            shared,
            self.native_context(),
            ArrayEverySomeVariant::Every,
        ));
        self.replace_with_subgraph(a.cast(), subgraph.to_node_ptr())
    }

    /// ES7 Array.prototype.inludes(searchElement[, fromIndex])
    /// https://tc39.es/ecma262/#sec-array.prototype.includes
    pub unsafe fn reduce_array_includes(&self, node: Ptr<Node>) -> Reduction {
        rt::object!(
            h = IteratingArrayBuiltinHelper::construct(node, self.broker(), self.jsgraph(), self.dependencies())
        );
        if !h.can_reduce() {
            return h.inference().no_change();
        }
        rt::object!(a = IteratingArrayBuiltinReducerAssembler::construct(self.p(), node));
        a.initialize_effect_control(h.effect().to_node_ptr(), h.control().to_node_ptr());
        let subgraph =
            a.reduce_array_prototype_index_of_includes(h.elements_kind(), ArrayIndexOfIncludesVariant::Includes);
        self.replace_with_subgraph(a.cast(), subgraph.to_node_ptr())
    }

    /// ES6 Array.prototype.indexOf(searchElement[, fromIndex])
    /// https://tc39.es/ecma262/#sec-array.prototype.indexof
    pub unsafe fn reduce_array_index_of(&self, node: Ptr<Node>) -> Reduction {
        rt::object!(
            h = IteratingArrayBuiltinHelper::construct(node, self.broker(), self.jsgraph(), self.dependencies())
        );
        if !h.can_reduce() {
            return h.inference().no_change();
        }
        rt::object!(a = IteratingArrayBuiltinReducerAssembler::construct(self.p(), node));
        a.initialize_effect_control(h.effect().to_node_ptr(), h.control().to_node_ptr());
        let subgraph =
            a.reduce_array_prototype_index_of_includes(h.elements_kind(), ArrayIndexOfIncludesVariant::IndexOf);
        self.replace_with_subgraph(a.cast(), subgraph.to_node_ptr())
    }

    pub unsafe fn reduce_array_some(&self, node: Ptr<Node>, shared: SharedFunctionInfoRef) -> Reduction {
        rt::object!(
            h = IteratingArrayBuiltinHelper::construct(node, self.broker(), self.jsgraph(), self.dependencies())
        );
        if !h.can_reduce() {
            return h.inference().no_change();
        }
        rt::object!(a = IteratingArrayBuiltinReducerAssembler::construct(self.p(), node));
        a.initialize_effect_control(h.effect().to_node_ptr(), h.control().to_node_ptr());
        let subgraph = TNode::<Object>::from_t_node_boolean(a.reduce_array_prototype_every_some(
            h.inference(),
            h.has_stability_dependency(),
            h.elements_kind(),
            shared,
            self.native_context(),
            ArrayEverySomeVariant::Some,
        ));
        self.replace_with_subgraph(a.cast(), subgraph.to_node_ptr())
    }

    pub unsafe fn reduce_wasm_method_wrapper(
        &self,
        node: Ptr<Node>,
        function: JSFunctionRef,
        shared: SharedFunctionInfoRef,
    ) -> Reduction {
        if !shared.has_builtin_id() || shared.builtin_id() != builtin::WasmMethodWrapper {
            return Reducer::no_change();
        }
        let n = JSCallNode::new(node);
        let p = n.parameters();
        if p.feedback().is_valid() && !matches!(p.speculation_mode(), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        // Duplicate the receiver into the first argument slot...
        node.insert_input(
            self.graph().zone(),
            JSCallOrConstructNode::first_argument_index(),
            n.receiver().to_node_ptr(),
        );
        NodeProperties::change_op(
            node,
            self.javascript().call(
                JSCallOrConstructNode::arity_for_argc(n.argument_count().wrapping_add(1)) as usize,
                p.frequency(),
                p.feedback(),
                ConvertReceiverMode::Any,
                p.speculation_mode(),
                CallFeedbackRelation::Unrelated,
            ),
        );
        // ...and call the target function directly.
        let context = function.context(self.broker());
        let target = context.get(self.broker(), METHOD_WRAPPER_CONTEXT_SLOT);
        if !target.has_value() {
            // This is unexpected; if you see this happening please tell
            // jkummerow@chromium.org how to reproduce it.
            if self.broker().tracing_enabled() {
                rt::object!(t = StdoutStream::construct());
                rt::object!(string, t_2 = self.broker().trace());
                shl::<_, 2>(
                    shl_2(
                        shl::<_, 2>(
                            shl::<_, 38>(
                                shl::<_, 3>(
                                    shl_context_ref(
                                        shl::<_, 26>(
                                            shl::<_, 9>(shl_string_2(t, t_2), Ptr::new(rt::literal(b"Missing \0"))),
                                            Ptr::new(rt::literal(b"target value for context \0")),
                                        ),
                                        context,
                                    ),
                                    Ptr::new(rt::literal(b" (\0")),
                                ),
                                Ptr::new(rt::literal(b"../../src/compiler/js-call-reducer.cc\0")),
                            ),
                            Ptr::new(rt::literal(b":\0")),
                        ),
                        4491,
                    ),
                    Ptr::new(rt::literal(b")\0")),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
            return Reducer::no_change();
        }
        node.replace_input(
            JSCallNode::target_index(),
            self.jsgraph().constant_no_hole_object_ref(target.value_object_ref(), self.broker()),
        );
        Reducer::changed(node).followed_by(self.reduce_js_call(node))
    }
}

pub unsafe fn can_inline_js_to_wasm_call(wasm_signature: Ptr<CanonicalSig>) -> bool {
    if wasm_signature.return_count() > 1 {
        return false;
    }
    let range = wasm_signature.all();
    for type_ in rt::values(range.begin(), range.end()) {
        if !WASM_I32.eq_canonical_value_type(type_)
            && !WASM_I64.eq_canonical_value_type(type_)
            && !WASM_F32.eq_canonical_value_type(type_)
            && !WASM_F64.eq_canonical_value_type(type_)
            && !WASM_EXTERN_REF.eq_canonical_value_type(type_)
        {
            return false;
        }
    }
    true
}

impl JSCallReducer {
    pub unsafe fn reduce_call_wasm_function(
        &self,
        node: Ptr<Node>,
        shared: SharedFunctionInfoRef,
        function_data: Tagged<WasmExportedFunctionData>,
    ) -> Reduction {
        // DCHECK(flags() & InlineJSToWasmCalls);
        // DCHECK_EQ(function_data, shared.object()->get_trusted_data(isolate()));
        let n = JSCallNode::new(node);
        let p = n.parameters();
        // Avoid deoptimization loops if feedback says we should be conservative.
        if p.feedback().is_valid() && !matches!(p.speculation_mode(), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        if function_data.is_promising() {
            return Reducer::no_change();
        }
        let instance_data = function_data.instance_data();
        let wasm_signature = function_data.internal().sig();
        if !can_inline_js_to_wasm_call(wasm_signature) {
            return Reducer::no_change();
        }
        let native_module = instance_data.native_module();
        let wasm_function_index = function_data.function_index();
        if self.wasm_native_module_for_inlining.is_null() {
            self.m().wasm_native_module_for_inlining = native_module;
        }
        // Keep the instance data (and thus the NativeModule) alive via a GC root.
        self.broker().canonical_persistent_handle::<WasmTrustedInstanceData, _, Handle_2<WasmTrustedInstanceData>>(
            instance_data,
        );
        let internal_function =
            self.broker().canonical_persistent_handle::<WasmInternalFunction, _, Handle_2<WasmInternalFunction>>(
                function_data.internal(),
            );
        // TODO(mliedtke): We should be able to remove module, signature, native
        // module and function index from the SharedFunctionInfoRef. However, for some
        // reason I may dereference the SharedFunctionInfoRef here but not in
        // JSInliningHeuristic later on.
        let op =
            self.javascript().call_wasm(native_module, wasm_function_index, shared, p.feedback(), internal_function);
        let mut actual_arity = n.argument_count() as usize;
        // DCHECK(JSCallNode::kFeedbackVectorIsLastInput);
        rt::dcheck!(
            actual_arity.wrapping_add(JSCallOrConstructNode::EXTRA_INPUT_COUNT as usize).wrapping_sub(1) as i128
                == JSCallOrConstructNode::feedback_vector_index(&n) as i128
        );
        let expected_arity = wasm_signature.parameter_count();
        // Remove additional inputs.
        while actual_arity > expected_arity {
            let removal_index = JSCallOrConstructNode::first_argument_index().wrapping_add(expected_arity as i32);
            rt::dcheck!(removal_index < node.input_count());
            node.remove_input(removal_index);
            actual_arity -= 1;
        }
        // Add missing inputs.
        while actual_arity < expected_arity {
            let insertion_index = JSCallOrConstructNode::argument_index(n.argument_count());
            node.insert_input(self.graph().zone(), insertion_index, self.jsgraph().undefined_constant().to_node_ptr());
            actual_arity += 1;
        }
        NodeProperties::change_op(node, op);
        Reducer::changed(node)
    }

    pub unsafe fn reduce_call_api_function(&self, node: Ptr<Node>, shared: SharedFunctionInfoRef) -> Reduction {
        let n = JSCallNode::new(node);
        let p = n.parameters();
        let argc = p.arity_without_implicit_args();
        let target = n.target().to_node_ptr();
        let global_proxy = self.jsgraph().constant_no_hole_object_ref(
            self.native_context().global_proxy_object(self.broker()).base.base.base.base,
            self.broker(),
        );
        let mut receiver: Ptr<Node> = if matches!(p.convert_mode(), ConvertReceiverMode::NullOrUndefined) {
            global_proxy
        } else {
            n.receiver().to_node_ptr()
        };
        let context = n.base.base.context().to_node_ptr();
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        let frame_state = n.base.base.frame_state();
        if !shared.function_template_info(self.broker()).has_value() {
            if self.broker().tracing_enabled() {
                rt::object!(t = StdoutStream::construct());
                rt::object!(string, t_2 = self.broker().trace());
                shl::<_, 2>(
                    shl_2(
                        shl::<_, 2>(
                            shl::<_, 38>(
                                shl::<_, 3>(
                                    shl_shared_function_info_ref(
                                        shl::<_, 44>(
                                            shl::<_, 9>(shl_string_2(t, t_2), Ptr::new(rt::literal(b"Missing \0"))),
                                            Ptr::new(rt::literal(b"FunctionTemplateInfo for function with SFI \0")),
                                        ),
                                        shared,
                                    ),
                                    Ptr::new(rt::literal(b" (\0")),
                                ),
                                Ptr::new(rt::literal(b"../../src/compiler/js-call-reducer.cc\0")),
                            ),
                            Ptr::new(rt::literal(b":\0")),
                        ),
                        4608,
                    ),
                    Ptr::new(rt::literal(b")\0")),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
            return Reducer::no_change();
        }
        // See if we can optimize this API call to {shared}.
        let function_template_info = shared.function_template_info(self.broker()).value();
        if function_template_info.accept_any_receiver() && function_template_info.is_signature_undefined(self.broker())
        {
            // We might be able to
            // optimize the API call depending on the {function_template_info}.
            // If the API function accepts any kind of {receiver}, we only need to
            // ensure that the {receiver} is actually a JSReceiver at this point,
            // and also pass that as the {holder}. There are two independent bits
            // here:
            //
            //  a. When the "accept any receiver" bit is set, it means we don't
            //     need to perform access checks, even if the {receiver}'s map
            //     has the "needs access check" bit set.
            //  b. When the {function_template_info} has no signature, we don't
            //     need to do the compatible receiver check, since all receivers
            //     are considered compatible at that point, and the {receiver}
            //     will be pass as the {holder}.
            //
            receiver = effect.assign(self.graph().new_node_node_node_effect_2(
                self.simplified().convert_receiver(p.convert_mode()),
                receiver,
                self.jsgraph().constant_no_hole_object_ref(self.native_context().base.base.base, self.broker()),
                global_proxy,
                effect,
                control,
            ));
        } else {
            // Try to infer the {receiver} maps from the graph.
            rt::object!(inference = MapInference::construct(self.broker(), receiver, effect));
            if inference.have_maps() {
                let receiver_maps = inference.get_maps();
                let first_receiver_map = receiver_maps.index(0);
                // See if we can constant-fold the compatible receiver checks.
                let api_holder =
                    function_template_info.lookup_holder_of_expected_type(self.broker(), first_receiver_map);
                if matches!(api_holder.lookup, HolderLookup::HolderNotFound) {
                    return inference.no_change();
                }
                // Check that all {receiver_maps} are actually JSReceiver maps and
                // that the {function_template_info} accepts them without access
                // checks (even if "access check needed" is set for {receiver}).
                //
                // Note that we don't need to know the concrete {receiver} maps here,
                // meaning it's fine if the {receiver_maps} are unreliable, and we also
                // don't need to install any stability dependencies, since the only
                // relevant information regarding the {receiver} is the Map::constructor
                // field on the root map (which is different from the JavaScript exposed
                // "constructor" property) and that field cannot change.
                //
                // So if we know that {receiver} had a certain constructor at some point
                // in the past (i.e. it had a certain map), then this constructor is going
                // to be the same later, since this information cannot change with map
                // transitions.
                //
                // The same is true for the instance type, e.g. we still know that the
                // instance type is JSObject even if that information is unreliable, and
                // the "access check needed" bit, which also cannot change later.
                check!(first_receiver_map.is_js_receiver_map(), c"first_receiver_map.IsJSReceiverMap()");
                check!(
                    !first_receiver_map.is_access_check_needed() || function_template_info.accept_any_receiver(),
                    c"!first_receiver_map.is_access_check_needed() || function_template_info.accept_any_receiver()"
                );
                let mut i: usize = 1;
                while i < receiver_maps.size() {
                    let receiver_map = receiver_maps.index(i);
                    let holder_i = function_template_info.lookup_holder_of_expected_type(self.broker(), receiver_map);
                    if api_holder.lookup != holder_i.lookup {
                        return inference.no_change();
                    }
                    rt::dcheck!(matches!(holder_i.lookup, HolderLookup::HolderFound | HolderLookup::HolderIsReceiver));
                    if matches!(holder_i.lookup, HolderLookup::HolderFound) {
                        // DCHECK(api_holder.holder.has_value() && holder_i.holder.has_value());
                        if !Ptr::to(&mut api_holder.holder.arrow())
                            .arrow()
                            .equals(holder_i.holder.deref().base.base.base)
                        {
                            return inference.no_change();
                        }
                    }
                    check!(receiver_map.is_js_receiver_map(), c"receiver_map.IsJSReceiverMap()");
                    check!(
                        !receiver_map.is_access_check_needed() || function_template_info.accept_any_receiver(),
                        c"!receiver_map.is_access_check_needed() || function_template_info.accept_any_receiver()"
                    );
                    i += 1;
                }
                if !matches!(p.speculation_mode(), SpeculationMode::AllowSpeculation)
                    && !inference.rely_on_maps_via_stability(self.dependencies())
                {
                    // We were not able to make the receiver maps reliable without map
                    // checks but doing map checks would lead to deopt loops, so give up.
                    return inference.no_change();
                }
                // TODO(neis): The maps were used in a way that does not actually require
                // map checks or stability dependencies.
                inference.rely_on_maps_prefer_stability(
                    self.dependencies(),
                    self.jsgraph(),
                    effect.p(),
                    control,
                    p.feedback(),
                );
            } else {
                // We don't have enough information to eliminate the access check
                // and/or the compatible receiver check, so use the generic builtin
                // that does those checks dynamically. This is still significantly
                // faster than the generic call sequence.
                let builtin_name: Builtin = if function_template_info.accept_any_receiver() {
                    builtin::CallFunctionTemplate_CheckCompatibleReceiver
                } else if function_template_info.is_signature_undefined(self.broker()) {
                    builtin::CallFunctionTemplate_CheckAccess
                } else {
                    builtin::CallFunctionTemplate_CheckAccessAndCompatibleReceiver
                };
                // The call_function_template builtin requires the {receiver} to be
                // an actual JSReceiver, so make sure we do the proper conversion
                // first if necessary.
                receiver = effect.assign(self.graph().new_node_node_node_effect_2(
                    self.simplified().convert_receiver(p.convert_mode()),
                    receiver,
                    self.jsgraph().constant_no_hole_object_ref(self.native_context().base.base.base, self.broker()),
                    global_proxy,
                    effect,
                    control,
                ));
                let callable = Builtins::CallableFor(self.isolate(), builtin_name);
                // implicit receiver
                let call_descriptor = Linkage::get_stub_call_descriptor(
                    self.graph().zone(),
                    Ptr::to(&mut callable.descriptor()),
                    argc.wrapping_add(1),
                    <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                        CallDescriptorFlag::NeedsFrameState,
                    ),
                    <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                    StubCallMode::CallCodeObject,
                );
                node.remove_input(JSCallOrConstructNode::feedback_vector_index(&n));
                node.insert_input(
                    self.graph().zone(),
                    0,
                    self.jsgraph().heap_constant_no_hole(Handle_2::from_handle(callable.code())),
                );
                node.replace_input(
                    1,
                    self.jsgraph().constant_no_hole_object_ref(function_template_info.base.base, self.broker()),
                );
                node.insert_input(self.graph().zone(), 2, self.jsgraph().int32_constant(js_parameter_count(argc)));
                node.replace_input(3, receiver); // Update receiver input.
                node.replace_input(6i32.wrapping_add(argc), effect.to_node_ptr()); // Update effect input.
                NodeProperties::change_op(node, self.common().call(call_descriptor));
                return Reducer::changed(node);
            }
        }
        // TODO(turbofan): Consider introducing a JSCallApiCallback operator for
        // this and lower it during JSGenericLowering, and unify this with the
        // JSNativeContextSpecialization::inline_api_call method a bit.
        let maybe_callback_data = function_template_info.callback_data(self.broker());
        // Check if the function has an associated C++ code to execute.
        if !maybe_callback_data.has_value() {
            // TODO(ishell): consider generating "return undefined" for empty function
            // instead of failing.
            if self.broker().tracing_enabled() {
                rt::object!(t = StdoutStream::construct());
                rt::object!(string, t_2 = self.broker().trace());
                shl::<_, 2>(
                    shl_2(
                        shl::<_, 2>(
                            shl::<_, 38>(
                                shl::<_, 3>(
                                    shl_function_template_info_ref(
                                        shl::<_, 38>(
                                            shl::<_, 9>(shl_string_2(t, t_2), Ptr::new(rt::literal(b"Missing \0"))),
                                            Ptr::new(rt::literal(b"call code for function template info \0")),
                                        ),
                                        function_template_info,
                                    ),
                                    Ptr::new(rt::literal(b" (\0")),
                                ),
                                Ptr::new(rt::literal(b"../../src/compiler/js-call-reducer.cc\0")),
                            ),
                            Ptr::new(rt::literal(b":\0")),
                        ),
                        4759,
                    ),
                    Ptr::new(rt::literal(b")\0")),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
            return Reducer::no_change();
        }
        // Handles overloaded functions.
        let c_function = get_fast_api_call_target(self.broker(), function_template_info, argc as usize);
        if c_function.address != 0 {
            rt::object!(
                a = FastApiCallReducerAssembler::construct(
                    self.p(),
                    node,
                    function_template_info,
                    c_function,
                    receiver,
                    shared,
                    target,
                    argc,
                    effect.to_node_ptr()
                )
            );
            let fast_call_subgraph = a.reduce_fast_api_call().to_node_ptr();
            return AdvancedReducer::replace(fast_call_subgraph);
        }
        // Slow call

        let no_profiling = self.broker().dependencies().depend_on_no_profiling_protector();
        let call_api_callback = Builtins::CallableFor(
            self.isolate(),
            if no_profiling { builtin::CallApiCallbackOptimizedNoProfiling } else { builtin::CallApiCallbackOptimized },
        );
        let cid = call_api_callback.descriptor();
        // implicit receiver
        let call_descriptor = Linkage::get_stub_call_descriptor(
            self.graph().zone(),
            cid.p(),
            argc.wrapping_add(1),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NeedsFrameState),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            StubCallMode::CallCodeObject,
        );
        let mut api_function = ApiFunction::new(function_template_info.callback(self.broker()));
        let function_reference =
            ExternalReference::create_api_function(api_function.p(), ExternalReferenceType::DIRECT_API_CALL);
        let continuation_frame_state = create_inlined_api_function_frame_state(
            self.jsgraph(),
            shared,
            target,
            context,
            receiver,
            frame_state.to_node_ptr(),
        );
        node.remove_input(JSCallOrConstructNode::feedback_vector_index(&n));
        node.insert_input(
            self.graph().zone(),
            0,
            self.jsgraph().heap_constant_no_hole(Handle_2::from_handle(call_api_callback.code())),
        );
        node.replace_input(1, self.jsgraph().external_constant(function_reference));
        node.insert_input(self.graph().zone(), 2, self.jsgraph().constant_no_hole(argc as f64));
        node.insert_input(
            self.graph().zone(),
            3,
            self.jsgraph().heap_constant_no_hole(Handle_2::from_handle(function_template_info.object())),
        );
        node.replace_input(4, receiver); // Update receiver input.
        // 6 + argc is context input.
        node.replace_input(5i32.wrapping_add(argc).wrapping_add(1), continuation_frame_state);
        node.replace_input(5i32.wrapping_add(argc).wrapping_add(2), effect.to_node_ptr());
        NodeProperties::change_op(node, self.common().call(call_descriptor));
        Reducer::changed(node)
    }
}

/// Check whether elements aren't mutated; we play it extremely safe here by
/// explicitly checking that {node} is only used by {load_field} or
/// {load_element}.
pub unsafe fn is_safe_arguments_elements(node: Ptr<Node>) -> bool {
    let range = node.use_edges();
    let begin = range.begin();
    let end = range.end();
    while begin.ne(end) {
        'next: {
            let edge = begin.deref();
            if !NodeProperties::is_value_edge(edge) {
                break 'next;
            }
            if !matches!(edge.from().opcode(), IrOpcodeValue::LoadField)
                && !matches!(edge.from().opcode(), IrOpcodeValue::LoadElement)
            {
                return false;
            }
        }
        begin.inc();
    }
    true
}

pub unsafe fn is_call_or_construct_with_spread(node: Ptr<Node>) -> bool {
    matches!(node.opcode(), IrOpcodeValue::JSCallWithSpread)
        || matches!(node.opcode(), IrOpcodeValue::JSConstructWithSpread)
}

pub unsafe fn is_call_with_array_like_or_spread(node: Ptr<Node>) -> bool {
    matches!(node.opcode(), IrOpcodeValue::JSCallWithArrayLike)
        || matches!(node.opcode(), IrOpcodeValue::JSCallWithSpread)
}

impl JSCallReducer {
    pub unsafe fn convert_hole_to_undefined(&self, value: Ptr<Node>, kind: ElementsKind) -> Ptr<Node> {
        rt::dcheck!(is_holey_elements_kind(kind));
        if matches!(kind, ElementsKind::HOLEY_DOUBLE_ELEMENTS) {
            return self
                .graph()
                .new_node_with_node(self.simplified().change_float64_or_undefined_or_hole_to_tagged(), value);
        }
        self.graph().new_node_with_node(self.simplified().convert_tagged_hole_to_undefined(), value)
    }

    /// Check whether the given new target value is a constructor function.
    pub unsafe fn check_if_constructor(&self, construct: Ptr<Node>) {
        let n = JSConstructNode::new(construct);
        let new_target = n.new_target().to_node_ptr();
        let control = n.base.base.control();
        let check = self.graph().new_node_with_node(self.simplified().object_is_constructor(), new_target);
        let check_branch = self.graph().new_node_control_node(
            self.common().branch(BranchHint::True, BranchSemantics::Unspecified),
            check,
            control,
        );
        let mut check_fail = self.graph().new_node_with_node(self.common().if_false(), check_branch);
        check_fail = self.graph().new_node_node_object_effect(
            self.javascript().call_runtime_with_arity(
                FunctionId::ThrowTypeError,
                2,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            ),
            self.jsgraph().constant_no_hole(MessageTemplate::NotConstructor as i32 as f64),
            new_target,
            n.base.base.context(),
            n.base.base.frame_state(),
            n.base.base.effect(),
            check_fail,
        );
        let check_throw = check_fail;
        control.assign(self.graph().new_node_with_node(self.common().if_true(), check_branch));
        NodeProperties::replace_control_input(construct, control.to_node_ptr(), 0);
        // Rewire potential exception edges.
        let mut on_exception: Ptr<Node> = Ptr::null();
        if NodeProperties::is_exceptional_call(construct, on_exception.p()) {
            // Create appropriate {if_exception}  and {if_success} nodes.
            let if_exception =
                self.graph().new_node_with_2_nodes(self.common().if_exception(), check_throw, check_fail);
            check_fail = self.graph().new_node_with_node(self.common().if_success(), check_fail);
            // Join the exception edges.
            let merge = self.graph().new_node_with_2_nodes(self.common().merge(2), if_exception, on_exception);
            let ephi =
                self.graph().new_node_with_3_nodes(self.common().effect_phi(2), if_exception, on_exception, merge);
            let phi = self.graph().new_node_with_3_nodes(
                self.common().phi(MachineRepresentation::Tagged, 2),
                if_exception,
                on_exception,
                merge,
            );
            self.replace_with_value(on_exception, phi, ephi, merge);
            merge.replace_input(1, on_exception);
            ephi.replace_input(1, on_exception);
            phi.replace_input(1, on_exception);
        }
        // The above %ThrowTypeError runtime call is an unconditional throw,
        // making it impossible to return a successful completion in this case. We
        // simply connect the successful completion to the graph end.
        let throw_node = self.graph().new_node_with_2_nodes(self.common().throw(), check_throw, check_fail);
        self.merge_control_to_end(self.graph(), self.common(), throw_node);
    }
}

pub unsafe fn should_use_call_ic_feedback(node: Ptr<Node>) -> bool {
    let m = HeapObjectMatcher::new(node);
    if m.has_resolved_value() || m.is_check_closure() || m.is_js_create_closure() {
        // Don't use CallIC feedback when we know the function
        // being called, i.e. either know the closure itself or
        // at least the SharedFunctionInfo.
        return false;
    } else if m.is_phi() {
        // Protect against endless loops here.
        let control = NodeProperties::get_control_input(node, 0);
        if matches!(control.opcode(), IrOpcodeValue::Loop) || matches!(control.opcode(), IrOpcodeValue::Dead) {
            return true;
        }
        // Check if {node} is a Phi of nodes which shouldn't
        // use CallIC feedback (not looking through loops).
        let value_input_count = m.node().op().value_input_count();
        for n in 0..value_input_count {
            if should_use_call_ic_feedback(node.input_at(n)) {
                return true;
            }
        }
        return false;
    }
    true
}

impl JSCallReducer {
    /// Check whether an array has the expected length. Returns the new effect.
    pub unsafe fn check_array_length(
        &self,
        array: Ptr<Node>,
        elements_kind: ElementsKind,
        array_length: u32,
        feedback_source: Ptr<FeedbackSource>,
        effect: Effect,
        control: Control,
    ) -> Ptr<Node> {
        let length = effect.assign(
            self.graph().new_node_effect_node_control(
                self.simplified()
                    .load_field(Ptr::to(&mut AccessBuilder::for_js_array_length_with_elements_kind(elements_kind))),
                array,
                effect,
                control,
            ),
        );
        let check = self.graph().new_node_with_2_nodes(
            self.simplified().number_equal(),
            length,
            self.jsgraph().constant_no_hole(array_length as f64),
        );
        self.graph().new_node_effect_node_control(
            self.simplified().check_if(DeoptimizeReason::ArrayLengthChanged, feedback_source),
            check,
            effect,
            control,
        )
    }

    pub unsafe fn reduce_call_or_construct_with_array_like_or_spread_of_create_arguments(
        &self,
        node: Ptr<Node>,
        arguments_list: Ptr<Node>,
        arraylike_or_spread_index: i32,
        frequency: Ptr<CallFrequency>,
        feedback: Ptr<FeedbackSource>,
        speculation_mode: SpeculationMode,
        feedback_relation: CallFeedbackRelation,
    ) -> Reduction {
        rt::dcheck!(matches!(arguments_list.opcode(), IrOpcodeValue::JSCreateArguments));
        // Check if {node} is the only value user of {arguments_list} (except for
        // value uses in frame states). If not, we give up for now.
        let range = arguments_list.use_edges();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let edge = begin.deref();
                if !NodeProperties::is_value_edge(edge) {
                    break 'next;
                }
                let user = edge.from();
                match user.opcode() {
                    IrOpcodeValue::CheckMaps
                    | IrOpcodeValue::FrameState
                    | IrOpcodeValue::StateValues
                    | IrOpcodeValue::ReferenceEqual
                    | IrOpcodeValue::Return => {
                        // Ignore safe uses that definitely don't mess with the arguments.
                        break 'next;
                    }
                    IrOpcodeValue::LoadField => {
                        rt::dcheck!(arguments_list == user.input_at(0));
                        let access = field_access_of(user.op());
                        if access.offset as usize == offset_of!(JSArray, length) {
                            // Ignore uses for arguments#length.
                            const { assert!(offset_of!(JSArray, length) as i32 == JSStrictArgumentsObject::LENGTH_OFFSET) };
                            const { assert!(offset_of!(JSArray, length) as i32 == JSSloppyArgumentsObject::LENGTH_OFFSET) };
                            break 'next;
                        } else if access.offset as usize == offset_of!(JSObject, elements) {
                            // Ignore safe uses for arguments#elements.
                            if is_safe_arguments_elements(user) {
                                break 'next;
                            }
                        }
                    }
                    IrOpcodeValue::JSCallWithArrayLike => {
                        // Ignore uses as argumentsList input to calls with array like.
                        if edge.index() == JSCallOrConstructNode::argument_index(0) {
                            break 'next;
                        }
                    }
                    IrOpcodeValue::JSConstructWithArrayLike => {
                        // Ignore uses as argumentsList input to calls with array like.
                        if edge.index() == JSCallOrConstructNode::argument_index(0) {
                            break 'next;
                        }
                    }
                    IrOpcodeValue::JSCallWithSpread => {
                        // Ignore uses as spread input to calls with spread.
                        let n = JSCallWithSpreadNode::new(user);
                        if edge.index() == JSCallOrConstructNode::last_argument_index(&n) {
                            break 'next;
                        }
                    }
                    IrOpcodeValue::JSConstructWithSpread => {
                        // Ignore uses as spread input to construct with spread.
                        let n = JSConstructWithSpreadNode::new(user);
                        if edge.index() == JSCallOrConstructNode::last_argument_index(&n) {
                            break 'next;
                        }
                    }
                    _ => {}
                }
                // We cannot currently reduce the {node} to something better than what
                // it already is, but we might be able to do something about the {node}
                // later, so put it on the waitlist and try again during finalization.
                self.waitlist.insert_copy_2(node.p());
                return Reducer::no_change();
            }
            begin.inc();
        }
        // Get to the actual frame state from which to extract the arguments;
        // we can only optimize this in case the {node} was already inlined into
        // some other function (and same for the {arguments_list}).
        let type_ = *create_arguments_type_of(arguments_list.op());
        let frame_state_node = NodeProperties::get_frame_state_input(arguments_list);
        if matches!(frame_state_node.opcode(), IrOpcodeValue::DeadValue) {
            // {arguments_list} may still be on the GraphReducer stack while its
            // FrameState input has already been replaced with DeadValue by
            // DeadCodeElimination.
            return Reducer::no_change();
        }
        let mut frame_state = FrameState::new(frame_state_node);
        let mut shared = Handle_2::<SharedFunctionInfo>::new();
        if !frame_state.frame_state_info().shared_info().to_handle(shared.p()) {
            return Reducer::no_change();
        }
        let formal_parameter_count = make_ref_handle::<_, SharedFunctionInfoRef>(self.broker(), shared)
            .internal_formal_parameter_count_without_receiver_deprecated();
        if matches!(type_, CreateArgumentsType::MappedArguments) {
            // Mapped arguments (sloppy mode) that are aliased can only be handled
            // here if there's no side-effect between the {node} and the {arg_array}.
            // TODO(turbofan): Further relax this constraint.
            if formal_parameter_count != 0 {
                let effect = NodeProperties::get_effect_input(node, 0);
                if !NodeProperties::no_observable_side_effect_between(effect, arguments_list) {
                    return Reducer::no_change();
                }
            }
        }
        // For call/construct with spread, we need to also install a code
        // dependency on the array iterator lookup protector cell to ensure
        // that no one messed with the %ArrayIteratorPrototype%.next method.
        if is_call_or_construct_with_spread(node) {
            if !self.dependencies().depend_on_array_iterator_protector() {
                return Reducer::no_change();
            }
        }
        // The {arguments_list} input will be removed later, after we are sure
        // we won't return no_change(), to avoid leaving the node in an invalid state.

        // The index of the first relevant parameter. Only non-zero when looking at
        // rest parameters, in which case it is set to the index of the first rest
        // parameter.
        let start_index: i32 =
            if matches!(type_, CreateArgumentsType::RestParameter) { formal_parameter_count } else { 0 };
        // After removing the arraylike or spread object, the argument count is:
        let mut argc = arraylike_or_spread_index.wrapping_sub(JSCallOrConstructNode::first_argument_index());
        // Check if are spreading to inlined arguments or to the arguments of
        // the outermost function.
        if !matches!(frame_state.outer_frame_state().opcode(), IrOpcodeValue::FrameState) {
            // Remove the {arguments_list} input from the {node}.
            node.remove_input(arraylike_or_spread_index);
            let op: Ptr<Operator> = if is_call_with_array_like_or_spread(node) {
                self.javascript()
                    .call_forward_varargs(argc.wrapping_add(TARGET_AND_RECEIVER) as usize, start_index as u32)
            } else {
                self.javascript()
                    .construct_forward_varargs(argc.wrapping_add(TARGET_AND_NEW_TARGET) as usize, start_index as u32)
            };
            node.remove_input(JSCallOrConstructNode::feedback_vector_index_for_argc(argc));
            NodeProperties::change_op(node, op);
            return Reducer::changed(node);
        }
        // Get to the actual frame state from which to extract the arguments;
        // we can only optimize this in case the {node} was already inlined into
        // some other function (and same for the {arg_array}).
        let outer_state = FrameState::new(frame_state.outer_frame_state());
        let outer_info = *outer_state.frame_state_info();
        if matches!(outer_info.type_(), FrameStateType::InlinedExtraArguments) {
            // Need to take the parameters from the inlined extra arguments frame state.
            frame_state = outer_state;
        }
        if matches!(frame_state.parameters().opcode(), IrOpcodeValue::DeadValue) {
            return Reducer::no_change();
        }
        // Remove the {arguments_list} input from the {node}.
        node.remove_input(arraylike_or_spread_index);
        // Add the actual parameters to the {node}, skipping the receiver.
        let parameters_access = StateValuesAccess::new(frame_state.parameters());
        let it = parameters_access.begin_without_receiver_and_skip(start_index);
        while !it.done() {
            rt::dcheck!(!it.node().is_null());
            node.insert_input(self.graph().zone(), JSCallOrConstructNode::argument_index(argc), it.node());
            argc = argc.wrapping_add(1);
            it.inc();
        }
        if is_call_with_array_like_or_spread(node) {
            NodeProperties::change_op(
                node,
                self.javascript().call(
                    JSCallOrConstructNode::arity_for_argc(argc) as usize,
                    frequency,
                    feedback,
                    ConvertReceiverMode::Any,
                    speculation_mode,
                    feedback_relation,
                ),
            );
            Reducer::changed(node).followed_by(self.reduce_js_call(node))
        } else {
            NodeProperties::change_op(
                node,
                self.javascript().construct_u32(
                    JSCallOrConstructNode::arity_for_argc(argc) as u32,
                    frequency,
                    feedback,
                ),
            );
            // Check whether the given new target value is a constructor function. The
            // replacement {JSConstruct} operator only checks the passed target value
            // but relies on the new target value to be implicitly valid.
            self.check_if_constructor(node);
            Reducer::changed(node).followed_by(self.reduce_js_construct(node))
        }
    }
}

pub const TARGET_AND_RECEIVER: i32 = 2;

pub const TARGET_AND_NEW_TARGET: i32 = 2;

impl JSCallReducer {
    pub unsafe fn reduce_call_or_construct_with_array_like_or_spread(
        &self,
        node: Ptr<Node>,
        argument_count: i32,
        arraylike_or_spread_index: i32,
        frequency: Ptr<CallFrequency>,
        feedback_source: Ptr<FeedbackSource>,
        speculation_mode: SpeculationMode,
        feedback_relation: CallFeedbackRelation,
        target: Ptr<Node>,
        effect: Effect,
        control: Control,
    ) -> Reduction {
        // DCHECK(IsCallOrConstructWithArrayLike(node) || is_call_or_construct_with_spread(node));
        rt::dcheck!(!matches!(speculation_mode, SpeculationMode::AllowSpeculation) || feedback_source.is_valid());
        // Let's not add instructions to the graph (like e.g., check_if_constructor
        // does) if the resulting call might be dead.
        if feedback_source.is_valid() {
            let call_feedback = self.broker().get_feedback_for_call(feedback_source);
            if call_feedback.is_insufficient() {
                return self.reduce_for_insufficient_feedback(node, DeoptimizeReason::InsufficientTypeFeedbackForCall);
            }
        }
        let arguments_list = NodeProperties::get_value_input(node, arraylike_or_spread_index);
        if matches!(arguments_list.opcode(), IrOpcodeValue::JSCreateArguments) {
            return self.reduce_call_or_construct_with_array_like_or_spread_of_create_arguments(
                node,
                arguments_list,
                arraylike_or_spread_index,
                frequency,
                feedback_source,
                speculation_mode,
                feedback_relation,
            );
        }
        if !V8_FLAGS.turbo_optimize_apply.to_value() {
            return Reducer::no_change();
        }
        // Optimization of construct nodes not supported yet.
        if !is_call_with_array_like_or_spread(node) {
            return Reducer::no_change();
        }
        // Avoid deoptimization loops.
        if !matches!(speculation_mode, SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        // Only optimize with array literals and heap constant arrays.
        if !matches!(arguments_list.opcode(), IrOpcodeValue::JSCreateLiteralArray)
            && !matches!(arguments_list.opcode(), IrOpcodeValue::JSCreateEmptyLiteralArray)
            && !matches!(arguments_list.opcode(), IrOpcodeValue::HeapConstant)
        {
            return Reducer::no_change();
        }
        // For call/construct with spread, we need to also install a code
        // dependency on the array iterator lookup protector cell to ensure
        // that no one messed with the %ArrayIteratorPrototype%.next method.
        if is_call_or_construct_with_spread(node) {
            if !self.dependencies().depend_on_array_iterator_protector() {
                return Reducer::no_change();
            }
        }
        if matches!(arguments_list.opcode(), IrOpcodeValue::JSCreateEmptyLiteralArray) {
            if self.generated_calls_with_array_like_or_spread.count(node.p()) != 0 {
                // Avoid infinite recursion.
                return Reducer::no_change();
            }
            rt::object!(a = JSCallReducerAssembler::construct(self.p(), node, Ptr::null(), Ptr::null()));
            let subgraph = a
                .reduce_js_call_with_array_like_or_spread_of_empty(self.generated_calls_with_array_like_or_spread.p())
                .to_node_ptr();
            return self.replace_with_subgraph(a, subgraph);
        }
        let array_map = optional_3::<MapRef>::new();
        let array_length: i32;
        if matches!(arguments_list.opcode(), IrOpcodeValue::HeapConstant) {
            let m = HeapObjectMatcher::new(arguments_list);
            if !m.has_resolved_value() || !m.ref_(self.broker()).is_js_array() {
                return Reducer::no_change();
            }
            let constant_array = m.ref_(self.broker()).as_js_array();
            // Using `length_unsafe` is safe here because we will emit a
            // check_array_length node later to validate the dynamic length at runtime.
            let len_ref = constant_array.length_unsafe(self.broker());
            if !len_ref.has_value() || !Ptr::to(&mut len_ref.arrow_object_ref()).arrow().is_smi() {
                return Reducer::no_change();
            }
            array_length = Ptr::to(&mut len_ref.arrow_object_ref()).arrow().as_smi();
            array_map.assign_value(constant_array.map(self.broker()));
        } else {
            rt::dcheck!(matches!(arguments_list.opcode(), IrOpcodeValue::JSCreateLiteralArray));
            // Find array length and elements' kind from the feedback's allocation
            // site's boilerplate JSArray.
            let args_node = JSCreateLiteralOpNode::new(arguments_list);
            let args_params = args_node.parameters();
            let array_feedback = args_params.feedback();
            let feedback = self.broker().get_feedback_for_array_or_object_literal(array_feedback);
            if feedback.is_insufficient() {
                return Reducer::no_change();
            }
            let site = feedback.as_literal().value();
            if !site.boilerplate(self.broker()).has_value() {
                return Reducer::no_change();
            }
            let boilerplate_array = Ptr::to(&mut site.boilerplate(self.broker()).arrow()).arrow().as_js_array();
            array_length = boilerplate_array.get_boilerplate_length(self.broker()).as_smi();
            array_map.assign_value(boilerplate_array.map(self.broker()));
        }
        sbxcheck_ge!(array_length, 0, c"array_length >= 0");
        // We'll replace the arguments_list input with {array_length} element loads.
        let new_argument_count = (array_length as u32).wrapping_add(argument_count as u32).wrapping_sub(1);
        // Do not optimize calls with a large number of arguments.
        // Arbitrarily sets the limit to 32 arguments.
        let max_arity_for_optimized_function_apply: u32 = 32;
        if new_argument_count > max_arity_for_optimized_function_apply {
            return Reducer::no_change();
        }
        // Determine the array's map.
        if !array_map.arrow_mut().supports_fast_array_iteration(self.broker()) {
            return Reducer::no_change();
        }
        // Check and depend on NoElementsProtector.
        if !self.dependencies().depend_on_no_elements_protector() {
            return Reducer::no_change();
        }
        // Remove the {arguments_list} node which will be replaced by a sequence of
        // load_element nodes.
        node.remove_input(arraylike_or_spread_index);
        // Speculate on that array's map is still equal to the dynamic map of
        // arguments_list; generate a map check.
        effect.assign(self.graph().new_node_effect_node_control(
            self.simplified().check_maps(
                CheckMapsFlags::from_flag_check_maps_flag(CheckMapsFlag::None),
                ZoneCompactSet::<MapRef>::with_handle(*array_map.deref_mut_2()),
                feedback_source,
            ),
            arguments_list,
            effect,
            control,
        ));
        // Speculate on that array's length being equal to the dynamic length of
        // arguments_list; generate a deopt check.
        let elements_kind = array_map.arrow_mut().elements_kind();
        effect.assign(self.check_array_length(
            arguments_list,
            elements_kind,
            array_length as u32,
            feedback_source,
            effect,
            control,
        ));
        // Generate N element loads to replace the {arguments_list} node with a set
        // of arguments loaded from it.
        let elements = effect.assign(self.graph().new_node_effect_node_control(
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_js_object_elements())),
            arguments_list,
            effect,
            control,
        ));
        for i in 0..array_length {
            // Load the i-th element from the array.
            let index = self.jsgraph().constant_no_hole(i as f64);
            let mut load = effect.assign(
                self.graph().new_node_node_effect(
                    self.simplified()
                        .load_element(Ptr::to(&mut AccessBuilder::for_fixed_array_element_with_kind(elements_kind))),
                    elements,
                    index,
                    effect,
                    control,
                ),
            );
            // In "holey" arrays some arguments might be missing and we pass
            // 'undefined' instead.
            if is_holey_elements_kind(elements_kind) {
                load = self.convert_hole_to_undefined(load, elements_kind);
            }
            node.insert_input(self.graph().zone(), arraylike_or_spread_index.wrapping_add(i), load);
        }
        NodeProperties::change_op(
            node,
            self.javascript().call(
                JSCallOrConstructNode::arity_for_argc(new_argument_count as i32) as usize,
                frequency,
                feedback_source,
                ConvertReceiverMode::Any,
                speculation_mode,
                CallFeedbackRelation::Unrelated,
            ),
        );
        NodeProperties::replace_effect_input(node, effect.to_node_ptr(), 0);
        Reducer::changed(node).followed_by(self.reduce_js_call(node))
    }

    pub unsafe fn is_builtin_or_api_function(&self, function: JSFunctionRef) -> bool {
        // TODO(neis): Add a way to check if function template info isn't serialized
        // and add a warning in such cases. Currently we can't tell if function
        // template info doesn't exist or wasn't serialized.
        function.shared(self.broker()).has_builtin_id()
            || function.shared(self.broker()).function_template_info(self.broker()).has_value()
    }

    pub unsafe fn reduce_js_call(&self, node: Ptr<Node>) -> Reduction {
        if self.broker().stack_has_overflowed() {
            return Reducer::no_change();
        }
        let n = JSCallNode::new(node);
        let p = n.parameters();
        let target = n.target().to_node_ptr();
        let effect = n.base.base.effect();
        let control = n.base.base.control();
        let mut arity = p.arity_without_implicit_args();
        let no_change_or_soft_deopt = move || -> Reduction {
            if p.feedback().is_valid() {
                let feedback = self.broker().get_feedback_for_call(p.feedback());
                if feedback.is_insufficient() {
                    return self
                        .reduce_for_insufficient_feedback(node, DeoptimizeReason::InsufficientTypeFeedbackForCall);
                }
            }
            Reducer::no_change()
        };
        // Try to specialize js_call {node}s with constant {target}s.
        let m = HeapObjectMatcher::new(target);
        if m.has_resolved_value() {
            let target_ref = m.ref_(self.broker()).base;
            if target_ref.is_js_function() {
                let function = target_ref.as_js_function();
                // Don't inline cross native context.
                if !function.native_context(self.broker()).equals(self.native_context().base.base.base) {
                    return Reducer::no_change();
                }
                let shared = function.shared(self.broker());
                let mut res = self.reduce_js_call_with_shared(node, shared);
                if !res.changed() {
                    res = self.reduce_wasm_method_wrapper(node, function, shared);
                }
                if !res.changed() {
                    return no_change_or_soft_deopt();
                }
                return res;
            } else if target_ref.is_js_bound_function() {
                let function = target_ref.as_js_bound_function();
                let bound_this = function.bound_this(self.broker());
                let convert_mode: ConvertReceiverMode = if bound_this.is_null_or_undefined() {
                    ConvertReceiverMode::NullOrUndefined
                } else {
                    ConvertReceiverMode::NotNullOrUndefined
                };
                // TODO(jgruber): Inline this block below once try_get is guaranteed to
                // succeed.
                let bound_arguments = function.bound_arguments(self.broker());
                let bound_arguments_length = bound_arguments.length();
                // receiver
                if (arity as u32).wrapping_add(bound_arguments_length).wrapping_add(1) > Code::MAX_ARGUMENTS as u32 {
                    return Reducer::no_change();
                }
                rt::object!(SmallVector<Ptr<Node>, 16>, args = <SmallVector<Ptr<Node>, 16>>::construct());
                for i in 0..bound_arguments_length {
                    let maybe_arg = bound_arguments.try_get(self.broker(), i);
                    if !maybe_arg.has_value() {
                        if self.broker().tracing_enabled() {
                            rt::object!(t = StdoutStream::construct());
                            rt::object!(string, t_2 = self.broker().trace());
                            shl::<_, 2>(
                                shl_2(
                                    shl::<_, 2>(
                                        shl::<_, 38>(
                                            shl::<_, 3>(
                                                shl::<_, 15>(
                                                    shl::<_, 9>(
                                                        shl_string_2(t, t_2),
                                                        Ptr::new(rt::literal(b"Missing \0")),
                                                    ),
                                                    Ptr::new(rt::literal(b"bound argument\0")),
                                                ),
                                                Ptr::new(rt::literal(b" (\0")),
                                            ),
                                            Ptr::new(rt::literal(b"../../src/compiler/js-call-reducer.cc\0")),
                                        ),
                                        Ptr::new(rt::literal(b":\0")),
                                    ),
                                    5380,
                                ),
                                Ptr::new(rt::literal(b")\0")),
                            )
                            .cast::<ostream>()
                            .shl(Some(endl_plain));
                        }
                        return no_change_or_soft_deopt();
                    }
                    args.emplace_back(Ptr::to(
                        &mut self.jsgraph().constant_no_hole_object_ref(maybe_arg.value_object_ref(), self.broker()),
                    ));
                }
                // Patch {node} to use [[BoundTargetFunction]] and [[BoundThis]].
                NodeProperties::replace_value_input(
                    node,
                    self.jsgraph().constant_no_hole_object_ref(
                        function.bound_target_function(self.broker()).base.base,
                        self.broker(),
                    ),
                    JSCallNode::target_index(),
                );
                NodeProperties::replace_value_input(
                    node,
                    self.jsgraph().constant_no_hole_object_ref(bound_this, self.broker()),
                    JSCallNode::receiver_index(),
                );
                // Insert the [[BoundArguments]] for {node}.
                for i in 0..bound_arguments_length {
                    node.insert_input(self.graph().zone(), i.wrapping_add(2) as i32, *args.index_mut(i as usize));
                    arity = arity.wrapping_add(1);
                }
                NodeProperties::change_op(
                    node,
                    self.javascript().call(
                        JSCallOrConstructNode::arity_for_argc(arity) as usize,
                        p.frequency(),
                        p.feedback(),
                        convert_mode,
                        p.speculation_mode(),
                        CallFeedbackRelation::Unrelated,
                    ),
                );
                // Try to further reduce the js_call {node}.
                return Reducer::changed(node).followed_by(self.reduce_js_call(node));
            }
            // Don't mess with other {node}s that have a constant {target}.
            // TODO(bmeurer): Also support proxies here.
            return no_change_or_soft_deopt();
        }
        // If {target} is the result of a JSCreateClosure operation, we can
        // just immediately try to inline based on the SharedFunctionInfo,
        // since TurboFan generally doesn't inline cross-context, and hence
        // the {target} must have the same native context as the call site.
        // Same if the {target} is the result of a check_closure operation.
        if matches!(target.opcode(), IrOpcodeValue::JSCreateClosure) {
            let mut res = self.reduce_js_call_with_shared(node, JSCreateClosureNode::new(target).shared_info());
            if !res.changed() {
                return no_change_or_soft_deopt();
            }
            return res;
        } else if matches!(target.opcode(), IrOpcodeValue::CheckClosure) {
            let cell = make_ref_handle::<_, FeedbackCellRef>(self.broker(), feedback_cell_of(target.op()));
            let shared = cell.shared_function_info(self.broker());
            if !shared.has_value() {
                if self.broker().tracing_enabled() {
                    rt::object!(t = StdoutStream::construct());
                    rt::object!(string, t_2 = self.broker().trace());
                    shl::<_, 2>(
                        shl_2(
                            shl::<_, 2>(
                                shl::<_, 38>(
                                    shl::<_, 3>(
                                        shl::<_, 23>(
                                            shl_feedback_cell_ref(
                                                shl::<_, 39>(
                                                    shl::<_, 9>(
                                                        shl_string_2(t, t_2),
                                                        Ptr::new(rt::literal(b"Missing \0")),
                                                    ),
                                                    Ptr::new(rt::literal(b"Unable to reduce JSCall. FeedbackCell \0")),
                                                ),
                                                cell,
                                            ),
                                            Ptr::new(rt::literal(b" has no FeedbackVector\0")),
                                        ),
                                        Ptr::new(rt::literal(b" (\0")),
                                    ),
                                    Ptr::new(rt::literal(b"../../src/compiler/js-call-reducer.cc\0")),
                                ),
                                Ptr::new(rt::literal(b":\0")),
                            ),
                            5433,
                        ),
                        Ptr::new(rt::literal(b")\0")),
                    )
                    .cast::<ostream>()
                    .shl(Some(endl_plain));
                }
                return no_change_or_soft_deopt();
            }
            let mut res = self.reduce_js_call_with_shared(node, shared.deref());
            if !res.changed() {
                return no_change_or_soft_deopt();
            }
            return res;
        }
        // If {target} is the result of a JSCreateBoundFunction operation,
        // we can just fold the construction and call the bound target
        // function directly instead.
        if matches!(target.opcode(), IrOpcodeValue::JSCreateBoundFunction) {
            let bound_target_function = NodeProperties::get_value_input(target, 0);
            let bound_this = NodeProperties::get_value_input(target, 1);
            let bound_arguments_length = create_bound_function_parameters_of(target.op()).arity() as u32;
            // Patch the {node} to use [[BoundTargetFunction]] and [[BoundThis]].
            NodeProperties::replace_value_input(node, bound_target_function, JSCallNode::target_index());
            NodeProperties::replace_value_input(node, bound_this, JSCallNode::receiver_index());
            // Insert the [[BoundArguments]] for {node}.
            for i in 0..bound_arguments_length {
                let value = NodeProperties::get_value_input(target, 2u32.wrapping_add(i) as i32);
                node.insert_input(self.graph().zone(), JSCallOrConstructNode::argument_index(i as i32), value);
                arity = arity.wrapping_add(1);
            }
            // Update the js_call operator on {node}.
            let convert_mode: ConvertReceiverMode =
                if NodeProperties::can_be_null_or_undefined(self.broker(), bound_this, effect) {
                    ConvertReceiverMode::Any
                } else {
                    ConvertReceiverMode::NotNullOrUndefined
                };
            NodeProperties::change_op(
                node,
                self.javascript().call(
                    JSCallOrConstructNode::arity_for_argc(arity) as usize,
                    p.frequency(),
                    p.feedback(),
                    convert_mode,
                    p.speculation_mode(),
                    CallFeedbackRelation::Unrelated,
                ),
            );
            // Try to further reduce the js_call {node}.
            return Reducer::changed(node).followed_by(self.reduce_js_call(node));
        }
        if !should_use_call_ic_feedback(target)
            || matches!(p.feedback_relation(), CallFeedbackRelation::Unrelated)
            || !p.feedback().is_valid()
        {
            return Reducer::no_change();
        }
        let feedback = self.broker().get_feedback_for_call(p.feedback());
        if feedback.is_insufficient() {
            return self.reduce_for_insufficient_feedback(node, DeoptimizeReason::InsufficientTypeFeedbackForCall);
        }
        let feedback_target: OptionalHeapObjectRef = if matches!(p.feedback_relation(), CallFeedbackRelation::Target) {
            feedback.as_call().target()
        } else {
            OptionalHeapObjectRef::from_ref_js_function_ref(
                self.native_context().function_prototype_apply(self.broker()),
            )
        };
        if feedback_target.has_value() && Ptr::to(&mut feedback_target.arrow()).arrow().map(self.broker()).is_callable()
        {
            let target_function =
                self.jsgraph().constant_no_hole_object_ref(feedback_target.deref().base, self.broker());
            // Check that the {target} is still the {target_function}.
            let check =
                self.graph().new_node_with_2_nodes(self.simplified().reference_equal(), target, target_function);
            effect.assign(self.graph().new_node_effect_node_control(
                self.simplified().check_if(DeoptimizeReason::WrongCallTarget, Ptr::to(&mut FeedbackSource::new())),
                check,
                effect,
                control,
            ));
            // Specialize the js_call node to the {target_function}.
            NodeProperties::replace_value_input(node, target_function, JSCallNode::target_index());
            NodeProperties::replace_effect_input(node, effect.to_node_ptr(), 0);
            // Try to further reduce the js_call {node}.
            return Reducer::changed(node).followed_by(self.reduce_js_call(node));
        } else if feedback_target.has_value() && Ptr::to(&mut feedback_target.arrow()).arrow().is_feedback_cell() {
            rt::dcheck!(matches!(p.feedback_relation(), CallFeedbackRelation::Target));
            rt::dcheck!(matches!(feedback.as_call().call_feedback_content(), CallFeedbackContent::Target));
            let feedback_cell = Ptr::to(&mut feedback_target.value()).as_feedback_cell();
            // TODO(neis): This check seems unnecessary.
            if feedback_cell.feedback_vector(self.broker()).has_value() {
                // Check that {target} is a closure with given {feedback_cell},
                // which uniquely identifies a given function inside a native context.
                let target_closure = effect.assign(self.graph().new_node_effect_node_control(
                    self.simplified().check_closure(Ptr::to(&mut feedback_cell.object())),
                    target,
                    effect,
                    control,
                ));
                // Specialize the js_call node to the {target_closure}.
                NodeProperties::replace_value_input(node, target_closure, JSCallNode::target_index());
                NodeProperties::replace_effect_input(node, effect.to_node_ptr(), 0);
                // Try to further reduce the js_call {node}.
                return Reducer::changed(node).followed_by(self.reduce_js_call(node));
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_call_with_shared(&self, node: Ptr<Node>, shared: SharedFunctionInfoRef) -> Reduction {
        let n = JSCallNode::new(node);
        let target = n.target().to_node_ptr();
        // Do not reduce calls to functions with break points.
        // If this state changes during background compilation, the compilation
        // job will be aborted from the main thread (see
        // Debug::prepare_function_for_debug_execution()).
        if shared.has_break_info(self.broker()) {
            return Reducer::no_change();
        }
        // Class constructors are callable, but [[Call]] will raise an exception.
        // See ES6 section 9.2.1 [[Call]] ( thisArgument, argumentsList ).
        if is_class_constructor(shared.kind()) {
            NodeProperties::replace_value_inputs(node, target);
            NodeProperties::change_op(
                node,
                self.javascript().call_runtime_with_arity(
                    FunctionId::ThrowConstructorNonCallableError,
                    1,
                    <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                ),
            );
            return Reducer::changed(node);
        }
        // Check for known builtin functions.

        let builtin: Builtin = if shared.has_builtin_id() { shared.builtin_id() } else { builtin::NoBuiltinId };
        match builtin {
            builtin::ArrayConstructor => return self.reduce_array_constructor(node),
            builtin::BooleanConstructor => return self.reduce_boolean_constructor(node),
            builtin::FunctionPrototypeApply => return self.reduce_function_prototype_apply(node),
            builtin::FastFunctionPrototypeBind => return self.reduce_function_prototype_bind(node),
            builtin::FunctionPrototypeCall => return self.reduce_function_prototype_call(node),
            builtin::FunctionPrototypeHasInstance => return self.reduce_function_prototype_has_instance(node),
            builtin::ObjectConstructor => return self.reduce_object_constructor(node),
            builtin::ObjectCreate => return self.reduce_object_create(node),
            builtin::ObjectGetPrototypeOf => return self.reduce_object_get_prototype_of(node),
            builtin::ObjectIs => return self.reduce_object_is(node),
            builtin::ObjectPrototypeGetProto => return self.reduce_object_prototype_get_proto(node),
            builtin::ObjectPrototypeHasOwnProperty => return self.reduce_object_prototype_has_own_property(node),
            builtin::ObjectPrototypeIsPrototypeOf => return self.reduce_object_prototype_is_prototype_of(node),
            builtin::ReflectApply => return self.reduce_reflect_apply(node),
            builtin::ReflectConstruct => return self.reduce_reflect_construct(node),
            builtin::ReflectGet => return self.reduce_reflect_get(node),
            builtin::ReflectGetPrototypeOf => return self.reduce_reflect_get_prototype_of(node),
            builtin::ReflectHas => return self.reduce_reflect_has(node),
            builtin::ArrayForEach => return self.reduce_array_for_each(node, shared),
            builtin::ArrayPrototypeSort => return self.reduce_array_sort(node, shared),
            builtin::ArrayMap => return self.reduce_array_map(node, shared),
            builtin::ArrayFilter => return self.reduce_array_filter(node, shared),
            builtin::ArrayReduce => return self.reduce_array_reduce(node, shared),
            builtin::ArrayReduceRight => return self.reduce_array_reduce_right(node, shared),
            builtin::ArrayPrototypeFind => return self.reduce_array_find(node, shared),
            builtin::ArrayPrototypeFindIndex => return self.reduce_array_find_index(node, shared),
            builtin::ArrayEvery => return self.reduce_array_every(node, shared),
            builtin::ArrayIndexOf => return self.reduce_array_index_of(node),
            builtin::ArrayIncludes => return self.reduce_array_includes(node),
            builtin::ArraySome => return self.reduce_array_some(node, shared),
            builtin::ArrayPrototypeAt => return self.reduce_array_prototype_at(node),
            builtin::ArrayPrototypePush => return self.reduce_array_prototype_push(node),
            builtin::ArrayPrototypePop => return self.reduce_array_prototype_pop(node),
            // TODO(v8:14409): The current implementation of the inlined
            // ArrayPrototypeShift version doesn't seem to be beneficial and even
            // counter-productive at least for Object ElementsKinds. Disable it until
            // improvements/better heuristics have been implemented.
            // case Builtin::kArrayPrototypeShift:
            //   return reduce_array_prototype_shift(node);
            builtin::ArrayPrototypeSlice => return self.reduce_array_prototype_slice(node),
            builtin::ArrayPrototypeEntries => {
                return self.reduce_array_iterator(node, ArrayIteratorKind::ArrayLike, IterationKind::Entries);
            }
            builtin::ArrayPrototypeKeys => {
                return self.reduce_array_iterator(node, ArrayIteratorKind::ArrayLike, IterationKind::Keys);
            }
            builtin::ArrayPrototypeValues => {
                return self.reduce_array_iterator(node, ArrayIteratorKind::ArrayLike, IterationKind::Values);
            }
            builtin::ArrayIteratorPrototypeNext => return self.reduce_array_iterator_prototype_next(node),
            builtin::GeneratorPrototypeNext => return self.reduce_generator_prototype_next(node),
            builtin::ArrayIsArray => return self.reduce_array_is_array(node),
            builtin::ArrayBufferIsView => return self.reduce_array_buffer_is_view(node),
            builtin::DataViewPrototypeGetByteLength => {
                // TODO(v8:11111): Optimize for JS_RAB_GSAB_DATA_VIEW_TYPE too.
                return self.reduce_array_buffer_view_byte_length_accessor(
                    node,
                    instance_types::JS_DATA_VIEW_TYPE,
                    builtin,
                );
            }
            builtin::DataViewPrototypeGetByteOffset => {
                // TODO(v8:11111): Optimize for JS_RAB_GSAB_DATA_VIEW_TYPE too.
                return self.reduce_array_buffer_view_byte_offset_accessor(
                    node,
                    instance_types::JS_DATA_VIEW_TYPE,
                    builtin,
                );
            }
            builtin::DataViewPrototypeGetUint8 => {
                return self.reduce_data_view_access(node, DataViewAccess::Get, EXTERNAL_UINT8_ARRAY);
            }
            builtin::DataViewPrototypeGetInt8 => {
                return self.reduce_data_view_access(node, DataViewAccess::Get, EXTERNAL_INT8_ARRAY);
            }
            builtin::DataViewPrototypeGetUint16 => {
                return self.reduce_data_view_access(node, DataViewAccess::Get, EXTERNAL_UINT16_ARRAY);
            }
            builtin::DataViewPrototypeGetInt16 => {
                return self.reduce_data_view_access(node, DataViewAccess::Get, EXTERNAL_INT16_ARRAY);
            }
            builtin::DataViewPrototypeGetUint32 => {
                return self.reduce_data_view_access(node, DataViewAccess::Get, EXTERNAL_UINT32_ARRAY);
            }
            builtin::DataViewPrototypeGetInt32 => {
                return self.reduce_data_view_access(node, DataViewAccess::Get, EXTERNAL_INT32_ARRAY);
            }
            builtin::DataViewPrototypeGetFloat16 => {
                return self.reduce_data_view_access(node, DataViewAccess::Get, EXTERNAL_FLOAT16_ARRAY);
            }
            builtin::DataViewPrototypeGetFloat32 => {
                return self.reduce_data_view_access(node, DataViewAccess::Get, EXTERNAL_FLOAT32_ARRAY);
            }
            builtin::DataViewPrototypeGetFloat64 => {
                return self.reduce_data_view_access(node, DataViewAccess::Get, EXTERNAL_FLOAT64_ARRAY);
            }
            builtin::DataViewPrototypeGetBigInt64 => {
                return self.reduce_data_view_access(node, DataViewAccess::Get, EXTERNAL_BIGINT64_ARRAY);
            }
            builtin::DataViewPrototypeGetBigUint64 => {
                return self.reduce_data_view_access(node, DataViewAccess::Get, EXTERNAL_BIG_UINT64_ARRAY);
            }
            builtin::DataViewPrototypeSetUint8 => {
                return self.reduce_data_view_access(node, DataViewAccess::Set, EXTERNAL_UINT8_ARRAY);
            }
            builtin::DataViewPrototypeSetInt8 => {
                return self.reduce_data_view_access(node, DataViewAccess::Set, EXTERNAL_INT8_ARRAY);
            }
            builtin::DataViewPrototypeSetUint16 => {
                return self.reduce_data_view_access(node, DataViewAccess::Set, EXTERNAL_UINT16_ARRAY);
            }
            builtin::DataViewPrototypeSetInt16 => {
                return self.reduce_data_view_access(node, DataViewAccess::Set, EXTERNAL_INT16_ARRAY);
            }
            builtin::DataViewPrototypeSetUint32 => {
                return self.reduce_data_view_access(node, DataViewAccess::Set, EXTERNAL_UINT32_ARRAY);
            }
            builtin::DataViewPrototypeSetInt32 => {
                return self.reduce_data_view_access(node, DataViewAccess::Set, EXTERNAL_INT32_ARRAY);
            }
            builtin::DataViewPrototypeSetFloat16 => {
                return self.reduce_data_view_access(node, DataViewAccess::Set, EXTERNAL_FLOAT16_ARRAY);
            }
            builtin::DataViewPrototypeSetFloat32 => {
                return self.reduce_data_view_access(node, DataViewAccess::Set, EXTERNAL_FLOAT32_ARRAY);
            }
            builtin::DataViewPrototypeSetFloat64 => {
                return self.reduce_data_view_access(node, DataViewAccess::Set, EXTERNAL_FLOAT64_ARRAY);
            }
            builtin::DataViewPrototypeSetBigInt64 => {
                return self.reduce_data_view_access(node, DataViewAccess::Set, EXTERNAL_BIGINT64_ARRAY);
            }
            builtin::DataViewPrototypeSetBigUint64 => {
                return self.reduce_data_view_access(node, DataViewAccess::Set, EXTERNAL_BIG_UINT64_ARRAY);
            }
            builtin::DatePrototypeGetFullYear => {
                return self.reduce_date_prototype_get_field(node, JSDateFieldIndex::Year);
            }
            builtin::DatePrototypeGetMonth => {
                return self.reduce_date_prototype_get_field(node, JSDateFieldIndex::Month);
            }
            builtin::DatePrototypeGetDate => return self.reduce_date_prototype_get_field(node, JSDateFieldIndex::Day),
            builtin::DatePrototypeGetDay => {
                return self.reduce_date_prototype_get_field(node, JSDateFieldIndex::Weekday);
            }
            builtin::DatePrototypeGetHours => {
                return self.reduce_date_prototype_get_field(node, JSDateFieldIndex::Hour);
            }
            builtin::DatePrototypeGetMinutes => {
                return self.reduce_date_prototype_get_field(node, JSDateFieldIndex::Minute);
            }
            builtin::DatePrototypeGetSeconds => {
                return self.reduce_date_prototype_get_field(node, JSDateFieldIndex::Second);
            }
            builtin::TypedArrayPrototypeByteLength => {
                return self.reduce_array_buffer_view_byte_length_accessor(
                    node,
                    instance_types::JS_TYPED_ARRAY_TYPE,
                    builtin,
                );
            }
            builtin::TypedArrayPrototypeByteOffset => {
                return self.reduce_array_buffer_view_byte_offset_accessor(
                    node,
                    instance_types::JS_TYPED_ARRAY_TYPE,
                    builtin,
                );
            }
            builtin::TypedArrayPrototypeLength => return self.reduce_typed_array_prototype_length(node),
            builtin::TypedArrayPrototypeToStringTag => return self.reduce_typed_array_prototype_to_string_tag(node),
            builtin::MathAbs => return self.reduce_math_unary(node, self.simplified().number_abs()),
            builtin::MathAcos => return self.reduce_math_unary(node, self.simplified().number_acos()),
            builtin::MathAcosh => return self.reduce_math_unary(node, self.simplified().number_acosh()),
            builtin::MathAsin => return self.reduce_math_unary(node, self.simplified().number_asin()),
            builtin::MathAsinh => return self.reduce_math_unary(node, self.simplified().number_asinh()),
            builtin::MathAtan => return self.reduce_math_unary(node, self.simplified().number_atan()),
            builtin::MathAtanh => return self.reduce_math_unary(node, self.simplified().number_atanh()),
            builtin::MathCbrt => return self.reduce_math_unary(node, self.simplified().number_cbrt()),
            builtin::MathCeil => return self.reduce_math_unary(node, self.simplified().number_ceil()),
            builtin::MathCos => return self.reduce_math_unary(node, self.simplified().number_cos()),
            builtin::MathCosh => return self.reduce_math_unary(node, self.simplified().number_cosh()),
            builtin::MathExp => return self.reduce_math_unary(node, self.simplified().number_exp()),
            builtin::MathExpm1 => return self.reduce_math_unary(node, self.simplified().number_expm1()),
            builtin::MathFloor => return self.reduce_math_unary(node, self.simplified().number_floor()),
            builtin::MathFround => return self.reduce_math_unary(node, self.simplified().number_fround()),
            builtin::MathLog => return self.reduce_math_unary(node, self.simplified().number_log()),
            builtin::MathLog1p => return self.reduce_math_unary(node, self.simplified().number_log1p()),
            builtin::MathLog10 => return self.reduce_math_unary(node, self.simplified().number_log10()),
            builtin::MathLog2 => return self.reduce_math_unary(node, self.simplified().number_log2()),
            builtin::MathRound => return self.reduce_math_unary(node, self.simplified().number_round()),
            builtin::MathSign => return self.reduce_math_unary(node, self.simplified().number_sign()),
            builtin::MathSin => return self.reduce_math_unary(node, self.simplified().number_sin()),
            builtin::MathSinh => return self.reduce_math_unary(node, self.simplified().number_sinh()),
            builtin::MathSqrt => return self.reduce_math_unary(node, self.simplified().number_sqrt()),
            builtin::MathTan => return self.reduce_math_unary(node, self.simplified().number_tan()),
            builtin::MathTanh => return self.reduce_math_unary(node, self.simplified().number_tanh()),
            builtin::MathTrunc => return self.reduce_math_unary(node, self.simplified().number_trunc()),
            builtin::MathAtan2 => return self.reduce_math_binary(node, self.simplified().number_atan2()),
            builtin::MathPow => return self.reduce_math_binary(node, self.simplified().number_pow()),
            builtin::MathClz32 => return self.reduce_math_clz32(node),
            builtin::MathImul => return self.reduce_math_imul(node),
            builtin::MathMax => {
                return self.reduce_math_min_max(
                    node,
                    self.simplified().number_max(),
                    self.jsgraph().constant_no_hole(-f64::INFINITY),
                );
            }
            builtin::MathMin => {
                return self.reduce_math_min_max(
                    node,
                    self.simplified().number_min(),
                    self.jsgraph().constant_no_hole(f64::INFINITY),
                );
            }
            builtin::NumberIsFinite => return self.reduce_number_is_finite(node),
            builtin::NumberIsInteger => return self.reduce_number_is_integer(node),
            builtin::NumberIsSafeInteger => return self.reduce_number_is_safe_integer(node),
            builtin::NumberIsNaN => return self.reduce_number_is_nan(node),
            builtin::NumberParseInt => return self.reduce_number_parse_int(node),
            builtin::GlobalIsFinite => return self.reduce_global_is_finite(node),
            builtin::GlobalIsNaN => return self.reduce_global_is_nan(node),
            builtin::MapPrototypeGet => return self.reduce_map_prototype_get(node),
            builtin::MapPrototypeHas => return self.reduce_map_prototype_has(node),
            builtin::WeakMapPrototypeGet => return self.reduce_weak_map_prototype_get(node),
            builtin::SetPrototypeHas => return self.reduce_set_prototype_has(node),
            builtin::RegExpPrototypeTest => return self.reduce_regexp_prototype_test(node),
            builtin::ReturnReceiver => return self.reduce_return_receiver(node),
            builtin::StringPrototypeIndexOf => {
                return self.reduce_string_prototype_index_of_includes(node, StringIndexOfIncludesVariant::IndexOf);
            }
            builtin::StringPrototypeIncludes => {
                return self.reduce_string_prototype_index_of_includes(node, StringIndexOfIncludesVariant::Includes);
            }
            builtin::StringPrototypeCharAt => return self.reduce_string_prototype_char_at(node),
            builtin::StringPrototypeCharCodeAt => return self.reduce_string_prototype_string_char_code_at(node),
            builtin::StringPrototypeCodePointAt => return self.reduce_string_prototype_string_code_point_at(node),
            builtin::StringPrototypeSubstring => return self.reduce_string_prototype_substring(node),
            builtin::StringPrototypeSlice => return self.reduce_string_prototype_slice(node),
            builtin::StringPrototypeSubstr => return self.reduce_string_prototype_substr(node),
            builtin::StringPrototypeStartsWith => return self.reduce_string_prototype_starts_with(node),
            builtin::StringPrototypeEndsWith => return self.reduce_string_prototype_ends_with(node),
            builtin::StringPrototypeLocaleCompareIntl => return self.reduce_string_prototype_locale_compare_intl(node),
            builtin::StringPrototypeToLowerCaseIntl => return self.reduce_string_prototype_to_lower_case_intl(node),
            builtin::StringPrototypeToUpperCaseIntl => return self.reduce_string_prototype_to_upper_case_intl(node),
            builtin::StringFromCharCode => return self.reduce_string_from_char_code(node),
            builtin::StringFromCodePoint => return self.reduce_string_from_code_point(node),
            builtin::StringPrototypeIterator => return self.reduce_string_prototype_iterator(node),
            builtin::StringIteratorPrototypeNext => return self.reduce_string_iterator_prototype_next(node),
            builtin::StringPrototypeConcat => return self.reduce_string_prototype_concat(node),
            builtin::TypedArrayPrototypeEntries => {
                return self.reduce_array_iterator(node, ArrayIteratorKind::TypedArray, IterationKind::Entries);
            }
            builtin::TypedArrayPrototypeKeys => {
                return self.reduce_array_iterator(node, ArrayIteratorKind::TypedArray, IterationKind::Keys);
            }
            builtin::TypedArrayPrototypeValues => {
                return self.reduce_array_iterator(node, ArrayIteratorKind::TypedArray, IterationKind::Values);
            }
            builtin::PromisePrototypeCatch => return self.reduce_promise_prototype_catch(node),
            builtin::PromisePrototypeFinally => return self.reduce_promise_prototype_finally(node),
            builtin::PromisePrototypeThen => return self.reduce_promise_prototype_then(node),
            builtin::PromiseResolveTrampoline => return self.reduce_promise_resolve_trampoline(node),
            builtin::MapPrototypeEntries => {
                return self.reduce_collection_iteration(node, CollectionKind::Map, IterationKind::Entries);
            }
            builtin::MapPrototypeKeys => {
                return self.reduce_collection_iteration(node, CollectionKind::Map, IterationKind::Keys);
            }
            builtin::MapPrototypeGetSize => return self.reduce_collection_prototype_size(node, CollectionKind::Map),
            builtin::MapPrototypeValues => {
                return self.reduce_collection_iteration(node, CollectionKind::Map, IterationKind::Values);
            }
            builtin::MapIteratorPrototypeNext => {
                return self.reduce_collection_iterator_prototype_next(node, CollectionKind::Map);
            }
            builtin::SetPrototypeEntries => {
                return self.reduce_collection_iteration(node, CollectionKind::Set, IterationKind::Entries);
            }
            builtin::SetPrototypeGetSize => return self.reduce_collection_prototype_size(node, CollectionKind::Set),
            builtin::SetPrototypeValues => {
                return self.reduce_collection_iteration(node, CollectionKind::Set, IterationKind::Values);
            }
            builtin::SetIteratorPrototypeNext => {
                return self.reduce_collection_iterator_prototype_next(node, CollectionKind::Set);
            }
            builtin::DatePrototypeGetTime => return self.reduce_date_prototype_get_time(node),
            builtin::DateNow => return self.reduce_date_now(node),
            builtin::NumberConstructor => return self.reduce_number_constructor(node),
            builtin::BigIntConstructor => return self.reduce_bigint_constructor(node),
            builtin::BigIntAsIntN | builtin::BigIntAsUintN => return self.reduce_bigint_as_n(node, builtin),
            builtin::GetContinuationPreservedEmbedderData => {
                return self.reduce_get_continuation_preserved_embedder_data(node);
            }
            builtin::SetContinuationPreservedEmbedderData => {
                return self.reduce_set_continuation_preserved_embedder_data(node);
            }
            _ => {}
        }
        if shared.function_template_info(self.broker()).has_value() {
            return self.reduce_call_api_function(node, shared);
        }
        if bitand_4(self.flags(), JSCallReducerFlag::InlineJSToWasmCalls).to_mask_type() != 0 {
            // Read the trusted object only once and pass it into
            // `reduce_call_wasm_function` to ensure a consistent view on it.
            let trusted_data = shared.object().get_trusted_data(IsolateForSandbox::from_isolate(self.isolate()));
            let mut function_data = <Tagged<WasmExportedFunctionData>>::new();
            if try_cast_tagged_union::<WasmExportedFunctionData, _, _, _, CastTraitsWasmExportedFunctionData, _>(
                trusted_data,
                function_data.p(),
            ) {
                return self.reduce_call_wasm_function(node, shared, function_data);
            }
        }
        Reducer::no_change()
    }
}

impl JSCallReducerAssembler {
    pub unsafe fn reduce_js_call_with_array_like_or_spread_of_empty(
        &self,
        generated_calls_with_array_like_or_spread: Ptr<UnorderedSetNodeAllocator>,
    ) -> TNode<Object> {
        // DCHECK_EQ(generated_calls_with_array_like_or_spread->count(node_ptr()), 0);
        let mut n = JSCallWithArrayLikeOrSpreadNode::new(self.node_ptr());
        let p = n.parameters();
        let arguments_list = n.last_argument();
        // DCHECK_EQ(static_cast<Node*>(arguments_list)->opcode(), IrOpcode::JSCreateEmptyLiteralArray);
        // Check that arguments_list's prototype is still an array prototype.
        let map = self.load_map(TNode::unchecked_cast(arguments_list.to_node_ptr()));
        let proto = TNode::<HeapObject>::unchecked_cast(
            self.load_field_node(Ptr::to(&mut AccessBuilder::for_map_prototype()), map.to_node_ptr()),
        );
        let initial_array_prototype = self.heap_constant(Handle_2::from_handle(
            self.broker().target_native_context().initial_array_prototype(self.broker()).object(),
        ));
        let check = self.reference_equal(
            TNode::from_t_node_heap_object(proto),
            TNode::from_t_node_heap_object(initial_array_prototype),
        );
        self.check_if(check.to_node_ptr(), DeoptimizeReason::WrongMap, p.feedback());
        // Turn the JSCallWithArrayLike or JSCallWithSpread roughly into:
        //
        //      "arguments_list array is still empty?"
        //               |
        //               |
        //            Branch
        //           /      \
        //          /        \
        //      if_true      if_false
        //         |          |
        //         |          |
        //      js_call    JSCallWithArrayLike/JSCallWithSpread
        //          \        /
        //           \      /
        //            Merge

        let length = TNode::<Number>::unchecked_cast(self.load_field_node(
            Ptr::to(&mut AccessBuilder::for_js_array_length_with_elements_kind(ElementsKind::NO_ELEMENTS)),
            arguments_list.to_node_ptr(),
        ));
        rt::object!(IfBuilder1<Object, Boolean>, t = self.select_if::<Object>(self.number_equal(length, self.zero_constant())));
        rt::temp!(t_2, function_3<TNode<Object>>);
        rt::temp!(t_3, function_3<TNode<Object>>);
        t.then({
            let n = n.p();
            *t_2.p().m() = rt::function!(move || -> TNode<Object> {
                let call = self.copy_node();
                call.to_node_ptr().remove_input(n.last_argument_index());
                NodeProperties::change_op(
                    call.to_node_ptr(),
                    self.javascript().call(
                        p.arity().wrapping_sub(1),
                        p.frequency(),
                        p.feedback(),
                        p.convert_mode(),
                        p.speculation_mode(),
                        p.feedback_relation(),
                    ),
                );
                call
            });
            t_2.live()
        })
        .else_({
            *t_3.p().m() = rt::function!(move || -> TNode<Object> {
                let call = self.copy_node();
                generated_calls_with_array_like_or_spread.insert(Ptr::to(&mut call.to_node_ptr()));
                call
            });
            t_3.live()
        })
        .expect_false()
        .value::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>()
    }
}

/// Check if the target is a class constructor.
/// We need to check all cases where the target will be typed as Function
/// to prevent later optimizations from using the call_function trampoline,
/// skipping the instance type check.
pub unsafe fn target_is_class_constructor(node: Ptr<Node>, broker: Ptr<JSHeapBroker>) -> bool {
    let target = NodeProperties::get_value_input(node, 0);
    let mut shared = OptionalSharedFunctionInfoRef::new();
    let m = HeapObjectMatcher::new(target);
    if m.has_resolved_value() {
        let target_ref = m.ref_(broker).base;
        if target_ref.is_js_function() {
            let function = target_ref.as_js_function();
            shared = OptionalSharedFunctionInfoRef::from_ref_shared_function_info_ref(function.shared(broker));
        }
    } else if matches!(target.opcode(), IrOpcodeValue::JSCreateClosure) {
        shared = OptionalSharedFunctionInfoRef::from_ref_shared_function_info_ref(
            JSCreateClosureNode::new(target).shared_info(),
        );
    } else if matches!(target.opcode(), IrOpcodeValue::CheckClosure) {
        let cell = make_ref_handle::<_, FeedbackCellRef>(broker, feedback_cell_of(target.op()));
        shared = cell.shared_function_info(broker);
    }
    if shared.has_value() && is_class_constructor(Ptr::to(&mut shared.arrow()).arrow().kind()) {
        return true;
    }
    false
}

impl JSCallReducer {
    pub unsafe fn reduce_js_call_with_array_like(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallWithArrayLikeNode::new(node);
        let p = n.parameters();
        rt::dcheck!(p.arity_without_implicit_args() == 1); // The arraylike object.
        // Class constructors are callable, but [[Call]] will raise an exception.
        // See ES6 section 9.2.1 [[Call]] ( thisArgument, argumentsList ).
        if target_is_class_constructor(node, self.broker()) {
            return Reducer::no_change();
        }
        let maybe_result = self.try_reduce_js_call_math_min_max_with_array_like(node);
        if maybe_result.base.has_value() {
            return *maybe_result.value_mut();
        }
        self.reduce_call_or_construct_with_array_like_or_spread(
            node,
            n.argument_count(),
            JSCallOrConstructNode::last_argument_index(&n),
            p.frequency(),
            p.feedback(),
            p.speculation_mode(),
            p.feedback_relation(),
            n.target().to_node_ptr(),
            n.base.base.effect(),
            n.base.base.control(),
        )
    }

    pub unsafe fn reduce_js_call_with_spread(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallWithSpreadNode::new(node);
        let p = n.parameters();
        rt::dcheck!(p.arity_without_implicit_args() >= 1); // At least the spread.
        // Class constructors are callable, but [[Call]] will raise an exception.
        // See ES6 section 9.2.1 [[Call]] ( thisArgument, argumentsList ).
        if target_is_class_constructor(node, self.broker()) {
            return Reducer::no_change();
        }
        self.reduce_call_or_construct_with_array_like_or_spread(
            node,
            n.argument_count(),
            JSCallOrConstructNode::last_argument_index(&n),
            p.frequency(),
            p.feedback(),
            p.speculation_mode(),
            p.feedback_relation(),
            n.target().to_node_ptr(),
            n.base.base.effect(),
            n.base.base.control(),
        )
    }

    pub unsafe fn reduce_js_construct(&self, node: Ptr<Node>) -> Reduction {
        if self.broker().stack_has_overflowed() {
            return Reducer::no_change();
        }
        let n = JSConstructNode::new(node);
        let p = n.parameters();
        let mut arity = p.arity_without_implicit_args();
        let target = n.target().to_node_ptr();
        let new_target = n.new_target().to_node_ptr();
        let effect = n.base.base.effect();
        let control = n.base.base.control();
        if p.feedback().is_valid() {
            let feedback = self.broker().get_feedback_for_call(p.feedback());
            if feedback.is_insufficient() {
                return self
                    .reduce_for_insufficient_feedback(node, DeoptimizeReason::InsufficientTypeFeedbackForConstruct);
            }
            let feedback_target = feedback.as_call().target();
            if feedback_target.has_value() && Ptr::to(&mut feedback_target.arrow()).arrow().is_allocation_site() {
                // The feedback is an AllocationSite, which means we have called the
                // Array function and collected transition feedback for the resulting
                // arrays.  This has to be kept in sync with the implementation in
                // Ignition.

                let array_function = self.jsgraph().constant_no_hole_object_ref(
                    self.native_context().array_function(self.broker()).base.base.base.base,
                    self.broker(),
                );
                // Check that the {target} is still the {array_function}.
                let check =
                    self.graph().new_node_with_2_nodes(self.simplified().reference_equal(), target, array_function);
                effect.assign(self.graph().new_node_effect_node_control(
                    self.simplified().check_if(DeoptimizeReason::WrongCallTarget, Ptr::to(&mut FeedbackSource::new())),
                    check,
                    effect,
                    control,
                ));
                // Turn the {node} into a {JSCreateArray} call.
                NodeProperties::replace_effect_input(node, effect.to_node_ptr(), 0);
                // TODO(jgruber): What we really want to check here is the layout of
                // create_array, not JSConstructNode. Coincidentally, the new_target_index
                // also 1 there.
                node.replace_input(JSConstructNode::new_target_index(), array_function);
                node.remove_input(JSCallOrConstructNode::feedback_vector_index(&n));
                NodeProperties::change_op(
                    node,
                    self.javascript().create_array(
                        arity as usize,
                        OptionalAllocationSiteRef::from_ref_allocation_site_ref(
                            Ptr::to(&mut feedback_target.arrow()).arrow().as_allocation_site(),
                        ),
                        Ptr::to(&mut FeedbackSource::new()),
                    ),
                );
                return Reducer::changed(node);
            } else if feedback_target.has_value()
                && !HeapObjectMatcher::new(new_target).has_resolved_value()
                && Ptr::to(&mut feedback_target.arrow()).arrow().map(self.broker()).is_constructor()
            {
                let new_target_feedback =
                    self.jsgraph().constant_no_hole_object_ref(feedback_target.deref().base, self.broker());
                // Check that the {new_target} is still the {new_target_feedback}.
                let check = self.graph().new_node_with_2_nodes(
                    self.simplified().reference_equal(),
                    new_target,
                    new_target_feedback,
                );
                effect.assign(self.graph().new_node_effect_node_control(
                    self.simplified().check_if(DeoptimizeReason::WrongCallTarget, Ptr::to(&mut FeedbackSource::new())),
                    check,
                    effect,
                    control,
                ));
                // Specialize the JSConstruct node to the {new_target_feedback}.
                node.replace_input(JSConstructNode::new_target_index(), new_target_feedback);
                NodeProperties::replace_effect_input(node, effect.to_node_ptr(), 0);
                if target == new_target {
                    node.replace_input(JSConstructNode::target_index(), new_target_feedback);
                }
                // Try to further reduce the JSConstruct {node}.
                return Reducer::changed(node).followed_by(self.reduce_js_construct(node));
            }
        }
        // Try to specialize JSConstruct {node}s with constant {target}s.
        let m = HeapObjectMatcher::new(target);
        if m.has_resolved_value() {
            let target_ref = m.ref_(self.broker());
            // Raise a type_error if the {target} is not a constructor.
            if !target_ref.map(self.broker()).is_constructor() {
                NodeProperties::replace_value_inputs(node, target);
                NodeProperties::change_op(
                    node,
                    self.javascript().call_runtime(FunctionId::ThrowConstructedNonConstructable),
                );
                return Reducer::changed(node);
            }
            if target_ref.is_js_function() {
                let function = target_ref.as_js_function();
                // Do not reduce constructors with break points.
                // If this state changes during background compilation, the compilation
                // job will be aborted from the main thread (see
                // Debug::prepare_function_for_debug_execution()).
                let sfi = function.shared(self.broker());
                if sfi.has_break_info(self.broker()) {
                    return Reducer::no_change();
                }
                // Don't inline cross native context.
                if !function.native_context(self.broker()).equals(self.native_context().base.base.base) {
                    return Reducer::no_change();
                }
                // Check for known builtin functions.
                let builtin: Builtin = if sfi.has_builtin_id() { sfi.builtin_id() } else { builtin::NoBuiltinId };
                match builtin {
                    builtin::ArrayConstructor => {
                        // Turn the {node} into a {JSCreateArray} call.
                        // TODO(bmeurer): Deal with Array subclasses here.
                        // TODO(jgruber): What we really want to check here is the layout of
                        // create_array, not JSConstructNode. Coincidentally, the
                        // new_target_index also 1 there. Also, there's no point in the
                        // replace_input call below since it replaces new_target with itself.
                        node.replace_input(JSConstructNode::new_target_index(), new_target);
                        node.remove_input(JSCallOrConstructNode::feedback_vector_index(&n));
                        NodeProperties::change_op(
                            node,
                            self.javascript().create_array(
                                arity as usize,
                                OptionalAllocationSiteRef::from_nullopt_t(NULLOPT),
                                p.feedback(),
                            ),
                        );
                        return Reducer::changed(node);
                    }
                    builtin::ObjectConstructor => {
                        // If no value is passed, we can immediately lower to a simple
                        // JSCreate and don't need to do any massaging of the {node}.
                        if arity == 0 {
                            node.remove_input(JSCallOrConstructNode::feedback_vector_index(&n));
                            NodeProperties::change_op(node, self.javascript().create());
                            return Reducer::changed(node);
                        }
                        // If {target} is not the same as {new_target} (i.e. the Object
                        // constructor), {value} will be ignored and therefore we can lower
                        // to {JSCreate}. See https://tc39.es/ecma262/#sec-object-value.
                        let mnew_target = HeapObjectMatcher::new(new_target);
                        if mnew_target.has_resolved_value()
                            && !mnew_target.ref_(self.broker()).equals(function.base.base.base.base)
                        {
                            // Drop the value inputs.
                            node.remove_input(JSCallOrConstructNode::feedback_vector_index(&n));
                            let mut i = n.argument_count().wrapping_sub(1);
                            while i >= 0 {
                                node.remove_input(JSCallOrConstructNode::argument_index(i));
                                i -= 1;
                            }
                            NodeProperties::change_op(node, self.javascript().create());
                            return Reducer::changed(node);
                        }
                    }
                    builtin::PromiseConstructor => return self.reduce_promise_constructor(node),
                    builtin::StringConstructor => return self.reduce_string_constructor(node, function),
                    builtin::TypedArrayConstructor => {
                        return self.reduce_typed_array_constructor(node, function.shared(self.broker()));
                    }
                    _ => {}
                }
            } else if target_ref.is_js_bound_function() {
                let function = target_ref.as_js_bound_function();
                let bound_target_function = function.bound_target_function(self.broker());
                let bound_arguments = function.bound_arguments(self.broker());
                let bound_arguments_length = bound_arguments.length();
                // TODO(jgruber): Inline this block below once try_get is guaranteed to
                // succeed.
                rt::object!(SmallVector<Ptr<Node>, 16>, args = <SmallVector<Ptr<Node>, 16>>::construct());
                for i in 0..bound_arguments_length {
                    let maybe_arg = bound_arguments.try_get(self.broker(), i);
                    if !maybe_arg.has_value() {
                        if self.broker().tracing_enabled() {
                            rt::object!(t = StdoutStream::construct());
                            rt::object!(string, t_2 = self.broker().trace());
                            shl::<_, 2>(
                                shl_2(
                                    shl::<_, 2>(
                                        shl::<_, 38>(
                                            shl::<_, 3>(
                                                shl::<_, 15>(
                                                    shl::<_, 9>(
                                                        shl_string_2(t, t_2),
                                                        Ptr::new(rt::literal(b"Missing \0")),
                                                    ),
                                                    Ptr::new(rt::literal(b"bound argument\0")),
                                                ),
                                                Ptr::new(rt::literal(b" (\0")),
                                            ),
                                            Ptr::new(rt::literal(b"../../src/compiler/js-call-reducer.cc\0")),
                                        ),
                                        Ptr::new(rt::literal(b":\0")),
                                    ),
                                    6270,
                                ),
                                Ptr::new(rt::literal(b")\0")),
                            )
                            .cast::<ostream>()
                            .shl(Some(endl_plain));
                        }
                        return Reducer::no_change();
                    }
                    args.emplace_back(Ptr::to(
                        &mut self.jsgraph().constant_no_hole_object_ref(maybe_arg.value_object_ref(), self.broker()),
                    ));
                }
                // Patch {node} to use [[BoundTargetFunction]].
                node.replace_input(
                    JSConstructNode::target_index(),
                    self.jsgraph().constant_no_hole_object_ref(bound_target_function.base.base, self.broker()),
                );
                // Patch {node} to use [[BoundTargetFunction]]
                // as new.target if {new_target} equals {target}.
                if target == new_target {
                    node.replace_input(
                        JSConstructNode::new_target_index(),
                        self.jsgraph().constant_no_hole_object_ref(bound_target_function.base.base, self.broker()),
                    );
                } else {
                    node.replace_input(
                        JSConstructNode::new_target_index(),
                        self.graph().new_node_with_3_nodes(
                            self.common().select(
                                MachineRepresentation::Tagged,
                                BranchHint::None,
                                BranchSemantics::Unspecified,
                            ),
                            self.graph().new_node_with_2_nodes(self.simplified().reference_equal(), target, new_target),
                            self.jsgraph().constant_no_hole_object_ref(bound_target_function.base.base, self.broker()),
                            new_target,
                        ),
                    );
                }
                // Insert the [[BoundArguments]] for {node}.
                for i in 0..bound_arguments_length {
                    node.insert_input(
                        self.graph().zone(),
                        JSCallOrConstructNode::argument_index(i as i32),
                        *args.index_mut(i as usize),
                    );
                    arity = arity.wrapping_add(1);
                }
                // Update the JSConstruct operator on {node}.
                NodeProperties::change_op(
                    node,
                    self.javascript().construct_u32(
                        JSCallOrConstructNode::arity_for_argc(arity) as u32,
                        p.frequency(),
                        Ptr::to(&mut FeedbackSource::new()),
                    ),
                );
                // Try to further reduce the JSConstruct {node}.
                return Reducer::changed(node).followed_by(self.reduce_js_construct(node));
            }
            // TODO(bmeurer): Also support optimizing proxies here.
        }
        // If {target} is the result of a JSCreateBoundFunction operation,
        // we can just fold the construction and construct the bound target
        // function directly instead.
        if matches!(target.opcode(), IrOpcodeValue::JSCreateBoundFunction) {
            let bound_target_function = NodeProperties::get_value_input(target, 0);
            let bound_arguments_length = create_bound_function_parameters_of(target.op()).arity() as u32;
            // Patch the {node} to use [[BoundTargetFunction]].
            node.replace_input(JSConstructNode::target_index(), bound_target_function);
            // Patch {node} to use [[BoundTargetFunction]]
            // as new.target if {new_target} equals {target}.
            if target == new_target {
                node.replace_input(JSConstructNode::new_target_index(), bound_target_function);
            } else {
                node.replace_input(
                    JSConstructNode::new_target_index(),
                    self.graph().new_node_with_3_nodes(
                        self.common().select(
                            MachineRepresentation::Tagged,
                            BranchHint::None,
                            BranchSemantics::Unspecified,
                        ),
                        self.graph().new_node_with_2_nodes(self.simplified().reference_equal(), target, new_target),
                        bound_target_function,
                        new_target,
                    ),
                );
            }
            // Insert the [[BoundArguments]] for {node}.
            for i in 0..bound_arguments_length {
                let value = NodeProperties::get_value_input(target, 2u32.wrapping_add(i) as i32);
                node.insert_input(self.graph().zone(), JSCallOrConstructNode::argument_index(i as i32), value);
                arity = arity.wrapping_add(1);
            }
            // Update the JSConstruct operator on {node}.
            NodeProperties::change_op(
                node,
                self.javascript().construct_u32(
                    JSCallOrConstructNode::arity_for_argc(arity) as u32,
                    p.frequency(),
                    Ptr::to(&mut FeedbackSource::new()),
                ),
            );
            // Try to further reduce the JSConstruct {node}.
            return Reducer::changed(node).followed_by(self.reduce_js_construct(node));
        }
        Reducer::no_change()
    }

    /// https://tc39.es/ecma262/#sec-string.prototype.indexof
    /// https://tc39.es/ecma262/#sec-string.prototype.includes
    pub unsafe fn reduce_string_prototype_index_of_includes(
        &self,
        node: Ptr<Node>,
        variant: StringIndexOfIncludesVariant,
    ) -> Reduction {
        let n = JSCallNode::new(node);
        let p = n.parameters();
        if !matches!(p.speculation_mode(), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        let effect = n.base.base.effect();
        let control = n.base.base.control();
        if n.argument_count() > 0 {
            let receiver = n.receiver().to_node_ptr();
            let new_receiver = effect.assign(self.graph().new_node_effect_node_control(
                self.simplified().check_string(p.feedback()),
                receiver,
                effect,
                control,
            ));
            let search_string = JSCallOrConstructNode::argument(&n, 0).to_node_ptr();
            let new_search_string = effect.assign(self.graph().new_node_effect_node_control(
                self.simplified().check_string(p.feedback()),
                search_string,
                effect,
                control,
            ));
            let mut new_position = get_argument_or_zero_if_undefined(n.p(), 1, self.jsgraph());
            if n.argument_count() > 1 {
                new_position = effect.assign(self.graph().new_node_effect_node_control(
                    self.simplified().check_smi(p.feedback()),
                    new_position,
                    effect,
                    control,
                ));
                let receiver_length = self.graph().new_node_with_node(self.simplified().string_length(), new_receiver);
                new_position = self.graph().new_node_with_2_nodes(
                    self.simplified().number_min(),
                    self.graph().new_node(self.simplified().number_max(), new_position, self.jsgraph().zero_constant()),
                    receiver_length,
                );
            }
            NodeProperties::replace_effect_input(node, effect.to_node_ptr(), 0);
            self.relax_effects_and_controls(node);
            node.replace_input(0, new_receiver);
            node.replace_input(1, new_search_string);
            node.replace_input(2, new_position);
            node.trim_input_count(3);
            NodeProperties::change_op(node, self.simplified().string_index_of());
            if matches!(variant, StringIndexOfIncludesVariant::IndexOf) {
                return Reducer::changed(node);
            } else {
                rt::dcheck!(matches!(variant, StringIndexOfIncludesVariant::Includes));
                let result = self.graph().new_node_with_node(
                    self.simplified().boolean_not(),
                    self.graph().new_node_with_2_nodes(
                        self.simplified().number_equal(),
                        node,
                        self.jsgraph().smi_constant(-1),
                    ),
                );
                return AdvancedReducer::replace(result);
            }
        }
        Reducer::no_change()
    }

    /// https://tc39.es/ecma262/#sec-string.prototype.substring
    pub unsafe fn reduce_string_prototype_substring(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        let p = n.parameters();
        if n.argument_count() < 1 {
            return Reducer::no_change();
        }
        if !matches!(p.speculation_mode(), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        rt::object!(a = JSCallReducerAssembler::construct(self.p(), node, Ptr::null(), Ptr::null()));
        let subgraph = a.reduce_string_prototype_substring().to_node_ptr();
        self.replace_with_subgraph(a, subgraph)
    }

    /// https://tc39.es/ecma262/#sec-string.prototype.slice
    pub unsafe fn reduce_string_prototype_slice(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        let p = n.parameters();
        if n.argument_count() < 1 {
            return Reducer::no_change();
        }
        if !matches!(p.speculation_mode(), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        rt::object!(a = JSCallReducerAssembler::construct(self.p(), node, Ptr::null(), Ptr::null()));
        let subgraph = a.reduce_string_prototype_slice().to_node_ptr();
        self.replace_with_subgraph(a, subgraph)
    }

    /// https://tc39.es/ecma262/#sec-string.prototype.substr
    pub unsafe fn reduce_string_prototype_substr(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        let p = n.parameters();
        if n.argument_count() < 1 {
            return Reducer::no_change();
        }
        if !matches!(p.speculation_mode(), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        let effect = n.base.base.effect();
        let control = n.base.base.control();
        let mut receiver = n.receiver().to_node_ptr();
        let mut start = JSCallOrConstructNode::argument(&n, 0).to_node_ptr();
        let mut end = JSCallOrConstructNode::argument_or_undefined(&n, 1, self.jsgraph()).to_node_ptr();
        receiver = effect.assign(self.graph().new_node_effect_node_control(
            self.simplified().check_string(p.feedback()),
            receiver,
            effect,
            control,
        ));
        start = effect.assign(self.graph().new_node_effect_node_control(
            self.simplified().check_smi(p.feedback()),
            start,
            effect,
            control,
        ));
        let length = self.graph().new_node_with_node(self.simplified().string_length(), receiver);
        // Replace {end} argument with {length} if it is undefined.
        let check =
            self.graph().new_node(self.simplified().reference_equal(), end, self.jsgraph().undefined_constant());
        let branch = self.graph().new_node_control_node(
            self.common().branch(BranchHint::False, BranchSemantics::Unspecified),
            check,
            control,
        );
        let if_true = self.graph().new_node_with_node(self.common().if_true(), branch);
        let mut etrue = effect.to_node_ptr();
        let vtrue = length;
        let if_false = self.graph().new_node_with_node(self.common().if_false(), branch);
        let mut efalse = effect.to_node_ptr();
        efalse = self.graph().new_node_with_3_nodes(self.simplified().check_smi(p.feedback()), end, efalse, if_false);
        let vfalse = efalse;
        control.assign(self.graph().new_node_with_2_nodes(self.common().merge(2), if_true, if_false));
        effect.assign(self.graph().new_node_node_control_node(self.common().effect_phi(2), etrue, efalse, control));
        end = self.graph().new_node_node_control_node(
            self.common().phi(MachineRepresentation::Tagged, 2),
            vtrue,
            vfalse,
            control,
        );
        let mut init_start = self.graph().new_node_with_3_nodes(
            self.common().select(MachineRepresentation::Tagged, BranchHint::False, BranchSemantics::Unspecified),
            self.graph().new_node(self.simplified().number_less_than(), start, self.jsgraph().zero_constant()),
            self.graph().new_node(
                self.simplified().number_max(),
                self.graph().new_node_with_2_nodes(self.simplified().number_add(), length, start),
                self.jsgraph().zero_constant(),
            ),
            start,
        );
        // The select above guarantees that initStart is non-negative, but
        // our typer can't figure that out yet.
        init_start = effect.assign(self.graph().new_node_effect_node_control(
            self.common().type_guard(Type::unsigned_small()),
            init_start,
            effect,
            control,
        ));
        let result_length = self.graph().new_node_with_2_nodes(
            self.simplified().number_min(),
            self.graph().new_node(self.simplified().number_max(), end, self.jsgraph().zero_constant()),
            self.graph().new_node_with_2_nodes(self.simplified().number_subtract(), length, init_start),
        );
        // The select below uses {resultLength} only if {resultLength > 0},
        // but our typer can't figure that out yet.
        let to = effect.assign(self.graph().new_node_effect_node_control(
            self.common().type_guard(Type::unsigned_small()),
            self.graph().new_node_with_2_nodes(self.simplified().number_add(), init_start, result_length),
            effect,
            control,
        ));
        // Return empty string if {from} is smaller than {to}.
        let check = self.graph().new_node_node_operator_t_node(
            self.simplified().number_less_than(),
            self.jsgraph().zero_constant(),
            result_length,
        );
        let branch = self.graph().new_node_control_node(
            self.common().branch(BranchHint::True, BranchSemantics::Unspecified),
            check,
            control,
        );
        let if_true = self.graph().new_node_with_node(self.common().if_true(), branch);
        let mut etrue = effect.to_node_ptr();
        etrue = self.graph().new_node_with_5_nodes(
            self.simplified().string_substring(),
            receiver,
            init_start,
            to,
            etrue,
            if_true,
        );
        let vtrue = etrue;
        let if_false = self.graph().new_node_with_node(self.common().if_false(), branch);
        let mut efalse = effect.to_node_ptr();
        let vfalse = self.jsgraph().empty_string_constant().to_node_ptr();
        control.assign(self.graph().new_node_with_2_nodes(self.common().merge(2), if_true, if_false));
        effect.assign(self.graph().new_node_node_control_node(self.common().effect_phi(2), etrue, efalse, control));
        let result_string = self.graph().new_node_node_control_node(
            self.common().phi(MachineRepresentation::Tagged, 2),
            vtrue,
            vfalse,
            control,
        );
        self.replace_with_value(node, result_string, effect.to_node_ptr(), control.to_node_ptr());
        AdvancedReducer::replace(result_string)
    }

    pub unsafe fn reduce_js_construct_with_array_like(&self, node: Ptr<Node>) -> Reduction {
        let n = JSConstructWithArrayLikeNode::new(node);
        let p = n.parameters();
        let arraylike_index = JSCallOrConstructNode::last_argument_index(&n);
        // DCHECK_EQ(n.argument_count(), 1);  // The arraylike object.
        self.reduce_call_or_construct_with_array_like_or_spread(
            node,
            n.argument_count(),
            arraylike_index,
            p.frequency(),
            p.feedback(),
            SpeculationMode::DisallowSpeculation,
            CallFeedbackRelation::Target,
            n.target().to_node_ptr(),
            n.base.base.effect(),
            n.base.base.control(),
        )
    }

    pub unsafe fn reduce_js_construct_with_spread(&self, node: Ptr<Node>) -> Reduction {
        let n = JSConstructWithSpreadNode::new(node);
        let p = n.parameters();
        let spread_index = JSCallOrConstructNode::last_argument_index(&n);
        // DCHECK_GE(n.argument_count(), 1);  // At least the spread.
        self.reduce_call_or_construct_with_array_like_or_spread(
            node,
            n.argument_count(),
            spread_index,
            p.frequency(),
            p.feedback(),
            SpeculationMode::DisallowSpeculation,
            CallFeedbackRelation::Target,
            n.target().to_node_ptr(),
            n.base.base.effect(),
            n.base.base.control(),
        )
    }

    pub unsafe fn reduce_js_construct_forward_all_args(&self, node: Ptr<Node>) -> Reduction {
        let n = JSConstructForwardAllArgsNode::new(node);
        // DCHECK_EQ(n.argument_count(), 0);
        // If this frame is not being inlined, JSConstructForwardAllArgs will be
        // lowered later in JSGenericLowering to a builtin call.
        let mut frame_state = n.base.base.frame_state();
        if !matches!(frame_state.outer_frame_state().opcode(), IrOpcodeValue::FrameState) {
            return Reducer::no_change();
        }
        // Hook up the arguments directly when forwarding arguments of inlined frames.
        let outer_state = FrameState::new(frame_state.outer_frame_state());
        let outer_info = *outer_state.frame_state_info();
        if matches!(outer_info.type_(), FrameStateType::InlinedExtraArguments) {
            frame_state = outer_state;
        }
        if matches!(frame_state.parameters().opcode(), IrOpcodeValue::DeadValue) {
            return Reducer::no_change();
        }
        let mut argc: i32 = 0;
        let parameters_access = StateValuesAccess::new(frame_state.parameters());
        let it = parameters_access.begin_without_receiver();
        while !it.done() {
            rt::dcheck!(!it.node().is_null());
            node.insert_input(self.graph().zone(), JSCallOrConstructNode::argument_index(argc), it.node());
            argc = argc.wrapping_add(1);
            it.inc();
        }
        let p = n.parameters();
        NodeProperties::change_op(
            node,
            self.javascript().construct_u32(
                JSCallOrConstructNode::arity_for_argc(argc) as u32,
                p.frequency(),
                p.feedback(),
            ),
        );
        self.check_if_constructor(node);
        Reducer::changed(node).followed_by(self.reduce_js_construct(node))
    }

    pub unsafe fn reduce_return_receiver(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        let receiver = n.receiver().to_node_ptr();
        self.replace_with_value(node, receiver, Ptr::null(), Ptr::null());
        AdvancedReducer::replace(receiver)
    }

    pub unsafe fn reduce_for_insufficient_feedback(&self, node: Ptr<Node>, reason: DeoptimizeReason) -> Reduction {
        rt::dcheck!(
            matches!(node.opcode(), IrOpcodeValue::JSCall)
                || matches!(node.opcode(), IrOpcodeValue::JSCallWithSpread)
                || matches!(node.opcode(), IrOpcodeValue::JSCallWithArrayLike)
                || matches!(node.opcode(), IrOpcodeValue::JSConstruct)
                || matches!(node.opcode(), IrOpcodeValue::JSConstructWithSpread)
                || matches!(node.opcode(), IrOpcodeValue::JSConstructWithArrayLike)
        );
        if bitand_4(self.flags(), JSCallReducerFlag::BailoutOnUninitialized).not() {
            return Reducer::no_change();
        }
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let frame_state = NodeProperties::find_frame_state_before(node, self.jsgraph().dead());
        let deoptimize = self.graph().new_node_with_3_nodes(
            self.common().deoptimize(reason, Ptr::to(&mut FeedbackSource::new())),
            frame_state,
            effect,
            control,
        );
        self.merge_control_to_end(self.graph(), self.common(), deoptimize);
        node.trim_input_count(0);
        NodeProperties::change_op(node, self.common().dead());
        Reducer::changed(node)
    }

    pub unsafe fn load_receiver_elements_kind(
        &self,
        receiver: Ptr<Node>,
        effect: Ptr<Effect>,
        control: Control,
    ) -> Ptr<Node> {
        let mut effect_node = effect.to_node_ptr();
        effect_node = self.graph().new_node_node_control_node(
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_map(
                WriteBarrierKind::MapWriteBarrier,
                SharedFlag::new(false),
            ))),
            receiver,
            effect_node,
            control,
        );
        let receiver_map = effect_node;
        effect_node = self.graph().new_node_node_control_node(
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_map_bit_field2())),
            receiver_map,
            effect_node,
            control,
        );
        let receiver_bit_field2 = effect_node;
        let receiver_elements_kind = self.graph().new_node_with_2_nodes(
            self.simplified().number_shift_right_logical(),
            self.graph().new_node_with_2_nodes(
                self.simplified().number_bitwise_and(),
                receiver_bit_field2,
                self.jsgraph().constant_no_hole(BitField::<ElementsKind, 2, 6, u8>::MASK_ELEMENTS_KIND as f64),
            ),
            self.jsgraph().constant_no_hole(BIT_FIELD_SHIFT_2 as f64),
        );
        effect.assign(effect_node);
        receiver_elements_kind
    }

    pub unsafe fn check_if_elements_kind(
        &self,
        receiver_elements_kind: Ptr<Node>,
        kind: ElementsKind,
        control: Ptr<Node>,
        if_true: Ptr<Ptr<Node>>,
        if_false: Ptr<Ptr<Node>>,
    ) {
        let is_packed_kind = self.graph().new_node_with_2_nodes(
            self.simplified().number_equal(),
            receiver_elements_kind,
            self.jsgraph().constant_no_hole(get_packed_elements_kind(kind) as u8 as f64),
        );
        let packed_branch = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            is_packed_kind,
            control,
        );
        let if_packed = self.graph().new_node_with_node(self.common().if_true(), packed_branch);
        if is_holey_elements_kind(kind) {
            let if_not_packed = self.graph().new_node_with_node(self.common().if_false(), packed_branch);
            let is_holey_kind = self.graph().new_node_with_2_nodes(
                self.simplified().number_equal(),
                receiver_elements_kind,
                self.jsgraph().constant_no_hole(get_holey_elements_kind(kind) as u8 as f64),
            );
            let holey_branch = self.graph().new_node_with_2_nodes(
                self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
                is_holey_kind,
                if_not_packed,
            );
            let if_holey = self.graph().new_node_with_node(self.common().if_true(), holey_branch);
            let if_not_packed_not_holey = self.graph().new_node_with_node(self.common().if_false(), holey_branch);
            *if_true.m() = self.graph().new_node_with_2_nodes(self.common().merge(2), if_packed, if_holey);
            *if_false.m() = if_not_packed_not_holey;
        } else {
            *if_true.m() = if_packed;
            *if_false.m() = self.graph().new_node_with_node(self.common().if_false(), packed_branch);
        }
    }

    /// ES6 section 23.1.3.1 Array.prototype.at ( )
    pub unsafe fn reduce_array_prototype_at(&self, node: Ptr<Node>) -> Reduction {
        if !V8_FLAGS.turbo_inline_array_builtins.to_value() {
            return Reducer::no_change();
        }
        let n = JSCallNode::new(node);
        let p = n.parameters();
        if !matches!(p.speculation_mode(), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        let receiver = n.receiver().to_node_ptr();
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        rt::object!(inference = MapInference::construct(self.broker(), receiver, effect));
        if !inference.have_maps() {
            return Reducer::no_change();
        }
        // Collecting maps, and checking if a fallback builtin call will be required
        // (it is required if at least one map doesn't support fast array iteration).
        let maps = ZoneVector::<MapRef>::new(self.broker().zone());
        let mut needs_fallback_builtin_call = false;
        let range = inference.get_maps();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let map = begin.deref();
            if map.supports_fast_array_iteration(self.broker()) {
                maps.push_back_copy(map.p());
            } else {
                needs_fallback_builtin_call = true;
            }
            begin.inc();
        }
        inference.rely_on_maps_prefer_stability(self.dependencies(), self.jsgraph(), effect.p(), control, p.feedback());
        if maps.empty() {
            // No map in the feedback supports fast iteration. Keeping the builtin call.
            return Reducer::no_change();
        }
        if !self.dependencies().depend_on_no_elements_protector() {
            return Reducer::no_change();
        }
        rt::object!(a = IteratingArrayBuiltinReducerAssembler::construct(self.p(), node));
        a.initialize_effect_control(effect.to_node_ptr(), control.to_node_ptr());
        let subgraph: TNode<Object> = {
            rt::local!(t, ZoneVector<MapRef>);
            a.reduce_array_prototype_at(
                {
                    t.construct_copy(maps.p());
                    t
                },
                needs_fallback_builtin_call,
            )
        };
        self.replace_with_subgraph(a.cast(), subgraph.to_node_ptr())
    }

    /// ES6 section 22.1.3.18 Array.prototype.push ( )
    /// Inlined even with --no-turbo-inline-array-builtins, which gates the iterating
    /// array builtins; push is hot enough to always be worth inlining.
    pub unsafe fn reduce_array_prototype_push(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        let p = n.parameters();
        if !matches!(p.speculation_mode(), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        let receiver = n.receiver().to_node_ptr();
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        rt::object!(inference = MapInference::construct(self.broker(), receiver, effect));
        if !inference.have_maps() {
            return Reducer::no_change();
        }
        let receiver_maps = inference.get_maps();
        rt::scoped!(vector<ElementsKind, allocator<ElementsKind>>, kinds = vector::<ElementsKind, allocator<ElementsKind>>::new());
        if !can_inline_array_resizing_builtin(self.broker(), receiver_maps, kinds.p(), true) {
            return inference.no_change();
        }
        if !self.dependencies().depend_on_no_elements_protector() {
            return inference.no_change();
        }
        inference.rely_on_maps_prefer_stability(self.dependencies(), self.jsgraph(), effect.p(), control, p.feedback());
        rt::object!(a = IteratingArrayBuiltinReducerAssembler::construct(self.p(), node));
        a.initialize_effect_control(effect.to_node_ptr(), control.to_node_ptr());
        let subgraph = TNode::<Object>::from_t_node_number(a.reduce_array_prototype_push(inference));
        self.replace_with_subgraph(a.cast(), subgraph.to_node_ptr())
    }

    /// ES6 section 22.1.3.17 Array.prototype.pop ( )
    pub unsafe fn reduce_array_prototype_pop(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        let p = n.parameters();
        if !matches!(p.speculation_mode(), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        let receiver = n.receiver().to_node_ptr();
        rt::object!(inference = MapInference::construct(self.broker(), receiver, effect));
        if !inference.have_maps() {
            return Reducer::no_change();
        }
        let receiver_maps = inference.get_maps();
        rt::scoped!(vector<ElementsKind, allocator<ElementsKind>>, kinds = vector::<ElementsKind, allocator<ElementsKind>>::new());
        if !can_inline_array_resizing_builtin(self.broker(), receiver_maps, kinds.p(), false) {
            return inference.no_change();
        }
        if !self.dependencies().depend_on_no_elements_protector() {
            return inference.no_change();
        }
        inference.rely_on_maps_prefer_stability(self.dependencies(), self.jsgraph(), effect.p(), control, p.feedback());
        rt::scoped!(
            vector<Ptr<Node>, allocator<Ptr<Node>>>,
            controls_to_merge = vector::<Ptr<Node>, allocator<Ptr<Node>>>::new()
        );
        rt::scoped!(
            vector<Ptr<Node>, allocator<Ptr<Node>>>,
            effects_to_merge = vector::<Ptr<Node>, allocator<Ptr<Node>>>::new()
        );
        rt::scoped!(
            vector<Ptr<Node>, allocator<Ptr<Node>>>,
            values_to_merge = vector::<Ptr<Node>, allocator<Ptr<Node>>>::new()
        );
        let mut value = self.jsgraph().undefined_constant().to_node_ptr();
        let receiver_elements_kind = self.load_receiver_elements_kind(receiver, effect.p(), control);
        let mut next_control = control.to_node_ptr();
        let next_effect = effect.to_node_ptr();
        let mut i: usize = 0;
        while i < kinds.size() {
            let kind = *kinds.index_mut(i);
            control.assign(next_control);
            effect.assign(next_effect);
            // We do not need branch for the last elements kind.
            if i != kinds.size().wrapping_sub(1) {
                let mut control_node = control.to_node_ptr();
                self.check_if_elements_kind(
                    receiver_elements_kind,
                    kind,
                    control_node,
                    control_node.p(),
                    next_control.p(),
                );
                control.assign(control_node);
            }
            // Load the "length" property of the {receiver}.
            let length = effect.assign(self.graph().new_node_effect_node_control(
                self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_js_array_length_with_elements_kind(kind))),
                receiver,
                effect,
                control,
            ));
            // Check if the {receiver} has any elements.
            let check = self.graph().new_node(self.simplified().number_equal(), length, self.jsgraph().zero_constant());
            let branch = self.graph().new_node_control_node(
                self.common().branch(BranchHint::False, BranchSemantics::Unspecified),
                check,
                control,
            );
            let if_true = self.graph().new_node_with_node(self.common().if_true(), branch);
            let etrue = effect.to_node_ptr();
            let vtrue = self.jsgraph().undefined_constant().to_node_ptr();
            let if_false = self.graph().new_node_with_node(self.common().if_false(), branch);
            let mut efalse = effect.to_node_ptr();
            // TODO(turbofan): We should trim the backing store if the capacity is too
            // big, as implemented in elements.cc:ElementsAccessorBase::SetLengthImpl.

            // Load the elements backing store from the {receiver}.
            efalse = self.graph().new_node_with_3_nodes(
                self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_js_object_elements())),
                receiver,
                efalse,
                if_false,
            );
            let mut elements = efalse;
            // Ensure that we aren't popping from a copy-on-write backing store.
            if is_smi_or_object_elements_kind(kind) {
                efalse = self.graph().new_node_with_4_nodes(
                    self.simplified().ensure_writable_fast_elements(),
                    receiver,
                    elements,
                    efalse,
                    if_false,
                );
                elements = efalse;
            }
            // Compute the new {length}.
            let mut new_length =
                self.graph().new_node(self.simplified().number_subtract(), length, self.jsgraph().one_constant());
            if FlagValues::TURBO_TYPER_HARDENING.to_value() {
                efalse = self.graph().new_node_with_4_nodes(
                    self.simplified().check_bounds(
                        p.feedback(),
                        BytecodeGraphBuilderFlags::from_flag(check_bounds_flag::ABORT_ON_OUT_OF_BOUNDS),
                    ),
                    new_length,
                    length,
                    efalse,
                    if_false,
                );
                new_length = efalse;
            }
            // Store the new {length} to the {receiver}.
            efalse = self.graph().new_node_with_4_nodes(
                self.simplified()
                    .store_field(Ptr::to(&mut AccessBuilder::for_js_array_length_with_elements_kind(kind)), true),
                receiver,
                new_length,
                efalse,
                if_false,
            );
            // Load the last entry from the {elements}.
            efalse = self.graph().new_node_with_4_nodes(
                self.simplified().load_element(Ptr::to(&mut AccessBuilder::for_fixed_array_element_with_kind(kind))),
                elements,
                new_length,
                efalse,
                if_false,
            );
            let vfalse = efalse;
            // Store a hole to the element we just removed from the {receiver}.
            efalse = self.graph().new_node_node_hole(
                self.simplified().store_element(Ptr::to(&mut AccessBuilder::for_fixed_array_element_with_kind(
                    get_holey_elements_kind(kind),
                ))),
                elements,
                new_length,
                self.jsgraph().the_hole_constant(),
                efalse,
                if_false,
            );
            control.assign(self.graph().new_node_with_2_nodes(self.common().merge(2), if_true, if_false));
            effect.assign(self.graph().new_node_node_control_node(self.common().effect_phi(2), etrue, efalse, control));
            value = self.graph().new_node_node_control_node(
                self.common().phi(MachineRepresentation::Tagged, 2),
                vtrue,
                vfalse,
                control,
            );
            // Convert the hole to undefined. Do this last, so that we can optimize
            // conversion operator via some smart strength reduction in many cases.
            if is_holey_elements_kind(kind) {
                value = self.graph().new_node_with_node(self.simplified().convert_tagged_hole_to_undefined(), value);
            }
            controls_to_merge.push_back_move(control.to_node_ptr());
            effects_to_merge.push_back_move(effect.to_node_ptr());
            values_to_merge.push_back_copy(value);
            i += 1;
        }
        if controls_to_merge.size() > 1 {
            let count = controls_to_merge.size() as i32;
            control.assign(self.graph().new_node_with_input_count(
                self.common().merge(count),
                count,
                controls_to_merge.front_mut(),
                false,
            ));
            effects_to_merge.push_back_move(control.to_node_ptr());
            effect.assign(self.graph().new_node_with_input_count(
                self.common().effect_phi(count),
                count.wrapping_add(1),
                effects_to_merge.front_mut(),
                false,
            ));
            values_to_merge.push_back_move(control.to_node_ptr());
            value = self.graph().new_node_with_input_count(
                self.common().phi(MachineRepresentation::Tagged, count),
                count.wrapping_add(1),
                values_to_merge.front_mut(),
                false,
            );
        }
        self.replace_with_value(node, value, effect.to_node_ptr(), control.to_node_ptr());
        AdvancedReducer::replace(value)
    }

    /// ES6 section 22.1.3.22 Array.prototype.shift ( )
    /// Currently disabled. See https://crbug.com/v8/14409
    pub unsafe fn reduce_array_prototype_shift(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        let p = n.parameters();
        if !matches!(p.speculation_mode(), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        let target = n.target().to_node_ptr();
        let receiver = n.receiver().to_node_ptr();
        let context = n.base.base.context().to_node_ptr();
        let frame_state = n.base.base.frame_state();
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        rt::object!(inference = MapInference::construct(self.broker(), receiver, effect));
        if !inference.have_maps() {
            return Reducer::no_change();
        }
        let receiver_maps = inference.get_maps();
        rt::scoped!(vector<ElementsKind, allocator<ElementsKind>>, kinds = vector::<ElementsKind, allocator<ElementsKind>>::new());
        if !can_inline_array_resizing_builtin(self.broker(), receiver_maps, kinds.p(), false) {
            return inference.no_change();
        }
        if !self.dependencies().depend_on_no_elements_protector() {
            return inference.no_change();
        }
        inference.rely_on_maps_prefer_stability(self.dependencies(), self.jsgraph(), effect.p(), control, p.feedback());
        rt::scoped!(
            vector<Ptr<Node>, allocator<Ptr<Node>>>,
            controls_to_merge = vector::<Ptr<Node>, allocator<Ptr<Node>>>::new()
        );
        rt::scoped!(
            vector<Ptr<Node>, allocator<Ptr<Node>>>,
            effects_to_merge = vector::<Ptr<Node>, allocator<Ptr<Node>>>::new()
        );
        rt::scoped!(
            vector<Ptr<Node>, allocator<Ptr<Node>>>,
            values_to_merge = vector::<Ptr<Node>, allocator<Ptr<Node>>>::new()
        );
        let mut value = self.jsgraph().undefined_constant().to_node_ptr();
        let receiver_elements_kind = self.load_receiver_elements_kind(receiver, effect.p(), control);
        let mut next_control = control.to_node_ptr();
        let next_effect = effect.to_node_ptr();
        let mut i: usize = 0;
        while i < kinds.size() {
            let kind = *kinds.index_mut(i);
            control.assign(next_control);
            effect.assign(next_effect);
            // We do not need branch for the last elements kind.
            if i != kinds.size().wrapping_sub(1) {
                let mut control_node = control.to_node_ptr();
                self.check_if_elements_kind(
                    receiver_elements_kind,
                    kind,
                    control_node,
                    control_node.p(),
                    next_control.p(),
                );
                control.assign(control_node);
            }
            // Load length of the {receiver}.
            let length = effect.assign(self.graph().new_node_effect_node_control(
                self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_js_array_length_with_elements_kind(kind))),
                receiver,
                effect,
                control,
            ));
            // Return undefined if {receiver} has no elements.
            let check0 =
                self.graph().new_node(self.simplified().number_equal(), length, self.jsgraph().zero_constant());
            let branch0 = self.graph().new_node_control_node(
                self.common().branch(BranchHint::False, BranchSemantics::Unspecified),
                check0,
                control,
            );
            let if_true0 = self.graph().new_node_with_node(self.common().if_true(), branch0);
            let etrue0 = effect.to_node_ptr();
            let vtrue0 = self.jsgraph().undefined_constant().to_node_ptr();
            let mut if_false0 = self.graph().new_node_with_node(self.common().if_false(), branch0);
            let mut efalse0 = effect.to_node_ptr();
            // Check if we should take the fast-path.
            let check1 = self.graph().new_node_with_2_nodes(
                self.simplified().number_less_than_or_equal(),
                length,
                self.jsgraph().constant_no_hole(JSArray::MAX_COPY_ELEMENTS as f64),
            );
            let branch1 = self.graph().new_node_with_2_nodes(
                self.common().branch(BranchHint::True, BranchSemantics::Unspecified),
                check1,
                if_false0,
            );
            let mut if_true1 = self.graph().new_node_with_node(self.common().if_true(), branch1);
            let mut etrue1 = efalse0;
            etrue1 = self.graph().new_node_with_3_nodes(
                self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_js_object_elements())),
                receiver,
                etrue1,
                if_true1,
            );
            let mut elements = etrue1;
            // Load the first element here, which we return below.
            etrue1 = self.graph().new_node_t_node_node_node(
                self.simplified().load_element(Ptr::to(&mut AccessBuilder::for_fixed_array_element_with_kind(kind))),
                elements,
                self.jsgraph().zero_constant(),
                etrue1,
                if_true1,
            );
            let vtrue1 = etrue1;
            // Ensure that we aren't shifting a copy-on-write backing store.
            if is_smi_or_object_elements_kind(kind) {
                etrue1 = self.graph().new_node_with_4_nodes(
                    self.simplified().ensure_writable_fast_elements(),
                    receiver,
                    elements,
                    etrue1,
                    if_true1,
                );
                elements = etrue1;
            }
            // Shift the remaining {elements} by one towards the start.
            let loop_ = self.graph().new_node_with_2_nodes(
                self.common().loop_(2, Ptr::to(&mut FeedbackSource::new())),
                if_true1,
                if_true1,
            );
            let eloop = self.graph().new_node_with_3_nodes(self.common().effect_phi(2), etrue1, etrue1, loop_);
            let terminate = self.graph().new_node_with_2_nodes(self.common().terminate(), eloop, loop_);
            self.merge_control_to_end(self.graph(), self.common(), terminate);
            let index = self.graph().new_node_node_node_operator(
                self.common().phi(MachineRepresentation::Tagged, 2),
                self.jsgraph().one_constant(),
                self.jsgraph().constant_no_hole((JSArray::MAX_COPY_ELEMENTS - 1) as f64),
                loop_,
            );
            let check2 = self.graph().new_node_with_2_nodes(self.simplified().number_less_than(), index, length);
            let branch2 = self.graph().new_node_with_2_nodes(
                self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
                check2,
                loop_,
            );
            if_true1 = self.graph().new_node_with_node(self.common().if_false(), branch2);
            etrue1 = eloop;
            let control2 = self.graph().new_node_with_node(self.common().if_true(), branch2);
            let mut effect2 = etrue1;
            let access = AccessBuilder::for_fixed_array_element_with_kind(kind);
            // When disable v8_flags.turbo_loop_variable, typer cannot infer index
            // is in [1, MAX_COPY_ELEMENTS-1], and will break in representing
            // kRepFloat64 (Range(1, inf)) to kRepWord64 when converting
            // input for LoadElement. So we need to add type guard here.
            // And we need to use index when using number_less_than to check
            // terminate and updating index, otherwise which will break inducing
            // variables in LoopVariableOptimizer.
            const { assert!(JSArray::MAX_COPY_ELEMENTS < SMI_MAX_VALUE) };
            effect2 = self.graph().new_node_with_3_nodes(
                self.common().type_guard(Type::unsigned_small()),
                index,
                effect2,
                control2,
            );
            let index_retyped = effect2;
            effect2 = self.graph().new_node_with_4_nodes(
                self.simplified().load_element(access.p()),
                elements,
                index_retyped,
                effect2,
                control2,
            );
            let value2 = effect2;
            effect2 = self.graph().new_node_with_5_nodes(
                self.simplified().store_element(access.p()),
                elements,
                self.graph().new_node(
                    self.simplified().number_subtract(),
                    index_retyped,
                    self.jsgraph().one_constant(),
                ),
                value2,
                effect2,
                control2,
            );
            loop_.replace_input(1, control2);
            eloop.replace_input(1, effect2);
            index.replace_input(
                1,
                self.graph().new_node(self.simplified().number_add(), index, self.jsgraph().one_constant()),
            );
            // Compute the new {length}.
            let mut new_length =
                self.graph().new_node(self.simplified().number_subtract(), length, self.jsgraph().one_constant());
            if FlagValues::TURBO_TYPER_HARDENING.to_value() {
                etrue1 = self.graph().new_node_with_4_nodes(
                    self.simplified().check_bounds(
                        p.feedback(),
                        BytecodeGraphBuilderFlags::from_flag(check_bounds_flag::ABORT_ON_OUT_OF_BOUNDS),
                    ),
                    new_length,
                    length,
                    etrue1,
                    if_true1,
                );
                new_length = etrue1;
            }
            // Store the new {length} to the {receiver}.
            etrue1 = self.graph().new_node_with_4_nodes(
                self.simplified()
                    .store_field(Ptr::to(&mut AccessBuilder::for_js_array_length_with_elements_kind(kind)), true),
                receiver,
                new_length,
                etrue1,
                if_true1,
            );
            // Store a hole to the element we just removed from the {receiver}.
            etrue1 = self.graph().new_node_node_hole(
                self.simplified().store_element(Ptr::to(&mut AccessBuilder::for_fixed_array_element_with_kind(
                    get_holey_elements_kind(kind),
                ))),
                elements,
                new_length,
                self.jsgraph().the_hole_constant(),
                etrue1,
                if_true1,
            );
            let mut if_false1 = self.graph().new_node_with_node(self.common().if_false(), branch1);
            let mut efalse1 = efalse0;
            // Call the generic C++ implementation.
            let builtin = builtin::ArrayShift;
            let call_descriptor = Linkage::get_cpp_builtin_call_descriptor(
                self.graph().zone(),
                BuiltinArguments::NUM_EXTRA_ARGS_WITH_RECEIVER,
                Builtins::name(builtin),
                node.op().properties(),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NeedsFrameState),
            );
            let has_builtin_exit_frame = true;
            let stub_code = self.jsgraph().c_entry_stub_constant(1, ArgvMode::Stack, has_builtin_exit_frame);
            let builtin_entry = Builtins::CppEntryOf(builtin);
            let entry = self
                .jsgraph()
                .external_constant(ExternalReference::create_usize(builtin_entry, ExternalReferenceType::BUILTIN_CALL));
            let argc = self.jsgraph().constant_no_hole(BuiltinArguments::NUM_EXTRA_ARGS_WITH_RECEIVER as f64);
            const { assert!(BuiltinArguments::NEW_TARGET_INDEX == 0) };
            const { assert!(BuiltinArguments::TARGET_INDEX == 1) };
            // No padding required.
            const { assert!(BuiltinArguments::NUM_EXTRA_ARGS == 3) };
            // Extra CPP builtin arguments.
            // JS arguments.
            // c_entry arguments.
            let vfalse1 = self.graph().new_node_undefined_node(
                self.common().call(call_descriptor),
                stub_code,
                /* new.target */ self.jsgraph().undefined_constant(),
                /* target */ target,
                /* argc */ argc,
                receiver,
                entry,
                argc,
                context,
                frame_state,
                efalse1,
                if_false1,
            );
            efalse1 = vfalse1;
            if_false1 = efalse1;
            if_false0 = self.graph().new_node_with_2_nodes(self.common().merge(2), if_true1, if_false1);
            efalse0 = self.graph().new_node_with_3_nodes(self.common().effect_phi(2), etrue1, efalse1, if_false0);
            let vfalse0 = self.graph().new_node_with_3_nodes(
                self.common().phi(MachineRepresentation::Tagged, 2),
                vtrue1,
                vfalse1,
                if_false0,
            );
            control.assign(self.graph().new_node_with_2_nodes(self.common().merge(2), if_true0, if_false0));
            effect.assign(self.graph().new_node_node_control_node(
                self.common().effect_phi(2),
                etrue0,
                efalse0,
                control,
            ));
            value = self.graph().new_node_node_control_node(
                self.common().phi(MachineRepresentation::Tagged, 2),
                vtrue0,
                vfalse0,
                control,
            );
            // Convert the hole to undefined. Do this last, so that we can optimize
            // conversion operator via some smart strength reduction in many cases.
            if is_holey_elements_kind(kind) {
                value = self.graph().new_node_with_node(self.simplified().convert_tagged_hole_to_undefined(), value);
            }
            controls_to_merge.push_back_move(control.to_node_ptr());
            effects_to_merge.push_back_move(effect.to_node_ptr());
            values_to_merge.push_back_copy(value);
            i += 1;
        }
        if controls_to_merge.size() > 1 {
            let count = controls_to_merge.size() as i32;
            control.assign(self.graph().new_node_with_input_count(
                self.common().merge(count),
                count,
                controls_to_merge.front_mut(),
                false,
            ));
            effects_to_merge.push_back_move(control.to_node_ptr());
            effect.assign(self.graph().new_node_with_input_count(
                self.common().effect_phi(count),
                count.wrapping_add(1),
                effects_to_merge.front_mut(),
                false,
            ));
            values_to_merge.push_back_move(control.to_node_ptr());
            value = self.graph().new_node_with_input_count(
                self.common().phi(MachineRepresentation::Tagged, count),
                count.wrapping_add(1),
                values_to_merge.front_mut(),
                false,
            );
        }
        self.replace_with_value(node, value, effect.to_node_ptr(), control.to_node_ptr());
        AdvancedReducer::replace(value)
    }

    /// ES6 section 22.1.3.23 Array.prototype.slice ( )
    pub unsafe fn reduce_array_prototype_slice(&self, node: Ptr<Node>) -> Reduction {
        if !V8_FLAGS.turbo_inline_array_builtins.to_value() {
            return Reducer::no_change();
        }
        let n = JSCallNode::new(node);
        let p = n.parameters();
        if !matches!(p.speculation_mode(), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        let receiver = n.receiver().to_node_ptr();
        let start =
            JSCallOrConstructNode::argument_or(&n, 0, TNode::from_t_node_number(self.jsgraph().zero_constant()))
                .to_node_ptr();
        let end = JSCallOrConstructNode::argument_or_undefined(&n, 1, self.jsgraph()).to_node_ptr();
        let context = n.base.base.context().to_node_ptr();
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        // Optimize for the case where we simply clone the {receiver}, i.e. when the
        // {start} is zero and the {end} is undefined (meaning it will be set to
        // {receiver}s "length" property).

        // This logic should be in sync with ArrayPrototypeSlice (to a reasonable
        // degree). This is because clone_fast_js_array produces arrays which are
        // potentially COW. If there's a discrepancy, TF generates code which produces
        // a COW array and then expects it to be non-COW (or the other way around) ->
        // immediate deopt.

        // LINT.IfChange(ArrayPrototypeSlice)
        if !NumberMatcher::new(start).is(Ptr::to(&mut 0.0))
            || !HeapObjectMatcher::new(end)
                .is(Ptr::to(&mut Handle_2::<HeapObject>::from_handle(self.factory().undefined_value())))
        {
            return Reducer::no_change();
        }
        // LINT.ThenChange(/src/builtins/array-slice.tq:ArrayPrototypeSlice)

        rt::object!(inference = MapInference::construct(self.broker(), receiver, effect));
        if !inference.have_maps() {
            return Reducer::no_change();
        }
        let receiver_maps = inference.get_maps();
        // Check that the maps are of JSArray (and more).
        // TODO(turbofan): Consider adding special case for the common pattern
        // `slice.call(arguments)`, for example jQuery makes heavy use of that.
        let mut can_be_holey = false;
        let begin = receiver_maps.begin();
        let end_2 = receiver_maps.end();
        while begin.ne(end_2) {
            let receiver_map = begin.deref();
            if !receiver_map.supports_fast_array_iteration(self.broker()) {
                return inference.no_change();
            }
            if is_holey_elements_kind(receiver_map.elements_kind()) {
                can_be_holey = true;
            }
            begin.inc();
        }
        if !self.dependencies().depend_on_array_species_protector() {
            return inference.no_change();
        }
        if can_be_holey && !self.dependencies().depend_on_no_elements_protector() {
            return inference.no_change();
        }
        inference.rely_on_maps_prefer_stability(self.dependencies(), self.jsgraph(), effect.p(), control, p.feedback());
        // TODO(turbofan): We can do even better here, either adding a CloneArray
        // simplified operator, whose output type indicates that it's an Array,
        // saving subsequent checks, or yet better, by introducing new operators
        // CopySmiOrObjectElements / CopyDoubleElements and inlining the JSArray
        // allocation in here. That way we'd even get escape analysis and scalar
        // replacement to help in some cases.
        let callable = Builtins::CallableFor(self.isolate(), builtin::CloneFastJSArray);
        let call_descriptor = Linkage::get_stub_call_descriptor(
            self.graph().zone(),
            Ptr::to(&mut callable.descriptor()),
            callable.descriptor().get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            bitor(OperatorProperty::NoThrow, OperatorProperty::NoDeopt),
            StubCallMode::CallCodeObject,
        );
        // Calls to Builtin::kCloneFastJSArray produce COW arrays
        // if the original array is COW
        let clone = effect.assign(self.graph().new_node_node_node_effect_2(
            self.common().call(call_descriptor),
            self.jsgraph().heap_constant_no_hole(Handle_2::from_handle(callable.code())),
            receiver,
            context,
            effect,
            control,
        ));
        self.replace_with_value(node, clone, effect.to_node_ptr(), control.to_node_ptr());
        AdvancedReducer::replace(clone)
    }

    /// ES6 section 22.1.2.2 Array.isArray ( arg )
    pub unsafe fn reduce_array_is_array(&self, node: Ptr<Node>) -> Reduction {
        // We certainly know that undefined is not an array.
        let n = JSCallNode::new(node);
        if n.argument_count() < 1 {
            let value = self.jsgraph().false_constant().to_node_ptr();
            self.replace_with_value(node, value, Ptr::null(), Ptr::null());
            return AdvancedReducer::replace(value);
        }
        let effect = n.base.base.effect();
        let control = n.base.base.control();
        let context = n.base.base.context().to_node_ptr();
        let frame_state = n.base.base.frame_state();
        let object = JSCallOrConstructNode::argument(&n, 0).to_node_ptr();
        node.replace_input(0, object);
        node.replace_input(1, context);
        node.replace_input(2, frame_state.to_node_ptr());
        node.replace_input(3, effect.to_node_ptr());
        node.replace_input(4, control.to_node_ptr());
        node.trim_input_count(5);
        NodeProperties::change_op(node, self.javascript().object_is_array());
        Reducer::changed(node)
    }

    pub unsafe fn reduce_array_iterator(
        &self,
        node: Ptr<Node>,
        array_kind: ArrayIteratorKind,
        iteration_kind: IterationKind,
    ) -> Reduction {
        let n = JSCallNode::new(node);
        let receiver = n.receiver().to_node_ptr();
        let context = n.base.base.context().to_node_ptr();
        let mut effect = n.base.base.effect();
        let mut control = n.base.base.control();
        // Check if we know that {receiver} is a valid JSReceiver.
        rt::object!(inference = MapInference::construct(self.broker(), receiver, effect));
        if !inference.have_maps() || !inference.all_of_instance_types_are_js_receiver() {
            return Reducer::no_change();
        }
        // TypedArray iteration is stricter: it throws if the receiver is not a typed
        // array. So don't bother optimizing in that case.
        if matches!(array_kind, ArrayIteratorKind::TypedArray)
            && !inference.all_of_instance_types_are(instance_types::JS_TYPED_ARRAY_TYPE)
        {
            return Reducer::no_change();
        }
        if matches!(array_kind, ArrayIteratorKind::TypedArray) {
            rt::dcheck!(!inference.any_of_instance_types_are(instance_types::JS_DETACHED_TYPED_ARRAY_TYPE));
            // Make sure we deopt when the JSArrayBuffer is detached.
            if !self.dependencies().depend_on_array_buffer_detaching_protector() {
                let p = call_parameters_of(node.op());
                if !matches!(p.speculation_mode(), SpeculationMode::AllowSpeculation) {
                    return Reducer::no_change();
                }
                rt::object!(elements_kinds = SetElementsKind::construct());
                let range = inference.get_maps();
                let begin = range.begin();
                let end = range.end();
                while begin.ne(end) {
                    let map = begin.deref();
                    elements_kinds.insert_move_4(Ptr::to(&mut map.elements_kind()));
                    begin.inc();
                }
                // The following detach check is built with the given {elements_kinds} in
                // mind, so we have to install dependency on those.
                inference.rely_on_maps_prefer_stability(
                    self.dependencies(),
                    self.jsgraph(),
                    effect.p(),
                    control,
                    call_parameters_of(node.op()).feedback(),
                );
                rt::object!(a = JSCallReducerAssembler::construct(self.p(), node, Ptr::null(), Ptr::null()));
                {
                    let a_2 = TNode::<JSTypedArray>::unchecked_cast(receiver);
                    rt::object!(t = SetElementsKind::construct_move(elements_kinds));
                    a.check_if_typed_array_was_detached_or_out_of_bounds(a_2, t, p.feedback());
                }
                let mut t = self.release_effect_and_control_from_assembler(a);
                Ptr::to(&mut tie_with_2_args(effect.p(), control.p())).assign_pair(t.p());
            }
        }
        // JSCreateArrayIterator doesn't have control output, so we bypass the old
        // js_call node on the control chain.
        self.replace_with_value(node, node, node, control.to_node_ptr());
        // Morph the {node} into a JSCreateArrayIterator with the given {kind}.
        node.replace_input(0, receiver);
        node.replace_input(1, context);
        node.replace_input(2, effect.to_node_ptr());
        node.replace_input(3, control.to_node_ptr());
        node.trim_input_count(4);
        NodeProperties::change_op(node, self.javascript().create_array_iterator(iteration_kind));
        Reducer::changed(node)
    }

    /// Finds the node that creates the receiver of {node}, a call of an iterator's
    /// "next". If the receiver is a phi, that's the only creation behind it, and
    /// nullptr if there is none or more than one. The receiver can be another
    /// iterator then, so whatever is concluded from the {creation} has to be
    /// checked. This is for generators and async functions that suspend within a
    /// for..of loop: they read the loop's iterator back from their register file,
    /// and only the way into the loop shows how it was made.
    ///
    /// Returns false if it is too early to say, because a call that makes an
    /// iterator is not reduced yet, or not inlined. Then {node} is on the waitlist.
    pub unsafe fn find_iterator_creation(
        &self,
        node: Ptr<Node>,
        opcode: IrOpcodeValue,
        creation: Ptr<Ptr<Node>>,
    ) -> bool {
        let max_phis: usize = 8;
        *creation.m() = Ptr::null();
        rt::object!(
            SmallVector<Ptr<Node>, 16>,
            worklist = <SmallVector<Ptr<Node>, 16>>::construct_with_init::<{ INLINE_SIZE_16 }>(
                initializer_list::of(&[JSCallNode::new(node).receiver().to_node_ptr()]),
                rt::zeroed!(allocator<Ptr<Node>>)
            )
        );
        if (*worklist.index_mut(0)).opcode() != opcode && !self.finalizing {
            self.waitlist.insert_copy_2(node.p());
            return false;
        }
        let mut is_unique = true;
        let mut i: usize = 0;
        while i < worklist.size() {
            let value = *worklist.index_mut(i);
            if value.opcode() == opcode {
                if !(*creation).is_null() {
                    is_unique = false;
                }
                *creation.m() = value;
            } else if matches!(value.opcode(), IrOpcodeValue::Phi) {
                if worklist.size() > max_phis {
                    is_unique = false;
                    break;
                }
                let mut j: i32 = 0;
                while j < value.op().value_input_count() {
                    let input = NodeProperties::get_value_input(value, j);
                    if find::<_, _, *mut Node>(worklist.begin_mut(), worklist.end_mut(), input.p())
                        == worklist.end_mut()
                    {
                        worklist.push_back(input);
                    }
                    j += 1;
                }
            } else if matches!(value.opcode(), IrOpcodeValue::JSGetIterator)
                || IrOpcode::is_inlinee_opcode(value.opcode())
            {
                self.waitlist.insert_copy_2(node.p());
                return false;
            }
            i += 1;
        }
        if !is_unique {
            *creation.m() = Ptr::null();
        }
        true
    }

    /// https://tc39.es/ecma262/#sec-generator.prototype.next
    pub unsafe fn reduce_generator_prototype_next(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        let p = n.parameters();
        let receiver = n.receiver().to_node_ptr();
        let value = JSCallOrConstructNode::argument_or_undefined(&n, 0, self.jsgraph()).to_node_ptr();
        let context = n.base.base.context().to_node_ptr();
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        if !matches!(p.speculation_mode(), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        // We build a LAZY_WITH_CATCH continuation frame state for the inlined call
        // so the deoptimizer treats the lazy-deopt continuation as a catch handler
        // when a throw arrives at the inlined call PC after the optimized code is
        // invalidated. That requires the surrounding function's SharedFunctionInfo,
        // which lives in the outer frame state.
        let outer_frame_state = n.base.base.frame_state();
        let mut outer_shared = Handle_2::<SharedFunctionInfo>::new();
        if !outer_frame_state.frame_state_info().shared_info().to_handle(outer_shared.p()) {
            return Reducer::no_change();
        }
        // Don't inline Generator.prototype.next across native contexts.
        let m = HeapObjectMatcher::new(n.target().to_node_ptr());
        if m.has_resolved_value() && m.ref_(self.broker()).is_js_function() {
            let function = m.ref_(self.broker()).as_js_function();
            if !function.native_context(self.broker()).equals(self.native_context().base.base.base) {
                return Reducer::no_change();
            }
        }
        rt::object!(inference = MapInference::construct(self.broker(), receiver, effect));
        let mut can_use_static_maps = false;
        if inference.have_maps() && inference.all_of_instance_types_are(instance_types::JS_GENERATOR_OBJECT_TYPE) {
            can_use_static_maps = true;
            let range = inference.get_maps();
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let map = begin.deref();
                let ctor = map.get_constructor(self.broker());
                if !ctor.has_value()
                    || !Ptr::to(&mut ctor.arrow_object_ref()).arrow().is_js_function()
                    || !Ptr::to(&mut ctor.arrow_object_ref())
                        .arrow()
                        .as_js_function()
                        .native_context(self.broker())
                        .equals(self.native_context().base.base.base)
                {
                    return inference.no_change();
                }
                begin.inc();
            }
        }
        if can_use_static_maps {
            inference.rely_on_maps_prefer_stability(
                self.dependencies(),
                self.jsgraph(),
                effect.p(),
                control,
                p.feedback(),
            );
        } else {
            // If we have no reliable map feedback (e.g. megamorphic next() calls),
            // we can still inline the generator resume by emitting a dynamic
            // instance type check, and deoptimizing if it's not a generator.

            // 1. Check if receiver is a Smi.
            let is_smi = self.graph().new_node_with_node(self.simplified().object_is_smi(), receiver);
            let is_not_smi = self.graph().new_node_with_node(self.simplified().boolean_not(), is_smi);
            effect.assign(self.graph().new_node_effect_node_control(
                self.simplified().check_if(DeoptimizeReason::Smi, p.feedback()),
                is_not_smi,
                effect,
                control,
            ));
            // 2. Check if receiver's InstanceType is JS_GENERATOR_OBJECT_TYPE.
            let receiver_map = effect.assign(self.graph().new_node_effect_node_control(
                self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_map(
                    WriteBarrierKind::MapWriteBarrier,
                    SharedFlag::new(false),
                ))),
                receiver,
                effect,
                control,
            ));
            let receiver_instance_type = effect.assign(self.graph().new_node_effect_node_control(
                self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_map_instance_type())),
                receiver_map,
                effect,
                control,
            ));
            let is_generator = self.graph().new_node_with_2_nodes(
                self.simplified().number_equal(),
                receiver_instance_type,
                self.jsgraph().constant_no_hole(instance_types::JS_GENERATOR_OBJECT_TYPE as f64),
            );
            effect.assign(self.graph().new_node_effect_node_control(
                self.simplified().check_if(DeoptimizeReason::WrongInstanceType, p.feedback()),
                is_generator,
                effect,
                control,
            ));
            let receiver_context = effect.assign(self.graph().new_node_effect_node_control(
                self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_js_generator_object_context())),
                receiver,
                effect,
                control,
            ));
            let receiver_context_map = effect.assign(self.graph().new_node_effect_node_control(
                self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_map(
                    WriteBarrierKind::MapWriteBarrier,
                    SharedFlag::new(false),
                ))),
                receiver_context,
                effect,
                control,
            ));
            let receiver_native_context = effect.assign(self.graph().new_node_effect_node_control(
                self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_map_native_context())),
                receiver_context_map,
                effect,
                control,
            ));
            let target_native_context =
                self.jsgraph().constant_no_hole_object_ref(self.native_context().base.base.base, self.broker());
            let check_realm = self.graph().new_node_with_2_nodes(
                self.simplified().reference_equal(),
                receiver_native_context,
                target_native_context,
            );
            effect.assign(self.graph().new_node_effect_node_control(
                self.simplified().check_if(DeoptimizeReason::WrongValue, p.feedback()),
                check_realm,
                effect,
                control,
            ));
        }
        // Check if the {receiver} is running or already closed.
        let receiver_continuation = effect.assign(self.graph().new_node_effect_node_control(
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_js_generator_object_continuation())),
            receiver,
            effect,
            control,
        ));
        let closed = self.jsgraph().constant_no_hole(JSGeneratorObject::GENERATOR_CLOSED as f64);
        let check_closed =
            self.graph().new_node_with_2_nodes(self.simplified().number_equal(), receiver_continuation, closed);
        let branch_closed = self.graph().new_node_control_node(
            self.common().branch(BranchHint::False, BranchSemantics::Unspecified),
            check_closed,
            control,
        );
        let if_receiverisclosed = self.graph().new_node_with_node(self.common().if_true(), branch_closed);
        let mut if_receiverisrunning = self.graph().new_node_with_node(self.common().if_false(), branch_closed);
        // If closed: return {value: undefined, done: true}
        let mut e_receiverisclosed = effect.to_node_ptr();
        e_receiverisclosed = self.graph().new_node_true_node(
            self.javascript().create_iter_result_object(),
            self.jsgraph().undefined_constant(),
            self.jsgraph().true_constant(),
            context,
            e_receiverisclosed,
        );
        let v_receiverisclosed = e_receiverisclosed;
        // If not closed, check if executing.
        let executing = self.jsgraph().constant_no_hole(JSGeneratorObject::GENERATOR_EXECUTING as f64);
        let check_executing =
            self.graph().new_node_with_2_nodes(self.simplified().number_equal(), receiver_continuation, executing);
        // A throwing/deopting check is better here, since executing generators are
        // extremely rare. We can just deoptimize if it's executing.
        let mut e_receiverisrunning = self.graph().new_node_effect_node_node(
            self.simplified().check_if(DeoptimizeReason::WrongCallTarget, p.feedback()),
            self.graph().new_node_with_node(self.simplified().boolean_not(), check_executing),
            effect,
            if_receiverisrunning,
        );
        // Set resume_mode to Next.
        e_receiverisrunning = self.graph().new_node_with_4_nodes(
            self.simplified().store_field(Ptr::to(&mut AccessBuilder::for_js_generator_object_resume_mode()), true),
            receiver,
            self.jsgraph().constant_no_hole(ResumeMode::Next as u32 as f64),
            e_receiverisrunning,
            if_receiverisrunning,
        );
        // Emit Call to ResumeGeneratorTrampoline
        let callable = Builtins::CallableFor(self.isolate(), builtin::ResumeGeneratorTrampoline);
        let descriptor = Linkage::get_stub_call_descriptor(
            self.graph().zone(),
            Ptr::to(&mut callable.descriptor()),
            callable.descriptor().get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NeedsFrameState),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            StubCallMode::CallCodeObject,
        );
        // Use a GeneratorPrototypeNextLazyDeoptContinuation to wrap the yielded
        // value correctly in case of a lazy deopt. LAZY_WITH_CATCH so the
        // continuation also handles the deopt-on-throw case (close the generator
        // and rethrow); see frame_state setup above.
        let mut lazy_deopt_parameters: [Ptr<Node>; 2] = [
            /* receiver of the JS continuation */ self.jsgraph().undefined_constant().to_node_ptr(),
            /* generator argument */ receiver,
        ];
        let frame_state = create_java_script_builtin_continuation_frame_state(
            self.jsgraph(),
            make_ref_handle(self.broker(), outer_shared),
            builtin::GeneratorPrototypeNextLazyDeoptContinuation,
            n.target().to_node_ptr(),
            context,
            lazy_deopt_parameters.p().cast(),
            arraysize_2!(lazy_deopt_parameters),
            n.base.base.frame_state().to_node_ptr(),
            ContinuationFrameStateMode::LAZY_WITH_CATCH,
        )
        .to_node_ptr();
        if_receiverisrunning = self.graph().new_node_with_7_nodes(
            self.common().call(descriptor),
            self.jsgraph().heap_constant_no_hole(Handle_2::from_handle(callable.code())),
            value,
            receiver,
            context,
            frame_state,
            e_receiverisrunning,
            if_receiverisrunning,
        );
        e_receiverisrunning = if_receiverisrunning;
        let result = e_receiverisrunning;
        // Close the generator if there was an exception, then dispatch to the
        // surrounding handler (if any) or physically rethrow. The
        // LAZY_WITH_CATCH continuation above handles the same flow when the
        // optimized code is invalidated mid-call.
        let if_exception =
            self.graph().new_node_with_2_nodes(self.common().if_exception(), e_receiverisrunning, if_receiverisrunning);
        let mut e_exception = if_exception;
        if_receiverisrunning = self.graph().new_node_with_node(self.common().if_success(), if_receiverisrunning);
        e_exception = self.graph().new_node_with_4_nodes(
            self.simplified().store_field(Ptr::to(&mut AccessBuilder::for_js_generator_object_continuation()), true),
            receiver,
            closed,
            e_exception,
            if_exception,
        );
        let mut on_exception: Ptr<Node> = Ptr::null();
        if NodeProperties::is_exceptional_call(node, on_exception.p()) {
            // Replace the original exception handler with our new exception path.
            self.replace_with_value(on_exception, if_exception, e_exception, if_exception);
        } else {
            // We must physically rethrow the exception.
            e_exception = self.graph().new_node_node_frame_state(
                self.javascript().call_runtime_with_arity(
                    FunctionId::ReThrow,
                    1,
                    <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                ),
                if_exception,
                context,
                n.base.base.frame_state(),
                e_exception,
                if_exception,
            );
            let rethrow = e_exception;
            let throw_node = self.graph().new_node_with_2_nodes(self.common().throw(), rethrow, rethrow);
            self.merge_control_to_end(self.graph(), self.common(), throw_node);
        }
        // The generator could have returned or yielded. JSResumeGenerator returns the
        // yielded value. Check the generator's state again to see if it's executing
        // (meaning it naturally returned).
        e_receiverisrunning = self.graph().new_node_with_3_nodes(
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_js_generator_object_continuation())),
            receiver,
            e_receiverisrunning,
            if_receiverisrunning,
        );
        let result_continuation = e_receiverisrunning;
        let check_returned =
            self.graph().new_node_with_2_nodes(self.simplified().number_equal(), result_continuation, executing);
        let branch_returned = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::False, BranchSemantics::Unspecified),
            check_returned,
            if_receiverisrunning,
        );
        let if_final_return = self.graph().new_node_with_node(self.common().if_true(), branch_returned);
        let if_yielded = self.graph().new_node_with_node(self.common().if_false(), branch_returned);
        // If it returned, close it.
        let mut e_final_return = self.graph().new_node_with_4_nodes(
            self.simplified().store_field(Ptr::to(&mut AccessBuilder::for_js_generator_object_continuation()), true),
            receiver,
            closed,
            e_receiverisrunning,
            if_final_return,
        );
        // Wrap the returned value in an IterResult object: {value: result, done:
        // true}
        e_final_return = self.graph().new_node_t_node_node_node(
            self.javascript().create_iter_result_object(),
            result,
            self.jsgraph().true_constant(),
            context,
            e_final_return,
        );
        let v_final_return = e_final_return;
        // If it yielded, the value is already wrapped by the generator.
        let v_yielded = result;
        let e_yielded = e_receiverisrunning;
        // Merge the returned and yielded paths.
        let control_after_resume =
            self.graph().new_node_with_2_nodes(self.common().merge(2), if_final_return, if_yielded);
        let e_after_resume = self.graph().new_node_with_3_nodes(
            self.common().effect_phi(2),
            e_final_return,
            e_yielded,
            control_after_resume,
        );
        let v_after_resume = self.graph().new_node_with_3_nodes(
            self.common().phi(MachineRepresentation::Tagged, 2),
            v_final_return,
            v_yielded,
            control_after_resume,
        );
        // Merge the originally closed path and the running path.
        control.assign(self.graph().new_node_with_2_nodes(
            self.common().merge(2),
            if_receiverisclosed,
            control_after_resume,
        ));
        effect.assign(self.graph().new_node_node_control_node(
            self.common().effect_phi(2),
            e_receiverisclosed,
            e_after_resume,
            control,
        ));
        let final_value = self.graph().new_node_node_control_node(
            self.common().phi(MachineRepresentation::Tagged, 2),
            v_receiverisclosed,
            v_after_resume,
            control,
        );
        self.replace_with_value(node, final_value, effect.to_node_ptr(), control.to_node_ptr());
        AdvancedReducer::replace(final_value)
    }

    /// https://tc39.es/ecma262/#sec-%arrayiteratorprototype%.next
    pub unsafe fn reduce_array_iterator_prototype_next(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        let p = n.parameters();
        let iterator = n.receiver().to_node_ptr();
        let context = n.base.base.context().to_node_ptr();
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        if !matches!(p.speculation_mode(), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        let mut creation = Ptr::<Node>::null();
        if !self.find_iterator_creation(node, IrOpcodeValue::JSCreateArrayIterator, creation.p()) {
            return Reducer::no_change();
        }
        if creation.is_null() {
            return self.reduce_unknown_array_iterator_prototype_next(node);
        }
        let iteration_kind = create_array_iterator_parameters_of(creation.op()).kind();
        let mut iterated_object = NodeProperties::get_value_input(creation, 0);
        let iterator_effect = Effect::new(NodeProperties::get_effect_input(creation, 0));
        rt::object!(inference = MapInference::construct(self.broker(), iterated_object, iterator_effect));
        if !inference.have_maps() {
            return Reducer::no_change();
        }
        let iterated_object_maps = inference.get_maps();
        // Check that various {iterated_object_maps} have compatible elements kinds.
        let mut elements_kind = iterated_object_maps.index(0).elements_kind();
        if is_typed_array_elements_kind(elements_kind) {
            // TurboFan doesn't support loading from BigInt typed arrays yet.
            if matches!(elements_kind, ElementsKind::BIGUINT64_ELEMENTS | ElementsKind::BIGINT64_ELEMENTS) {
                return inference.no_change();
            }
            let begin = iterated_object_maps.begin();
            let end = iterated_object_maps.end();
            while begin.ne(end) {
                let iterated_object_map = begin.deref();
                if iterated_object_map.instance_type() == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE {
                    return inference.no_change();
                }
                if iterated_object_map.elements_kind() != elements_kind {
                    return inference.no_change();
                }
                begin.inc();
            }
        } else if !can_inline_array_iterating_builtin(self.broker(), iterated_object_maps, elements_kind.p()) {
            return inference.no_change();
        }
        if is_holey_elements_kind(elements_kind) && !self.dependencies().depend_on_no_elements_protector() {
            return inference.no_change();
        }
        if iterator != creation {
            // The {iterator} is only likely to be the one from {creation}.
            effect.assign(self.graph().new_node_effect_node_control(
                self.simplified().check_maps(
                    CheckMapsFlags::from_flag_check_maps_flag(CheckMapsFlag::None),
                    ZoneCompactSet::<MapRef>::with_handle(
                        self.native_context().initial_array_iterator_map(self.broker()),
                    ),
                    p.feedback(),
                ),
                iterator,
                effect,
                control,
            ));
            let kind = effect.assign(self.graph().new_node_effect_node_control(
                self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_js_array_iterator_kind())),
                iterator,
                effect,
                control,
            ));
            let check = self.graph().new_node_with_2_nodes(
                self.simplified().number_equal(),
                kind,
                self.jsgraph().constant_no_hole(iteration_kind as i32 as f64),
            );
            effect.assign(self.graph().new_node_effect_node_control(
                self.simplified().check_if(DeoptimizeReason::WrongValue, p.feedback()),
                check,
                effect,
                control,
            ));
            iterated_object = effect.assign(self.graph().new_node_effect_node_control(
                self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_js_array_iterator_iterated_object())),
                iterator,
                effect,
                control,
            ));
        }
        // Since the map inference was done relative to {iterator_effect} rather than
        // {effect}, we need to guard the use of the map(s) even when the inference
        // was reliable.
        inference.insert_map_checks(self.jsgraph(), effect.p(), control, p.feedback(), iterated_object);
        if is_typed_array_elements_kind(elements_kind) {
            // See if we can skip the detaching check.
            if !self.dependencies().depend_on_array_buffer_detaching_protector() {
                // Bail out if the {iterated_object}s JSArrayBuffer was detached.
                let buffer = effect.assign(self.graph().new_node_effect_node_control(
                    self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_js_array_buffer_view_buffer())),
                    iterated_object,
                    effect,
                    control,
                ));
                let buffer_bit_field = effect.assign(self.graph().new_node_effect_node_control(
                    self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_js_array_buffer_bit_field())),
                    buffer,
                    effect,
                    control,
                ));
                let check = self.graph().new_node(
                    self.simplified().number_equal(),
                    self.graph().new_node_with_2_nodes(
                        self.simplified().number_bitwise_and(),
                        buffer_bit_field,
                        self.jsgraph().constant_no_hole(<BitField<bool, 2, 1>>::MASK_BOOL as f64),
                    ),
                    self.jsgraph().zero_constant(),
                );
                effect.assign(self.graph().new_node_effect_node_control(
                    self.simplified().check_if(DeoptimizeReason::ArrayBufferWasDetached, p.feedback()),
                    check,
                    effect,
                    control,
                ));
            }
        }
        // Load the [[next_index]] from the {iterator} and leverage the fact
        // that we definitely know that it's in Unsigned32 range since the
        // {iterated_object} is either a JSArray or a JSTypedArray. For the
        // latter case we even know that it's a Smi in unsigned_small range.
        let mut index_access = AccessBuilder::for_js_array_iterator_next_index();
        if !is_typed_array_elements_kind(elements_kind) {
            index_access.type_ = TypeCache::get().js_array_length_type;
        }
        let mut index = effect.assign(self.graph().new_node_effect_node_control(
            self.simplified().load_field(index_access.p()),
            iterator,
            effect,
            control,
        ));
        // Load the elements of the {iterated_object}. While it feels
        // counter-intuitive to place the elements pointer load before
        // the condition below, as it might not be needed (if the {index}
        // is out of bounds for the {iterated_object}), it's better this
        // way as it allows the LoadElimination to eliminate redundant
        // reloads of the elements pointer.
        let elements = effect.assign(self.graph().new_node_effect_node_control(
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_js_object_elements())),
            iterated_object,
            effect,
            control,
        ));
        // Load the length of the {iterated_object}. Due to the map checks we
        // already know something about the length here, which we can leverage
        // to generate Word32 operations below without additional checking.
        let length: Ptr<Node> = if is_typed_array_elements_kind(elements_kind) {
            let byte_length = effect.assign(self.graph().new_node_effect_node_control(
                self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_js_typed_array_byte_length())),
                iterated_object,
                effect,
                control,
            ));
            let byte_length_shifted = self.graph().new_node_with_2_nodes(
                self.jsgraph().machine().word_shr(),
                byte_length,
                self.jsgraph().uint_ptr_constant(elements_kind_to_shift_size(elements_kind) as usize),
            );
            self.graph().new_node_with_node(
                self.common().exit_machine_graph(
                    MachineType::PointerRepresentation(),
                    TypeCache::get().js_typed_array_length_type,
                ),
                byte_length_shifted,
            )
        } else {
            effect.assign(
                self.graph().new_node_effect_node_control(
                    self.simplified()
                        .load_field(Ptr::to(&mut AccessBuilder::for_js_array_length_with_elements_kind(elements_kind))),
                    iterated_object,
                    effect,
                    control,
                ),
            )
        };
        // Check whether {index} is within the valid range for the {iterated_object}.
        let check = self.graph().new_node_with_2_nodes(self.simplified().number_less_than(), index, length);
        let branch = self.graph().new_node_control_node(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        let mut etrue = effect.to_node_ptr();
        let if_true = self.graph().new_node_with_node(self.common().if_true(), branch);
        // This extra check exists to refine the type of {index} but also to break
        // an exploitation technique that abuses typer mismatches.
        if FlagValues::TURBO_TYPER_HARDENING.to_value() {
            etrue = self.graph().new_node_with_4_nodes(
                self.simplified().check_bounds(
                    p.feedback(),
                    simplified_operator::bitor(
                        check_bounds_flag::ABORT_ON_OUT_OF_BOUNDS,
                        if is_typed_array_elements_kind(elements_kind) {
                            check_bounds_flag::ALLOW64_BIT_BOUNDS
                        } else {
                            0
                        },
                    ),
                ),
                index,
                length,
                etrue,
                if_true,
            );
            index = etrue;
        }
        let done_true = self.jsgraph().false_constant().to_node_ptr();
        let mut value_true: Ptr<Node>;
        if matches!(iteration_kind, IterationKind::Keys) {
            // Just return the {index}.
            value_true = index;
        } else {
            rt::dcheck!(matches!(iteration_kind, IterationKind::Entries | IterationKind::Values));
            if is_typed_array_elements_kind(elements_kind) {
                etrue = self.graph().new_node_with_3_nodes(
                    self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_js_typed_array_base_pointer())),
                    iterated_object,
                    etrue,
                    if_true,
                );
                let base_ptr = etrue;
                etrue = self.graph().new_node_with_3_nodes(
                    self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_js_typed_array_external_pointer())),
                    iterated_object,
                    etrue,
                    if_true,
                );
                let external_ptr = etrue;
                let array_type: ExternalArrayType = match elements_kind {
                    ElementsKind::UINT8_ELEMENTS => EXTERNAL_UINT8_ARRAY,
                    ElementsKind::INT8_ELEMENTS => EXTERNAL_INT8_ARRAY,
                    ElementsKind::UINT16_ELEMENTS => EXTERNAL_UINT16_ARRAY,
                    ElementsKind::INT16_ELEMENTS => EXTERNAL_INT16_ARRAY,
                    ElementsKind::UINT32_ELEMENTS => EXTERNAL_UINT32_ARRAY,
                    ElementsKind::INT32_ELEMENTS => EXTERNAL_INT32_ARRAY,
                    ElementsKind::BIGUINT64_ELEMENTS => EXTERNAL_BIG_UINT64_ARRAY,
                    ElementsKind::BIGINT64_ELEMENTS => EXTERNAL_BIGINT64_ARRAY,
                    ElementsKind::UINT8_CLAMPED_ELEMENTS => EXTERNAL_UINT8_CLAMPED_ARRAY,
                    ElementsKind::FLOAT32_ELEMENTS => EXTERNAL_FLOAT32_ARRAY,
                    ElementsKind::FLOAT64_ELEMENTS => EXTERNAL_FLOAT64_ARRAY,
                    ElementsKind::FLOAT16_ELEMENTS => EXTERNAL_FLOAT16_ARRAY,
                    _ => unreachable!(),
                };
                etrue = self.graph().new_node_with_3_nodes(
                    self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_js_array_buffer_view_buffer())),
                    iterated_object,
                    etrue,
                    if_true,
                );
                let buffer = etrue;
                etrue = self.graph().new_node_with_6_nodes(
                    self.simplified().load_typed_element(array_type.p()),
                    buffer,
                    base_ptr,
                    external_ptr,
                    index,
                    etrue,
                    if_true,
                );
                value_true = etrue;
            } else {
                etrue = self.graph().new_node_with_4_nodes(
                    self.simplified()
                        .load_element(Ptr::to(&mut AccessBuilder::for_fixed_array_element_with_kind(elements_kind))),
                    elements,
                    index,
                    etrue,
                    if_true,
                );
                value_true = etrue;
                // Convert hole to undefined if needed.
                if is_holey_elements_kind(elements_kind) {
                    value_true = self.convert_hole_to_undefined(value_true, elements_kind);
                }
            }
            if matches!(iteration_kind, IterationKind::Entries) {
                // Allocate elements for key/value pair
                etrue = self.graph().new_node_with_4_nodes(
                    self.javascript().create_key_value_array(),
                    index,
                    value_true,
                    context,
                    etrue,
                );
                value_true = etrue;
                // DCHECK_EQ(IterationKind::Values, iteration_kind);
            }
        }
        // Increment the [[next_index]] field in the {iterator}. The TypeGuards
        // above guarantee that the {next_index} is in the unsigned_small range.
        let next_index = self.graph().new_node(self.simplified().number_add(), index, self.jsgraph().one_constant());
        etrue = self.graph().new_node_with_4_nodes(
            self.simplified().store_field(index_access.p(), true),
            iterator,
            next_index,
            etrue,
            if_true,
        );
        let mut efalse = effect.to_node_ptr();
        let if_false = self.graph().new_node_with_node(self.common().if_false(), branch);
        // iterator.[[next_index]] >= array.length, stop iterating.
        let done_false = self.jsgraph().true_constant().to_node_ptr();
        let value_false = self.jsgraph().undefined_constant().to_node_ptr();
        // Mark the {iterator} as exhausted by setting the [[next_index]] to a
        // value that will never pass the length check again (aka the maximum
        // value possible for the specific iterated object). Note that this is
        // different from what the specification says, which is changing the
        // [[IteratedObject]] field to undefined, but that makes it difficult
        // to eliminate the map checks and "length" accesses in for..of loops.
        let end_index = self.jsgraph().constant_no_hole(index_access.type_.max());
        efalse = self.graph().new_node_with_4_nodes(
            self.simplified().store_field(index_access.p(), true),
            iterator,
            end_index,
            efalse,
            if_false,
        );
        control.assign(self.graph().new_node_with_2_nodes(self.common().merge(2), if_true, if_false));
        effect.assign(self.graph().new_node_node_control_node(self.common().effect_phi(2), etrue, efalse, control));
        let mut value = self.graph().new_node_node_control_node(
            self.common().phi(MachineRepresentation::Tagged, 2),
            value_true,
            value_false,
            control,
        );
        let done = self.graph().new_node_node_control_node(
            self.common().phi(MachineRepresentation::Tagged, 2),
            done_true,
            done_false,
            control,
        );
        // Create IteratorResult object.
        value = effect.assign(self.graph().new_node_node_node_effect_4(
            self.javascript().create_iter_result_object(),
            value,
            done,
            context,
            effect,
        ));
        self.replace_with_value(node, value, effect.to_node_ptr(), control.to_node_ptr());
        AdvancedReducer::replace(value)
    }

    /// For iterators that come from somewhere else, above all from the frame at an
    /// OSR entry. The kind of the iteration and of the elements is read at run time.
    pub unsafe fn reduce_unknown_array_iterator_prototype_next(&self, node: Ptr<Node>) -> Reduction {
        if !self.dependencies().depend_on_no_elements_protector() {
            return Reducer::no_change();
        }
        rt::object!(a = JSCallReducerAssembler::construct(self.p(), node, Ptr::null(), Ptr::null()));
        let subgraph = a.reduce_unknown_array_iterator_prototype_next();
        self.replace_with_subgraph(a, subgraph.to_node_ptr())
    }

    /// ES6 section 21.1.3.2 String.prototype.charCodeAt ( pos )
    pub unsafe fn reduce_string_prototype_string_char_code_at(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        let p = n.parameters();
        if !matches!(p.speculation_mode(), SpeculationMode::AllowSpeculation)
            && !matches!(p.speculation_mode(), SpeculationMode::DisallowBoundsCheckSpeculation)
        {
            return Reducer::no_change();
        }
        rt::object!(a = JSCallReducerAssembler::construct(self.p(), node, Ptr::null(), Ptr::null()));
        let subgraph = a.reduce_string_prototype_char_code_at(p.speculation_mode()).to_node_ptr();
        self.replace_with_subgraph(a, subgraph)
    }

    /// ES6 section 21.1.3.3 String.prototype.codePointAt ( pos )
    pub unsafe fn reduce_string_prototype_string_code_point_at(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        let p = n.parameters();
        if !matches!(p.speculation_mode(), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        let mut receiver = n.receiver().to_node_ptr();
        let mut index = get_argument_or_zero_if_undefined(n.p(), 0, self.jsgraph());
        let effect = n.base.base.effect();
        let control = n.base.base.control();
        // Ensure that the {receiver} is actually a String.
        receiver = effect.assign(self.graph().new_node_effect_node_control(
            self.simplified().check_string(p.feedback()),
            receiver,
            effect,
            control,
        ));
        // Determine the {receiver} length.
        let receiver_length = self.graph().new_node_with_node(self.simplified().string_length(), receiver);
        // TODO(olivf): Support SpeculationMode::kOutOfBands.
        // Check that the {index} is within range.
        index = effect.assign(self.graph().new_node_node_effect(
            self.simplified().check_bounds(p.feedback(), BytecodeGraphBuilderFlags::new()),
            index,
            receiver_length,
            effect,
            control,
        ));
        // Return the character from the {receiver} as single character string.
        let value = effect.assign(self.graph().new_node_node_effect(
            self.simplified().string_code_point_at(),
            receiver,
            index,
            effect,
            control,
        ));
        self.replace_with_value(node, value, effect.to_node_ptr(), control.to_node_ptr());
        AdvancedReducer::replace(value)
    }

    /// ES section 21.1.3.20
    /// String.prototype.startsWith ( searchString [ , position ] )
    pub unsafe fn reduce_string_prototype_starts_with(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        let p = n.parameters();
        if !matches!(p.speculation_mode(), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        let search_element = JSCallOrConstructNode::argument_or_undefined(&n, 0, self.jsgraph());
        // Here are three conditions:
        // First, If search_element is definitely not a string, we make no change.
        // Second, If search_element is definitely a string and its length is less
        // or equal than max inline matching sequence threshold, we could inline
        // the entire matching sequence.
        // Third, we try to inline, and have a runtime deopt if search_element is
        // not a string.
        let search_element_matcher = HeapObjectMatcher::new(search_element.to_node_ptr());
        if search_element_matcher.has_resolved_value() {
            let target_ref = search_element_matcher.ref_(self.broker()).base;
            if !target_ref.is_string() {
                return Reducer::no_change();
            }
            let search_element_string = target_ref.as_string();
            if !search_element_string.is_content_accessible() {
                return Reducer::no_change();
            }
            let length = search_element_string.length() as i32;
            // If search_element's length is less or equal than
            // MAX_INLINE_MATCH_SEQUENCE, we inline the entire
            // matching sequence.
            if length <= Self::MAX_INLINE_MATCH_SEQUENCE {
                rt::object!(a = JSCallReducerAssembler::construct(self.p(), node, Ptr::null(), Ptr::null()));
                let subgraph = a
                    .reduce_string_prototype_starts_with_with_search_element_string(search_element_string)
                    .to_node_ptr();
                return self.replace_with_subgraph(a, subgraph);
            }
        }
        rt::object!(a = JSCallReducerAssembler::construct(self.p(), node, Ptr::null(), Ptr::null()));
        let subgraph = a.reduce_string_prototype_starts_with().to_node_ptr();
        self.replace_with_subgraph(a, subgraph)
    }

    /// ES section 21.1.3.7
    /// String.prototype.endsWith(searchString [, endPosition])
    pub unsafe fn reduce_string_prototype_ends_with(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        let p = n.parameters();
        if !matches!(p.speculation_mode(), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        let search_element = JSCallOrConstructNode::argument_or_undefined(&n, 0, self.jsgraph());
        // Here are three conditions:
        // First, If search_element is definitely not a string, we make no change.
        // Second, If search_element is definitely a string and its length is less
        // or equal than max inline matching sequence threshold, we could inline
        // the entire matching sequence.
        // Third, we try to inline, and have a runtime deopt if search_element is
        // not a string.
        let search_element_matcher = HeapObjectMatcher::new(search_element.to_node_ptr());
        if search_element_matcher.has_resolved_value() {
            let target_ref = search_element_matcher.ref_(self.broker()).base;
            if !target_ref.is_string() {
                return Reducer::no_change();
            }
            let search_element_string = target_ref.as_string();
            if !search_element_string.is_content_accessible() {
                return Reducer::no_change();
            }
            let length = search_element_string.length() as i32;
            // If search_element's length is less or equal than
            // MAX_INLINE_MATCH_SEQUENCE, we inline the entire
            // matching sequence.
            if length <= Self::MAX_INLINE_MATCH_SEQUENCE {
                rt::object!(a = JSCallReducerAssembler::construct(self.p(), node, Ptr::null(), Ptr::null()));
                let subgraph =
                    a.reduce_string_prototype_ends_with_with_search_element_string(search_element_string).to_node_ptr();
                return self.replace_with_subgraph(a, subgraph);
            }
        }
        rt::object!(a = JSCallReducerAssembler::construct(self.p(), node, Ptr::null(), Ptr::null()));
        let subgraph = a.reduce_string_prototype_ends_with().to_node_ptr();
        self.replace_with_subgraph(a, subgraph)
    }

    /// ES section 21.1.3.1 String.prototype.charAt ( pos )
    pub unsafe fn reduce_string_prototype_char_at(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        let p = n.parameters();
        if !matches!(p.speculation_mode(), SpeculationMode::AllowSpeculation)
            && !matches!(p.speculation_mode(), SpeculationMode::DisallowBoundsCheckSpeculation)
        {
            return Reducer::no_change();
        }
        let receiver = n.receiver().to_node_ptr();
        let index =
            JSCallOrConstructNode::argument_or(&n, 0, TNode::from_t_node_number(self.jsgraph().zero_constant()))
                .to_node_ptr();
        // Attempt to constant fold the operation when we know
        // that receiver is a string and index is a number.
        let receiver_matcher = HeapObjectMatcher::new(receiver);
        let index_matcher = NumberMatcher::new(index);
        if receiver_matcher.has_resolved_value() {
            let receiver_ref = receiver_matcher.ref_(self.broker());
            if !receiver_ref.is_string() {
                return Reducer::no_change();
            }
            let receiver_string = receiver_ref.as_string();
            let is_content_accessible = receiver_string.is_content_accessible();
            let is_integer_in_max_range = index_matcher.is_integer()
                && index_matcher.is_in_range(Ptr::to(&mut 0.0), Ptr::to(&mut (JSObject::MAX_ELEMENT_INDEX as f64)));
            if is_content_accessible && is_integer_in_max_range {
                rt::object!(a = JSCallReducerAssembler::construct(self.p(), node, Ptr::null(), Ptr::null()));
                let subgraph = a
                    .reduce_string_prototype_char_at_string_ref(
                        receiver_string,
                        rt::f64_to_u32(*ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::resolved_value(
                            &index_matcher,
                        )),
                    )
                    .to_node_ptr();
                return self.replace_with_subgraph(a, subgraph);
            }
        }
        rt::object!(a = JSCallReducerAssembler::construct(self.p(), node, Ptr::null(), Ptr::null()));
        let subgraph = a.reduce_string_prototype_char_at(p.speculation_mode()).to_node_ptr();
        self.replace_with_subgraph(a, subgraph)
    }

    pub unsafe fn reduce_string_prototype_to_lower_case_intl(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        let p = n.parameters();
        if !matches!(p.speculation_mode(), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        let effect = n.base.base.effect();
        let control = n.base.base.control();
        let frame_state = n.base.base.frame_state();
        let receiver = effect.assign(self.graph().new_node_effect_t_node_control(
            self.simplified().check_string(p.feedback()),
            n.receiver(),
            effect,
            control,
        ));
        node.replace_input(0, receiver);
        node.replace_input(1, frame_state.to_node_ptr());
        node.replace_input(2, n.base.base.context().to_node_ptr());
        node.replace_input(3, effect.to_node_ptr());
        node.replace_input(4, control.to_node_ptr());
        node.trim_input_count(5);
        NodeProperties::change_op(node, self.simplified().string_to_lower_case_intl());
        Reducer::changed(node)
    }

    pub unsafe fn reduce_string_prototype_to_upper_case_intl(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        let p = n.parameters();
        if !matches!(p.speculation_mode(), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        let effect = n.base.base.effect();
        let control = n.base.base.control();
        let frame_state = n.base.base.frame_state();
        let receiver = effect.assign(self.graph().new_node_effect_t_node_control(
            self.simplified().check_string(p.feedback()),
            n.receiver(),
            effect,
            control,
        ));
        node.replace_input(0, receiver);
        node.replace_input(1, frame_state.to_node_ptr());
        node.replace_input(2, n.base.base.context().to_node_ptr());
        node.replace_input(3, effect.to_node_ptr());
        node.replace_input(4, control.to_node_ptr());
        node.trim_input_count(5);
        NodeProperties::change_op(node, self.simplified().string_to_upper_case_intl());
        Reducer::changed(node)
    }

    /// https://tc39.es/ecma262/#sec-string.fromcharcode
    pub unsafe fn reduce_string_from_char_code(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        let p = n.parameters();
        if !matches!(p.speculation_mode(), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        if n.argument_count() == 1 {
            let effect = n.base.base.effect();
            let control = n.base.base.control();
            let mut input = JSCallOrConstructNode::argument(&n, 0).to_node_ptr();
            input = effect.assign(self.graph().new_node_effect_node_control(
                self.simplified().speculative_to_number(NumberOperationHint::NumberOrOddball, p.feedback()),
                input,
                effect,
                control,
            ));
            let value = self.graph().new_node_with_node(self.simplified().string_from_single_char_code(), input);
            self.replace_with_value(node, value, effect.to_node_ptr(), Ptr::null());
            return AdvancedReducer::replace(value);
        }
        Reducer::no_change()
    }

    /// https://tc39.es/ecma262/#sec-string.fromcodepoint
    pub unsafe fn reduce_string_from_code_point(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        let p = n.parameters();
        if !matches!(p.speculation_mode(), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        if n.argument_count() != 1 {
            return Reducer::no_change();
        }
        let effect = n.base.base.effect();
        let control = n.base.base.control();
        let mut input = JSCallOrConstructNode::argument(&n, 0).to_node_ptr();
        input = effect.assign(self.graph().new_node_node_effect(
            self.simplified().check_bounds(
                p.feedback(),
                BytecodeGraphBuilderFlags::from_flag(check_bounds_flag::CONVERT_STRING_AND_MINUS_ZERO),
            ),
            input,
            self.jsgraph().constant_no_hole((0x10FFFFi32 + 1) as f64),
            effect,
            control,
        ));
        let value = self.graph().new_node_with_node(self.simplified().string_from_single_code_point(), input);
        self.replace_with_value(node, value, effect.to_node_ptr(), Ptr::null());
        AdvancedReducer::replace(value)
    }

    pub unsafe fn reduce_string_prototype_iterator(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        let p = n.parameters();
        if !matches!(p.speculation_mode(), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        effect = self.graph().new_node_node_node_operator(
            self.simplified().check_string(p.feedback()),
            n.receiver(),
            effect,
            control,
        );
        let receiver = effect;
        effect = self.graph().new_node_t_node_node_operator(
            self.javascript().create_string_iterator(),
            receiver,
            self.jsgraph().no_context_constant(),
            effect,
        );
        let iterator = effect;
        self.replace_with_value(node, iterator, effect, control);
        AdvancedReducer::replace(iterator)
    }

    pub unsafe fn reduce_string_prototype_locale_compare_intl(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        // Signature: receiver.localeCompare(compareString, locales, options)
        if n.argument_count() < 1 || n.argument_count() > 3 {
            return Reducer::no_change();
        }
        let m =
            HeapObjectMatcher::new(JSCallOrConstructNode::argument_or_undefined(&n, 1, self.jsgraph()).to_node_ptr());
        if !m.has_resolved_value() {
            return Reducer::no_change();
        }
        let locales: DirectHandle<Object, Handle<Object>> =
            if m.is(Ptr::to(&mut Handle_2::<HeapObject>::from_handle(self.factory().undefined_value()))) {
                DirectHandle::<Object, Handle<Object>>::from_handle_undefined(self.factory().undefined_value())
            } else {
                let ref_ = m.ref_(self.broker()).base;
                if !ref_.is_string() {
                    return Reducer::no_change();
                }
                let sref = ref_.as_string();
                let maybe_locales = sref.object_if_content_accessible(self.broker());
                if maybe_locales.to_bool() {
                    DirectHandle::<Object, Handle<Object>>::from_handle_string(*maybe_locales.deref_mut_2())
                } else {
                    return Reducer::no_change();
                }
            };
        let options = JSCallOrConstructNode::argument_or_undefined(&n, 2, self.jsgraph());
        let m = HeapObjectMatcher::new(options.to_node_ptr());
        if !m.is(Ptr::to(&mut Handle_2::<HeapObject>::from_handle(self.factory().undefined_value()))) {
            return Reducer::no_change();
        }
        if !matches!(
            Intl::compare_strings_options_for_local_isolate(
                self.broker().local_isolate_or_isolate(),
                locales,
                DirectHandle::from_handle_undefined(self.factory().undefined_value())
            ),
            CompareStringsOptions::TryFastPath
        ) {
            return Reducer::no_change();
        }
        // Reshape the js_call's value inputs to match StringLocaleCompareIntl's
        // input layout (target, receiver, compareString, locales, context,
        // frame_state), then swap the operator in place. In-place rewrite
        // preserves any if_exception edge attached to the js_call.
        node.remove_input(JSCallOrConstructNode::feedback_vector_index(&n));
        if n.argument_count() == 3 {
            node.remove_input(JSCallOrConstructNode::argument_index(2)); // drop options
        } else if n.argument_count() == 1 {
            node.insert_input(
                self.graph().zone(),
                JSCallOrConstructNode::last_argument_index(&n).wrapping_add(1),
                self.jsgraph().undefined_constant().to_node_ptr(),
            ); // pad locales
            // DCHECK_EQ(2, n.argument_count());
        }
        NodeProperties::change_op(node, self.simplified().string_locale_compare_intl());
        Reducer::changed(node)
    }

    pub unsafe fn reduce_string_iterator_prototype_next(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        let receiver = n.receiver().to_node_ptr();
        let effect = n.base.base.effect();
        let control = n.base.base.control();
        let context = n.base.base.context().to_node_ptr();
        rt::object!(inference = MapInference::construct(self.broker(), receiver, effect));
        if !inference.have_maps() {
            let p = n.parameters();
            if !matches!(p.speculation_mode(), SpeculationMode::AllowSpeculation) {
                return Reducer::no_change();
            }
            let mut creation = Ptr::<Node>::null();
            if !self.find_iterator_creation(node, IrOpcodeValue::JSCreateStringIterator, creation.p()) {
                return Reducer::no_change();
            }
            effect.assign(self.graph().new_node_effect_node_control(
                self.simplified().check_maps(
                    CheckMapsFlags::from_flag_check_maps_flag(CheckMapsFlag::None),
                    ZoneCompactSet::<MapRef>::with_handle(
                        self.native_context().initial_string_iterator_map(self.broker()),
                    ),
                    p.feedback(),
                ),
                receiver,
                effect,
                control,
            ));
        } else if !inference.all_of_instance_types_are(instance_types::JS_STRING_ITERATOR_TYPE) {
            return Reducer::no_change();
        }
        let string = effect.assign(self.graph().new_node_effect_node_control(
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_js_string_iterator_string())),
            receiver,
            effect,
            control,
        ));
        let mut index = effect.assign(self.graph().new_node_effect_node_control(
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_js_string_iterator_index())),
            receiver,
            effect,
            control,
        ));
        let length = self.graph().new_node_with_node(self.simplified().string_length(), string);
        // branch0: if (index < length)
        let check0 = self.graph().new_node_with_2_nodes(self.simplified().number_less_than(), index, length);
        let branch0 = self.graph().new_node_control_node(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            check0,
            control,
        );
        let mut etrue0 = effect.to_node_ptr();
        let if_true0 = self.graph().new_node_with_node(self.common().if_true(), branch0);
        let done_true = self.jsgraph().false_constant().to_node_ptr();
        etrue0 = self.graph().new_node_with_4_nodes(
            self.simplified().string_from_code_point_at(),
            string,
            index,
            etrue0,
            if_true0,
        );
        let vtrue0 = etrue0;
        // Update iterator.[[next_index]]
        let char_length = self.graph().new_node_with_node(self.simplified().string_length(), vtrue0);
        index = self.graph().new_node_with_2_nodes(self.simplified().number_add(), index, char_length);
        etrue0 = self.graph().new_node_with_4_nodes(
            self.simplified().store_field(Ptr::to(&mut AccessBuilder::for_js_string_iterator_index()), true),
            receiver,
            index,
            etrue0,
            if_true0,
        );
        let if_false0 = self.graph().new_node_with_node(self.common().if_false(), branch0);
        let vfalse0 = self.jsgraph().undefined_constant().to_node_ptr();
        let done_false = self.jsgraph().true_constant().to_node_ptr();
        control.assign(self.graph().new_node_with_2_nodes(self.common().merge(2), if_true0, if_false0));
        effect.assign(self.graph().new_node_effect_node_control(self.common().effect_phi(2), etrue0, effect, control));
        let mut value = self.graph().new_node_node_control_node(
            self.common().phi(MachineRepresentation::Tagged, 2),
            vtrue0,
            vfalse0,
            control,
        );
        let done = self.graph().new_node_node_control_node(
            self.common().phi(MachineRepresentation::Tagged, 2),
            done_true,
            done_false,
            control,
        );
        value = effect.assign(self.graph().new_node_node_node_effect_4(
            self.javascript().create_iter_result_object(),
            value,
            done,
            context,
            effect,
        ));
        self.replace_with_value(node, value, effect.to_node_ptr(), control.to_node_ptr());
        AdvancedReducer::replace(value)
    }

    /// https://tc39.es/ecma262/#sec-string.prototype.concat
    pub unsafe fn reduce_string_prototype_concat(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        let p = n.parameters();
        let parameter_count = n.argument_count();
        if parameter_count > 1 {
            return Reducer::no_change();
        }
        if !matches!(p.speculation_mode(), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        let effect = n.base.base.effect();
        let control = n.base.base.control();
        let receiver = effect.assign(self.graph().new_node_effect_t_node_control(
            self.simplified().check_string(p.feedback()),
            n.receiver(),
            effect,
            control,
        ));
        if parameter_count == 0 {
            self.replace_with_value(node, receiver, effect.to_node_ptr(), control.to_node_ptr());
            return AdvancedReducer::replace(receiver);
        }
        let argument = effect.assign(self.graph().new_node_effect_t_node_control(
            self.simplified().check_string(p.feedback()),
            JSCallOrConstructNode::argument(&n, 0),
            effect,
            control,
        ));
        let receiver_length = self.graph().new_node_with_node(self.simplified().string_length(), receiver);
        let argument_length = self.graph().new_node_with_node(self.simplified().string_length(), argument);
        let mut length =
            self.graph().new_node_with_2_nodes(self.simplified().number_add(), receiver_length, argument_length);
        length = effect.assign(self.graph().new_node_node_effect(
            self.simplified().check_bounds(p.feedback(), BytecodeGraphBuilderFlags::new()),
            length,
            self.jsgraph().constant_no_hole((String::MAX_LENGTH + 1) as f64),
            effect,
            control,
        ));
        let value = self.graph().new_node_with_3_nodes(self.simplified().string_concat(), length, receiver, argument);
        self.replace_with_value(node, value, effect.to_node_ptr(), control.to_node_ptr());
        AdvancedReducer::replace(value)
    }
}

pub unsafe fn create_string_create_lazy_deopt_continuation_frame_state(
    graph: Ptr<JSGraph>,
    shared: SharedFunctionInfoRef,
    target: Ptr<Node>,
    context: Ptr<Node>,
    outer_frame_state: Ptr<Node>,
) -> FrameState {
    let receiver = graph.tdz_hole_constant().to_node_ptr();
    let mut stack_parameters: [Ptr<Node>; 1] = [receiver];
    let stack_parameter_count = arraysize_2!(stack_parameters);
    create_java_script_builtin_continuation_frame_state(
        graph,
        shared,
        builtin::StringCreateLazyDeoptContinuation,
        target,
        context,
        stack_parameters.p().cast(),
        stack_parameter_count,
        outer_frame_state,
        ContinuationFrameStateMode::LAZY,
    )
}

impl JSCallReducer {
    pub unsafe fn reduce_string_constructor(&self, node: Ptr<Node>, constructor: JSFunctionRef) -> Reduction {
        let n = JSConstructNode::new(node);
        if n.target().to_node_ptr() != n.new_target().to_node_ptr() {
            return Reducer::no_change();
        }
        rt::dcheck!(eq_object_ref(
            constructor.base.base.base.base,
            self.native_context().string_function(self.broker).base.base.base.base
        ));
        rt::dcheck!(constructor.initial_map(self.broker).is_js_primitive_wrapper_map());
        let context = n.base.base.context().to_node_ptr();
        let mut frame_state = n.base.base.frame_state();
        let effect = n.base.base.effect();
        let control = n.base.base.control();
        let primitive_value: Ptr<Node>;
        if n.argument_count() == 0 {
            primitive_value = self.jsgraph().empty_string_constant().to_node_ptr();
        } else {
            // Insert a construct stub frame into the chain of frame states. This will
            // reconstruct the proper frame when deoptimizing within the constructor.
            frame_state = create_construct_invoke_stub_frame_state(
                node,
                frame_state.to_node_ptr(),
                constructor.shared(self.broker),
                context,
                self.common(),
                self.graph(),
            );
            // This continuation takes the newly created primitive string, and wraps it
            // in a string wrapper, matching create_string_wrapper.
            let continuation_frame_state = create_string_create_lazy_deopt_continuation_frame_state(
                self.jsgraph(),
                constructor.shared(self.broker),
                n.target().to_node_ptr(),
                context,
                frame_state.to_node_ptr(),
            )
            .to_node_ptr();
            primitive_value = effect.assign(control.assign(self.graph().new_node_node_node_effect(
                self.javascript().to_string(),
                JSCallOrConstructNode::argument(&n, 0),
                context,
                continuation_frame_state,
                effect,
                control,
            )));
            // Rewire potential exception edges.
            let mut on_exception: Ptr<Node> = Ptr::null();
            if NodeProperties::is_exceptional_call(node, on_exception.p()) {
                // Create appropriate {if_exception} and {if_success} nodes.
                let if_exception = self.graph().new_node_control_effect(self.common().if_exception(), effect, control);
                control.assign(self.graph().new_node_operator_control(self.common().if_success(), control));
                // Join the exception edges.
                let merge = self.graph().new_node_with_2_nodes(self.common().merge(2), if_exception, on_exception);
                let ephi =
                    self.graph().new_node_with_3_nodes(self.common().effect_phi(2), if_exception, on_exception, merge);
                let phi = self.graph().new_node_with_3_nodes(
                    self.common().phi(MachineRepresentation::Tagged, 2),
                    if_exception,
                    on_exception,
                    merge,
                );
                self.replace_with_value(on_exception, phi, ephi, merge);
                merge.replace_input(1, on_exception);
                ephi.replace_input(1, on_exception);
                phi.replace_input(1, on_exception);
            }
        }
        self.relax_controls(node, control.to_node_ptr());
        node.replace_input(0, primitive_value);
        node.replace_input(1, context);
        node.replace_input(2, effect.to_node_ptr());
        node.trim_input_count(3);
        NodeProperties::change_op(node, self.javascript().create_string_wrapper());
        Reducer::changed(node)
    }

    pub unsafe fn reduce_promise_constructor(&self, node: Ptr<Node>) -> Reduction {
        rt::object!(a = PromiseBuiltinReducerAssembler::construct(self.p(), node));
        // We only inline when we have the executor.
        if a.construct_arity() < 1 {
            return Reducer::no_change();
        }
        // Only handle builtins Promises, not subclasses.
        if a.target_input().to_node_ptr() != a.new_target_input().to_node_ptr() {
            return Reducer::no_change();
        }
        if !self.dependencies().depend_on_promise_hook_protector() {
            return Reducer::no_change();
        }
        let subgraph = a.reduce_promise_constructor(self.native_context());
        self.replace_with_subgraph(a.cast(), subgraph.to_node_ptr())
    }

    /// Helper to verify promise receiver maps are as expected.
    /// On bailout from a reduction, be sure to return inference.no_change().
    pub unsafe fn do_promise_checks(&self, inference: Ptr<MapInference>) -> bool {
        if !inference.have_maps() {
            return false;
        }
        let receiver_maps = inference.get_maps();
        // Check whether all {receiver_maps} are JSPromise maps and
        // have the initial Promise.prototype as their [[Prototype]].
        let begin = receiver_maps.begin();
        let end = receiver_maps.end();
        while begin.ne(end) {
            let receiver_map = begin.deref();
            if !receiver_map.is_js_promise_map() {
                return false;
            }
            let prototype = receiver_map.prototype(self.broker());
            if !prototype.equals(self.native_context().promise_prototype(self.broker()).base.base.base) {
                return false;
            }
            begin.inc();
        }
        true
    }

    /// https://tc39.es/ecma262/#sec-promise.prototype.catch
    pub unsafe fn reduce_promise_prototype_catch(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        let p = n.parameters();
        if !matches!(p.speculation_mode(), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        let mut arity = p.arity_without_implicit_args();
        let receiver = n.receiver().to_node_ptr();
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        rt::object!(inference = MapInference::construct(self.broker(), receiver, effect));
        if !self.do_promise_checks(inference) {
            return inference.no_change();
        }
        if !self.dependencies().depend_on_promise_then_protector() {
            return inference.no_change();
        }
        inference.rely_on_maps_prefer_stability(self.dependencies(), self.jsgraph(), effect.p(), control, p.feedback());
        // Massage the {node} to call "then" instead by first removing all inputs
        // following the onRejected parameter, and then filling up the parameters
        // to two inputs from the left with undefined.
        let target = self.jsgraph().constant_no_hole_object_ref(
            self.native_context().promise_then(self.broker()).base.base.base.base,
            self.broker(),
        );
        NodeProperties::replace_value_input(node, target, 0);
        NodeProperties::replace_effect_input(node, effect.to_node_ptr(), 0);
        while arity > 1 {
            node.remove_input(3);
            arity -= 1;
        }
        while arity < 2 {
            node.insert_input(self.graph().zone(), 2, self.jsgraph().undefined_constant().to_node_ptr());
            arity += 1;
        }
        NodeProperties::change_op(
            node,
            self.javascript().call(
                JSCallOrConstructNode::arity_for_argc(arity) as usize,
                p.frequency(),
                p.feedback(),
                ConvertReceiverMode::NotNullOrUndefined,
                p.speculation_mode(),
                CallFeedbackRelation::Unrelated,
            ),
        );
        Reducer::changed(node).followed_by(self.reduce_promise_prototype_then(node))
    }

    pub unsafe fn create_closure_from_builtin_shared_function_info(
        &self,
        shared: SharedFunctionInfoRef,
        context: Ptr<Node>,
        effect: Ptr<Node>,
        control: Ptr<Node>,
    ) -> Ptr<Node> {
        rt::dcheck!(shared.has_builtin_id());
        let feedback_cell = self.isolate().factory().many_closures_cell();
        self.graph().new_node_with_4_nodes(
            self.javascript().create_closure(shared),
            self.jsgraph().heap_constant_no_hole(Handle_2::from_handle(feedback_cell)),
            context,
            effect,
            control,
        )
    }

    /// https://tc39.es/ecma262/#sec-promise.prototype.finally
    pub unsafe fn reduce_promise_prototype_finally(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        let p = n.parameters();
        let mut arity = p.arity_without_implicit_args();
        let receiver = n.receiver().to_node_ptr();
        let on_finally = JSCallOrConstructNode::argument_or_undefined(&n, 0, self.jsgraph()).to_node_ptr();
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        if !matches!(p.speculation_mode(), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        rt::object!(inference = MapInference::construct(self.broker(), receiver, effect));
        if !self.do_promise_checks(inference) {
            return inference.no_change();
        }
        let receiver_maps = inference.get_maps();
        if !self.dependencies().depend_on_promise_hook_protector() {
            return inference.no_change();
        }
        if !self.dependencies().depend_on_promise_then_protector() {
            return inference.no_change();
        }
        if !self.dependencies().depend_on_promise_species_protector() {
            return inference.no_change();
        }
        inference.rely_on_maps_prefer_stability(self.dependencies(), self.jsgraph(), effect.p(), control, p.feedback());
        // Check if {on_finally} is callable, and if so wrap it into appropriate
        // closures that perform the finalization.
        let check = self.graph().new_node_with_node(self.simplified().object_is_callable(), on_finally);
        let branch = self.graph().new_node_control_node(
            self.common().branch(BranchHint::True, BranchSemantics::Unspecified),
            check,
            control,
        );
        let if_true = self.graph().new_node_with_node(self.common().if_true(), branch);
        let mut etrue = effect.to_node_ptr();
        let mut context =
            self.jsgraph().constant_no_hole_object_ref(self.native_context().base.base.base, self.broker());
        let constructor = self.jsgraph().constant_no_hole_object_ref(
            self.native_context().promise_function(self.broker()).base.base.base.base,
            self.broker(),
        );
        // Allocate shared context for the closures below.
        etrue = self.graph().new_node_with_3_nodes(
            self.javascript().create_function_context(
                self.native_context().scope_info(self.broker()),
                PromiseBuiltins::PROMISE_FINALLY_CONTEXT_LENGTH as i32 - ContextField::MIN_CONTEXT_SLOTS as i32,
                ScopeType::FUNCTION_SCOPE,
            ),
            context,
            etrue,
            if_true,
        );
        context = etrue;
        etrue = self.graph().new_node_with_4_nodes(
            self.simplified().store_field(
                Ptr::to(&mut AccessBuilder::for_context_slot(PromiseBuiltins::ON_FINALLY_SLOT as usize)),
                true,
            ),
            context,
            on_finally,
            etrue,
            if_true,
        );
        etrue = self.graph().new_node_with_4_nodes(
            self.simplified().store_field(
                Ptr::to(&mut AccessBuilder::for_context_slot(PromiseBuiltins::CONSTRUCTOR_SLOT as usize)),
                true,
            ),
            context,
            constructor,
            etrue,
            if_true,
        );
        // Allocate the closure for the reject case.
        let promise_catch_finally = make_ref_handle::<_, SharedFunctionInfoRef>(
            self.broker(),
            self.factory().promise_catch_finally_shared_fun(),
        );
        etrue = self.create_closure_from_builtin_shared_function_info(promise_catch_finally, context, etrue, if_true);
        let catch_true = etrue;
        // Allocate the closure for the fulfill case.
        let promise_then_finally = make_ref_handle::<_, SharedFunctionInfoRef>(
            self.broker(),
            self.factory().promise_then_finally_shared_fun(),
        );
        etrue = self.create_closure_from_builtin_shared_function_info(promise_then_finally, context, etrue, if_true);
        let then_true = etrue;
        let if_false = self.graph().new_node_with_node(self.common().if_false(), branch);
        let efalse = effect.to_node_ptr();
        let catch_false = on_finally;
        let then_false = on_finally;
        control.assign(self.graph().new_node_with_2_nodes(self.common().merge(2), if_true, if_false));
        effect.assign(self.graph().new_node_node_control_node(self.common().effect_phi(2), etrue, efalse, control));
        let catch_finally = self.graph().new_node_node_control_node(
            self.common().phi(MachineRepresentation::Tagged, 2),
            catch_true,
            catch_false,
            control,
        );
        let then_finally = self.graph().new_node_node_control_node(
            self.common().phi(MachineRepresentation::Tagged, 2),
            then_true,
            then_false,
            control,
        );
        // At this point we definitely know that {receiver} has one of the
        // {receiver_maps}, so insert a map_guard as a hint for the lowering
        // of the call to "then" below.
        effect.assign(self.graph().new_node_effect_node_control(
            self.simplified().map_guard(*receiver_maps),
            receiver,
            effect,
            control,
        ));
        // Massage the {node} to call "then" instead by first removing all inputs
        // following the onFinally parameter, and then replacing the only parameter
        // input with the {on_finally} value.
        let target = self.jsgraph().constant_no_hole_object_ref(
            self.native_context().promise_then(self.broker()).base.base.base.base,
            self.broker(),
        );
        NodeProperties::replace_value_input(node, target, JSCallNode::target_index());
        NodeProperties::replace_effect_input(node, effect.to_node_ptr(), 0);
        NodeProperties::replace_control_input(node, control.to_node_ptr(), 0);
        while arity > 2 {
            node.remove_input(2);
            arity -= 1;
        }
        while arity < 2 {
            node.insert_input(self.graph().zone(), 2, then_finally);
            arity += 1;
        }
        node.replace_input(2, then_finally);
        node.replace_input(3, catch_finally);
        NodeProperties::change_op(
            node,
            self.javascript().call(
                JSCallOrConstructNode::arity_for_argc(arity) as usize,
                p.frequency(),
                p.feedback(),
                ConvertReceiverMode::NotNullOrUndefined,
                p.speculation_mode(),
                CallFeedbackRelation::Unrelated,
            ),
        );
        Reducer::changed(node).followed_by(self.reduce_promise_prototype_then(node))
    }

    pub unsafe fn reduce_promise_prototype_then(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        let p = n.parameters();
        if !matches!(p.speculation_mode(), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        let receiver = n.receiver().to_node_ptr();
        let mut on_fulfilled = JSCallOrConstructNode::argument_or_undefined(&n, 0, self.jsgraph()).to_node_ptr();
        let mut on_rejected = JSCallOrConstructNode::argument_or_undefined(&n, 1, self.jsgraph()).to_node_ptr();
        let context = n.base.base.context().to_node_ptr();
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        let frame_state = n.base.base.frame_state();
        rt::object!(inference = MapInference::construct(self.broker(), receiver, effect));
        if !self.do_promise_checks(inference) {
            return inference.no_change();
        }
        if !self.dependencies().depend_on_promise_hook_protector() {
            return inference.no_change();
        }
        if !self.dependencies().depend_on_promise_species_protector() {
            return inference.no_change();
        }
        inference.rely_on_maps_prefer_stability(self.dependencies(), self.jsgraph(), effect.p(), control, p.feedback());
        // Check that {on_fulfilled} is callable.
        on_fulfilled = self.graph().new_node_node_t_node_operator(
            self.common().select(MachineRepresentation::Tagged, BranchHint::True, BranchSemantics::Unspecified),
            self.graph().new_node_with_node(self.simplified().object_is_callable(), on_fulfilled),
            on_fulfilled,
            self.jsgraph().undefined_constant(),
        );
        // Check that {on_rejected} is callable.
        on_rejected = self.graph().new_node_node_t_node_operator(
            self.common().select(MachineRepresentation::Tagged, BranchHint::True, BranchSemantics::Unspecified),
            self.graph().new_node_with_node(self.simplified().object_is_callable(), on_rejected),
            on_rejected,
            self.jsgraph().undefined_constant(),
        );
        // Create the resulting JSPromise.
        let mut promise = effect.assign(self.graph().new_node_effect_node_operator(
            self.javascript().create_promise(),
            context,
            effect,
        ));
        // Chain {result} onto {receiver}.
        promise = effect.assign(self.graph().new_node_node_node_node_5(
            self.javascript().perform_promise_then(),
            receiver,
            on_fulfilled,
            on_rejected,
            promise,
            context,
            frame_state,
            effect,
            control,
        ));
        // At this point we know that {promise} is going to have the
        // initial Promise map, since even if {perform_promise_then}
        // above called into the host rejection tracker, the {promise}
        // doesn't escape to user JavaScript. So bake this information
        // into the graph such that subsequent passes can use the
        // information for further optimizations.
        let promise_map = self.native_context().promise_function(self.broker()).initial_map(self.broker());
        effect.assign(self.graph().new_node_effect_node_control(
            self.simplified().map_guard(ZoneCompactSet::<MapRef>::with_handle(promise_map)),
            promise,
            effect,
            control,
        ));
        self.replace_with_value(node, promise, effect.to_node_ptr(), control.to_node_ptr());
        AdvancedReducer::replace(promise)
    }

    /// https://tc39.es/ecma262/#sec-promise.resolve
    pub unsafe fn reduce_promise_resolve_trampoline(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        let receiver = n.receiver().to_node_ptr();
        let value = JSCallOrConstructNode::argument_or_undefined(&n, 0, self.jsgraph()).to_node_ptr();
        let context = n.base.base.context().to_node_ptr();
        let effect = n.base.base.effect();
        let control = n.base.base.control();
        let frame_state = n.base.base.frame_state();
        // Only reduce when the receiver is guaranteed to be a JSReceiver.
        rt::object!(inference = MapInference::construct(self.broker(), receiver, effect));
        if !inference.have_maps() || !inference.all_of_instance_types_are_js_receiver() {
            return Reducer::no_change();
        }
        // Morph the {node} into a JSPromiseResolve operation.
        node.replace_input(0, receiver);
        node.replace_input(1, value);
        node.replace_input(2, context);
        node.replace_input(3, frame_state.to_node_ptr());
        node.replace_input(4, effect.to_node_ptr());
        node.replace_input(5, control.to_node_ptr());
        node.trim_input_count(6);
        NodeProperties::change_op(node, self.javascript().promise_resolve());
        Reducer::changed(node)
    }

    /// https://tc39.es/ecma262/#sec-typedarray-constructors
    pub unsafe fn reduce_typed_array_constructor(&self, node: Ptr<Node>, shared: SharedFunctionInfoRef) -> Reduction {
        let n = JSConstructNode::new(node);
        let target = n.target().to_node_ptr();
        let arg0 = JSCallOrConstructNode::argument_or_undefined(&n, 0, self.jsgraph()).to_node_ptr();
        let arg1 = JSCallOrConstructNode::argument_or_undefined(&n, 1, self.jsgraph()).to_node_ptr();
        let arg2 = JSCallOrConstructNode::argument_or_undefined(&n, 2, self.jsgraph()).to_node_ptr();
        let new_target = n.new_target().to_node_ptr();
        let context = n.base.base.context().to_node_ptr();
        let mut frame_state = n.base.base.frame_state();
        let effect = n.base.base.effect();
        let control = n.base.base.control();
        // Insert a construct stub frame into the chain of frame states. This will
        // reconstruct the proper frame when deoptimizing within the constructor.
        frame_state = create_construct_invoke_stub_frame_state(
            node,
            frame_state.to_node_ptr(),
            shared,
            context,
            self.common(),
            self.graph(),
        );
        // This continuation just returns the newly created JSTypedArray. We
        // pass tdz_hole as the receiver, just like the builtin construct stub
        // does in this case.
        let receiver = self.jsgraph().tdz_hole_constant().to_node_ptr();
        let continuation_frame_state = create_generic_lazy_deopt_continuation_frame_state(
            self.jsgraph(),
            shared,
            target,
            context,
            receiver,
            frame_state.to_node_ptr(),
        )
        .to_node_ptr();
        let result = self.graph().new_node_node_node_node_8(
            self.javascript().create_typed_array(),
            target,
            new_target,
            arg0,
            arg1,
            arg2,
            context,
            continuation_frame_state,
            effect,
            control,
        );
        AdvancedReducer::replace(result)
    }

    /// https://tc39.es/ecma262/#sec-get-%typedarray%.prototype-@@tostringtag
    pub unsafe fn reduce_typed_array_prototype_to_string_tag(&self, node: Ptr<Node>) -> Reduction {
        let receiver = NodeProperties::get_value_input(node, 1);
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let mut control = NodeProperties::get_control_input(node, 0);
        let values = NodeVector::new(self.graph().zone());
        let effects = NodeVector::new(self.graph().zone());
        let controls = NodeVector::new(self.graph().zone());
        let smi_check = self.graph().new_node_with_node(self.simplified().object_is_smi(), receiver);
        control = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::False, BranchSemantics::Unspecified),
            smi_check,
            control,
        );
        values.push_back(Ptr::to(&mut self.jsgraph().undefined_constant().to_node_ptr()));
        effects.push_back_copy(effect.p());
        controls.push_back(Ptr::to(&mut self.graph().new_node_with_node(self.common().if_true(), control)));
        control = self.graph().new_node_with_node(self.common().if_false(), control);
        effect = self.graph().new_node_with_3_nodes(
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_map(
                WriteBarrierKind::MapWriteBarrier,
                SharedFlag::new(false),
            ))),
            receiver,
            effect,
            control,
        );
        let receiver_map = effect;
        effect = self.graph().new_node_with_3_nodes(
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_map_bit_field2())),
            receiver_map,
            effect,
            control,
        );
        let receiver_bit_field2 = effect;
        let mut receiver_elements_kind = self.graph().new_node_with_2_nodes(
            self.simplified().number_shift_right_logical(),
            self.graph().new_node_with_2_nodes(
                self.simplified().number_bitwise_and(),
                receiver_bit_field2,
                self.jsgraph().constant_no_hole(BitField::<ElementsKind, 2, 6, u8>::MASK_ELEMENTS_KIND as f64),
            ),
            self.jsgraph().constant_no_hole(BIT_FIELD_SHIFT_2 as f64),
        );
        // Offset the elements kind by FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND,
        // so that the branch cascade below is turned into a simple table
        // switch by the ControlFlowOptimizer later.
        receiver_elements_kind = self.graph().new_node_with_2_nodes(
            self.simplified().number_subtract(),
            receiver_elements_kind,
            self.jsgraph().constant_no_hole(ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as u8 as f64),
        );
        // To be converted into a switch by the ControlFlowOptimizer, the below
        // code requires that TYPED_ARRAYS and RAB_GSAB_TYPED_ARRAYS are consecutive.
        const {
            assert!(
                ElementsKind::LAST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32 + 1
                    == ElementsKind::FIRST_RAB_GSAB_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
            )
        };
        let check = self.graph().new_node_with_2_nodes(
            self.simplified().number_equal(),
            receiver_elements_kind,
            self.jsgraph().constant_no_hole(
                (ElementsKind::UINT8_ELEMENTS as i32 - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32)
                    as f64,
            ),
        );
        control = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        values.push_back(Ptr::to(&mut self.jsgraph().constant_no_hole_object_ref(
            self.broker().get_typed_array_string_tag(ElementsKind::UINT8_ELEMENTS).base.base.base,
            self.broker(),
        )));
        effects.push_back_copy(effect.p());
        controls.push_back(Ptr::to(&mut self.graph().new_node_with_node(self.common().if_true(), control)));
        control = self.graph().new_node_with_node(self.common().if_false(), control);
        let check = self.graph().new_node_with_2_nodes(
            self.simplified().number_equal(),
            receiver_elements_kind,
            self.jsgraph().constant_no_hole(
                (ElementsKind::INT8_ELEMENTS as i32 - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32)
                    as f64,
            ),
        );
        control = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        values.push_back(Ptr::to(&mut self.jsgraph().constant_no_hole_object_ref(
            self.broker().get_typed_array_string_tag(ElementsKind::INT8_ELEMENTS).base.base.base,
            self.broker(),
        )));
        effects.push_back_copy(effect.p());
        controls.push_back(Ptr::to(&mut self.graph().new_node_with_node(self.common().if_true(), control)));
        control = self.graph().new_node_with_node(self.common().if_false(), control);
        let check = self.graph().new_node_with_2_nodes(
            self.simplified().number_equal(),
            receiver_elements_kind,
            self.jsgraph().constant_no_hole(
                (ElementsKind::UINT16_ELEMENTS as i32 - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32)
                    as f64,
            ),
        );
        control = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        values.push_back(Ptr::to(&mut self.jsgraph().constant_no_hole_object_ref(
            self.broker().get_typed_array_string_tag(ElementsKind::UINT16_ELEMENTS).base.base.base,
            self.broker(),
        )));
        effects.push_back_copy(effect.p());
        controls.push_back(Ptr::to(&mut self.graph().new_node_with_node(self.common().if_true(), control)));
        control = self.graph().new_node_with_node(self.common().if_false(), control);
        let check = self.graph().new_node_with_2_nodes(
            self.simplified().number_equal(),
            receiver_elements_kind,
            self.jsgraph().constant_no_hole(
                (ElementsKind::INT16_ELEMENTS as i32 - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32)
                    as f64,
            ),
        );
        control = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        values.push_back(Ptr::to(&mut self.jsgraph().constant_no_hole_object_ref(
            self.broker().get_typed_array_string_tag(ElementsKind::INT16_ELEMENTS).base.base.base,
            self.broker(),
        )));
        effects.push_back_copy(effect.p());
        controls.push_back(Ptr::to(&mut self.graph().new_node_with_node(self.common().if_true(), control)));
        control = self.graph().new_node_with_node(self.common().if_false(), control);
        let check = self.graph().new_node_with_2_nodes(
            self.simplified().number_equal(),
            receiver_elements_kind,
            self.jsgraph().constant_no_hole(
                (ElementsKind::UINT32_ELEMENTS as i32 - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32)
                    as f64,
            ),
        );
        control = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        values.push_back(Ptr::to(&mut self.jsgraph().constant_no_hole_object_ref(
            self.broker().get_typed_array_string_tag(ElementsKind::UINT32_ELEMENTS).base.base.base,
            self.broker(),
        )));
        effects.push_back_copy(effect.p());
        controls.push_back(Ptr::to(&mut self.graph().new_node_with_node(self.common().if_true(), control)));
        control = self.graph().new_node_with_node(self.common().if_false(), control);
        let check = self.graph().new_node_with_2_nodes(
            self.simplified().number_equal(),
            receiver_elements_kind,
            self.jsgraph().constant_no_hole(
                (ElementsKind::INT32_ELEMENTS as i32 - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32)
                    as f64,
            ),
        );
        control = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        values.push_back(Ptr::to(&mut self.jsgraph().constant_no_hole_object_ref(
            self.broker().get_typed_array_string_tag(ElementsKind::INT32_ELEMENTS).base.base.base,
            self.broker(),
        )));
        effects.push_back_copy(effect.p());
        controls.push_back(Ptr::to(&mut self.graph().new_node_with_node(self.common().if_true(), control)));
        control = self.graph().new_node_with_node(self.common().if_false(), control);
        let check = self.graph().new_node_with_2_nodes(
            self.simplified().number_equal(),
            receiver_elements_kind,
            self.jsgraph().constant_no_hole(
                (ElementsKind::BIGUINT64_ELEMENTS as i32 - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32)
                    as f64,
            ),
        );
        control = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        values.push_back(Ptr::to(&mut self.jsgraph().constant_no_hole_object_ref(
            self.broker().get_typed_array_string_tag(ElementsKind::BIGUINT64_ELEMENTS).base.base.base,
            self.broker(),
        )));
        effects.push_back_copy(effect.p());
        controls.push_back(Ptr::to(&mut self.graph().new_node_with_node(self.common().if_true(), control)));
        control = self.graph().new_node_with_node(self.common().if_false(), control);
        let check = self.graph().new_node_with_2_nodes(
            self.simplified().number_equal(),
            receiver_elements_kind,
            self.jsgraph().constant_no_hole(
                (ElementsKind::BIGINT64_ELEMENTS as i32 - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32)
                    as f64,
            ),
        );
        control = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        values.push_back(Ptr::to(&mut self.jsgraph().constant_no_hole_object_ref(
            self.broker().get_typed_array_string_tag(ElementsKind::BIGINT64_ELEMENTS).base.base.base,
            self.broker(),
        )));
        effects.push_back_copy(effect.p());
        controls.push_back(Ptr::to(&mut self.graph().new_node_with_node(self.common().if_true(), control)));
        control = self.graph().new_node_with_node(self.common().if_false(), control);
        let check = self.graph().new_node_with_2_nodes(
            self.simplified().number_equal(),
            receiver_elements_kind,
            self.jsgraph().constant_no_hole(
                (ElementsKind::UINT8_CLAMPED_ELEMENTS as i32
                    - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) as f64,
            ),
        );
        control = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        values.push_back(Ptr::to(&mut self.jsgraph().constant_no_hole_object_ref(
            self.broker().get_typed_array_string_tag(ElementsKind::UINT8_CLAMPED_ELEMENTS).base.base.base,
            self.broker(),
        )));
        effects.push_back_copy(effect.p());
        controls.push_back(Ptr::to(&mut self.graph().new_node_with_node(self.common().if_true(), control)));
        control = self.graph().new_node_with_node(self.common().if_false(), control);
        let check = self.graph().new_node_with_2_nodes(
            self.simplified().number_equal(),
            receiver_elements_kind,
            self.jsgraph().constant_no_hole(
                (ElementsKind::FLOAT32_ELEMENTS as i32 - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32)
                    as f64,
            ),
        );
        control = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        values.push_back(Ptr::to(&mut self.jsgraph().constant_no_hole_object_ref(
            self.broker().get_typed_array_string_tag(ElementsKind::FLOAT32_ELEMENTS).base.base.base,
            self.broker(),
        )));
        effects.push_back_copy(effect.p());
        controls.push_back(Ptr::to(&mut self.graph().new_node_with_node(self.common().if_true(), control)));
        control = self.graph().new_node_with_node(self.common().if_false(), control);
        let check = self.graph().new_node_with_2_nodes(
            self.simplified().number_equal(),
            receiver_elements_kind,
            self.jsgraph().constant_no_hole(
                (ElementsKind::FLOAT64_ELEMENTS as i32 - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32)
                    as f64,
            ),
        );
        control = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        values.push_back(Ptr::to(&mut self.jsgraph().constant_no_hole_object_ref(
            self.broker().get_typed_array_string_tag(ElementsKind::FLOAT64_ELEMENTS).base.base.base,
            self.broker(),
        )));
        effects.push_back_copy(effect.p());
        controls.push_back(Ptr::to(&mut self.graph().new_node_with_node(self.common().if_true(), control)));
        control = self.graph().new_node_with_node(self.common().if_false(), control);
        let check = self.graph().new_node_with_2_nodes(
            self.simplified().number_equal(),
            receiver_elements_kind,
            self.jsgraph().constant_no_hole(
                (ElementsKind::FLOAT16_ELEMENTS as i32 - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32)
                    as f64,
            ),
        );
        control = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        values.push_back(Ptr::to(&mut self.jsgraph().constant_no_hole_object_ref(
            self.broker().get_typed_array_string_tag(ElementsKind::FLOAT16_ELEMENTS).base.base.base,
            self.broker(),
        )));
        effects.push_back_copy(effect.p());
        controls.push_back(Ptr::to(&mut self.graph().new_node_with_node(self.common().if_true(), control)));
        control = self.graph().new_node_with_node(self.common().if_false(), control);
        let check = self.graph().new_node_with_2_nodes(
            self.simplified().number_equal(),
            receiver_elements_kind,
            self.jsgraph().constant_no_hole(
                (ElementsKind::RAB_GSAB_UINT8_ELEMENTS as i32
                    - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) as f64,
            ),
        );
        control = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        values.push_back(Ptr::to(&mut self.jsgraph().constant_no_hole_object_ref(
            self.broker().get_typed_array_string_tag(ElementsKind::RAB_GSAB_UINT8_ELEMENTS).base.base.base,
            self.broker(),
        )));
        effects.push_back_copy(effect.p());
        controls.push_back(Ptr::to(&mut self.graph().new_node_with_node(self.common().if_true(), control)));
        control = self.graph().new_node_with_node(self.common().if_false(), control);
        let check = self.graph().new_node_with_2_nodes(
            self.simplified().number_equal(),
            receiver_elements_kind,
            self.jsgraph().constant_no_hole(
                (ElementsKind::RAB_GSAB_INT8_ELEMENTS as i32
                    - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) as f64,
            ),
        );
        control = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        values.push_back(Ptr::to(&mut self.jsgraph().constant_no_hole_object_ref(
            self.broker().get_typed_array_string_tag(ElementsKind::RAB_GSAB_INT8_ELEMENTS).base.base.base,
            self.broker(),
        )));
        effects.push_back_copy(effect.p());
        controls.push_back(Ptr::to(&mut self.graph().new_node_with_node(self.common().if_true(), control)));
        control = self.graph().new_node_with_node(self.common().if_false(), control);
        let check = self.graph().new_node_with_2_nodes(
            self.simplified().number_equal(),
            receiver_elements_kind,
            self.jsgraph().constant_no_hole(
                (ElementsKind::RAB_GSAB_UINT16_ELEMENTS as i32
                    - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) as f64,
            ),
        );
        control = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        values.push_back(Ptr::to(&mut self.jsgraph().constant_no_hole_object_ref(
            self.broker().get_typed_array_string_tag(ElementsKind::RAB_GSAB_UINT16_ELEMENTS).base.base.base,
            self.broker(),
        )));
        effects.push_back_copy(effect.p());
        controls.push_back(Ptr::to(&mut self.graph().new_node_with_node(self.common().if_true(), control)));
        control = self.graph().new_node_with_node(self.common().if_false(), control);
        let check = self.graph().new_node_with_2_nodes(
            self.simplified().number_equal(),
            receiver_elements_kind,
            self.jsgraph().constant_no_hole(
                (ElementsKind::RAB_GSAB_INT16_ELEMENTS as i32
                    - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) as f64,
            ),
        );
        control = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        values.push_back(Ptr::to(&mut self.jsgraph().constant_no_hole_object_ref(
            self.broker().get_typed_array_string_tag(ElementsKind::RAB_GSAB_INT16_ELEMENTS).base.base.base,
            self.broker(),
        )));
        effects.push_back_copy(effect.p());
        controls.push_back(Ptr::to(&mut self.graph().new_node_with_node(self.common().if_true(), control)));
        control = self.graph().new_node_with_node(self.common().if_false(), control);
        let check = self.graph().new_node_with_2_nodes(
            self.simplified().number_equal(),
            receiver_elements_kind,
            self.jsgraph().constant_no_hole(
                (ElementsKind::RAB_GSAB_UINT32_ELEMENTS as i32
                    - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) as f64,
            ),
        );
        control = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        values.push_back(Ptr::to(&mut self.jsgraph().constant_no_hole_object_ref(
            self.broker().get_typed_array_string_tag(ElementsKind::RAB_GSAB_UINT32_ELEMENTS).base.base.base,
            self.broker(),
        )));
        effects.push_back_copy(effect.p());
        controls.push_back(Ptr::to(&mut self.graph().new_node_with_node(self.common().if_true(), control)));
        control = self.graph().new_node_with_node(self.common().if_false(), control);
        let check = self.graph().new_node_with_2_nodes(
            self.simplified().number_equal(),
            receiver_elements_kind,
            self.jsgraph().constant_no_hole(
                (ElementsKind::RAB_GSAB_INT32_ELEMENTS as i32
                    - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) as f64,
            ),
        );
        control = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        values.push_back(Ptr::to(&mut self.jsgraph().constant_no_hole_object_ref(
            self.broker().get_typed_array_string_tag(ElementsKind::RAB_GSAB_INT32_ELEMENTS).base.base.base,
            self.broker(),
        )));
        effects.push_back_copy(effect.p());
        controls.push_back(Ptr::to(&mut self.graph().new_node_with_node(self.common().if_true(), control)));
        control = self.graph().new_node_with_node(self.common().if_false(), control);
        let check = self.graph().new_node_with_2_nodes(
            self.simplified().number_equal(),
            receiver_elements_kind,
            self.jsgraph().constant_no_hole(
                (ElementsKind::RAB_GSAB_BIGUINT64_ELEMENTS as i32
                    - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) as f64,
            ),
        );
        control = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        values.push_back(Ptr::to(&mut self.jsgraph().constant_no_hole_object_ref(
            self.broker().get_typed_array_string_tag(ElementsKind::RAB_GSAB_BIGUINT64_ELEMENTS).base.base.base,
            self.broker(),
        )));
        effects.push_back_copy(effect.p());
        controls.push_back(Ptr::to(&mut self.graph().new_node_with_node(self.common().if_true(), control)));
        control = self.graph().new_node_with_node(self.common().if_false(), control);
        let check = self.graph().new_node_with_2_nodes(
            self.simplified().number_equal(),
            receiver_elements_kind,
            self.jsgraph().constant_no_hole(
                (ElementsKind::RAB_GSAB_BIGINT64_ELEMENTS as i32
                    - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) as f64,
            ),
        );
        control = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        values.push_back(Ptr::to(&mut self.jsgraph().constant_no_hole_object_ref(
            self.broker().get_typed_array_string_tag(ElementsKind::RAB_GSAB_BIGINT64_ELEMENTS).base.base.base,
            self.broker(),
        )));
        effects.push_back_copy(effect.p());
        controls.push_back(Ptr::to(&mut self.graph().new_node_with_node(self.common().if_true(), control)));
        control = self.graph().new_node_with_node(self.common().if_false(), control);
        let check = self.graph().new_node_with_2_nodes(
            self.simplified().number_equal(),
            receiver_elements_kind,
            self.jsgraph().constant_no_hole(
                (ElementsKind::RAB_GSAB_UINT8_CLAMPED_ELEMENTS as i32
                    - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) as f64,
            ),
        );
        control = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        values.push_back(Ptr::to(&mut self.jsgraph().constant_no_hole_object_ref(
            self.broker().get_typed_array_string_tag(ElementsKind::RAB_GSAB_UINT8_CLAMPED_ELEMENTS).base.base.base,
            self.broker(),
        )));
        effects.push_back_copy(effect.p());
        controls.push_back(Ptr::to(&mut self.graph().new_node_with_node(self.common().if_true(), control)));
        control = self.graph().new_node_with_node(self.common().if_false(), control);
        let check = self.graph().new_node_with_2_nodes(
            self.simplified().number_equal(),
            receiver_elements_kind,
            self.jsgraph().constant_no_hole(
                (ElementsKind::RAB_GSAB_FLOAT32_ELEMENTS as i32
                    - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) as f64,
            ),
        );
        control = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        values.push_back(Ptr::to(&mut self.jsgraph().constant_no_hole_object_ref(
            self.broker().get_typed_array_string_tag(ElementsKind::RAB_GSAB_FLOAT32_ELEMENTS).base.base.base,
            self.broker(),
        )));
        effects.push_back_copy(effect.p());
        controls.push_back(Ptr::to(&mut self.graph().new_node_with_node(self.common().if_true(), control)));
        control = self.graph().new_node_with_node(self.common().if_false(), control);
        let check = self.graph().new_node_with_2_nodes(
            self.simplified().number_equal(),
            receiver_elements_kind,
            self.jsgraph().constant_no_hole(
                (ElementsKind::RAB_GSAB_FLOAT64_ELEMENTS as i32
                    - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) as f64,
            ),
        );
        control = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        values.push_back(Ptr::to(&mut self.jsgraph().constant_no_hole_object_ref(
            self.broker().get_typed_array_string_tag(ElementsKind::RAB_GSAB_FLOAT64_ELEMENTS).base.base.base,
            self.broker(),
        )));
        effects.push_back_copy(effect.p());
        controls.push_back(Ptr::to(&mut self.graph().new_node_with_node(self.common().if_true(), control)));
        control = self.graph().new_node_with_node(self.common().if_false(), control);
        let check = self.graph().new_node_with_2_nodes(
            self.simplified().number_equal(),
            receiver_elements_kind,
            self.jsgraph().constant_no_hole(
                (ElementsKind::RAB_GSAB_FLOAT16_ELEMENTS as i32
                    - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) as f64,
            ),
        );
        control = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        values.push_back(Ptr::to(&mut self.jsgraph().constant_no_hole_object_ref(
            self.broker().get_typed_array_string_tag(ElementsKind::RAB_GSAB_FLOAT16_ELEMENTS).base.base.base,
            self.broker(),
        )));
        effects.push_back_copy(effect.p());
        controls.push_back(Ptr::to(&mut self.graph().new_node_with_node(self.common().if_true(), control)));
        control = self.graph().new_node_with_node(self.common().if_false(), control);
        values.push_back(Ptr::to(&mut self.jsgraph().undefined_constant().to_node_ptr()));
        effects.push_back_copy(effect.p());
        controls.push_back_copy(control.p());
        let count = controls.size() as i32;
        control =
            self.graph().new_node_with_input_count(self.common().merge(count), count, controls.front_mut(), false);
        effects.push_back_copy(control.p());
        effect = self.graph().new_node_with_input_count(
            self.common().effect_phi(count),
            count.wrapping_add(1),
            effects.front_mut(),
            false,
        );
        values.push_back_copy(control.p());
        let value = self.graph().new_node_with_input_count(
            self.common().phi(MachineRepresentation::Tagged, count),
            count.wrapping_add(1),
            values.front_mut(),
            false,
        );
        self.replace_with_value(node, value, effect, control);
        AdvancedReducer::replace(value)
    }

    pub unsafe fn reduce_array_buffer_view_byte_length_accessor(
        &self,
        node: Ptr<Node>,
        instance_type: InstanceType,
        builtin: Builtin,
    ) -> Reduction {
        // TODO(v8:11111): Optimize for JS_RAB_GSAB_DATA_VIEW_TYPE too.
        rt::dcheck!(
            instance_type == instance_types::JS_TYPED_ARRAY_TYPE || instance_type == instance_types::JS_DATA_VIEW_TYPE
        );
        let receiver = NodeProperties::get_value_input(node, 1);
        let mut effect = Effect::new(NodeProperties::get_effect_input(node, 0));
        let control = Control::new(NodeProperties::get_control_input(node, 0));
        rt::object!(inference = MapInference::construct(self.broker(), receiver, effect));
        if !inference.have_maps() || !inference.all_of_instance_types_are(instance_type) {
            return inference.no_change();
        }
        rt::object!(elements_kinds = SetElementsKind::construct());
        let mut maybe_rab_gsab = false;
        if instance_type == instance_types::JS_TYPED_ARRAY_TYPE {
            let range = inference.get_maps();
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let map = begin.deref();
                let kind = map.elements_kind();
                elements_kinds.insert_copy_4(kind.p());
                if is_rab_gsab_typed_array_elements_kind(kind) {
                    maybe_rab_gsab = true;
                }
                begin.inc();
            }
        }
        if !maybe_rab_gsab {
            // We do not perform any change depending on this inference.
            inference.no_change();
            // Call default implementation for non-rab/gsab TAs.
            return self.reduce_array_buffer_view_accessor(
                node,
                instance_type,
                Ptr::to(&mut AccessBuilder::for_js_array_buffer_view_byte_length()),
                builtin,
            );
        }
        let p = call_parameters_of(node.op());
        if !matches!(p.speculation_mode(), SpeculationMode::AllowSpeculation) {
            return inference.no_change();
        }
        rt::dcheck!(p.feedback().is_valid());
        inference.rely_on_maps_prefer_stability(self.dependencies(), self.jsgraph(), effect.p(), control, p.feedback());
        let depended_on_detaching_protector = self.dependencies().depend_on_array_buffer_detaching_protector();
        if !depended_on_detaching_protector && instance_type == instance_types::JS_DATA_VIEW_TYPE {
            // DataView prototype accessors throw on detached ArrayBuffers instead of
            // return 0, so skip the optimization.
            //
            // TODO(turbofan): Ideally we would bail out if the buffer is actually
            // detached.
            return inference.no_change();
        }
        rt::object!(a = JSCallReducerAssembler::construct(self.p(), node, Ptr::null(), Ptr::null()));
        let typed_array = TNode::<JSTypedArray>::unchecked_cast(receiver);
        let mut length: TNode<Number> = {
            let a_2 = TNode::<JSArrayBufferView>::from_t_node_js_typed_array(typed_array);
            rt::object!(t = SetElementsKind::construct_move(elements_kinds));
            a.array_buffer_view_byte_length(a_2, instance_type, t, a.context_input())
        };
        if !depended_on_detaching_protector {
            rt::object!(IfBuilder1<Number, Word32T>, t = a.machine_select_if::<Number>(a.array_buffer_view_detached_bit(TNode::from_t_node_js_typed_array(typed_array))));
            rt::temp!(t_2, function_3<TNode<Number>>);
            rt::temp!(t_3, function_3<TNode<Number>>);
            length = t
                .then({
                    *t_2.p().m() = rt::function!(move || a.number_constant(0.0));
                    t_2.live()
                })
                .else_({
                    let length = length.p();
                    *t_3.p().m() = rt::function!(move || *length);
                    t_3.live()
                })
                .expect_false()
                .value::<{ PHI_MACHINE_REPRESENTATION_OF_NUMBER as u8 }>();
        }
        self.replace_with_subgraph(a, length.to_node_ptr())
    }

    pub unsafe fn reduce_array_buffer_view_byte_offset_accessor(
        &self,
        node: Ptr<Node>,
        instance_type: InstanceType,
        builtin: Builtin,
    ) -> Reduction {
        // TODO(v8:11111): Optimize for JS_RAB_GSAB_DATA_VIEW_TYPE too.
        rt::dcheck!(
            instance_type == instance_types::JS_TYPED_ARRAY_TYPE || instance_type == instance_types::JS_DATA_VIEW_TYPE
        );
        let receiver = NodeProperties::get_value_input(node, 1);
        let effect = Effect::new(NodeProperties::get_effect_input(node, 0));
        Control::new(NodeProperties::get_control_input(node, 0));
        rt::object!(inference = MapInference::construct(self.broker(), receiver, effect));
        if !inference.have_maps() || !inference.all_of_instance_types_are(instance_type) {
            return inference.no_change();
        }
        rt::object!(elements_kinds = SetElementsKind::construct());
        let mut maybe_rab_gsab = false;
        if instance_type == instance_types::JS_TYPED_ARRAY_TYPE {
            let range = inference.get_maps();
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let map = begin.deref();
                let kind = map.elements_kind();
                elements_kinds.insert_copy_4(kind.p());
                if is_rab_gsab_typed_array_elements_kind(kind) {
                    maybe_rab_gsab = true;
                }
                begin.inc();
            }
        }
        if !maybe_rab_gsab {
            // We do not perform any change depending on this inference.
            inference.no_change();
            // Call default implementation for non-rab/gsab TAs.
            return self.reduce_array_buffer_view_accessor(
                node,
                instance_type,
                Ptr::to(&mut AccessBuilder::for_js_array_buffer_view_byte_offset()),
                builtin,
            );
        }
        // TODO(v8:11111): Optimize for RAG/GSAB TypedArray/DataView.
        inference.no_change()
    }

    pub unsafe fn reduce_typed_array_prototype_length(&self, node: Ptr<Node>) -> Reduction {
        let receiver = NodeProperties::get_value_input(node, 1);
        let effect = Effect::new(NodeProperties::get_effect_input(node, 0));
        Control::new(NodeProperties::get_control_input(node, 0));
        rt::object!(inference = MapInference::construct(self.broker(), receiver, effect));
        if !inference.have_maps() || !inference.all_of_instance_types_are(instance_types::JS_TYPED_ARRAY_TYPE) {
            return inference.no_change();
        }
        rt::object!(elements_kinds = SetElementsKind::construct());
        let mut maybe_rab_gsab = false;
        let range = inference.get_maps();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let map = begin.deref();
            let kind = map.elements_kind();
            elements_kinds.insert_copy_4(kind.p());
            if is_rab_gsab_typed_array_elements_kind(kind) {
                maybe_rab_gsab = true;
            }
            begin.inc();
        }
        if !maybe_rab_gsab {
            // We do not perform any change depending on this inference.
            inference.no_change();
            // Call default implementation for non-rab/gsab TAs.
            return self.reduce_array_buffer_view_accessor(
                node,
                instance_types::JS_TYPED_ARRAY_TYPE,
                Ptr::to(&mut AccessBuilder::for_js_typed_array_byte_length()),
                builtin::TypedArrayPrototypeLength,
            );
        }
        if !inference.rely_on_maps_via_stability(self.dependencies()) {
            return inference.no_change();
        }
        rt::object!(a = JSCallReducerAssembler::construct(self.p(), node, Ptr::null(), Ptr::null()));
        let typed_array = TNode::<JSTypedArray>::unchecked_cast(receiver);
        let mut length: TNode<Number> = {
            rt::object!(t = SetElementsKind::construct_move(elements_kinds));
            a.typed_array_length(typed_array, t, a.context_input())
        };
        if !self.dependencies().depend_on_array_buffer_detaching_protector() {
            rt::object!(IfBuilder1<Number, Word32T>, t = a.machine_select_if::<Number>(a.array_buffer_view_detached_bit(TNode::from_t_node_js_typed_array(typed_array))));
            rt::temp!(t_2, function_3<TNode<Number>>);
            rt::temp!(t_3, function_3<TNode<Number>>);
            length = t
                .then({
                    *t_2.p().m() = rt::function!(move || a.number_constant(0.0));
                    t_2.live()
                })
                .else_({
                    let length = length.p();
                    *t_3.p().m() = rt::function!(move || *length);
                    t_3.live()
                })
                .expect_false()
                .value::<{ PHI_MACHINE_REPRESENTATION_OF_NUMBER as u8 }>();
        }
        self.replace_with_subgraph(a, length.to_node_ptr())
    }

    /// https://tc39.es/ecma262/#sec-number.isfinite
    pub unsafe fn reduce_number_is_finite(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        if n.argument_count() < 1 {
            let value = self.jsgraph().false_constant().to_node_ptr();
            self.replace_with_value(node, value, Ptr::null(), Ptr::null());
            return AdvancedReducer::replace(value);
        }
        let input = JSCallOrConstructNode::argument(&n, 0).to_node_ptr();
        let value = self.graph().new_node_with_node(self.simplified().object_is_finite_number(), input);
        self.replace_with_value(node, value, Ptr::null(), Ptr::null());
        AdvancedReducer::replace(value)
    }

    /// https://tc39.es/ecma262/#sec-number.isfinite
    pub unsafe fn reduce_number_is_integer(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        if n.argument_count() < 1 {
            let value = self.jsgraph().false_constant().to_node_ptr();
            self.replace_with_value(node, value, Ptr::null(), Ptr::null());
            return AdvancedReducer::replace(value);
        }
        let input = JSCallOrConstructNode::argument(&n, 0).to_node_ptr();
        let value = self.graph().new_node_with_node(self.simplified().object_is_integer(), input);
        self.replace_with_value(node, value, Ptr::null(), Ptr::null());
        AdvancedReducer::replace(value)
    }

    /// https://tc39.es/ecma262/#sec-number.issafeinteger
    pub unsafe fn reduce_number_is_safe_integer(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        if n.argument_count() < 1 {
            let value = self.jsgraph().false_constant().to_node_ptr();
            self.replace_with_value(node, value, Ptr::null(), Ptr::null());
            return AdvancedReducer::replace(value);
        }
        let input = JSCallOrConstructNode::argument(&n, 0).to_node_ptr();
        let value = self.graph().new_node_with_node(self.simplified().object_is_safe_integer(), input);
        self.replace_with_value(node, value, Ptr::null(), Ptr::null());
        AdvancedReducer::replace(value)
    }

    /// https://tc39.es/ecma262/#sec-number.isnan
    pub unsafe fn reduce_number_is_nan(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        if n.argument_count() < 1 {
            let value = self.jsgraph().false_constant().to_node_ptr();
            self.replace_with_value(node, value, Ptr::null(), Ptr::null());
            return AdvancedReducer::replace(value);
        }
        let input = JSCallOrConstructNode::argument(&n, 0).to_node_ptr();
        let value = self.graph().new_node_with_node(self.simplified().object_is_nan(), input);
        self.replace_with_value(node, value, Ptr::null(), Ptr::null());
        AdvancedReducer::replace(value)
    }

    pub unsafe fn reduce_weak_map_prototype_get(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        if n.argument_count() != 1 {
            return Reducer::no_change();
        }
        let receiver = NodeProperties::get_value_input(node, 1);
        let effect = Effect::new(NodeProperties::get_effect_input(node, 0));
        let control = Control::new(NodeProperties::get_control_input(node, 0));
        let key = NodeProperties::get_value_input(node, 2);
        rt::object!(inference = MapInference::construct(self.broker(), receiver, effect));
        if !inference.have_maps() || !inference.all_of_instance_types_are(instance_types::JS_WEAK_MAP_TYPE) {
            return Reducer::no_change();
        }
        let value = effect.assign(self.graph().new_node_node_effect(
            self.simplified().weak_collection_get(),
            receiver,
            key,
            effect,
            control,
        ));
        self.replace_with_value(node, value, effect.to_node_ptr(), control.to_node_ptr());
        AdvancedReducer::replace(value)
    }

    pub unsafe fn reduce_map_prototype_get(&self, node: Ptr<Node>) -> Reduction {
        // We only optimize if we have target, receiver and key parameters.
        let n = JSCallNode::new(node);
        if n.argument_count() != 1 {
            return Reducer::no_change();
        }
        let receiver = NodeProperties::get_value_input(node, 1);
        let effect = Effect::new(NodeProperties::get_effect_input(node, 0));
        let control = Control::new(NodeProperties::get_control_input(node, 0));
        let key = NodeProperties::get_value_input(node, 2);
        rt::object!(inference = MapInference::construct(self.broker(), receiver, effect));
        if !inference.have_maps() || !inference.all_of_instance_types_are(instance_types::JS_MAP_TYPE) {
            return Reducer::no_change();
        }
        let table = effect.assign(self.graph().new_node_effect_node_control(
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_js_collection_table())),
            receiver,
            effect,
            control,
        ));
        let entry = effect.assign(self.graph().new_node_node_effect(
            self.simplified().find_ordered_collection_entry(CollectionKind::Map),
            table,
            key,
            effect,
            control,
        ));
        let check = self.graph().new_node(self.simplified().number_equal(), entry, self.jsgraph().minus_one_constant());
        let branch = self.graph().new_node_control_node(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        // Key not found.
        let if_true = self.graph().new_node_with_node(self.common().if_true(), branch);
        let etrue = effect.to_node_ptr();
        let vtrue = self.jsgraph().undefined_constant().to_node_ptr();
        // Key found.
        let if_false = self.graph().new_node_with_node(self.common().if_false(), branch);
        let mut efalse = effect.to_node_ptr();
        efalse = self.graph().new_node_with_4_nodes(
            self.simplified().load_element(Ptr::to(&mut AccessBuilder::for_ordered_hash_map_entry_value())),
            table,
            entry,
            efalse,
            if_false,
        );
        let vfalse = efalse;
        control.assign(self.graph().new_node_with_2_nodes(self.common().merge(2), if_true, if_false));
        let value = self.graph().new_node_node_control_node(
            self.common().phi(MachineRepresentation::Tagged, 2),
            vtrue,
            vfalse,
            control,
        );
        effect.assign(self.graph().new_node_node_control_node(self.common().effect_phi(2), etrue, efalse, control));
        self.replace_with_value(node, value, effect.to_node_ptr(), control.to_node_ptr());
        AdvancedReducer::replace(value)
    }
}

pub unsafe fn instance_type_for_collection_kind(kind: CollectionKind) -> InstanceType {
    match kind {
        CollectionKind::Map => instance_types::JS_MAP_TYPE,
        CollectionKind::Set => instance_types::JS_SET_TYPE,
    }
}

impl JSCallReducer {
    pub unsafe fn reduce_collection_prototype_has(
        &self,
        node: Ptr<Node>,
        collection_kind: CollectionKind,
    ) -> Reduction {
        // We only optimize if we have target, receiver and key parameters.
        let n = JSCallNode::new(node);
        if n.argument_count() != 1 {
            return Reducer::no_change();
        }
        let receiver = NodeProperties::get_value_input(node, 1);
        let effect = Effect::new(NodeProperties::get_effect_input(node, 0));
        let control = Control::new(NodeProperties::get_control_input(node, 0));
        let key = NodeProperties::get_value_input(node, 2);
        let instance_type = instance_type_for_collection_kind(collection_kind);
        rt::object!(inference = MapInference::construct(self.broker(), receiver, effect));
        if !inference.have_maps() || !inference.all_of_instance_types_are(instance_type) {
            return Reducer::no_change();
        }
        let table = effect.assign(self.graph().new_node_effect_node_control(
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_js_collection_table())),
            receiver,
            effect,
            control,
        ));
        let index = effect.assign(self.graph().new_node_node_effect(
            self.simplified().find_ordered_collection_entry(collection_kind),
            table,
            key,
            effect,
            control,
        ));
        let mut value =
            self.graph().new_node(self.simplified().number_equal(), index, self.jsgraph().minus_one_constant());
        value = self.graph().new_node_with_node(self.simplified().boolean_not(), value);
        self.replace_with_value(node, value, effect.to_node_ptr(), control.to_node_ptr());
        AdvancedReducer::replace(value)
    }

    pub unsafe fn reduce_map_prototype_has(&self, node: Ptr<Node>) -> Reduction {
        self.reduce_collection_prototype_has(node, CollectionKind::Map)
    }

    pub unsafe fn reduce_set_prototype_has(&self, node: Ptr<Node>) -> Reduction {
        self.reduce_collection_prototype_has(node, CollectionKind::Set)
    }

    pub unsafe fn reduce_collection_iteration(
        &self,
        node: Ptr<Node>,
        collection_kind: CollectionKind,
        iteration_kind: IterationKind,
    ) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSCall));
        let receiver = NodeProperties::get_value_input(node, 1);
        let context = NodeProperties::get_context_input(node);
        let effect = Effect::new(NodeProperties::get_effect_input(node, 0));
        let control = Control::new(NodeProperties::get_control_input(node, 0));
        let type_ = instance_type_for_collection_kind(collection_kind);
        rt::object!(inference = MapInference::construct(self.broker(), receiver, effect));
        if !inference.have_maps() || !inference.all_of_instance_types_are(type_) {
            return Reducer::no_change();
        }
        let js_create_iterator = effect.assign(self.graph().new_node_node_effect(
            self.javascript().create_collection_iterator(collection_kind, iteration_kind),
            receiver,
            context,
            effect,
            control,
        ));
        self.replace_with_value(node, js_create_iterator, effect.to_node_ptr(), Ptr::null());
        AdvancedReducer::replace(js_create_iterator)
    }

    pub unsafe fn reduce_collection_prototype_size(
        &self,
        node: Ptr<Node>,
        collection_kind: CollectionKind,
    ) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSCall));
        let receiver = NodeProperties::get_value_input(node, 1);
        let effect = Effect::new(NodeProperties::get_effect_input(node, 0));
        let control = Control::new(NodeProperties::get_control_input(node, 0));
        let type_ = instance_type_for_collection_kind(collection_kind);
        rt::object!(inference = MapInference::construct(self.broker(), receiver, effect));
        if !inference.have_maps() || !inference.all_of_instance_types_are(type_) {
            return Reducer::no_change();
        }
        let table = effect.assign(self.graph().new_node_effect_node_control(
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_js_collection_table())),
            receiver,
            effect,
            control,
        ));
        let value = effect.assign(self.graph().new_node_effect_node_control(
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_ordered_hash_map_or_set_number_of_elements())),
            table,
            effect,
            control,
        ));
        self.replace_with_value(node, value, effect.to_node_ptr(), control.to_node_ptr());
        AdvancedReducer::replace(value)
    }

    pub unsafe fn reduce_collection_iterator_prototype_next(
        &self,
        node: Ptr<Node>,
        collection_kind: CollectionKind,
    ) -> Reduction {
        let n = JSCallNode::new(node);
        let p = n.parameters();
        if !matches!(p.speculation_mode(), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        let receiver = n.receiver().to_node_ptr();
        let context = n.base.base.context().to_node_ptr();
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        // A word of warning to begin with: This whole method might look a bit
        // strange at times, but that's mostly because it was carefully handcrafted
        // to allow for full escape analysis and scalar replacement of both the
        // collection iterator object and the iterator results, including the
        // key-value arrays in case of Set/Map entry iteration.
        //
        // TODO(turbofan): Currently the escape analysis (and the store-load
        // forwarding) is unable to eliminate the allocations for the key-value
        // arrays in case of Set/Map entry iteration, and we should investigate
        // how to update the escape analysis / arrange the graph in a way that
        // this becomes possible.

        // One for each kind of iteration that is possible here.
        rt::object!(SmallVector<MapRef, 3>, receiver_maps = <SmallVector<MapRef, 3>>::construct());
        let entry_size: i32;
        let empty_collection: Handle_2<HeapObject>;
        match collection_kind {
            CollectionKind::Map => {
                entry_size = OrderedHashTable::<OrderedHashMap, 2>::ENTRY_SIZE;
                empty_collection = Handle_2::<HeapObject>::from_handle(self.factory().empty_ordered_hash_map());
            }
            CollectionKind::Set => {
                entry_size = OrderedHashTable::<OrderedHashSet, 1>::ENTRY_SIZE;
                empty_collection = Handle_2::<HeapObject>::from_handle(self.factory().empty_ordered_hash_set());
            }
        }
        rt::object!(inference = MapInference::construct(self.broker(), receiver, effect));
        if inference.have_maps() {
            let receiver_instance_type = inference.get_maps().index(0).instance_type();
            if !inference.all_of_instance_types_are(receiver_instance_type) {
                return inference.no_change();
            }
            match collection_kind {
                CollectionKind::Map => {
                    if !is_js_map_iterator(receiver_instance_type) {
                        return inference.no_change();
                    }
                }
                CollectionKind::Set => {
                    if !is_js_set_iterator(receiver_instance_type) {
                        return inference.no_change();
                    }
                }
            }
            receiver_maps.push_back(inference.get_maps().index(0));
            inference.rely_on_maps_prefer_stability(
                self.dependencies(),
                self.jsgraph(),
                effect.p(),
                control,
                p.feedback(),
            );
        } else {
            let mut creation = Ptr::<Node>::null();
            if !self.find_iterator_creation(node, IrOpcodeValue::JSCreateCollectionIterator, creation.p()) {
                return Reducer::no_change();
            }
            if !creation.is_null() {
                let c = create_collection_iterator_parameters_of(creation.op());
                if c.collection_kind() != collection_kind {
                    return Reducer::no_change();
                }
                receiver_maps.push_back(self.native_context().get_collection_iterator_map(
                    self.broker(),
                    collection_kind,
                    c.iteration_kind(),
                ));
            } else {
                let mut t = rt::room!([IterationKind; 3]);
                *t.p().cast::<IterationKind>().m() = IterationKind::Entries;
                *t.p().cast::<IterationKind>().add(1).m() = IterationKind::Values;
                *t.p().cast::<IterationKind>().add(2).m() = IterationKind::Keys;
                let range = initializer_list::<IterationKind>::of(t.p().raw());
                for iteration_kind in rt::values(range.begin(), range.end()) {
                    // Keys of a set are its values.
                    if matches!(collection_kind, CollectionKind::Set) && matches!(iteration_kind, IterationKind::Keys) {
                        continue;
                    }
                    receiver_maps.push_back(self.native_context().get_collection_iterator_map(
                        self.broker(),
                        collection_kind,
                        iteration_kind,
                    ));
                }
            }
            effect.assign(self.graph().new_node_effect_node_control(
                self.simplified().check_maps(
                    CheckMapsFlags::from_flag_check_maps_flag(CheckMapsFlag::None),
                    ZoneCompactSet::with_first(receiver_maps.begin_mut(), receiver_maps.end_mut(), self.graph().zone()),
                    p.feedback(),
                ),
                receiver,
                effect,
                control,
            ));
        }
        // Transition the JSCollectionIterator {receiver} if necessary
        // (i.e. there were certain mutations while we're iterating).
        let loop_ = control.assign(self.graph().new_node_control_control(
            self.common().loop_(2, Ptr::to(&mut FeedbackSource::new())),
            control,
            control,
        ));
        let eloop =
            effect.assign(self.graph().new_node_effect_effect(self.common().effect_phi(2), effect, effect, loop_));
        let terminate = self.graph().new_node_with_2_nodes(self.common().terminate(), eloop, loop_);
        self.merge_control_to_end(self.graph(), self.common(), terminate);
        // Check if reached the final table of the {receiver}.
        let table = effect.assign(self.graph().new_node_effect_node_control(
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_js_collection_iterator_table())),
            receiver,
            effect,
            control,
        ));
        let next_table = effect.assign(self.graph().new_node_effect_node_control(
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_ordered_hash_map_or_set_next_table())),
            table,
            effect,
            control,
        ));
        let check = self.graph().new_node_with_node(self.simplified().object_is_smi(), next_table);
        control.assign(self.graph().new_node_control_node(
            self.common().branch(BranchHint::True, BranchSemantics::Unspecified),
            check,
            control,
        ));
        // Abort the {loop} when we reach the final table.
        let done_loop = self.graph().new_node_operator_control(self.common().if_true(), control);
        let done_eloop = effect.to_node_ptr();
        // Migrate to the {next_table} otherwise.
        control.assign(self.graph().new_node_operator_control(self.common().if_false(), control));
        // Self-heal the {receiver}s index.
        let mut index = effect.assign(self.graph().new_node_effect_node_control(
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_js_collection_iterator_index())),
            receiver,
            effect,
            control,
        ));
        let callable = Builtins::CallableFor(self.isolate(), builtin::OrderedHashTableHealIndex);
        let call_descriptor = Linkage::get_stub_call_descriptor(
            self.graph().zone(),
            Ptr::to(&mut callable.descriptor()),
            callable.descriptor().get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Eliminatable),
            StubCallMode::CallCodeObject,
        );
        index = effect.assign(self.graph().new_node_node_node_number(
            self.common().call(call_descriptor),
            self.jsgraph().heap_constant_no_hole(Handle_2::from_handle(callable.code())),
            table,
            index,
            self.jsgraph().no_context_constant(),
            effect,
        ));
        index = effect.assign(self.graph().new_node_effect_node_control(
            self.common().type_guard(TypeCache::get().fixed_array_length_type),
            index,
            effect,
            control,
        ));
        // Update the {index} and {table} on the {receiver}.
        effect.assign(self.graph().new_node_node_effect(
            self.simplified().store_field(Ptr::to(&mut AccessBuilder::for_js_collection_iterator_index()), true),
            receiver,
            index,
            effect,
            control,
        ));
        effect.assign(self.graph().new_node_node_effect(
            self.simplified().store_field(Ptr::to(&mut AccessBuilder::for_js_collection_iterator_table()), true),
            receiver,
            next_table,
            effect,
            control,
        ));
        // Tie the knot.
        loop_.replace_input(1, control.to_node_ptr());
        eloop.replace_input(1, effect.to_node_ptr());
        control.assign(done_loop);
        effect.assign(done_eloop);
        // Get current index and table from the JSCollectionIterator {receiver}.
        let mut index = effect.assign(self.graph().new_node_effect_node_control(
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_js_collection_iterator_index())),
            receiver,
            effect,
            control,
        ));
        let table = effect.assign(self.graph().new_node_effect_node_control(
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_js_collection_iterator_table())),
            receiver,
            effect,
            control,
        ));
        // Create the {JSIteratorResult} first to ensure that we always have
        // a dominating Allocate node for the allocation folding phase.
        let iterator_result = effect.assign(self.graph().new_node_true_effect(
            self.javascript().create_iter_result_object(),
            self.jsgraph().undefined_constant(),
            self.jsgraph().true_constant(),
            context,
            effect,
        ));
        // Look for the next non-holey key, starting from {index} in the {table}.
        let mut controls = rt::room!([Ptr<Node>; 2]);
        let mut effects = rt::room!([Ptr<Node>; 3]);
        // Compute the currently used capacity.
        let number_of_buckets = effect.assign(self.graph().new_node_effect_node_control(
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_ordered_hash_map_or_set_number_of_buckets())),
            table,
            effect,
            control,
        ));
        let number_of_elements = effect.assign(self.graph().new_node_effect_node_control(
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_ordered_hash_map_or_set_number_of_elements())),
            table,
            effect,
            control,
        ));
        let number_of_deleted_elements = effect.assign(
            self.graph().new_node_effect_node_control(
                self.simplified()
                    .load_field(Ptr::to(&mut AccessBuilder::for_ordered_hash_map_or_set_number_of_deleted_elements())),
                table,
                effect,
                control,
            ),
        );
        let used_capacity = self.graph().new_node_with_2_nodes(
            self.simplified().number_add(),
            number_of_elements,
            number_of_deleted_elements,
        );
        // Skip holes and update the {index}.
        let loop_ = self.graph().new_node_control_control(
            self.common().loop_(2, Ptr::to(&mut FeedbackSource::new())),
            control,
            control,
        );
        let eloop = self.graph().new_node_effect_effect(self.common().effect_phi(2), effect, effect, loop_);
        let terminate = self.graph().new_node_with_2_nodes(self.common().terminate(), eloop, loop_);
        self.merge_control_to_end(self.graph(), self.common(), terminate);
        let iloop = self.graph().new_node_with_3_nodes(
            self.common().phi(MachineRepresentation::Tagged, 2),
            index,
            index,
            loop_,
        );
        index = effect.assign(self.graph().new_node_node_control_node(
            self.common().type_guard(TypeCache::get().fixed_array_length_type),
            iloop,
            eloop,
            control,
        ));
        let check0 = self.graph().new_node_with_2_nodes(self.simplified().number_less_than(), index, used_capacity);
        let branch0 = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::True, BranchSemantics::Unspecified),
            check0,
            loop_,
        );
        let if_false0 = self.graph().new_node_with_node(self.common().if_false(), branch0);
        let mut efalse0 = effect.to_node_ptr();
        // Mark the {receiver} as exhausted.
        efalse0 = self.graph().new_node_with_4_nodes(
            self.simplified().store_field(Ptr::to(&mut AccessBuilder::for_js_collection_iterator_table()), true),
            receiver,
            self.jsgraph().heap_constant_no_hole(empty_collection),
            efalse0,
            if_false0,
        );
        controls[0] = if_false0;
        effects[0] = efalse0;
        let if_true0 = self.graph().new_node_with_node(self.common().if_true(), branch0);
        let mut etrue0 = effect.to_node_ptr();
        // Load the key of the entry.
        const { assert!(OrderedHashMap::PREFIX_SIZE + 1 + 1 + 1 == OrderedHashSet::PREFIX_SIZE + 1 + 1 + 1) };
        let entry_start_position = self.graph().new_node_with_2_nodes(
            self.simplified().number_add(),
            self.graph().new_node_with_2_nodes(
                self.simplified().number_add(),
                self.graph().new_node_with_2_nodes(
                    self.simplified().number_multiply(),
                    index,
                    self.jsgraph().constant_no_hole(entry_size as f64),
                ),
                number_of_buckets,
            ),
            self.jsgraph().constant_no_hole(OrderedHashTable::<OrderedHashMap, 2>::hash_table_start_index() as f64),
        );
        etrue0 = self.graph().new_node_with_4_nodes(
            self.simplified().load_element(Ptr::to(&mut AccessBuilder::for_fixed_array_element())),
            table,
            entry_start_position,
            etrue0,
            if_true0,
        );
        let entry_key = etrue0;
        // Advance the index.
        index = self.graph().new_node(self.simplified().number_add(), index, self.jsgraph().one_constant());
        let check1 = self.graph().new_node(
            self.simplified().reference_equal(),
            entry_key,
            self.jsgraph().hash_table_hole_constant(),
        );
        let branch1 = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::False, BranchSemantics::Unspecified),
            check1,
            if_true0,
        );
        {
            // Abort loop with resulting value.
            control.assign(self.graph().new_node_with_node(self.common().if_false(), branch1));
            effect.assign(etrue0);
            let mut value = effect.assign(self.graph().new_node_effect_node_control(
                self.common().type_guard(Type::non_internal()),
                entry_key,
                effect,
                control,
            ));
            let done = self.jsgraph().false_constant().to_node_ptr();
            // Advance the index on the {receiver}.
            effect.assign(self.graph().new_node_node_effect(
                self.simplified().store_field(Ptr::to(&mut AccessBuilder::for_js_collection_iterator_index()), true),
                receiver,
                index,
                effect,
                control,
            ));
            // The actual {value} depends on the {receiver} iteration type.
            let load_entry_value = move |effect: Ptr<Ptr<Node>>, control: Ptr<Node>| -> Ptr<Node> {
                let mut t = rt::room!(ElementAccess);
                *effect.m() = self.graph().new_node_with_4_nodes(
                    self.simplified().load_element({
                        t = AccessBuilder::for_fixed_array_element();
                        t.p()
                    }),
                    table,
                    self.graph().new_node_with_2_nodes(
                        self.simplified().number_add(),
                        entry_start_position,
                        self.jsgraph().constant_no_hole(OrderedHashMap::VALUE_OFFSET as f64),
                    ),
                    *effect,
                    control,
                );
                *effect
            };
            let build_value = {
                let value = value.p();
                move |type_: InstanceType, effect: Ptr<Ptr<Node>>, control: Ptr<Node>| match type_ {
                    instance_types::JS_MAP_KEY_ITERATOR_TYPE | instance_types::JS_SET_VALUE_ITERATOR_TYPE => *value,
                    instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE => {
                        *effect.m() = self.graph().new_node_with_4_nodes(
                            self.javascript().create_key_value_array(),
                            *value,
                            *value,
                            context,
                            *effect,
                        );
                        *effect
                    }
                    instance_types::JS_MAP_VALUE_ITERATOR_TYPE => load_entry_value(effect, control),
                    instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE => {
                        let entry_value: Ptr<Node> = load_entry_value(effect, control);
                        *effect.m() = self.graph().new_node_with_4_nodes(
                            self.javascript().create_key_value_array(),
                            entry_key,
                            entry_value,
                            context,
                            *effect,
                        );
                        *effect
                    }
                    _ => unreachable!(),
                }
            };
            rt::object!(SmallVector<Ptr<Node>, 4>, values = <SmallVector<Ptr<Node>, 4>>::construct());
            rt::object!(SmallVector<Ptr<Node>, 4>, value_effects = <SmallVector<Ptr<Node>, 4>>::construct());
            rt::object!(SmallVector<Ptr<Node>, 4>, value_controls = <SmallVector<Ptr<Node>, 4>>::construct());
            let mut value_effect = effect.to_node_ptr();
            let mut value_control = control.to_node_ptr();
            for map in rt::values(receiver_maps.begin_mut(), receiver_maps.end_mut()) {
                let mut if_map = value_control;
                if !map.equals(receiver_maps.back_mut().base.base) {
                    value_effect = self.graph().new_node_with_3_nodes(
                        self.simplified().compare_maps(ZoneCompactSet::<MapRef>::with_handle(map)),
                        receiver,
                        value_effect,
                        value_control,
                    );
                    let check = value_effect;
                    let branch = self.graph().new_node_with_2_nodes(
                        self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
                        check,
                        value_control,
                    );
                    if_map = self.graph().new_node_with_node(self.common().if_true(), branch);
                    value_control = self.graph().new_node_with_node(self.common().if_false(), branch);
                }
                let mut if_map_effect = value_effect;
                values.push_back(build_value(map.instance_type(), if_map_effect.p(), if_map));
                value_effects.push_back(if_map_effect);
                value_controls.push_back(if_map);
            }
            if receiver_maps.size() == 1 {
                value = *values.index_mut(0);
                effect.assign(*value_effects.index_mut(0));
            } else {
                let count = receiver_maps.size() as i32;
                control.assign(self.graph().new_node_with_input_count(
                    self.common().merge(count),
                    count,
                    value_controls.data_mut(),
                    false,
                ));
                values.push_back(control.to_node_ptr());
                value = self.graph().new_node_with_input_count(
                    self.common().phi(MachineRepresentation::Tagged, count),
                    count.wrapping_add(1),
                    values.data_mut(),
                    false,
                );
                value_effects.push_back(control.to_node_ptr());
                effect.assign(self.graph().new_node_with_input_count(
                    self.common().effect_phi(count),
                    count.wrapping_add(1),
                    value_effects.data_mut(),
                    false,
                ));
            }
            // Store final {value} and {done} into the {iterator_result}.
            effect.assign(self.graph().new_node_node_effect(
                self.simplified().store_field(Ptr::to(&mut AccessBuilder::for_js_iterator_result_value()), true),
                iterator_result,
                value,
                effect,
                control,
            ));
            effect.assign(self.graph().new_node_node_effect(
                self.simplified().store_field(Ptr::to(&mut AccessBuilder::for_js_iterator_result_done()), true),
                iterator_result,
                done,
                effect,
                control,
            ));
            controls[1] = control.to_node_ptr();
            effects[1] = effect.to_node_ptr();
        }
        // Continue with next loop index.
        loop_.replace_input(1, self.graph().new_node_with_node(self.common().if_true(), branch1));
        eloop.replace_input(1, etrue0);
        iloop.replace_input(1, index);
        control.assign({
            let p_2 = effects[2].p();
            *p_2.m() = self.graph().new_node_with_input_count(self.common().merge(2), 2, controls.p().cast(), false);
            *p_2
        });
        effect.assign(self.graph().new_node_with_input_count(
            self.common().effect_phi(2),
            3,
            effects.p().cast(),
            false,
        ));
        // Yield the final {iterator_result}.
        self.replace_with_value(node, iterator_result, effect.to_node_ptr(), control.to_node_ptr());
        AdvancedReducer::replace(iterator_result)
    }

    pub unsafe fn reduce_array_buffer_is_view(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        let value = JSCallOrConstructNode::argument_or_undefined(&n, 0, self.jsgraph()).to_node_ptr();
        self.relax_effects_and_controls(node);
        node.replace_input(0, value);
        node.trim_input_count(1);
        NodeProperties::change_op(node, self.simplified().object_is_array_buffer_view());
        Reducer::changed(node)
    }

    pub unsafe fn reduce_array_buffer_view_accessor(
        &self,
        node: Ptr<Node>,
        instance_type: InstanceType,
        access: Ptr<FieldAccess>,
        builtin: Builtin,
    ) -> Reduction {
        // TODO(v8:11111): Optimize for JS_RAB_GSAB_DATA_VIEW_TYPE too.
        let receiver = TNode::<JSArrayBufferView>::unchecked_cast(NodeProperties::get_value_input(node, 1));
        let effect = Effect::new(NodeProperties::get_effect_input(node, 0));
        rt::object!(inference = MapInference::construct(self.broker(), receiver.to_node_ptr(), effect));
        if !inference.have_maps() || !inference.all_of_instance_types_are(instance_type) {
            return inference.no_change();
        }
        // DCHECK_IMPLIES((builtin == Builtin::kTypedArrayPrototypeLength || builtin ==
        //     Builtin::kTypedArrayPrototypeByteLength), base::none_of(inference.get_maps(), [](MapRef map) { return
        //     is_rab_gsab_typed_array_elements_kind(map.elements_kind()); }));
        if !inference.rely_on_maps_via_stability(self.dependencies()) {
            return inference.no_change();
        }
        let depended_on_detaching_protector = self.dependencies().depend_on_array_buffer_detaching_protector();
        if !depended_on_detaching_protector && instance_type == instance_types::JS_DATA_VIEW_TYPE {
            // DataView prototype accessors throw on detached ArrayBuffers instead of
            // return 0, so skip the optimization.
            //
            // TODO(turbofan): Ideally we would bail out if the buffer is actually
            // detached.
            return inference.no_change();
        }
        rt::object!(a = JSCallReducerAssembler::construct(self.p(), node, effect.to_node_ptr(), Ptr::null()));
        // Load the {receiver}s field.
        rt::dcheck!(access.machine_type.representation() == MachineType::PointerRepresentation());
        let mut value = a.enter_machine_graph(
            a.load_field::<UintPtrT>(access, TNode::<HeapObject>::from_t_node_js_array_buffer_view(receiver)),
            UseInfo::word(),
        );
        // See if we can skip the detaching check.
        if !depended_on_detaching_protector {
            // Check whether {receiver}s JSArrayBuffer was detached.
            //
            // TODO(turbofan): Ideally we would bail out here if the {receiver}s
            // JSArrayBuffer was detached, but there's no way to guard against
            // deoptimization loops right now, since the js_call {node} is usually
            // created from a LOAD_IC inlining, and so there's no CALL_IC slot
            // from which we could use the speculation bit.
            value = a.machine_select(
                a.array_buffer_view_detached_bit(receiver),
                a.uint_ptr_constant(0),
                value,
                BranchHint::False,
            );
        }
        if builtin == builtin::TypedArrayPrototypeLength {
            let byte_length = value;
            // Divide the byte length by element size.
            let map = a.load_map(TNode::unchecked_cast(receiver.to_node_ptr()));
            let elements_kind = a.load_elements_kind(map);
            let shift = a.lookup_byte_shift_for_elements_kind(elements_kind);
            value = TNode::<UintPtrT>::unchecked_cast(a.word_shr(
                byte_length.to_node_ptr(),
                a.change_uint32_to_uint_ptr(SloppyTNode::from_t_node(shift)).to_node_ptr(),
            ));
        }
        let result = a.exit_machine_graph(
            value,
            MachineType::PointerRepresentation(),
            TypeCache::get().js_typed_array_length_type,
        );
        self.replace_with_subgraph(a, result.to_node_ptr())
    }

    pub unsafe fn reduce_data_view_access(
        &self,
        node: Ptr<Node>,
        access: DataViewAccess,
        element_type: ExternalArrayType,
    ) -> Reduction {
        // TODO(v8:11111): Optimize for JS_RAB_GSAB_DATA_VIEW_TYPE too.
        let n = JSCallNode::new(node);
        let p = n.parameters();
        let element_size = external_array_element_size(element_type) as usize;
        let effect = n.base.base.effect();
        let control = n.base.base.control();
        let receiver = n.receiver().to_node_ptr();
        let mut offset =
            JSCallOrConstructNode::argument_or(&n, 0, TNode::from_t_node_number(self.jsgraph().zero_constant()))
                .to_node_ptr();
        let mut value: Ptr<Node> = Ptr::null();
        if !is64() && (element_type == EXTERNAL_BIGINT64_ARRAY || element_type == EXTERNAL_BIG_UINT64_ARRAY) {
            return Reducer::no_change();
        }
        if matches!(access, DataViewAccess::Set) {
            value = JSCallOrConstructNode::argument_or_undefined(&n, 1, self.jsgraph()).to_node_ptr();
        }
        let endian_index: i32 = if matches!(access, DataViewAccess::Get) { 1 } else { 2 };
        let mut is_little_endian = JSCallOrConstructNode::argument_or(
            &n,
            endian_index,
            TNode::from_t_node_false(self.jsgraph().false_constant()),
        )
        .to_node_ptr();
        if !matches!(p.speculation_mode(), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        // Only do stuff if the {receiver} is really a DataView.
        rt::object!(inference = MapInference::construct(self.broker(), receiver, effect));
        if !inference.have_maps() || !inference.all_of_instance_types_are(instance_types::JS_DATA_VIEW_TYPE) {
            return Reducer::no_change();
        }
        // Check that the {offset} is within range for the {receiver}.
        let m = HeapObjectMatcher::new(receiver);
        if m.has_resolved_value() && m.ref_(self.broker()).is_js_data_view() {
            // We only deal with DataViews here whose [[byte_length]] is at least
            // {element_size}, as for all other DataViews it'll be out-of-bounds.
            let dataview = m.ref_(self.broker()).as_js_data_view();
            let length = dataview.byte_length();
            if length < element_size {
                return Reducer::no_change();
            }
            // Check that the {offset} is within range of the {length}.
            let mut byte_length =
                self.jsgraph().constant_no_hole(length.wrapping_sub(element_size.wrapping_sub(1)) as f64);
            offset = effect.assign(self.graph().new_node_node_effect(
                self.simplified().check_bounds(
                    p.feedback(),
                    BytecodeGraphBuilderFlags::from_flag(check_bounds_flag::ALLOW64_BIT_BOUNDS),
                ),
                offset,
                byte_length,
                effect,
                control,
            ));
        } else {
            // We only deal with DataViews here that have Smi [[byte_length]]s.
            let mut byte_length = effect.assign(self.graph().new_node_effect_node_control(
                self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_js_array_buffer_view_byte_length())),
                receiver,
                effect,
                control,
            ));
            if element_size > 1 {
                // For non-byte accesses we also need to check that the {offset}
                // plus the {element_size}-1 fits within the given {byte_length}.
                // So to keep this as a single check on the {offset}, we subtract
                // the {element_size}-1 from the {byte_length} here (clamped to
                // positive safe integer range), and perform a check against that
                // with the {offset} below.
                byte_length = self.graph().new_node_node_operator_t_node(
                    self.simplified().number_max(),
                    self.jsgraph().zero_constant(),
                    self.graph().new_node_with_2_nodes(
                        self.simplified().number_subtract(),
                        byte_length,
                        self.jsgraph().constant_no_hole((element_size - 1) as f64),
                    ),
                );
            }
            // Check that the {offset} is within range of the {byte_length}.
            offset = effect.assign(self.graph().new_node_node_effect(
                self.simplified().check_bounds(
                    p.feedback(),
                    BytecodeGraphBuilderFlags::from_flag(check_bounds_flag::ALLOW64_BIT_BOUNDS),
                ),
                offset,
                byte_length,
                effect,
                control,
            ));
        }
        // Coerce {is_little_endian} to boolean.
        is_little_endian = self.graph().new_node_with_node(self.simplified().to_boolean(), is_little_endian);
        // Coerce {value} to Number.
        if matches!(access, DataViewAccess::Set) {
            if element_type == EXTERNAL_BIGINT64_ARRAY || element_type == EXTERNAL_BIG_UINT64_ARRAY {
                value = effect.assign(self.graph().new_node_effect_node_control(
                    self.simplified().speculative_to_bigint(BigIntOperationHint::BigInt, p.feedback()),
                    value,
                    effect,
                    control,
                ));
            } else {
                value = effect.assign(self.graph().new_node_effect_node_control(
                    self.simplified().speculative_to_number(NumberOperationHint::NumberOrOddball, p.feedback()),
                    value,
                    effect,
                    control,
                ));
            }
        }
        // We need to retain either the {receiver} itself or its backing
        // JSArrayBuffer to make sure that the GC doesn't collect the raw
        // memory. We default to {receiver} here, and only use the buffer
        // if we anyways have to load it (to reduce register pressure).
        let mut buffer_or_receiver = receiver;
        let depend_on_detaching = self.dependencies().depend_on_array_buffer_detaching_protector();
        let depend_on_mutable: bool = if matches!(access, DataViewAccess::Set) {
            self.dependencies().depend_on_array_buffer_mutable_protector()
        } else {
            true
        };
        if !depend_on_detaching || !depend_on_mutable {
            // Get the underlying buffer and check that it has not been detached.
            let buffer = effect.assign(self.graph().new_node_effect_node_control(
                self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_js_array_buffer_view_buffer())),
                receiver,
                effect,
                control,
            ));
            // Bail out if the {buffer} was detached.
            let buffer_bit_field = effect.assign(self.graph().new_node_effect_node_control(
                self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_js_array_buffer_bit_field())),
                buffer,
                effect,
                control,
            ));
            let check = self.graph().new_node(
                self.simplified().number_equal(),
                self.graph().new_node_with_2_nodes(
                    self.simplified().number_bitwise_and(),
                    buffer_bit_field,
                    self.jsgraph().constant_no_hole(JSArrayBuffer::not_valid_mask(
                        if matches!(access, DataViewAccess::Set) {
                            TypedArrayAccessMode::Write
                        } else {
                            TypedArrayAccessMode::Read
                        },
                    ) as f64),
                ),
                self.jsgraph().zero_constant(),
            );
            effect.assign(self.graph().new_node_effect_node_control(
                self.simplified().check_if(DeoptimizeReason::ArrayBufferWasDetached, p.feedback()),
                check,
                effect,
                control,
            ));
            // We can reduce register pressure by holding on to the {buffer}
            // now to retain the backing store memory.
            buffer_or_receiver = buffer;
        }
        // Load the {receiver}s data pointer.
        let data_pointer = effect.assign(self.graph().new_node_effect_node_control(
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_js_data_view_data_pointer())),
            receiver,
            effect,
            control,
        ));
        match access {
            DataViewAccess::Get => {
                // Perform the load.
                value = effect.assign(self.graph().new_node_node_node_node(
                    self.simplified().load_data_view_element(element_type.p()),
                    buffer_or_receiver,
                    data_pointer,
                    offset,
                    is_little_endian,
                    effect,
                    control,
                ));
            }
            DataViewAccess::Set => {
                // Perform the store.
                effect.assign(self.graph().new_node_node_node_node_4(
                    self.simplified().store_data_view_element(element_type.p()),
                    buffer_or_receiver,
                    data_pointer,
                    offset,
                    value,
                    is_little_endian,
                    effect,
                    control,
                ));
                value = self.jsgraph().undefined_constant().to_node_ptr();
            }
        }
        self.replace_with_value(node, value, effect.to_node_ptr(), control.to_node_ptr());
        Reducer::changed(value)
    }

    /// ES6 section 18.2.2 isFinite ( number )
    pub unsafe fn reduce_global_is_finite(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        let p = n.parameters();
        if !matches!(p.speculation_mode(), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        if n.argument_count() < 1 {
            let value = self.jsgraph().false_constant().to_node_ptr();
            self.replace_with_value(node, value, Ptr::null(), Ptr::null());
            return AdvancedReducer::replace(value);
        }
        let effect = n.base.base.effect();
        let control = n.base.base.control();
        let mut input = JSCallOrConstructNode::argument(&n, 0).to_node_ptr();
        input = effect.assign(self.graph().new_node_effect_node_control(
            self.simplified().speculative_to_number(NumberOperationHint::NumberOrOddball, p.feedback()),
            input,
            effect,
            control,
        ));
        let value = self.graph().new_node_with_node(self.simplified().number_is_finite(), input);
        self.replace_with_value(node, value, effect.to_node_ptr(), Ptr::null());
        AdvancedReducer::replace(value)
    }

    /// ES6 section 18.2.3 isNaN ( number )
    pub unsafe fn reduce_global_is_nan(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        let p = n.parameters();
        if !matches!(p.speculation_mode(), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        if n.argument_count() < 1 {
            let value = self.jsgraph().true_constant().to_node_ptr();
            self.replace_with_value(node, value, Ptr::null(), Ptr::null());
            return AdvancedReducer::replace(value);
        }
        let effect = n.base.base.effect();
        let control = n.base.base.control();
        let mut input = JSCallOrConstructNode::argument(&n, 0).to_node_ptr();
        input = effect.assign(self.graph().new_node_effect_node_control(
            self.simplified().speculative_to_number(NumberOperationHint::NumberOrOddball, p.feedback()),
            input,
            effect,
            control,
        ));
        let value = self.graph().new_node_with_node(self.simplified().number_is_nan(), input);
        self.replace_with_value(node, value, effect.to_node_ptr(), Ptr::null());
        AdvancedReducer::replace(value)
    }

    /// ES6 section 20.3.4.10 Date.prototype.getTime ( )
    pub unsafe fn reduce_date_prototype_get_time(&self, node: Ptr<Node>) -> Reduction {
        let receiver = NodeProperties::get_value_input(node, 1);
        let effect = Effect::new(NodeProperties::get_effect_input(node, 0));
        let control = Control::new(NodeProperties::get_control_input(node, 0));
        rt::object!(inference = MapInference::construct(self.broker(), receiver, effect));
        if !inference.have_maps() || !inference.all_of_instance_types_are(instance_types::JS_DATE_TYPE) {
            return Reducer::no_change();
        }
        let value = effect.assign(self.graph().new_node_effect_node_control(
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_js_date_value())),
            receiver,
            effect,
            control,
        ));
        self.replace_with_value(node, value, effect.to_node_ptr(), control.to_node_ptr());
        AdvancedReducer::replace(value)
    }

    /// https://tc39.es/ecma262/#sec-date.prototype.getdate
    /// https://tc39.es/ecma262/#sec-date.prototype.getday
    /// https://tc39.es/ecma262/#sec-date.prototype.getfullyear
    /// https://tc39.es/ecma262/#sec-date.prototype.gethours
    /// https://tc39.es/ecma262/#sec-date.prototype.getminutes
    /// https://tc39.es/ecma262/#sec-date.prototype.getmonth
    /// https://tc39.es/ecma262/#sec-date.prototype.getseconds
    pub unsafe fn reduce_date_prototype_get_field(&self, node: Ptr<Node>, field: JSDateFieldIndex) -> Reduction {
        rt::dcheck!((field as i32) < JSDateFieldIndex::FIRST_UNCACHED_FIELD as i32);
        if !V8_FLAGS.turbofan_inline_date_accessors.to_value() {
            return Reducer::no_change();
        }
        let receiver = NodeProperties::get_value_input(node, 1);
        let effect = Effect::new(NodeProperties::get_effect_input(node, 0));
        let control = Control::new(NodeProperties::get_control_input(node, 0));
        rt::object!(inference = MapInference::construct(self.broker(), receiver, effect));
        if !inference.have_maps() || !inference.all_of_instance_types_are(instance_types::JS_DATE_TYPE) {
            return Reducer::no_change();
        }
        if !self.dependencies().depend_on_no_date_time_configuration_change_protector() {
            return Reducer::no_change();
        }
        rt::object!(
            gasm = JSGraphAssembler::construct(
                self.broker(),
                self.jsgraph(),
                self.jsgraph().zone(),
                BranchSemantics::JS,
                Ptr::to(
                    &mut rt::scoped(optional::<
                        function<*const __policy_storage, *mut Node>,
                        OptionalMoveBaseFnFunction_21,
                    >::from_nullopt_t(NULLOPT))
                    .0
                ),
                false
            )
        );
        gasm.initialize_effect_control(effect.to_node_ptr(), control.to_node_ptr());
        let value = gasm
            .load_field::<Object>(
                Ptr::to(&mut AccessBuilder::for_js_date_field(field)),
                TNode::unchecked_cast(receiver),
            )
            .to_node_ptr();
        self.replace_with_value(node, value, gasm.effect().to_node_ptr(), gasm.control().to_node_ptr());
        AdvancedReducer::replace(value)
    }

    /// ES6 section 20.3.3.1 Date.now ( )
    pub unsafe fn reduce_date_now(&self, node: Ptr<Node>) -> Reduction {
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        effect = self.graph().new_node_with_2_nodes(self.simplified().date_now(), effect, control);
        let value = effect;
        self.replace_with_value(node, value, effect, control);
        AdvancedReducer::replace(value)
    }

    /// ES6 section 20.1.2.13 Number.parseInt ( string, radix )
    pub unsafe fn reduce_number_parse_int(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        if n.argument_count() < 1 {
            let value = self.jsgraph().nan_constant().to_node_ptr();
            self.replace_with_value(node, value, Ptr::null(), Ptr::null());
            return AdvancedReducer::replace(value);
        }
        let effect = n.base.base.effect();
        let control = n.base.base.control();
        let context = n.base.base.context().to_node_ptr();
        let frame_state = n.base.base.frame_state();
        let object = JSCallOrConstructNode::argument(&n, 0).to_node_ptr();
        let radix = JSCallOrConstructNode::argument_or_undefined(&n, 1, self.jsgraph()).to_node_ptr();
        // Try constant-folding when input is a string constant.
        let object_matcher = HeapObjectMatcher::new(object);
        let radix_object_matcher = HeapObjectMatcher::new(radix);
        let radix_number_matcher = NumberMatcher::new(radix);
        if object_matcher.has_resolved_value()
            && object_matcher.ref_(self.broker()).is_string()
            && (radix_object_matcher
                .is(Ptr::to(&mut Handle_2::<HeapObject>::from_handle(self.factory().undefined_value())))
                || ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::has_resolved_value(
                    &radix_number_matcher,
                ))
        {
            let input_value = object_matcher.ref_(self.broker()).as_string();
            // {undefined} is treated same as 0.
            let radix_value: i32 = if radix_object_matcher
                .is(Ptr::to(&mut Handle_2::<HeapObject>::from_handle(self.factory().undefined_value())))
            {
                0
            } else {
                double_to_int32(*ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::resolved_value(
                    &radix_number_matcher,
                ))
            };
            if radix_value != 0 && (radix_value < 2 || radix_value > 36) {
                let value = self.jsgraph().nan_constant().to_node_ptr();
                self.replace_with_value(node, value, Ptr::null(), Ptr::null());
                return AdvancedReducer::replace(value);
            }
            let number = input_value.to_int(self.broker(), radix_value);
            if number.has_value() {
                let result = self.graph().new_node_2(self.common().number_constant(*number.value_mut()));
                self.replace_with_value(node, result, Ptr::null(), Ptr::null());
                return AdvancedReducer::replace(result);
            }
        }
        node.replace_input(0, object);
        node.replace_input(1, radix);
        node.replace_input(2, context);
        node.replace_input(3, frame_state.to_node_ptr());
        node.replace_input(4, effect.to_node_ptr());
        node.replace_input(5, control.to_node_ptr());
        node.trim_input_count(6);
        NodeProperties::change_op(node, self.javascript().parse_int());
        Reducer::changed(node)
    }

    pub unsafe fn reduce_regexp_prototype_test(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        let p = n.parameters();
        if V8_FLAGS.force_slow_path.to_value() {
            return Reducer::no_change();
        }
        if n.argument_count() < 1 {
            return Reducer::no_change();
        }
        if !matches!(p.speculation_mode(), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        let regexp = n.receiver().to_node_ptr();
        // Only the initial JSRegExp map is valid here, since the following lastIndex
        // check as well as the lowered builtin call rely on a known location of the
        // lastIndex field.
        let regexp_initial_map = self.native_context().regexp_function(self.broker()).initial_map(self.broker());
        rt::object!(inference = MapInference::construct(self.broker(), regexp, effect));
        if !inference.is(regexp_initial_map) {
            return inference.no_change();
        }
        let regexp_maps = inference.get_maps();
        let access_infos = ZoneVector::<PropertyAccessInfo>::new(self.graph().zone());
        rt::local!(access_info_factory = AccessInfoFactory::construct(self.broker(), self.graph().zone()));
        let begin = regexp_maps.begin();
        let end = regexp_maps.end();
        while begin.ne(end) {
            {
                let map = begin.deref();
                rt::local!(t, PropertyAccessInfo);
                access_infos.push_back_property_access_info({
                    self.broker().get_property_access_info(
                        t,
                        map,
                        self.broker().exec_string().base.base,
                        AccessMode::Load,
                        OptionalObjectRef::new(),
                    );
                    t
                });
            }
            begin.inc();
        }
        rt::local!(ai_exec, PropertyAccessInfo);
        {
            rt::local!(t, ZoneVector<PropertyAccessInfo>);
            access_info_factory.finalize_property_access_infos_as_one(
                ai_exec,
                {
                    t.construct_copy(access_infos.p());
                    t
                },
                AccessMode::Load,
            );
        }
        if ai_exec.is_invalid() {
            return inference.no_change();
        }
        if !ai_exec.is_fast_data_constant() {
            return inference.no_change();
        }
        // Do not reduce if the exec method is not on the prototype chain.
        let holder = ai_exec.holder();
        if !holder.has_value() {
            return inference.no_change();
        }
        // Bail out if the exec method is not the original one.
        if ai_exec.field_representation().is_double() {
            return inference.no_change();
        }
        let constant = Ptr::to(&mut holder.arrow()).arrow().get_own_fast_constant_data_property(
            self.broker(),
            ai_exec.field_representation(),
            ai_exec.field_index(),
            self.dependencies(),
        );
        if !constant.has_value()
            || !Ptr::to(&mut constant.arrow_object_ref())
                .arrow()
                .equals(self.native_context().regexp_exec_function(self.broker()).base.base.base.base)
        {
            return inference.no_change();
        }
        // Add proper dependencies on the {regexp}s [[Prototype]]s.
        self.dependencies().depend_on_stable_prototype_chains(
            ai_exec.lookup_start_object_maps(),
            WhereToStart::StartAtPrototype,
            OptionalJSObjectRef::from_ref_js_object_ref(holder.value()),
        );
        inference.rely_on_maps_prefer_stability(self.dependencies(), self.jsgraph(), effect.p(), control, p.feedback());
        let context = n.base.base.context().to_node_ptr();
        let frame_state = n.base.base.frame_state();
        let search = JSCallOrConstructNode::argument(&n, 0).to_node_ptr();
        let search_string = effect.assign(self.graph().new_node_effect_node_control(
            self.simplified().check_string(p.feedback()),
            search,
            effect,
            control,
        ));
        let last_index = effect.assign(self.graph().new_node_effect_node_control(
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_js_regexp_last_index())),
            regexp,
            effect,
            control,
        ));
        let last_index_smi = effect.assign(self.graph().new_node_effect_node_control(
            self.simplified().check_smi(p.feedback()),
            last_index,
            effect,
            control,
        ));
        let is_positive = self.graph().new_node_node_operator_t_node(
            self.simplified().number_less_than_or_equal(),
            self.jsgraph().zero_constant(),
            last_index_smi,
        );
        effect.assign(self.graph().new_node_effect_node_control(
            self.simplified().check_if(DeoptimizeReason::NotASmi, p.feedback()),
            is_positive,
            effect,
            control,
        ));
        node.replace_input(0, regexp);
        node.replace_input(1, search_string);
        node.replace_input(2, context);
        node.replace_input(3, frame_state.to_node_ptr());
        node.replace_input(4, effect.to_node_ptr());
        node.replace_input(5, control.to_node_ptr());
        node.trim_input_count(6);
        NodeProperties::change_op(node, self.javascript().regexp_test());
        Reducer::changed(node)
    }

    /// https://tc39.es/ecma262/#sec-number-constructor
    pub unsafe fn reduce_number_constructor(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        let target = n.target().to_node_ptr();
        let receiver = n.receiver().to_node_ptr();
        let value =
            JSCallOrConstructNode::argument_or(&n, 0, TNode::from_t_node_number(self.jsgraph().zero_constant()))
                .to_node_ptr();
        let context = n.base.base.context().to_node_ptr();
        let frame_state = n.base.base.frame_state();
        // Create the artificial frame state in the middle of the Number constructor.
        let shared_info = self.native_context().number_function(self.broker()).shared(self.broker());
        let continuation_frame_state = create_generic_lazy_deopt_continuation_frame_state(
            self.jsgraph(),
            shared_info,
            target,
            context,
            receiver,
            frame_state.to_node_ptr(),
        )
        .to_node_ptr();
        // Convert the {value} to a Number.
        NodeProperties::replace_value_inputs(node, value);
        NodeProperties::change_op(node, self.javascript().to_number_convert_bigint());
        NodeProperties::replace_frame_state_input(node, continuation_frame_state);
        Reducer::changed(node)
    }

    /// https://tc39.es/ecma262/#sec-bigint-constructor
    pub unsafe fn reduce_bigint_constructor(&self, node: Ptr<Node>) -> Reduction {
        if !self.jsgraph().machine().is64() {
            return Reducer::no_change();
        }
        let n = JSCallNode::new(node);
        if n.argument_count() < 1 {
            return Reducer::no_change();
        }
        let target = n.target().to_node_ptr();
        let receiver = n.receiver().to_node_ptr();
        let value = JSCallOrConstructNode::argument(&n, 0).to_node_ptr();
        let context = n.base.base.context().to_node_ptr();
        let frame_state = n.base.base.frame_state();
        // Create the artificial frame state in the middle of the BigInt constructor.
        let shared_info = self.native_context().bigint_function(self.broker()).shared(self.broker());
        let continuation_frame_state = create_generic_lazy_deopt_continuation_frame_state(
            self.jsgraph(),
            shared_info,
            target,
            context,
            receiver,
            frame_state.to_node_ptr(),
        )
        .to_node_ptr();
        // Convert the {value} to a BigInt.
        NodeProperties::replace_value_inputs(node, value);
        NodeProperties::change_op(node, self.javascript().to_bigint_convert_number());
        NodeProperties::replace_frame_state_input(node, continuation_frame_state);
        Reducer::changed(node)
    }

    pub unsafe fn reduce_bigint_as_n(&self, node: Ptr<Node>, builtin: Builtin) -> Reduction {
        rt::dcheck!(builtin == builtin::BigIntAsIntN || builtin == builtin::BigIntAsUintN);
        if !self.jsgraph().machine().is64() {
            return Reducer::no_change();
        }
        let n = JSCallNode::new(node);
        let p = n.parameters();
        if !matches!(p.speculation_mode(), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        if n.argument_count() < 2 {
            return Reducer::no_change();
        }
        let effect = n.base.base.effect();
        let control = n.base.base.control();
        let bits = JSCallOrConstructNode::argument(&n, 0).to_node_ptr();
        let mut value = JSCallOrConstructNode::argument(&n, 1).to_node_ptr();
        let matcher = NumberMatcher::new(bits);
        if matcher.is_integer() && matcher.is_in_range(Ptr::to(&mut 0.0), Ptr::to(&mut 64.0)) {
            let bits_value: i32 = rt::f64_to_i32(
                *ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::resolved_value(&matcher),
            );
            value = effect.assign(self.graph().new_node_effect_node_control(
                if builtin == builtin::BigIntAsIntN {
                    self.simplified().speculative_bigint_as_int_n(bits_value, p.feedback())
                } else {
                    self.simplified().speculative_bigint_as_uint_n(bits_value, p.feedback())
                },
                value,
                effect,
                control,
            ));
            self.replace_with_value(node, value, effect.to_node_ptr(), Ptr::null());
            return AdvancedReducer::replace(value);
        }
        Reducer::no_change()
    }

    pub unsafe fn try_reduce_js_call_math_min_max_with_array_like(&self, node: Ptr<Node>) -> optional_3<Reduction> {
        if !V8_FLAGS.turbo_optimize_math_minmax.to_value() {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        let n = JSCallWithArrayLikeNode::new(node);
        let p = n.parameters();
        let target = n.target().to_node_ptr();
        let effect = n.base.base.effect();
        let control = n.base.base.control();
        if !matches!(p.speculation_mode(), SpeculationMode::AllowSpeculation) {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        if n.argument_count() != 1 {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        if !self.dependencies().depend_on_no_elements_protector() {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        // These ops are handled by reduce_call_or_construct_with_array_like_or_spread.
        // IrOpcode::JSCreateEmptyLiteralArray is not included, since arguments_list
        // for Math.min/min is not likely to keep empty.
        let arguments_list = JSCallOrConstructNode::argument(&n, 0).to_node_ptr();
        if matches!(arguments_list.opcode(), IrOpcodeValue::JSCreateLiteralArray)
            || matches!(arguments_list.opcode(), IrOpcodeValue::JSCreateArguments)
        {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        let m = HeapObjectMatcher::new(target);
        if m.has_resolved_value() {
            let target_ref = m.ref_(self.broker()).base;
            if target_ref.is_js_function() {
                let function = target_ref.as_js_function();
                // Don't inline cross native context.
                if !function.native_context(self.broker()).equals(self.native_context().base.base.base) {
                    return optional_3::from_nullopt_t(NULLOPT);
                }
                let shared = function.shared(self.broker());
                let builtin: Builtin = if shared.has_builtin_id() { shared.builtin_id() } else { builtin::NoBuiltinId };
                if builtin == builtin::MathMax || builtin == builtin::MathMin {
                    return optional_3::from_value(self.reduce_js_call_math_min_max_with_array_like(node, builtin));
                } else {
                    return optional_3::from_nullopt_t(NULLOPT);
                }
            }
        }
        // Try specialize the JSCallWithArrayLike node with feedback target.
        if should_use_call_ic_feedback(target)
            && matches!(p.feedback_relation(), CallFeedbackRelation::Target)
            && p.feedback().is_valid()
        {
            let feedback = self.broker().get_feedback_for_call(p.feedback());
            if feedback.is_insufficient() {
                return optional_3::from_nullopt_t(NULLOPT);
            }
            let feedback_target = feedback.as_call().target();
            if feedback_target.has_value()
                && Ptr::to(&mut feedback_target.arrow()).arrow().map(self.broker()).is_callable()
            {
                let target_function =
                    self.jsgraph().constant_no_hole_object_ref(feedback_target.deref().base, self.broker());
                let target_ref = feedback_target.value().base;
                if !target_ref.is_js_function() {
                    return optional_3::from_nullopt_t(NULLOPT);
                }
                let function = target_ref.as_js_function();
                let shared = function.shared(self.broker());
                let builtin: Builtin = if shared.has_builtin_id() { shared.builtin_id() } else { builtin::NoBuiltinId };
                if builtin == builtin::MathMax || builtin == builtin::MathMin {
                    // Check that the {target} is still the {target_function}.
                    let check = self.graph().new_node_with_2_nodes(
                        self.simplified().reference_equal(),
                        target,
                        target_function,
                    );
                    effect.assign(
                        self.graph().new_node_effect_node_control(
                            self.simplified()
                                .check_if(DeoptimizeReason::WrongCallTarget, Ptr::to(&mut FeedbackSource::new())),
                            check,
                            effect,
                            control,
                        ),
                    );
                    // Specialize the JSCallWithArrayLike node to the {target_function}.
                    NodeProperties::replace_value_input(node, target_function, JSCallWithArrayLikeNode::target_index());
                    NodeProperties::replace_effect_input(node, effect.to_node_ptr(), 0);
                    // Try to further reduce the Call MathMin/Max with double array.
                    return optional_3::from_value(
                        Reducer::changed(node)
                            .followed_by(self.reduce_js_call_math_min_max_with_array_like(node, builtin)),
                    );
                }
            }
        }
        optional_3::from_nullopt_t(NULLOPT)
    }

    pub unsafe fn reduce_js_call_math_min_max_with_array_like(&self, node: Ptr<Node>, builtin: Builtin) -> Reduction {
        // DCHECK_NE(n.Parameters().speculation_mode(), SpeculationMode::DisallowSpeculation);
        // DCHECK_EQ(n.argument_count(), 1);
        rt::object!(a = JSCallReducerAssembler::construct(self.p(), node, Ptr::null(), Ptr::null()));
        let subgraph = a.reduce_js_call_math_min_max_with_array_like(builtin).to_node_ptr();
        self.replace_with_subgraph(a, subgraph)
    }

    pub unsafe fn reduce_get_continuation_preserved_embedder_data(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        let effect = n.base.base.effect();
        let control = n.base.base.control();
        let value = effect.assign(
            self.graph().new_node_operator_effect(self.simplified().get_continuation_preserved_embedder_data(), effect),
        );
        self.replace_with_value(node, value, effect.to_node_ptr(), control.to_node_ptr());
        AdvancedReducer::replace(node)
    }

    pub unsafe fn reduce_set_continuation_preserved_embedder_data(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCallNode::new(node);
        let effect = n.base.base.effect();
        let control = n.base.base.control();
        if n.argument_count() == 0 {
            return Reducer::no_change();
        }
        effect.assign(self.graph().new_node_effect_t_node_operator(
            self.simplified().set_continuation_preserved_embedder_data(),
            JSCallOrConstructNode::argument(&n, 0),
            effect,
        ));
        let value = self.jsgraph().undefined_constant().to_node_ptr();
        self.replace_with_value(node, value, effect.to_node_ptr(), control.to_node_ptr());
        AdvancedReducer::replace(node)
    }

    pub unsafe fn dependencies(&self) -> Ptr<CompilationDependencies> { self.broker().dependencies() }

    pub unsafe fn graph(&self) -> Ptr<TFGraph> { self.jsgraph().graph() }

    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.jsgraph().isolate() }

    pub unsafe fn factory(&self) -> Ptr<Factory> { self.isolate().factory() }

    pub unsafe fn native_context(&self) -> NativeContextRef { self.broker().target_native_context() }

    pub unsafe fn common(&self) -> Ptr<CommonOperatorBuilder> { self.jsgraph().common() }

    pub unsafe fn javascript(&self) -> Ptr<JSOperatorBuilder> { self.jsgraph().javascript() }

    pub unsafe fn simplified(&self) -> Ptr<SimplifiedOperatorBuilder> { self.jsgraph().simplified() }
}
