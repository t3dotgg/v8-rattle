// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/js-call-reducer.cc, src/compiler/js-call-reducer.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::experimental::redline::commands::{minimize_command, roundtrip_command, selftest_selection};
use crate::experimental::redline::fast::scope;
use crate::include::v8_fast_api_calls::{CFunctionInfo, c_type_info_type};
use crate::include::v8_internal::{SMI_MAX_VALUE, is64};
use crate::lib::algorithm::all_of_2;
use crate::lib::array::{Array0, Array0_2, array};
use crate::lib::functional::{
    __policy_storage, function, function_105, function_2, function_3, function_53, function_6, function_95,
};
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, OptionalFn_20, optional};
use crate::lib::ostream::{basic_ostream, shl, shl_3};
use crate::lib::set::{SetElementsKind, SetNodePtrAllocator};
use crate::lib::string::basic_string;
use crate::lib::tree::{TreeConstIteratorNodePtr, __tree_node, __tree_node_2, ne_tree_const_iterator};
use crate::lib::tuple::{TupleObjectTNodeRefNumber, tie, tuple_2};
use crate::lib::unordered_set::UnorderedSetNodeNodePtrAllocator;
use crate::lib::utility::{PairNumber, make_pair, pair};
use crate::lib::vector::{VectorElementsKind, VectorNodePtrAllocator_2};
use crate::opaque::SharedFlagTag;
use crate::src::api::api::ApiFunction;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_2, BitFieldBool2U32, BitFieldElementsKind2};
use crate::src::base::flags::{Flags, FlagsBytecodeGraphBuilderFlag, bitand_4};
use crate::src::base::logging::{check, unreachable, v8_fatal};
use crate::src::base::macros::{Use, arraysize_2, use_2};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::builtins::builtins_array_gen::Call;
use crate::src::builtins::builtins_promise::PromiseBuiltins;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::callable::Callable;
use crate::src::codegen::external_reference::{ExternalReference, ExternalReferenceType};
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::signature::Signature;
use crate::src::codegen::tnode::{
    MACHINE_REPRESENTATION_OF_VALUE_3, PHI_MACHINE_REPRESENTATION_OF_NUMBER, PHI_MACHINE_REPRESENTATION_OF_OBJECT,
    PHI_MACHINE_REPRESENTATION_OF_STRING, SloppyTNode, TNode, TNodeNumber, Uint32T, UintPtrT,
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
    ContinuationFrameStateMode, FrameStateInfo, FrameStateType, OutputFrameStateCombine,
    create_generic_lazy_deopt_continuation_frame_state, create_inlined_api_function_frame_state,
    create_java_script_builtin_continuation_frame_state, create_stub_builtin_continuation_frame_state,
};
use crate::src::compiler::globals::{CallFeedbackRelation, external_array_element_size};
use crate::src::compiler::graph_assembler::{
    CatchScope, GraphAssembler, GraphAssemblerLabel, GraphAssemblerLabel0, GraphAssemblerLabel4294967295,
    GraphAssemblerLoopScope, GraphAssemblerLoopScopeTagged, IfBuilder0, JSGraphAssembler, JSGraphAssemblerIfBuilder1,
    JSGraphAssemblerIfBuilder1Boolean, JSGraphAssemblerIfBuilder1Word32T,
};
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, Reducer, Reduction};
use crate::src::compiler::heap_refs::{
    AccessMode, AllocationSiteRef, ArrowOperatorHelper, CFunctionInfoWithDetails, ContextRef, DescriptorArrayRef,
    FeedbackCellRef, FixedArrayBaseRef, FixedArrayRef, FunctionTemplateInfoRef, HeapObjectRef, JSArrayRef,
    JSBoundFunctionRef, JSDataViewRef, JSFunctionRef, JSObjectRef, MapRef, NameRef, NativeContextRef, ObjectRef,
    OptionalRef, SharedFunctionInfoRef, StringRef,
};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::{JSHeapBroker, make_ref_handle};
use crate::src::compiler::js_operator::{
    CallFrequency, CallParameters, ConstructParameters, CreateLiteralParameters, ForInMode, ForInParameters,
    JSCallNodeBaseVtable, JSCallNodeBaseVtable999, JSCallOrConstructNode, JSConstructNodeBaseVtable,
    JSCreateClosureNode, JSCreateLiteralOpNode, JSForInNextNode, JSOperatorBuilder, ToObjectMode, call_parameters_of,
    create_arguments_type_of, create_array_iterator_parameters_of, create_bound_function_parameters_of,
    to_object_mode_of,
};
use crate::src::compiler::linkage::{CallDescriptor, CallDescriptorFlag, Linkage};
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::machine_operator::MachineOperatorBuilder;
use crate::src::compiler::map_inference::MapInference;
use crate::src::compiler::node::{Control, Effect, Node, UseEdgesIterator};
use crate::src::compiler::node_matchers::{FloatMatcher, HeapObjectMatcherImpl, ValueMatcher, ValueMatcherHeapObject};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{Operator, OperatorProperty, bitor};
use crate::src::compiler::processed_feedback::{CallFeedback, ProcessedFeedback};
use crate::src::compiler::simplified_operator::{
    BigIntOperationHint, CheckMapsFlag, ElementAccess, FastApiCallFunction, FastApiCallNode, FieldAccess,
    NumberOperationHint, SimplifiedOperatorBuilder, check_bounds_flag, feedback_cell_of, field_access_of,
};
use crate::src::compiler::state_values_utils::{StateValuesAccess, StateValuesAccessIterator};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::type_cache::TypeCache;
use crate::src::compiler::use_info::UseInfo;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::logging::cmp_ge_impl_i32;
use crate::src::copies::base::small_vector::{INLINE_SIZE_1, INLINE_SIZE_16, INLINE_SIZE_4};
use crate::src::copies::lib::ostream::{
    endl, shl_context_ref, shl_feedback_cell_ref, shl_function_template_info_ref, shl_map_ref,
    shl_shared_function_info_ref, shl_string_2,
};
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::ic::call_optimization::HolderLookup;
use crate::src::numbers::conversions::double_to_int32;
use crate::src::objects::arguments::{JSSloppyArgumentsObject, JSStrictArgumentsObject};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::try_cast_tagged_union;
use crate::src::objects::code::Code;
use crate::src::objects::contexts::{Context, ContextField};
use crate::src::objects::elements_kind::{
    ElementsKind, elements_kind_to_shift_size, get_holey_elements_kind, get_packed_elements_kind,
    is_double_elements_kind, is_holey_elements_kind, is_rab_gsab_typed_array_elements_kind, is_smi_elements_kind,
    is_smi_or_object_elements_kind, is_typed_array_elements_kind, union_elements_kind_upto_packedness,
    union_elements_kind_upto_size,
};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::function_kind::is_class_constructor;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::Hole;
use crate::src::objects::instance_type::{InstanceType, is_js_function_or_bound_function_or_wrapped_function};
use crate::src::objects::internal_index::{InternalIndex, InternalIndexRange};
use crate::src::objects::intl_objects::{CompareStringsOptions, Intl};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSArrayBufferView, JSTypedArray};
use crate::src::objects::js_function::{JSFunction, JSFunctionOrBoundFunctionOrWrappedFunction};
use crate::src::objects::js_generator::{JSGeneratorObject, ResumeMode};
use crate::src::objects::js_objects::{JSDateFieldIndex, JSObject};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{CastTraitsWasmExportedFunctionData, Object, is_special_receiver_instance_type};
use crate::src::objects::oddball::{Boolean, Null, True, Undefined};
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashSet, OrderedHashTable};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, SeqTwoByteString, String};
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::Union;
use crate::src::runtime::runtime::FunctionId;
use crate::src::sandbox::check::sbxcheck_ge;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::BytecodeOffset;
use crate::src::wasm::value_type::{
    CanonicalSig, CanonicalValueType, WASM_EXTERN_REF, WASM_F32, WASM_F64, WASM_I32, WASM_I64,
};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_objects::{
    METHOD_WRAPPER_CONTEXT_SLOT, WasmExportedFunctionData, WasmFunctionData, WasmInternalFunction,
    WasmTrustedInstanceData,
};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::{ZoneCompactSet, ZoneCompactSetConstIterator};
use crate::src::zone::zone_containers::ZoneVector;
use rt::offset_of;

/// Performs strength reduction on {JSConstruct} and {js_call} nodes,
/// which might allow inlining or other optimizations to be performed afterwards.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducer {
    pub base: AdvancedReducer,
    pub jsgraph: *mut JSGraph,
    pub broker: *mut JSHeapBroker,
    pub temp_zone: *mut Zone,
    pub flags: Flags<JSCallReducerFlag, u32>,
    pub waitlist: SetNodePtrAllocator,
    /// For preventing infinite recursion via ReduceJSCallWithArrayLikeOrSpread.
    pub generated_calls_with_array_like_or_spread: UnorderedSetNodeNodePtrAllocator,
    pub wasm_native_module_for_inlining: *const NativeModule,
}

impl JSCallReducer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UnorderedSetNodeNodePtrAllocator::destroy(&raw mut (*this).generated_calls_with_array_like_or_spread);
        SetNodePtrAllocator::destroy(&raw mut (*this).waitlist);
        AdvancedReducer::destroy(this as *mut AdvancedReducer);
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
        this: *mut Self,
        editor: *mut AdvancedReducerEditor,
        jsgraph: *mut JSGraph,
        broker: *mut JSHeapBroker,
        temp_zone: *mut Zone,
        flags: Flags<JSCallReducerFlag, u32>,
    ) {
        *(this as *mut AdvancedReducer) = AdvancedReducer::new(editor);
        (*this).base.base.vptr = &raw const JS_CALL_REDUCER_VTABLE.0.0.slots as *const rt::Table;
        (*this).jsgraph = jsgraph;
        (*this).broker = broker;
        (*this).temp_zone = temp_zone;
        (*this).flags = flags;
        SetNodePtrAllocator::construct(&raw mut (*this).waitlist);
        (*this).generated_calls_with_array_like_or_spread = UnorderedSetNodeNodePtrAllocator::new();
        (*this).wasm_native_module_for_inlining = std::ptr::null::<NativeModule>();
    }

    /// Max string length for inlining entire match sequence for
    /// String.prototype.startsWith in JSCallReducer.
    pub const MAX_INLINE_MATCH_SEQUENCE: i32 = 3;

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"JSCallReducer".as_ptr() }

    /// JSCallReducer outsources much work to a graph assembler.
    #[inline]
    pub unsafe fn revisit_for_graph_assembler(this: *mut Self, node: *mut Node) {
        AdvancedReducer::revisit(this as *mut AdvancedReducer, node);
    }

    #[inline]
    pub unsafe fn zone_for_graph_assembler(this: *const Self) -> *mut Zone { Self::temp_zone(this) }

    #[inline]
    pub unsafe fn js_graph_for_graph_assembler(this: *const Self) -> *mut JSGraph { Self::jsgraph(this) }

    #[inline]
    pub unsafe fn has_js_wasm_calls(this: *const Self) -> bool { !(*this).wasm_native_module_for_inlining.is_null() }

    #[inline]
    pub unsafe fn wasm_native_module_for_inlining(this: *const Self) -> *const NativeModule {
        (*this).wasm_native_module_for_inlining
    }

    #[inline]
    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker { (*this).broker }

    #[inline]
    pub unsafe fn jsgraph(this: *const Self) -> *mut JSGraph { (*this).jsgraph }

    #[inline]
    pub unsafe fn temp_zone(this: *const Self) -> *mut Zone { (*this).temp_zone }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> Flags<JSCallReducerFlag, u32> { (*this).flags }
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
    unsafe fn destroy(this: *mut JSCallReducer) { JSCallReducer::destroy(this) }
}

pub static JS_CALL_REDUCER_VTABLE: rt::Const<(rt::VTable<JSCallReducerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallReducerVtable {
        destroy: JSCallReducer::destroy,
        delete: |p0| unsafe {
            JSCallReducer::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reducer_name: JSCallReducer::reducer_name,
        finalize: JSCallReducer::finalize,
        reduce: JSCallReducer::reduce,
    },
},));

// Shorter lambda declarations with less visual clutter.

/// Optional integer positions treat an omitted or known undefined value as 0.
pub unsafe fn get_argument_or_zero_if_undefined(
    call: *const JSCallNodeBaseVtable<997>,
    index: i32,
    jsgraph: *mut JSGraph,
) -> *mut Node {
    let argument = JSCallOrConstructNode::argument_or(
        call as *const JSCallOrConstructNode,
        index,
        TNode::<Object>::from_t_node_number(JSGraph::zero_constant(jsgraph)),
    )
    .to_node_ptr();
    if argument == JSGraph::undefined_constant(jsgraph).to_node_ptr() {
        JSGraph::zero_constant(jsgraph).to_node_ptr()
    } else {
        argument
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssembler {
    pub base: JSGraphAssembler,
    pub dependencies: *mut CompilationDependencies,
    pub node: *mut Node,
}

impl JSCallReducerAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSGraphAssembler::destroy(this as *mut JSGraphAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryCatchBuilder0 {
    pub gasm: *mut JSCallReducerAssembler,
    pub try_body: function_6,
}

impl TryCatchBuilder0 {
    #[inline]
    pub unsafe fn new(gasm: *mut JSCallReducerAssembler, try_body: *const function_6) -> Self {
        Self { gasm, try_body: function_6::new_copy(try_body) }
    }

    #[inline]
    pub unsafe fn catch(this: *mut Self, catch_body: *const function_95) {
        let mut handler_exception = TNode::<Object>::new();
        let mut handler_effect = Effect::new(std::ptr::null_mut::<Node>());
        let mut handler_control = Control::new(std::ptr::null_mut::<Node>());
        rt::local!(
            GraphAssemblerLabel0,
            continuation = GraphAssembler::make_label((*this).gasm as *mut GraphAssembler)
        );
        // Try.
        {
            let mut catch_scope = rt::room!(CatchScope);
            CatchScope::inner(
                &raw mut catch_scope,
                GraphAssembler::temp_zone((*this).gasm as *const GraphAssembler),
                (*this).gasm as *mut JSGraphAssembler,
            );
            let _catch_scope = rt::guard(&raw mut catch_scope);
            function_6::call(&raw const (*this).try_body);
            GraphAssembler::goto_graph_assembler_label((*this).gasm as *mut GraphAssembler, continuation);
            CatchScope::merge_exceptional_paths(
                &raw mut catch_scope,
                &raw mut handler_exception,
                &raw mut handler_effect,
                &raw mut handler_control,
            );
        }
        // Catch.
        GraphAssembler::initialize_effect_control(
            (*this).gasm as *mut GraphAssembler,
            handler_effect.base.to_node_ptr(),
            handler_control.base.to_node_ptr(),
        );
        function_95::call(catch_body, handler_exception);
        GraphAssembler::goto_graph_assembler_label((*this).gasm as *mut GraphAssembler, continuation);
        GraphAssembler::bind::<0, Array0_2<*mut Node>, Array0<MachineRepresentation, 1>>(
            (*this).gasm as *mut GraphAssembler,
            continuation,
        );
    }
}

impl rt::Destroy for TryCatchBuilder0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut TryCatchBuilder0) { TryCatchBuilder0::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForBuilder0 {
    pub gasm: *mut JSGraphAssembler,
    pub initial_value: TNodeNumber,
    pub cond: function_53,
    pub step: function_3<*mut TNodeNumber, TNodeNumber>,
}

impl ForBuilder0 {
    #[inline]
    pub unsafe fn new(
        gasm: *mut JSGraphAssembler,
        initial_value: TNodeNumber,
        cond: *const function_53,
        step: *const function_3<*mut TNodeNumber, TNodeNumber>,
    ) -> Self {
        Self {
            gasm,
            initial_value,
            cond: function_53::new_copy(cond),
            step: function_3::<*mut TNodeNumber, TNodeNumber>::new_copy(step),
        }
    }

    #[inline]
    pub unsafe fn do_(this: *mut Self, body: *const function<*const __policy_storage, *mut TNodeNumber>) {
        rt::local!(GraphAssemblerLabel0, loop_exit = GraphAssembler::make_label((*this).gasm as *mut GraphAssembler));
        {
            rt::object!(loop_scope = GraphAssemblerLoopScope::construct((*this).gasm as *mut GraphAssembler));
            let loop_header = GraphAssemblerLoopScope::loop_header_label(loop_scope);
            rt::local!(
                GraphAssemblerLabel0,
                loop_body = GraphAssembler::make_label((*this).gasm as *mut GraphAssembler)
            );
            GraphAssembler::goto::<TNodeNumber>(
                (*this).gasm as *mut GraphAssembler,
                loop_header,
                (*this).initial_value,
            );
            GraphAssembler::bind::<1, array<*mut Node, 1>, array<MachineRepresentation, 1>>(
                (*this).gasm as *mut GraphAssembler,
                loop_header,
            );
            let i = <GraphAssemblerLabel<1>>::phi_at::<Union<Smi, HeapNumber>>(loop_header, 0);
            GraphAssembler::branch_with_hint_node(
                (*this).gasm as *mut GraphAssembler,
                function_53::call_2(&raw const (*this).cond, i).to_node_ptr(),
                loop_body,
                loop_exit,
                BranchHint::True,
            );
            GraphAssembler::bind::<0, Array0_2<*mut Node>, Array0<MachineRepresentation, 1>>(
                (*this).gasm as *mut GraphAssembler,
                loop_body,
            );
            function::<*const __policy_storage, *mut TNodeNumber>::call(body, i);
            GraphAssembler::goto::<TNodeNumber>(
                (*this).gasm as *mut GraphAssembler,
                loop_header,
                function_3::<*mut TNodeNumber, TNodeNumber>::call_2(&raw const (*this).step, i),
            );
        }
        GraphAssembler::bind::<0, Array0_2<*mut Node>, Array0<MachineRepresentation, 1>>(
            (*this).gasm as *mut GraphAssembler,
            loop_exit,
        );
    }
}

impl rt::Destroy for ForBuilder0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ForBuilder0) { ForBuilder0::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForBuilder1 {
    pub gasm: *mut JSGraphAssembler,
    pub initial_value: TNodeNumber,
    pub cond: function_53,
    pub step: function_3<*mut TNodeNumber, TNodeNumber>,
    pub body: function_105,
    pub initial_arg0: TNode<Object>,
}

impl ForBuilder1 {
    #[inline]
    pub unsafe fn new(
        gasm: *mut JSGraphAssembler,
        initial_value: TNodeNumber,
        cond: *const function_53,
        step: *const function_3<*mut TNodeNumber, TNodeNumber>,
        initial_arg0: TNode<Object>,
    ) -> Self {
        Self {
            gasm,
            initial_value,
            cond: function_53::new_copy(cond),
            step: function_3::<*mut TNodeNumber, TNodeNumber>::new_copy(step),
            body: function_105::new(),
            initial_arg0,
        }
    }

    #[inline]
    pub unsafe fn do_(this: *mut Self, body: *const function_105) -> *mut Self {
        function_105::assign(&raw mut (*this).body, body);
        this
    }

    #[inline]
    pub unsafe fn value(this: *mut Self) -> TNode<Object> {
        let mut loop_exit = rt::room!(GraphAssemblerLabel<1>);
        GraphAssembler::make_deferred_label_machine_representation(
            &raw mut loop_exit,
            (*this).gasm as *mut GraphAssembler,
            Self::PHI_REPRESENTATION,
        );
        let mut arg0: TNode<Object>;
        {
            rt::object!(loop_scope = GraphAssemblerLoopScopeTagged::construct((*this).gasm as *mut GraphAssembler));
            let loop_header = GraphAssemblerLoopScopeTagged::loop_header_label(loop_scope);
            let mut loop_body = rt::room!(GraphAssemblerLabel<1>);
            GraphAssembler::make_deferred_label_machine_representation(
                &raw mut loop_body,
                (*this).gasm as *mut GraphAssembler,
                Self::PHI_REPRESENTATION,
            );
            GraphAssembler::goto_number(
                (*this).gasm as *mut GraphAssembler,
                loop_header,
                (*this).initial_value,
                (*this).initial_arg0,
            );
            GraphAssembler::bind::<2, array<*mut Node, 2>, array<MachineRepresentation, 2>>(
                (*this).gasm as *mut GraphAssembler,
                loop_header,
            );
            let i = <GraphAssemblerLabel<2>>::phi_at::<Union<Smi, HeapNumber>>(loop_header, 0);
            arg0 = <GraphAssemblerLabel<2>>::phi_at::<Object>(loop_header, 1);
            GraphAssembler::branch_with_hint::<Object>(
                (*this).gasm as *mut GraphAssembler,
                function_53::call_2(&raw const (*this).cond, i).to_node_ptr(),
                &raw mut loop_body,
                &raw mut loop_exit,
                BranchHint::True,
                arg0,
            );
            GraphAssembler::bind::<1, array<*mut Node, 1>, array<MachineRepresentation, 1>>(
                (*this).gasm as *mut GraphAssembler,
                &raw mut loop_body,
            );
            function_105::call_5(&raw const (*this).body, i, &raw mut arg0);
            GraphAssembler::goto_number(
                (*this).gasm as *mut GraphAssembler,
                loop_header,
                function_3::<*mut TNodeNumber, TNodeNumber>::call_2(&raw const (*this).step, i),
                arg0,
            );
        }
        GraphAssembler::bind::<1, array<*mut Node, 1>, array<MachineRepresentation, 1>>(
            (*this).gasm as *mut GraphAssembler,
            &raw mut loop_exit,
        );
        TNode::unchecked_cast(<GraphAssemblerLabel<1>>::phi_at::<Object>(&raw mut loop_exit, 0).to_node_ptr())
    }

    #[inline]
    pub unsafe fn value_is_unused(this: *mut Self) {
        use_2!(Use::new::<TNode<Object>>(&mut Self::value(this)));
    }

    pub const PHI_REPRESENTATION: MachineRepresentation = MachineRepresentation::Tagged;
}

impl rt::Destroy for ForBuilder1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ForBuilder1) { ForBuilder1::destroy(this) }
}

impl JSCallReducerAssembler {
    pub const MARK_LOOP_EXITS: bool = true;

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        reducer: *mut JSCallReducer,
        node: *mut Node,
        effect: *mut Node,
        control: *mut Node,
    ) {
        (*this).base.base.vptr = &raw const JS_CALL_REDUCER_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t = rt::room!(JSCallReducerAssemblerClosure);
            rt::temp!(t_2, OptionalFn_20);
            JSGraphAssembler::construct(
                this as *mut JSGraphAssembler,
                JSCallReducer::broker(reducer),
                JSCallReducer::js_graph_for_graph_assembler(reducer),
                JSCallReducer::zone_for_graph_assembler(reducer),
                BranchSemantics::JS,
                {
                    OptionalFn_20::construct_from_v_2::<JSCallReducerAssemblerClosure>(t_2.p(), {
                        t = JSCallReducerAssemblerClosure { reducer };
                        &raw mut t
                    });
                    t_2.live()
                },
                Self::MARK_LOOP_EXITS,
            );
        }
        (*this).base.base.vptr = &raw const JS_CALL_REDUCER_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
        (*this).dependencies = JSCallReducer::dependencies(reducer);
        (*this).node = node;
        GraphAssembler::initialize_effect_control(
            this as *mut GraphAssembler,
            if !effect.is_null() { effect } else { NodeProperties::get_effect_input(node, 0) },
            if !control.is_null() { control } else { NodeProperties::get_control_input(node, 0) },
        );
        // Finish initializing the outermost catch scope.
        let has_handler = NodeProperties::is_exceptional_call(node, &raw mut (*this).base.outermost_handler);
        CatchScope::set_has_handler(&raw mut (*this).base.outermost_catch_scope, has_handler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssemblerClosure {
    pub reducer: *mut JSCallReducer,
}

impl JSCallReducerAssemblerClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut Node) {
        JSCallReducer::revisit_for_graph_assembler((*this).reducer, n);
    }
}

impl JSCallReducerAssembler {
    #[inline]
    pub unsafe fn target_input(this: *const Self) -> TNode<Object> {
        JSCallNodeBaseVtable::<997>::target(&JSCallNodeBaseVtable::<997>::new(Self::node_ptr(this)))
    }

    #[inline]
    pub unsafe fn receiver_input_as<T: Copy>(this: *const Self) -> TNode<T> {
        TNode::<T>::unchecked_cast(
            JSCallNodeBaseVtable::<997>::receiver(&JSCallNodeBaseVtable::<997>::new(Self::node_ptr(this)))
                .to_node_ptr(),
        )
    }

    #[inline]
    pub unsafe fn receiver_input(this: *const Self) -> TNode<Object> { Self::receiver_input_as::<Object>(this) }

    #[inline]
    pub unsafe fn node_ptr(this: *const Self) -> *mut Node { (*this).node }

    #[inline]
    pub unsafe fn number_inc(this: *mut Self, value: TNodeNumber) -> TNodeNumber {
        JSGraphAssembler::number_add(
            this as *mut JSGraphAssembler,
            value,
            JSGraphAssembler::one_constant(this as *mut JSGraphAssembler),
        )
    }

    #[inline]
    pub unsafe fn enter_machine_graph(this: *mut Self, input: TNode<UintPtrT>, use_info: UseInfo) -> TNode<UintPtrT> {
        GraphAssembler::add_node::<UintPtrT>(
            this as *mut GraphAssembler,
            TFGraph::new_node_operator_t_node::<UintPtrT>(
                GraphAssembler::graph(this as *const GraphAssembler),
                CommonOperatorBuilder::enter_machine_graph(
                    GraphAssembler::common(this as *const GraphAssembler),
                    use_info,
                ),
                input,
            ),
        )
    }

    #[inline]
    pub unsafe fn exit_machine_graph(
        this: *mut Self,
        input: TNode<UintPtrT>,
        output_representation: MachineRepresentation,
        output_type: Type,
    ) -> TNodeNumber {
        GraphAssembler::add_node::<Union<Smi, HeapNumber>>(
            this as *mut GraphAssembler,
            TFGraph::new_node_operator_t_node::<UintPtrT>(
                GraphAssembler::graph(this as *const GraphAssembler),
                CommonOperatorBuilder::exit_machine_graph(
                    GraphAssembler::common(this as *const GraphAssembler),
                    output_representation,
                    output_type,
                ),
                input,
            ),
        )
    }

    #[inline]
    pub unsafe fn maybe_insert_map_checks(
        this: *mut Self,
        inference: *mut MapInference,
        has_stability_dependency: bool,
    ) {
        // TODO(jgruber): Implement MapInference::insert_map_checks in graph
        // assembler.
        if !has_stability_dependency {
            let mut e = GraphAssembler::effect(this as *const GraphAssembler);
            MapInference::insert_map_checks(
                inference,
                JSGraphAssembler::jsgraph(this as *const JSGraphAssembler),
                &raw mut e,
                GraphAssembler::control(this as *const GraphAssembler),
                Self::feedback(this),
            );
            GraphAssembler::initialize_effect_control(
                this as *mut GraphAssembler,
                e.base.to_node_ptr(),
                GraphAssembler::control(this as *const GraphAssembler).base.to_node_ptr(),
            );
        }
    }

    #[inline]
    pub unsafe fn convert_hole_to_undefined(
        this: *mut Self,
        value: TNode<Object>,
        kind: ElementsKind,
    ) -> TNode<Object> {
        if matches!(kind, ElementsKind::HOLEY_DOUBLE_ELEMENTS) {
            return TNode::from_t_node_number(GraphAssembler::add_node::<Union<Smi, HeapNumber>>(
                this as *mut GraphAssembler,
                TFGraph::new_node_operator_t_node::<Object>(
                    GraphAssembler::graph(this as *const GraphAssembler),
                    SimplifiedOperatorBuilder::change_float64_or_undefined_or_hole_to_tagged(
                        JSGraphAssembler::simplified(this as *mut JSGraphAssembler),
                    ),
                    value,
                ),
            ));
        }
        JSGraphAssembler::convert_tagged_hole_to_undefined(this as *mut JSGraphAssembler, value)
    }
}

impl TryCatchBuilder0 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { function_6::destroy(&raw mut (*this).try_body); }
}

impl JSCallReducerAssembler {
    #[inline]
    pub unsafe fn try_(ret: *mut TryCatchBuilder0, this: *mut Self, try_body: *const function_6) {
        *ret = TryCatchBuilder0::new(this, try_body);
    }
}

impl ForBuilder0 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        function_3::<*mut TNodeNumber, TNodeNumber>::destroy(&raw mut (*this).step);
        function_53::destroy(&raw mut (*this).cond);
    }
}

impl JSCallReducerAssembler {
    #[inline]
    pub unsafe fn for_zero_until(ret: *mut ForBuilder0, this: *mut Self, excluded_limit: TNodeNumber) {
        let initial_value = JSGraphAssembler::zero_constant(this as *mut JSGraphAssembler);
        let cond = JSCallReducerAssemblerForZeroUntilClosure { this_: this, excluded_limit };
        let step = JSCallReducerAssemblerForZeroUntilClosure_2 { this_: this };
        *ret = {
            rt::temp!(t, function_53);
            rt::temp!(t_2, function_3<*mut TNodeNumber, TNodeNumber>);
            function_53::construct_2::<JSCallReducerAssemblerForZeroUntilClosure>(t.p(), cond);
            ForBuilder0::new(this as *mut JSGraphAssembler, initial_value, t.live(), {
                function_3::<*mut TNodeNumber, TNodeNumber>::construct_2::<JSCallReducerAssemblerForZeroUntilClosure_2>(
                    t_2.p(),
                    step,
                );
                t_2.live()
            })
        };
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssemblerForZeroUntilClosure {
    pub this_: *mut JSCallReducerAssembler,
    pub excluded_limit: TNodeNumber,
}

impl JSCallReducerAssemblerForZeroUntilClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, i: TNodeNumber) -> TNode<Boolean> {
        JSGraphAssembler::number_less_than((*this).this_ as *mut JSGraphAssembler, i, (*this).excluded_limit)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssemblerForZeroUntilClosure_2 {
    pub this_: *mut JSCallReducerAssembler,
}

impl JSCallReducerAssemblerForZeroUntilClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, i: TNodeNumber) -> TNodeNumber {
        JSGraphAssembler::number_add(
            (*this).this_ as *mut JSGraphAssembler,
            i,
            JSGraphAssembler::one_constant((*this).this_ as *mut JSGraphAssembler),
        )
    }
}

impl JSCallReducerAssembler {
    #[inline]
    pub unsafe fn forever(
        ret: *mut ForBuilder0,
        this: *mut Self,
        initial_value: TNodeNumber,
        step: *const function_3<*mut TNodeNumber, TNodeNumber>,
    ) {
        *ret = {
            rt::temp!(t, function_53);
            function_53::construct_2::<ForeverClosure>(t.p(), ForeverClosure { this_: this });
            ForBuilder0::new(this as *mut JSGraphAssembler, initial_value, t.live(), step)
        };
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForeverClosure {
    pub this_: *mut JSCallReducerAssembler,
}

impl ForeverClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: TNodeNumber) -> TNode<Boolean> {
        JSGraphAssembler::true_constant((*this).this_ as *mut JSGraphAssembler)
    }
}

impl ForBuilder1 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        function_105::destroy(&raw mut (*this).body);
        function_3::<*mut TNodeNumber, TNodeNumber>::destroy(&raw mut (*this).step);
        function_53::destroy(&raw mut (*this).cond);
    }
}

impl JSCallReducerAssembler {
    #[inline]
    pub unsafe fn for1(
        ret: *mut ForBuilder1,
        this: *mut Self,
        initial_value: TNodeNumber,
        cond: *const function_53,
        step: *const function_3<*mut TNodeNumber, TNodeNumber>,
        initial_arg0: TNode<Object>,
    ) {
        *ret = ForBuilder1::new(this as *mut JSGraphAssembler, initial_value, cond, step, initial_arg0);
    }

    #[inline]
    pub unsafe fn for1_zero_until(
        ret: *mut ForBuilder1,
        this: *mut Self,
        excluded_limit: TNodeNumber,
        initial_arg0: TNode<Object>,
    ) {
        let initial_value = JSGraphAssembler::zero_constant(this as *mut JSGraphAssembler);
        let cond = JSCallReducerAssemblerFor1ZeroUntilClosure { this_: this, excluded_limit };
        let step = JSCallReducerAssemblerFor1ZeroUntilClosure_2 { this_: this };
        *ret = {
            rt::temp!(t, function_53);
            rt::temp!(t_2, function_3<*mut TNodeNumber, TNodeNumber>);
            function_53::construct_2::<JSCallReducerAssemblerFor1ZeroUntilClosure>(t.p(), cond);
            ForBuilder1::new(
                this as *mut JSGraphAssembler,
                initial_value,
                t.live(),
                {
                    function_3::<*mut TNodeNumber, TNodeNumber>::construct_2::<
                        JSCallReducerAssemblerFor1ZeroUntilClosure_2,
                    >(t_2.p(), step);
                    t_2.live()
                },
                initial_arg0,
            )
        };
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssemblerFor1ZeroUntilClosure {
    pub this_: *mut JSCallReducerAssembler,
    pub excluded_limit: TNodeNumber,
}

impl JSCallReducerAssemblerFor1ZeroUntilClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, i: TNodeNumber) -> TNode<Boolean> {
        JSGraphAssembler::number_less_than((*this).this_ as *mut JSGraphAssembler, i, (*this).excluded_limit)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssemblerFor1ZeroUntilClosure_2 {
    pub this_: *mut JSCallReducerAssembler,
}

impl JSCallReducerAssemblerFor1ZeroUntilClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, i: TNodeNumber) -> TNodeNumber {
        JSGraphAssembler::number_add(
            (*this).this_ as *mut JSGraphAssembler,
            i,
            JSGraphAssembler::one_constant((*this).this_ as *mut JSGraphAssembler),
        )
    }
}

impl JSCallReducerAssembler {
    #[inline]
    pub unsafe fn throw_if_not_callable(
        this: *mut Self,
        mut maybe_callable: TNode<Object>,
        mut frame_state: FrameState,
    ) {
        {
            rt::temp!(t, IfBuilder0);
            rt::temp!(t_2, function_6);
            JSGraphAssembler::if_not(
                t.p(),
                this as *mut JSGraphAssembler,
                JSGraphAssembler::object_is_callable(this as *mut JSGraphAssembler, maybe_callable),
            );
            IfBuilder0::expect_true(IfBuilder0::then(t.live(), {
                function_6::construct::<ThrowIfNotCallableClosure>(
                    t_2.p(),
                    ThrowIfNotCallableClosure {
                        this_: this,
                        maybe_callable: &raw mut maybe_callable,
                        frame_state: &raw mut frame_state,
                    },
                );
                t_2.live()
            }));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowIfNotCallableClosure {
    pub this_: *mut JSCallReducerAssembler,
    pub maybe_callable: *mut TNode<Object>,
    pub frame_state: *mut FrameState,
}

impl ThrowIfNotCallableClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        JSGraphAssembler::js_call_runtime1(
            (*this).this_ as *mut JSGraphAssembler,
            FunctionId::ThrowCalledNonCallable,
            *(*this).maybe_callable,
            JSCallReducerAssembler::context_input((*this).this_),
            optional::<FrameState>::from_v_ref(*(*this).frame_state),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        );
        GraphAssembler::unreachable((*this).this_ as *mut GraphAssembler); // The runtime call throws unconditionally.
    }
}

impl JSCallReducerAssembler {
    #[inline]
    pub unsafe fn feedback(this: *const Self) -> *const FeedbackSource {
        let p = call_parameters_of(Node::op(Self::node_ptr(this)));
        CallParameters::feedback(p)
    }

    #[inline]
    pub unsafe fn argument_count(this: *const Self) -> i32 {
        JSCallNodeBaseVtable::<997>::argument_count(&JSCallNodeBaseVtable::<997>::new(Self::node_ptr(this)))
    }

    #[inline]
    pub unsafe fn argument(this: *const Self, index: i32) -> TNode<Object> {
        TNode::<Object>::unchecked_cast(
            JSCallOrConstructNode::argument(&JSCallNodeBaseVtable::<997>::new(Self::node_ptr(this)).base, index)
                .to_node_ptr(),
        )
    }

    #[inline]
    pub unsafe fn argument_or_nan(this: *mut Self, index: i32) -> TNode<Object> {
        TNode::unchecked_cast(
            (if Self::argument_count(this) > index {
                Self::argument(this, index)
            } else {
                TNode::<Object>::from_t_node_number(JSGraphAssembler::nan_constant(this as *mut JSGraphAssembler))
            })
            .to_node_ptr(),
        )
    }

    #[inline]
    pub unsafe fn argument_or_undefined(this: *mut Self, index: i32) -> TNode<Object> {
        TNode::unchecked_cast(
            (if Self::argument_count(this) > index {
                Self::argument(this, index)
            } else {
                TNode::<Object>::from_t_node_undefined(JSGraphAssembler::undefined_constant(
                    this as *mut JSGraphAssembler,
                ))
            })
            .to_node_ptr(),
        )
    }

    #[inline]
    pub unsafe fn argument_or_zero_if_undefined(this: *mut Self, index: i32) -> TNode<Object> {
        TNode::<Object>::unchecked_cast(get_argument_or_zero_if_undefined(
            &JSCallNodeBaseVtable::<997>::new(Self::node_ptr(this)),
            index,
            JSGraphAssembler::jsgraph(this as *const JSGraphAssembler),
        ))
    }

    #[inline]
    pub unsafe fn context_input(this: *const Self) -> TNode<Context> {
        TNode::<Context>::unchecked_cast(NodeProperties::get_context_input((*this).node))
    }

    #[inline]
    pub unsafe fn frame_state_input(this: *const Self) -> FrameState {
        FrameState::new(NodeProperties::get_frame_state_input((*this).node))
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
    unsafe fn destroy(this: *mut JSCallReducerAssembler) { JSCallReducerAssembler::destroy(this) }
}

pub static JS_CALL_REDUCER_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<JSCallReducerAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JSCallReducerAssemblerVtable {
            destroy: JSCallReducerAssembler::destroy,
            delete: |p0| unsafe {
                JSCallReducerAssembler::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            simplified: |p0| unsafe { JSGraphAssembler::simplified(p0 as *mut JSGraphAssembler) },
        },
    },));

impl Call<*mut Node, ()> for JSCallReducerAssemblerClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, n: *mut Node) { JSCallReducerAssemblerClosure::call(this, n) }
}

impl minimize_command::Call<TNodeNumber, TNode<Boolean>, 0, (), 0> for JSCallReducerAssemblerForZeroUntilClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, i: TNodeNumber) -> TNode<Boolean> {
        JSCallReducerAssemblerForZeroUntilClosure::call(this, i)
    }
}

impl minimize_command::Call<TNodeNumber, TNodeNumber, 0, (), 0> for JSCallReducerAssemblerForZeroUntilClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, i: TNodeNumber) -> TNodeNumber {
        JSCallReducerAssemblerForZeroUntilClosure_2::call(this, i)
    }
}

impl minimize_command::Call<TNodeNumber, TNode<Boolean>, 0, (), 0> for ForeverClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, p1: TNodeNumber) -> TNode<Boolean> { ForeverClosure::call(this, p1) }
}

impl minimize_command::Call<TNodeNumber, TNode<Boolean>, 0, (), 0> for JSCallReducerAssemblerFor1ZeroUntilClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, i: TNodeNumber) -> TNode<Boolean> {
        JSCallReducerAssemblerFor1ZeroUntilClosure::call(this, i)
    }
}

impl minimize_command::Call<TNodeNumber, TNodeNumber, 0, (), 0> for JSCallReducerAssemblerFor1ZeroUntilClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, i: TNodeNumber) -> TNodeNumber {
        JSCallReducerAssemblerFor1ZeroUntilClosure_2::call(this, i)
    }
}

impl roundtrip_command::Call for ThrowIfNotCallableClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) { ThrowIfNotCallableClosure::call(this) }
}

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

impl IteratingArrayBuiltinReducerAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSCallReducerAssembler::destroy(this as *mut JSCallReducerAssembler); }

    /// Not all users consult turbo_inline_array_builtins; reduce_array_prototype_push
    /// inlines unconditionally.
    #[inline]
    pub unsafe fn construct(this: *mut Self, reducer: *mut JSCallReducer, node: *mut Node) {
        JSCallReducerAssembler::construct(
            this as *mut JSCallReducerAssembler,
            reducer,
            node,
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<Node>(),
        );
        *(this as *mut *const rt::Table) =
            &raw const ITERATING_ARRAY_BUILTIN_REDUCER_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
    }

    /// Returns {index,value}. Assumes that the map has not changed, but possibly
    /// the length and backing store.
    #[inline]
    pub unsafe fn safe_load_element(
        this: *mut Self,
        kind: ElementsKind,
        o: TNode<JSArray>,
        mut index: TNodeNumber,
    ) -> PairNumber {
        // Make sure that the access is still in bounds, since the callback could
        // have changed the array's size.
        let length = TNodeNumber::from_t_node_smi(Self::load_js_array_length(this, o, kind));
        index = JSCallReducerAssembler::check_bounds(
            this as *mut JSCallReducerAssembler,
            TNode::<Object>::from_t_node_number(index),
            length,
            FlagsBytecodeGraphBuilderFlag::new_3(),
        );
        // Reload the elements pointer before calling the callback, since the
        // previous callback might have resized the array causing the elements
        // buffer to be re-allocated.
        let elements = JSGraphAssembler::load_field::<HeapObject>(
            this as *mut JSGraphAssembler,
            &AccessBuilder::for_js_object_elements(),
            TNode::<HeapObject>::from_t_node_js_array(o),
        );
        let value = JSGraphAssembler::load_element(
            this as *mut JSGraphAssembler,
            &AccessBuilder::for_fixed_array_element_with_kind(kind),
            elements,
            index,
        );
        make_pair::<TNodeNumber, TNode<Object>>(index, value)
    }

    #[inline]
    pub unsafe fn maybe_skip_hole_object(
        this: *mut Self,
        o: TNode<Object>,
        kind: ElementsKind,
        continue_label: *mut GraphAssemblerLabel0,
    ) -> TNode<Object> {
        if !is_holey_elements_kind(kind) {
            return o;
        }
        rt::local!(GraphAssemblerLabel0, if_not_hole = GraphAssembler::make_label(this as *mut GraphAssembler));
        GraphAssembler::branch_with_hint_node(
            this as *mut GraphAssembler,
            Self::hole_check(this, kind, o).to_node_ptr(),
            continue_label,
            if_not_hole,
            BranchHint::False,
        );
        // The contract is that we don't leak "the hole" into "user JavaScript",
        // so we must rename the {element} here to explicitly exclude "the hole"
        // from the type of {element}.
        GraphAssembler::bind::<0, Array0_2<*mut Node>, Array0<MachineRepresentation, 1>>(
            this as *mut GraphAssembler,
            if_not_hole,
        );
        JSCallReducerAssembler::type_guard_non_internal(this as *mut JSCallReducerAssembler, o)
    }

    #[inline]
    pub unsafe fn maybe_skip_hole<Vars0: Copy>(
        this: *mut Self,
        o: TNode<Object>,
        kind: ElementsKind,
        continue_label: *mut GraphAssemblerLabel<1>,
        vars: TNode<Vars0>,
    ) -> TNode<Object> {
        if !is_holey_elements_kind(kind) {
            return o;
        }
        let mut if_not_hole = rt::room!(GraphAssemblerLabel<1>);
        GraphAssembler::make_label_machine_representation(
            &raw mut if_not_hole,
            this as *mut GraphAssembler,
            MACHINE_REPRESENTATION_OF_VALUE_3,
        );
        GraphAssembler::branch_with_hint::<Vars0>(
            this as *mut GraphAssembler,
            Self::hole_check(this, kind, o).to_node_ptr(),
            continue_label,
            &raw mut if_not_hole,
            BranchHint::False,
            vars,
        );
        // The contract is that we don't leak "the hole" into "user JavaScript",
        // so we must rename the {element} here to explicitly exclude "the hole"
        // from the type of {element}.
        GraphAssembler::bind::<1, array<*mut Node, 1>, array<MachineRepresentation, 1>>(
            this as *mut GraphAssembler,
            &raw mut if_not_hole,
        );
        JSCallReducerAssembler::type_guard_non_internal(this as *mut JSCallReducerAssembler, o)
    }

    #[inline]
    pub unsafe fn load_js_array_length(this: *mut Self, array: TNode<JSArray>, kind: ElementsKind) -> TNode<Smi> {
        JSGraphAssembler::load_field::<Smi>(
            this as *mut JSGraphAssembler,
            &AccessBuilder::for_js_array_length_with_elements_kind(kind),
            TNode::<HeapObject>::from_t_node_js_array(array),
        )
    }

    #[inline]
    pub unsafe fn store_js_array_length(
        this: *mut Self,
        array: TNode<JSArray>,
        value: TNodeNumber,
        kind: ElementsKind,
    ) {
        JSGraphAssembler::store_field(
            this as *mut JSGraphAssembler,
            &AccessBuilder::for_js_array_length_with_elements_kind(kind),
            array.to_node_ptr(),
            value.to_node_ptr(),
        );
    }

    #[inline]
    pub unsafe fn store_fixed_array_base_element(
        this: *mut Self,
        o: TNode<FixedArrayBase>,
        index: TNodeNumber,
        v: TNode<Object>,
        kind: ElementsKind,
    ) {
        JSGraphAssembler::store_element(
            this as *mut JSGraphAssembler,
            &AccessBuilder::for_fixed_array_element_with_kind(kind),
            o.to_node_ptr(),
            index.to_node_ptr(),
            v.to_node_ptr(),
        );
    }

    #[inline]
    pub unsafe fn load_elements(this: *mut Self, o: TNode<JSObject>) -> TNode<FixedArrayBase> {
        JSGraphAssembler::load_field::<FixedArrayBase>(
            this as *mut JSGraphAssembler,
            &AccessBuilder::for_js_object_elements(),
            TNode::<HeapObject>::from_t_node_js_object(o),
        )
    }

    #[inline]
    pub unsafe fn load_fixed_array_base_length(this: *mut Self, o: TNode<FixedArrayBase>) -> TNode<Smi> {
        JSGraphAssembler::load_field::<Smi>(
            this as *mut JSGraphAssembler,
            &AccessBuilder::for_fixed_array_length_legacy(),
            TNode::<HeapObject>::from_t_node_fixed_array_base(o),
        )
    }

    #[inline]
    pub unsafe fn hole_check(this: *mut Self, kind: ElementsKind, v: TNode<Object>) -> TNode<Boolean> {
        if is_double_elements_kind(kind) {
            JSGraphAssembler::number_is_float64_hole(
                this as *mut JSGraphAssembler,
                TNodeNumber::unchecked_cast(v.to_node_ptr()),
            )
        } else {
            JSGraphAssembler::is_the_hole(this as *mut JSGraphAssembler, v)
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
        IteratingArrayBuiltinReducerAssembler::destroy(this)
    }
}

pub static ITERATING_ARRAY_BUILTIN_REDUCER_ASSEMBLER_VTABLE: rt::Const<(
    rt::VTable<IteratingArrayBuiltinReducerAssemblerVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IteratingArrayBuiltinReducerAssemblerVtable {
        destroy: IteratingArrayBuiltinReducerAssembler::destroy,
        delete: |p0| unsafe {
            IteratingArrayBuiltinReducerAssembler::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        simplified: |p0| unsafe { JSGraphAssembler::simplified(p0 as *mut JSGraphAssembler) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromiseBuiltinReducerAssembler {
    pub base: JSCallReducerAssembler,
}

impl PromiseBuiltinReducerAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSCallReducerAssembler::destroy(this as *mut JSCallReducerAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, reducer: *mut JSCallReducer, node: *mut Node) {
        JSCallReducerAssembler::construct(
            this as *mut JSCallReducerAssembler,
            reducer,
            node,
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<Node>(),
        );
        *(this as *mut *const rt::Table) =
            &raw const PROMISE_BUILTIN_REDUCER_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn construct_arity(this: *const Self) -> i32 {
        JSConstructNodeBaseVtable::<1004>::argument_count(&JSConstructNodeBaseVtable::<1004>::new(
            JSCallReducerAssembler::node_ptr(this as *const JSCallReducerAssembler),
        ))
    }

    #[inline]
    pub unsafe fn target_input(this: *const Self) -> TNode<Object> {
        JSConstructNodeBaseVtable::<1004>::target(&JSConstructNodeBaseVtable::<1004>::new(
            JSCallReducerAssembler::node_ptr(this as *const JSCallReducerAssembler),
        ))
    }

    #[inline]
    pub unsafe fn new_target_input(this: *const Self) -> TNode<Object> {
        JSConstructNodeBaseVtable::<1004>::new_target(&JSConstructNodeBaseVtable::<1004>::new(
            JSCallReducerAssembler::node_ptr(this as *const JSCallReducerAssembler),
        ))
    }

    #[inline]
    pub unsafe fn create_promise(this: *mut Self, context: TNode<Context>) -> TNode<JSPromise> {
        GraphAssembler::add_node::<JSPromise>(
            this as *mut GraphAssembler,
            TFGraph::new_node_effect_t_node_operator::<Context>(
                GraphAssembler::graph(this as *const GraphAssembler),
                JSOperatorBuilder::create_promise(JSGraphAssembler::javascript(this as *const JSGraphAssembler)),
                context,
                GraphAssembler::effect(this as *const GraphAssembler),
            ),
        )
    }

    #[inline]
    pub unsafe fn create_function_context(
        this: *mut Self,
        native_context: NativeContextRef,
        outer_context: TNode<Context>,
        slot_count: i32,
    ) -> TNode<Context> {
        GraphAssembler::add_node::<Context>(
            this as *mut GraphAssembler,
            TFGraph::new_node_effect_t_node_control::<Context>(
                GraphAssembler::graph(this as *const GraphAssembler),
                JSOperatorBuilder::create_function_context(
                    JSGraphAssembler::javascript(this as *const JSGraphAssembler),
                    ContextRef::scope_info(
                        &raw const native_context.base,
                        JSGraphAssembler::broker(this as *const JSGraphAssembler),
                    ),
                    slot_count.wrapping_sub(ContextField::MIN_CONTEXT_SLOTS as i32),
                    ScopeType::FUNCTION_SCOPE,
                ),
                outer_context,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    #[inline]
    pub unsafe fn store_context_no_cell_slot(
        this: *mut Self,
        context: TNode<Context>,
        slot_index: usize,
        value: TNode<Object>,
    ) {
        JSGraphAssembler::store_field(
            this as *mut JSGraphAssembler,
            &AccessBuilder::for_context_slot(slot_index),
            context.to_node_ptr(),
            value.to_node_ptr(),
        );
    }

    #[inline]
    pub unsafe fn create_closure_from_builtin_shared_function_info(
        this: *mut Self,
        shared: SharedFunctionInfoRef,
        context: TNode<Context>,
    ) -> TNode<JSFunction> {
        let feedback_cell = FactoryBase::<Factory>::many_closures_cell::<Isolate>(Isolate::factory(
            JSGraphAssembler::isolate(this as *const JSGraphAssembler),
        )
            as *mut FactoryBase<Factory>);
        GraphAssembler::add_node::<JSFunction>(
            this as *mut GraphAssembler,
            TFGraph::new_node_t_node_effect::<HeapObject, Context>(
                GraphAssembler::graph(this as *const GraphAssembler),
                JSOperatorBuilder::create_closure(
                    JSGraphAssembler::javascript(this as *const JSGraphAssembler),
                    shared,
                ),
                JSGraphAssembler::heap_constant(
                    this as *mut JSGraphAssembler,
                    Handle::<HeapObject>::from_handle::<FeedbackCell>(feedback_cell),
                ),
                context,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    #[inline]
    pub unsafe fn call_promise_executor(
        this: *mut Self,
        mut executor: TNode<Object>,
        mut resolve: TNode<JSFunction>,
        mut reject: TNode<JSFunction>,
        mut frame_state: FrameState,
    ) {
        let mut n = JSConstructNodeBaseVtable::<1004>::new(JSCallReducerAssembler::node_ptr(
            this as *const JSCallReducerAssembler,
        ));
        let p = JSConstructNodeBaseVtable::<1004>::parameters(&raw const n);
        let mut no_feedback_source = FeedbackSource::new();
        let mut no_feedback = JSGraphAssembler::undefined_constant(this as *mut JSGraphAssembler).to_node_ptr();
        {
            rt::temp!(t, function_2<TNode<Object>>);
            function_2::<TNode<Object>>::construct::<CallPromiseExecutorClosure>(
                t.p(),
                CallPromiseExecutorClosure {
                    this_: this,
                    p,
                    no_feedback_source: &raw mut no_feedback_source,
                    executor: &raw mut executor,
                    resolve: &raw mut resolve,
                    reject: &raw mut reject,
                    no_feedback: &raw mut no_feedback,
                    n: &raw mut n,
                    frame_state: &raw mut frame_state,
                },
            );
            JSGraphAssembler::may_throw(this as *mut JSGraphAssembler, t.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallPromiseExecutorClosure {
    pub this_: *mut PromiseBuiltinReducerAssembler,
    pub p: *const ConstructParameters,
    pub no_feedback_source: *mut FeedbackSource,
    pub executor: *mut TNode<Object>,
    pub resolve: *mut TNode<JSFunction>,
    pub reject: *mut TNode<JSFunction>,
    pub no_feedback: *mut *mut Node,
    pub n: *mut JSConstructNodeBaseVtable<1004>,
    pub frame_state: *mut FrameState,
}

impl CallPromiseExecutorClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> {
        GraphAssembler::add_node::<Object>(
            (*this).this_ as *mut GraphAssembler,
            TFGraph::new_node_undefined_object(
                GraphAssembler::graph((*this).this_ as *const GraphAssembler),
                JSOperatorBuilder::call(
                    JSGraphAssembler::javascript((*this).this_ as *const JSGraphAssembler),
                    JSCallOrConstructNode::arity_for_argc(2) as usize,
                    ConstructParameters::frequency((*this).p),
                    (*this).no_feedback_source,
                    ConvertReceiverMode::NullOrUndefined,
                    SpeculationMode::DisallowSpeculation,
                    CallFeedbackRelation::Unrelated,
                ),
                *(*this).executor,
                JSGraphAssembler::undefined_constant((*this).this_ as *mut JSGraphAssembler),
                *(*this).resolve,
                *(*this).reject,
                *(*this).no_feedback,
                (*(*this).n).base.base.context(),
                *(*this).frame_state,
                GraphAssembler::effect((*this).this_ as *const GraphAssembler),
                GraphAssembler::control((*this).this_ as *const GraphAssembler),
            ),
        )
    }
}

impl PromiseBuiltinReducerAssembler {
    #[inline]
    pub unsafe fn call_promise_reject(
        this: *mut Self,
        mut reject: TNode<JSFunction>,
        mut exception: TNode<Object>,
        mut frame_state: FrameState,
    ) {
        let mut n = JSConstructNodeBaseVtable::<1004>::new(JSCallReducerAssembler::node_ptr(
            this as *const JSCallReducerAssembler,
        ));
        let p = JSConstructNodeBaseVtable::<1004>::parameters(&raw const n);
        let mut no_feedback_source = FeedbackSource::new();
        let mut no_feedback = JSGraphAssembler::undefined_constant(this as *mut JSGraphAssembler).to_node_ptr();
        {
            rt::temp!(t, function_2<TNode<Object>>);
            function_2::<TNode<Object>>::construct::<CallPromiseRejectClosure>(
                t.p(),
                CallPromiseRejectClosure {
                    this_: this,
                    p,
                    no_feedback_source: &raw mut no_feedback_source,
                    reject: &raw mut reject,
                    exception: &raw mut exception,
                    no_feedback: &raw mut no_feedback,
                    n: &raw mut n,
                    frame_state: &raw mut frame_state,
                },
            );
            JSGraphAssembler::may_throw(this as *mut JSGraphAssembler, t.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallPromiseRejectClosure {
    pub this_: *mut PromiseBuiltinReducerAssembler,
    pub p: *const ConstructParameters,
    pub no_feedback_source: *mut FeedbackSource,
    pub reject: *mut TNode<JSFunction>,
    pub exception: *mut TNode<Object>,
    pub no_feedback: *mut *mut Node,
    pub n: *mut JSConstructNodeBaseVtable<1004>,
    pub frame_state: *mut FrameState,
}

impl CallPromiseRejectClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> {
        GraphAssembler::add_node::<Object>(
            (*this).this_ as *mut GraphAssembler,
            TFGraph::new_node_undefined_js_function(
                GraphAssembler::graph((*this).this_ as *const GraphAssembler),
                JSOperatorBuilder::call(
                    JSGraphAssembler::javascript((*this).this_ as *const JSGraphAssembler),
                    JSCallOrConstructNode::arity_for_argc(1) as usize,
                    ConstructParameters::frequency((*this).p),
                    (*this).no_feedback_source,
                    ConvertReceiverMode::NullOrUndefined,
                    SpeculationMode::DisallowSpeculation,
                    CallFeedbackRelation::Unrelated,
                ),
                *(*this).reject,
                JSGraphAssembler::undefined_constant((*this).this_ as *mut JSGraphAssembler),
                *(*this).exception,
                *(*this).no_feedback,
                (*(*this).n).base.base.context(),
                *(*this).frame_state,
                GraphAssembler::effect((*this).this_ as *const GraphAssembler),
                GraphAssembler::control((*this).this_ as *const GraphAssembler),
            ),
        )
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
    unsafe fn destroy(this: *mut PromiseBuiltinReducerAssembler) { PromiseBuiltinReducerAssembler::destroy(this) }
}

pub static PROMISE_BUILTIN_REDUCER_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<PromiseBuiltinReducerAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PromiseBuiltinReducerAssemblerVtable {
            destroy: PromiseBuiltinReducerAssembler::destroy,
            delete: |p0| unsafe {
                PromiseBuiltinReducerAssembler::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            simplified: |p0| unsafe { JSGraphAssembler::simplified(p0 as *mut JSGraphAssembler) },
        },
    },));

impl selftest_selection::Call<TNode<Object>, 0> for CallPromiseExecutorClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Object> { CallPromiseExecutorClosure::call(this) }
}

impl selftest_selection::Call<TNode<Object>, 0> for CallPromiseRejectClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Object> { CallPromiseRejectClosure::call(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiCallReducerAssembler {
    pub base: JSCallReducerAssembler,
    pub c_function: FastApiCallFunction,
    pub function_template_info: FunctionTemplateInfoRef,
    pub receiver: *mut Node,
    pub shared: SharedFunctionInfoRef,
    pub target: *mut Node,
    pub arity: i32,
}

impl FastApiCallReducerAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSCallReducerAssembler::destroy(this as *mut JSCallReducerAssembler); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        reducer: *mut JSCallReducer,
        node: *mut Node,
        function_template_info: FunctionTemplateInfoRef,
        c_function: FastApiCallFunction,
        receiver: *mut Node,
        shared: SharedFunctionInfoRef,
        target: *mut Node,
        arity: i32,
        effect: *mut Node,
    ) {
        JSCallReducerAssembler::construct(
            this as *mut JSCallReducerAssembler,
            reducer,
            node,
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<Node>(),
        );
        *(this as *mut *const rt::Table) =
            &raw const FAST_API_CALL_REDUCER_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
        (*this).c_function = c_function;
        (*this).function_template_info = function_template_info;
        (*this).receiver = receiver;
        (*this).shared = shared;
        (*this).target = target;
        (*this).arity = arity;
        GraphAssembler::initialize_effect_control(
            this as *mut GraphAssembler,
            effect,
            NodeProperties::get_control_input(node, 0),
        );
    }

    #[inline]
    pub unsafe fn reduce_fast_api_call(this: *mut Self) -> TNode<Object> {
        let n =
            JSCallNodeBaseVtable::<997>::new(JSCallReducerAssembler::node_ptr(this as *const JSCallReducerAssembler));
        // C arguments include the receiver at index 0. Thus C index 1 corresponds
        // to the JS argument 0, etc.
        // All functions in c_candidate_functions have the same number of
        // arguments, so extract c_argument_count from the first function.
        let c_argument_count = (*(*this).c_function.signature).argument_count() as i32;
        let _cmp = cmp_ge_impl_i32(c_argument_count, Self::RECEIVER);
        rt::check!(_cmp, v8_fatal, c"c_argument_count >= kReceiver");
        // Arguments for CallApiCallbackOptimizedXXX builtin including
        // context, see CallApiCallbackOptimizedDescriptor.
        // JS arguments.
        let slow_arg_count = (Self::SLOW_BUILTIN_PARAMS + Self::RECEIVER).wrapping_add((*this).arity);
        let value_input_count = FastApiCallNode::arity_for_argc(c_argument_count, slow_arg_count);
        rt::object!(
            SmallVector<*mut Node, 16>,
            inputs = <SmallVector<*mut Node, 16>>::construct_with_size::<{ INLINE_SIZE_16 }>(
                value_input_count.wrapping_add(Self::EFFECT_AND_CONTROL) as usize,
                rt::zeroed!(allocator<*mut Node>)
            )
        );
        let mut cursor: i32 = 0;
        let v = cursor;
        cursor = v.wrapping_add(1);
        *<SmallVector<*mut Node, 16>>::index(inputs, v as usize) = (*this).receiver;
        // TODO(turbofan): Consider refactoring CFunctionInfo to distinguish
        // between receiver and arguments, simplifying this (and related) spots.
        let js_args_count = c_argument_count.wrapping_sub(Self::RECEIVER);
        for i in 0..js_args_count {
            if i < JSCallNodeBaseVtable::<997>::argument_count(&raw const n) {
                let v_2 = cursor;
                cursor = v_2.wrapping_add(1);
                *<SmallVector<*mut Node, 16>>::index(inputs, v_2 as usize) =
                    JSCallOrConstructNode::argument(&raw const n.base, i).to_node_ptr();
            } else {
                *<SmallVector<*mut Node, 16>>::index(inputs, {
                    let v_2 = cursor;
                    cursor = v_2.wrapping_add(1);
                    v_2
                } as usize) = JSGraphAssembler::undefined_constant(this as *mut JSGraphAssembler).to_node_ptr();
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
        let no_profiling = CompilationDependencies::depend_on_no_profiling_protector(JSHeapBroker::dependencies(
            JSGraphAssembler::broker(this as *const JSGraphAssembler),
        ));
        let call_api_callback = Builtins::CallableFor(
            JSGraphAssembler::isolate(this as *const JSGraphAssembler),
            if no_profiling { builtin::CallApiCallbackOptimizedNoProfiling } else { builtin::CallApiCallbackOptimized },
        );
        let cid = call_api_callback.descriptor();
        let call_descriptor = Linkage::get_stub_call_descriptor(
            TFGraph::zone(GraphAssembler::graph(this as *const GraphAssembler)),
            &raw const cid,
            (*this).arity.wrapping_add(Self::RECEIVER),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NeedsFrameState),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            StubCallMode::CallCodeObject,
        );
        rt::local!(
            ZoneVector<CFunctionInfoWithDetails>,
            overloads = FunctionTemplateInfoRef::c_functions_with_signatures(
                &raw const (*this).function_template_info,
                JSGraphAssembler::broker(this as *const JSGraphAssembler)
            )
        );
        let overloads_count = ZoneVector::<CFunctionInfoWithDetails>::size(overloads);
        let mut c_functions = ZoneVector::<usize>::with_size_usize(
            overloads_count,
            TFGraph::zone(GraphAssembler::graph(this as *const GraphAssembler)),
        );
        let mut c_signatures = ZoneVector::<*const CFunctionInfo>::with_size_c_function_info(
            overloads_count,
            TFGraph::zone(GraphAssembler::graph(this as *const GraphAssembler)),
        );
        for i in 0..overloads_count {
            *ZoneVector::<usize>::index(&raw mut c_functions, i) =
                (*ZoneVector::<CFunctionInfoWithDetails>::index_const(overloads, i)).address;
            *ZoneVector::<*const CFunctionInfo>::index(&raw mut c_signatures, i) =
                (*ZoneVector::<CFunctionInfoWithDetails>::index_const(overloads, i)).signature;
        }
        let mut api_function = ApiFunction::new(FunctionTemplateInfoRef::callback(
            &raw const (*this).function_template_info,
            JSGraphAssembler::broker(this as *const JSGraphAssembler),
        ));
        let function_reference = ExternalReference::create_isolate(
            JSGraphAssembler::isolate(this as *const JSGraphAssembler),
            &raw mut api_function,
            ExternalReferenceType::DIRECT_API_CALL,
            ZoneVector::<usize>::data(&raw mut c_functions),
            ZoneVector::<*const CFunctionInfo>::data(&raw mut c_signatures),
            overloads_count as u32,
        );
        // LINT.IfChange
        // TODO(crbug.com/418936518): Support deopt for functions with return value.
        let error_message = JSGraph::smi_constant(
            JSGraphAssembler::jsgraph(this as *const JSGraphAssembler),
            AbortReason::UnsupportedDeopt as i32,
        );
        let continuation_frame_state: *mut Node =
            if (*CFunctionInfo::return_info((*this).c_function.signature)).get_type() == c_type_info_type::VOID {
                create_inlined_api_function_frame_state(
                    JSGraphAssembler::jsgraph(this as *const JSGraphAssembler),
                    (*this).shared,
                    (*this).target,
                    JSCallReducerAssembler::context_input(this as *const JSCallReducerAssembler).to_node_ptr(),
                    (*this).receiver,
                    JSCallReducerAssembler::frame_state_input(this as *const JSCallReducerAssembler)
                        .base
                        .base
                        .to_node_ptr(),
                )
            } else {
                create_stub_builtin_continuation_frame_state(
                    JSGraphAssembler::jsgraph(this as *const JSGraphAssembler),
                    builtin::Abort,
                    JSCallReducerAssembler::context_input(this as *const JSCallReducerAssembler).to_node_ptr(),
                    &raw const error_message,
                    1,
                    JSCallReducerAssembler::frame_state_input(this as *const JSCallReducerAssembler)
                        .base
                        .base
                        .to_node_ptr(),
                    ContinuationFrameStateMode::LAZY,
                    std::ptr::null::<CanonicalSig>(),
                )
                .base
                .base
                .to_node_ptr()
            };
        // The `DeoptimizationEntry_LazyAfterFastCall` builtin currently sets the
        // return value unconditionally to `undefined`. If a continuation builtin is
        // set up here, then the entry builtin should not overwrite the return
        // value.
        // LINT.ThenChange(/src/builtins/x64/builtins-x64.cc:DeoptAfterFastCallSetReturnValue)

        // Callback data value for fast Api calls. Unlike slow Api calls, the fast
        // variant passes callback data directly.
        *<SmallVector<*mut Node, 16>>::index(inputs, {
            let v_2 = cursor;
            cursor = v_2.wrapping_add(1);
            v_2
        } as usize) = JSGraphAssembler::constant(
            this as *mut JSGraphAssembler,
            FunctionTemplateInfoRef::callback_data(
                &raw const (*this).function_template_info,
                JSGraphAssembler::broker(this as *const JSGraphAssembler),
            )
            .value_object_ref(),
        )
        .to_node_ptr();
        *<SmallVector<*mut Node, 16>>::index(inputs, {
            let v_2 = cursor;
            cursor = v_2.wrapping_add(1);
            v_2
        } as usize) = JSGraphAssembler::heap_constant(
            this as *mut JSGraphAssembler,
            Handle::<HeapObject>::from_handle::<Code>(call_api_callback.code()),
        )
        .to_node_ptr();
        *<SmallVector<*mut Node, 16>>::index(inputs, {
            let v_2 = cursor;
            cursor = v_2.wrapping_add(1);
            v_2
        } as usize) = GraphAssembler::external_constant(this as *mut GraphAssembler, function_reference);
        *<SmallVector<*mut Node, 16>>::index(inputs, {
            let v_2 = cursor;
            cursor = v_2.wrapping_add(1);
            v_2
        } as usize) =
            JSGraphAssembler::number_constant(this as *mut JSGraphAssembler, (*this).arity as f64).to_node_ptr();
        *<SmallVector<*mut Node, 16>>::index(inputs, {
            let v_2 = cursor;
            cursor = v_2.wrapping_add(1);
            v_2
        } as usize) = JSGraphAssembler::heap_constant(
            this as *mut JSGraphAssembler,
            Handle::<HeapObject>::from_handle::<FunctionTemplateInfo>(FunctionTemplateInfoRef::object(
                &raw const (*this).function_template_info,
            )),
        )
        .to_node_ptr();
        let v_2 = cursor;
        cursor = v_2.wrapping_add(1);
        *<SmallVector<*mut Node, 16>>::index(inputs, v_2 as usize) = (*this).receiver;
        for i in 0..(*this).arity {
            let v_3 = cursor;
            cursor = v_3.wrapping_add(1);
            *<SmallVector<*mut Node, 16>>::index(inputs, v_3 as usize) =
                JSCallReducerAssembler::argument(this as *const JSCallReducerAssembler, i).to_node_ptr();
        }
        *<SmallVector<*mut Node, 16>>::index(inputs, {
            let v_3 = cursor;
            cursor = v_3.wrapping_add(1);
            v_3
        } as usize) = JSCallReducerAssembler::context_input(this as *const JSCallReducerAssembler).to_node_ptr();
        let v_3 = cursor;
        cursor = v_3.wrapping_add(1);
        *<SmallVector<*mut Node, 16>>::index(inputs, v_3 as usize) = continuation_frame_state;
        let v_4 = cursor;
        cursor = v_4.wrapping_add(1);
        *<SmallVector<*mut Node, 16>>::index(inputs, v_4 as usize) =
            GraphAssembler::effect(this as *const GraphAssembler).base.to_node_ptr();
        let v_5 = cursor;
        cursor = v_5.wrapping_add(1);
        *<SmallVector<*mut Node, 16>>::index(inputs, v_5 as usize) =
            GraphAssembler::control(this as *const GraphAssembler).base.to_node_ptr();
        Self::fast_api_call(
            this,
            call_descriptor,
            <SmallVector<*mut Node, 16>>::begin(inputs),
            <SmallVector<*mut Node, 16>>::size(inputs),
        )
    }

    pub const EFFECT_AND_CONTROL: i32 = 2;

    /// Api function address, argc, FunctionTemplateInfo, context.
    /// See CallApiCallbackOptimizedDescriptor.
    pub const SLOW_BUILTIN_PARAMS: i32 = 4;

    pub const RECEIVER: i32 = 1;

    #[inline]
    pub unsafe fn fast_api_call(
        this: *mut Self,
        descriptor: *mut CallDescriptor,
        inputs: *mut *mut Node,
        inputs_size: usize,
    ) -> TNode<Object> {
        GraphAssembler::add_node::<Object>(
            this as *mut GraphAssembler,
            TFGraph::new_node_with_input_count(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::fast_api_call(
                    JSGraphAssembler::simplified(this as *mut JSGraphAssembler),
                    (*this).c_function,
                    JSCallReducerAssembler::feedback(this as *const JSCallReducerAssembler),
                    descriptor,
                ),
                inputs_size as i32,
                inputs,
                false,
            ),
        )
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
    unsafe fn destroy(this: *mut FastApiCallReducerAssembler) { FastApiCallReducerAssembler::destroy(this) }
}

pub static FAST_API_CALL_REDUCER_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<FastApiCallReducerAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FastApiCallReducerAssemblerVtable {
            destroy: FastApiCallReducerAssembler::destroy,
            delete: |p0| unsafe {
                FastApiCallReducerAssembler::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            simplified: |p0| unsafe { JSGraphAssembler::simplified(p0 as *mut JSGraphAssembler) },
        },
    },));

impl JSCallReducerAssembler {
    /// Simplified operators.
    pub unsafe fn speculative_to_number(
        this: *mut Self,
        value: TNode<Object>,
        hint: NumberOperationHint,
    ) -> TNodeNumber {
        GraphAssembler::add_node::<Union<Smi, HeapNumber>>(
            this as *mut GraphAssembler,
            TFGraph::new_node_effect_t_node_control::<Object>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::speculative_to_number(
                    JSGraphAssembler::simplified(this as *mut JSGraphAssembler),
                    hint,
                    Self::feedback(this),
                ),
                value,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn check_smi(this: *mut Self, value: TNode<Object>) -> TNode<Smi> {
        GraphAssembler::add_node::<Smi>(
            this as *mut GraphAssembler,
            TFGraph::new_node_effect_t_node_control::<Object>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::check_smi(
                    JSGraphAssembler::simplified(this as *mut JSGraphAssembler),
                    Self::feedback(this),
                ),
                value,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn check_number(this: *mut Self, value: TNode<Object>) -> TNodeNumber {
        GraphAssembler::add_node::<Union<Smi, HeapNumber>>(
            this as *mut GraphAssembler,
            TFGraph::new_node_effect_t_node_control::<Object>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::check_number(
                    JSGraphAssembler::simplified(this as *mut JSGraphAssembler),
                    Self::feedback(this),
                ),
                value,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn check_string(this: *mut Self, value: TNode<Object>) -> TNode<String> {
        GraphAssembler::add_node::<String>(
            this as *mut GraphAssembler,
            TFGraph::new_node_effect_t_node_control::<Object>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::check_string(
                    JSGraphAssembler::simplified(this as *mut JSGraphAssembler),
                    Self::feedback(this),
                ),
                value,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn check_bounds(
        this: *mut Self,
        value: TNode<Object>,
        limit: TNodeNumber,
        flags: FlagsBytecodeGraphBuilderFlag,
    ) -> TNodeNumber {
        GraphAssembler::add_node::<Union<Smi, HeapNumber>>(
            this as *mut GraphAssembler,
            TFGraph::new_node_t_node_effect::<Object, Union<Smi, HeapNumber>>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::check_bounds(
                    JSGraphAssembler::simplified(this as *mut JSGraphAssembler),
                    Self::feedback(this),
                    flags,
                ),
                value,
                limit,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    /// Common operators.
    pub unsafe fn type_guard_unsigned_small(this: *mut Self, value: TNode<Object>) -> TNode<Smi> {
        TNode::unchecked_cast(
            GraphAssembler::type_guard::<Object>(this as *mut GraphAssembler, Type::unsigned_small(), value)
                .to_node_ptr(),
        )
    }

    pub unsafe fn type_guard_non_internal(this: *mut Self, value: TNode<Object>) -> TNode<Object> {
        TNode::unchecked_cast(
            GraphAssembler::type_guard::<Object>(this as *mut GraphAssembler, Type::non_internal(), value)
                .to_node_ptr(),
        )
    }

    pub unsafe fn type_guard_fixed_array_length(this: *mut Self, value: TNode<Object>) -> TNodeNumber {
        TNodeNumber::unchecked_cast(
            GraphAssembler::type_guard::<Object>(
                this as *mut GraphAssembler,
                (*TypeCache::get()).fixed_array_length_type,
                value,
            )
            .to_node_ptr(),
        )
    }

    pub unsafe fn call4(
        this: *mut Self,
        callable: *const Callable,
        context: TNode<Context>,
        arg0: TNode<Object>,
        arg1: TNode<Object>,
        arg2: TNode<Object>,
        arg3: TNode<Object>,
    ) -> TNode<Object> {
        // TODO(jgruber): Make this more generic. Currently it's fitted to its single
        // callsite.
        let desc = Linkage::get_stub_call_descriptor(
            TFGraph::zone(GraphAssembler::graph(this as *const GraphAssembler)),
            &(*callable).descriptor(),
            (*callable).descriptor().get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Eliminatable),
            StubCallMode::CallCodeObject,
        );
        TNode::unchecked_cast(
            GraphAssembler::call_object(
                this as *mut GraphAssembler,
                desc,
                JSGraphAssembler::heap_constant(
                    this as *mut JSGraphAssembler,
                    Handle::<HeapObject>::from_handle::<Code>((*callable).code()),
                )
                .to_node_ptr(),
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
        this: *mut Self,
        mut function: TNode<Object>,
        mut this_arg: TNode<Object>,
        mut arg0: TNode<Object>,
        mut arg1: TNode<Object>,
        mut frame_state: FrameState,
    ) -> TNode<Object> {
        let mut n = JSCallNodeBaseVtable::<997>::new(Self::node_ptr(this));
        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
        {
            rt::temp!(t, function_2<TNode<Object>>);
            function_2::<TNode<Object>>::construct::<JSCall2Closure>(
                t.p(),
                JSCall2Closure {
                    this_: this,
                    p,
                    function: &raw mut function,
                    this_arg: &raw mut this_arg,
                    arg0: &raw mut arg0,
                    arg1: &raw mut arg1,
                    n: &raw mut n,
                    frame_state: &raw mut frame_state,
                },
            );
            JSGraphAssembler::may_throw(this as *mut JSGraphAssembler, t.live())
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCall2Closure {
    pub this_: *mut JSCallReducerAssembler,
    pub p: *const CallParameters,
    pub function: *mut TNode<Object>,
    pub this_arg: *mut TNode<Object>,
    pub arg0: *mut TNode<Object>,
    pub arg1: *mut TNode<Object>,
    pub n: *mut JSCallNodeBaseVtable<997>,
    pub frame_state: *mut FrameState,
}

impl JSCall2Closure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> {
        GraphAssembler::add_node::<Object>(
            (*this).this_ as *mut GraphAssembler,
            TFGraph::new_node_object_object(
                GraphAssembler::graph((*this).this_ as *const GraphAssembler),
                JSOperatorBuilder::call(
                    JSGraphAssembler::javascript((*this).this_ as *const JSGraphAssembler),
                    JSCallOrConstructNode::arity_for_argc(2) as usize,
                    CallParameters::frequency((*this).p),
                    CallParameters::feedback((*this).p),
                    ConvertReceiverMode::Any,
                    CallParameters::speculation_mode((*this).p),
                    CallFeedbackRelation::Unrelated,
                ),
                *(*this).function,
                *(*this).this_arg,
                *(*this).arg0,
                *(*this).arg1,
                JSCallOrConstructNode::feedback_vector((*this).n as *const JSCallOrConstructNode),
                JSCallReducerAssembler::context_input((*this).this_),
                *(*this).frame_state,
                GraphAssembler::effect((*this).this_ as *const GraphAssembler),
                GraphAssembler::control((*this).this_ as *const GraphAssembler),
            ),
        )
    }
}

impl selftest_selection::Call<TNode<Object>, 0> for JSCall2Closure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Object> { JSCall2Closure::call(this) }
}

impl JSCallReducerAssembler {
    pub unsafe fn js_call3(
        this: *mut Self,
        mut function: TNode<Object>,
        mut this_arg: TNode<Object>,
        mut arg0: TNode<Object>,
        mut arg1: TNode<Object>,
        mut arg2: TNode<Object>,
        mut frame_state: FrameState,
    ) -> TNode<Object> {
        let mut n = JSCallNodeBaseVtable::<997>::new(Self::node_ptr(this));
        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
        {
            rt::temp!(t, function_2<TNode<Object>>);
            function_2::<TNode<Object>>::construct::<JSCall3Closure>(
                t.p(),
                JSCall3Closure {
                    this_: this,
                    p,
                    function: &raw mut function,
                    this_arg: &raw mut this_arg,
                    arg0: &raw mut arg0,
                    arg1: &raw mut arg1,
                    arg2: &raw mut arg2,
                    n: &raw mut n,
                    frame_state: &raw mut frame_state,
                },
            );
            JSGraphAssembler::may_throw(this as *mut JSGraphAssembler, t.live())
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCall3Closure {
    pub this_: *mut JSCallReducerAssembler,
    pub p: *const CallParameters,
    pub function: *mut TNode<Object>,
    pub this_arg: *mut TNode<Object>,
    pub arg0: *mut TNode<Object>,
    pub arg1: *mut TNode<Object>,
    pub arg2: *mut TNode<Object>,
    pub n: *mut JSCallNodeBaseVtable<997>,
    pub frame_state: *mut FrameState,
}

impl JSCall3Closure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> {
        GraphAssembler::add_node::<Object>(
            (*this).this_ as *mut GraphAssembler,
            TFGraph::new_node_object_operator(
                GraphAssembler::graph((*this).this_ as *const GraphAssembler),
                JSOperatorBuilder::call(
                    JSGraphAssembler::javascript((*this).this_ as *const JSGraphAssembler),
                    JSCallOrConstructNode::arity_for_argc(3) as usize,
                    CallParameters::frequency((*this).p),
                    CallParameters::feedback((*this).p),
                    ConvertReceiverMode::Any,
                    CallParameters::speculation_mode((*this).p),
                    CallFeedbackRelation::Unrelated,
                ),
                *(*this).function,
                *(*this).this_arg,
                *(*this).arg0,
                *(*this).arg1,
                *(*this).arg2,
                JSCallOrConstructNode::feedback_vector((*this).n as *const JSCallOrConstructNode),
                JSCallReducerAssembler::context_input((*this).this_),
                *(*this).frame_state,
                GraphAssembler::effect((*this).this_ as *const GraphAssembler),
                GraphAssembler::control((*this).this_ as *const GraphAssembler),
            ),
        )
    }
}

impl selftest_selection::Call<TNode<Object>, 0> for JSCall3Closure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Object> { JSCall3Closure::call(this) }
}

impl JSCallReducerAssembler {
    pub unsafe fn js_call4(
        this: *mut Self,
        mut function: TNode<Object>,
        mut this_arg: TNode<Object>,
        mut arg0: TNode<Object>,
        mut arg1: TNode<Object>,
        mut arg2: TNode<Object>,
        mut arg3: TNode<Object>,
        mut frame_state: FrameState,
    ) -> TNode<Object> {
        let mut n = JSCallNodeBaseVtable::<997>::new(Self::node_ptr(this));
        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
        {
            rt::temp!(t, function_2<TNode<Object>>);
            function_2::<TNode<Object>>::construct::<JSCall4Closure>(
                t.p(),
                JSCall4Closure {
                    this_: this,
                    p,
                    function: &raw mut function,
                    this_arg: &raw mut this_arg,
                    arg0: &raw mut arg0,
                    arg1: &raw mut arg1,
                    arg2: &raw mut arg2,
                    arg3: &raw mut arg3,
                    n: &raw mut n,
                    frame_state: &raw mut frame_state,
                },
            );
            JSGraphAssembler::may_throw(this as *mut JSGraphAssembler, t.live())
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCall4Closure {
    pub this_: *mut JSCallReducerAssembler,
    pub p: *const CallParameters,
    pub function: *mut TNode<Object>,
    pub this_arg: *mut TNode<Object>,
    pub arg0: *mut TNode<Object>,
    pub arg1: *mut TNode<Object>,
    pub arg2: *mut TNode<Object>,
    pub arg3: *mut TNode<Object>,
    pub n: *mut JSCallNodeBaseVtable<997>,
    pub frame_state: *mut FrameState,
}

impl JSCall4Closure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> {
        GraphAssembler::add_node::<Object>(
            (*this).this_ as *mut GraphAssembler,
            TFGraph::new_node_object_control(
                GraphAssembler::graph((*this).this_ as *const GraphAssembler),
                JSOperatorBuilder::call(
                    JSGraphAssembler::javascript((*this).this_ as *const JSGraphAssembler),
                    JSCallOrConstructNode::arity_for_argc(4) as usize,
                    CallParameters::frequency((*this).p),
                    CallParameters::feedback((*this).p),
                    ConvertReceiverMode::Any,
                    CallParameters::speculation_mode((*this).p),
                    CallFeedbackRelation::Unrelated,
                ),
                *(*this).function,
                *(*this).this_arg,
                *(*this).arg0,
                *(*this).arg1,
                *(*this).arg2,
                *(*this).arg3,
                JSCallOrConstructNode::feedback_vector((*this).n as *const JSCallOrConstructNode),
                JSCallReducerAssembler::context_input((*this).this_),
                *(*this).frame_state,
                GraphAssembler::effect((*this).this_ as *const GraphAssembler),
                GraphAssembler::control((*this).this_ as *const GraphAssembler),
            ),
        )
    }
}

impl selftest_selection::Call<TNode<Object>, 0> for JSCall4Closure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Object> { JSCall4Closure::call(this) }
}

impl JSCallReducerAssembler {
    /// Emplace a copy of the call node into the graph at current effect/control.
    pub unsafe fn copy_node(this: *mut Self) -> TNode<Object> {
        rt::temp!(t, function_2<TNode<Object>>);
        function_2::<TNode<Object>>::construct::<CopyNodeClosure>(t.p(), CopyNodeClosure { this_: this });
        JSGraphAssembler::may_throw(this as *mut JSGraphAssembler, t.live())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyNodeClosure {
    pub this_: *mut JSCallReducerAssembler,
}

impl CopyNodeClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> {
        let copy = TFGraph::clone_node(
            GraphAssembler::graph((*this).this_ as *const GraphAssembler),
            JSCallReducerAssembler::node_ptr((*this).this_),
        );
        NodeProperties::replace_effect_input(
            copy,
            GraphAssembler::effect((*this).this_ as *const GraphAssembler).base.to_node_ptr(),
            0,
        );
        NodeProperties::replace_control_input(
            copy,
            GraphAssembler::control((*this).this_ as *const GraphAssembler).base.to_node_ptr(),
            0,
        );
        GraphAssembler::add_node::<Object>((*this).this_ as *mut GraphAssembler, copy)
    }
}

impl selftest_selection::Call<TNode<Object>, 0> for CopyNodeClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Object> { CopyNodeClosure::call(this) }
}

impl JSCallReducerAssembler {
    /// Used in special cases in which we are certain create_array does not throw.
    pub unsafe fn create_array_no_throw(
        this: *mut Self,
        ctor: TNode<Object>,
        size: TNodeNumber,
        frame_state: FrameState,
    ) -> TNode<JSArray> {
        GraphAssembler::add_node::<JSArray>(
            this as *mut GraphAssembler,
            TFGraph::new_node_object_number(
                GraphAssembler::graph(this as *const GraphAssembler),
                JSOperatorBuilder::create_array(
                    JSGraphAssembler::javascript(this as *const JSGraphAssembler),
                    1,
                    OptionalRef::<AllocationSiteRef>::from_nullopt_t(NULLOPT),
                    Self::feedback(this),
                ),
                ctor,
                ctor,
                size,
                Self::context_input(this),
                frame_state,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn allocate_empty_js_array(
        this: *mut Self,
        kind: ElementsKind,
        native_context: NativeContextRef,
    ) -> TNode<JSArray> {
        // TODO(jgruber): Port AllocationBuilder to JSGraphAssembler.
        let map = NativeContextRef::get_initial_js_array_map(
            &raw const native_context,
            JSGraphAssembler::broker(this as *const JSGraphAssembler),
            kind,
        );
        let mut ab = AllocationBuilder::new(
            JSGraphAssembler::jsgraph(this as *const JSGraphAssembler),
            JSGraphAssembler::broker(this as *const JSGraphAssembler),
            GraphAssembler::effect(this as *const GraphAssembler).base.to_node_ptr(),
            GraphAssembler::control(this as *const GraphAssembler).base.to_node_ptr(),
        );
        AllocationBuilder::allocate(
            &raw mut ab,
            MapRef::instance_size(&raw const map),
            AllocationType::Young,
            Type::array(),
        );
        AllocationBuilder::store_object_ref(
            &raw mut ab,
            &AccessBuilder::for_map(
                WriteBarrierKind::MapWriteBarrier,
                StrongAlias::<SharedFlagTag, bool>::from_move(false),
            ),
            map.base.base,
        );
        let empty_fixed_array =
            JSGraph::empty_fixed_array_constant(JSGraphAssembler::jsgraph(this as *const JSGraphAssembler))
                .to_node_ptr();
        AllocationBuilder::store(
            &raw mut ab,
            &AccessBuilder::for_js_object_properties_or_hash_known_pointer(),
            empty_fixed_array,
        );
        AllocationBuilder::store(&raw mut ab, &AccessBuilder::for_js_object_elements(), empty_fixed_array);
        AllocationBuilder::store(
            &raw mut ab,
            &AccessBuilder::for_js_array_length_with_elements_kind(kind),
            JSGraph::zero_constant(JSGraphAssembler::jsgraph(this as *const JSGraphAssembler)).to_node_ptr(),
        );
        let mut i: i32 = 0;
        while i < MapRef::get_in_object_properties(&raw const map) {
            AllocationBuilder::store(
                &raw mut ab,
                &AccessBuilder::for_js_object_in_object_property(map, i, MachineType::AnyTagged()),
                JSGraph::undefined_constant(JSGraphAssembler::jsgraph(this as *const JSGraphAssembler)).to_node_ptr(),
            );
            i += 1;
        }
        let result = AllocationBuilder::finish(&raw mut ab);
        GraphAssembler::initialize_effect_control(
            this as *mut GraphAssembler,
            result,
            GraphAssembler::control(this as *const GraphAssembler).base.to_node_ptr(),
        );
        TNode::unchecked_cast(result)
    }

    pub unsafe fn load_map_elements_kind(this: *mut Self, map: TNode<Map>) -> TNodeNumber {
        let bit_field2 = JSGraphAssembler::load_field::<Union<Smi, HeapNumber>>(
            this as *mut JSGraphAssembler,
            &AccessBuilder::for_map_bit_field2(),
            TNode::<HeapObject>::from_t_node_map(map),
        );
        JSGraphAssembler::number_shift_right_logical(
            this as *mut JSGraphAssembler,
            JSGraphAssembler::number_bitwise_and(
                this as *mut JSGraphAssembler,
                bit_field2,
                JSGraphAssembler::number_constant(
                    this as *mut JSGraphAssembler,
                    BitFieldElementsKind2::MASK_ELEMENTS_KIND as f64,
                ),
            ),
            JSGraphAssembler::number_constant(this as *mut JSGraphAssembler, BIT_FIELD_SHIFT_2 as f64),
        )
    }

    pub unsafe fn reduce_math_unary(this: *mut Self, op: *const Operator) -> TNode<Object> {
        let input = Self::argument(this, 0);
        let input_as_number = Self::speculative_to_number(this, input, NumberOperationHint::NumberOrOddball);
        TNode::unchecked_cast(TFGraph::new_node_operator_t_node::<Union<Smi, HeapNumber>>(
            GraphAssembler::graph(this as *const GraphAssembler),
            op,
            input_as_number,
        ))
    }

    pub unsafe fn reduce_math_binary(this: *mut Self, op: *const Operator) -> TNode<Object> {
        let left = Self::argument(this, 0);
        let right = Self::argument_or_nan(this, 1);
        let left_number = Self::speculative_to_number(this, left, NumberOperationHint::NumberOrOddball);
        let right_number = Self::speculative_to_number(this, right, NumberOperationHint::NumberOrOddball);
        TNode::unchecked_cast(TFGraph::new_node_t_node_operator::<Union<Smi, HeapNumber>>(
            GraphAssembler::graph(this as *const GraphAssembler),
            op,
            left_number,
            right_number,
        ))
    }

    pub unsafe fn reduce_string_prototype_substring(this: *mut Self) -> TNode<String> {
        let receiver = Self::receiver_input(this);
        let start = Self::argument(this, 0);
        let mut end = Self::argument_or_undefined(this, 1);
        let receiver_string = Self::check_string(this, receiver);
        let start_smi = TNodeNumber::from_t_node_smi(Self::check_smi(this, start));
        let mut length = JSGraphAssembler::string_length(this as *mut JSGraphAssembler, receiver_string);
        let end_smi: TNodeNumber = {
            rt::temp!(t, JSGraphAssemblerIfBuilder1Boolean);
            rt::temp!(t_2, function_2<TNodeNumber>);
            rt::temp!(t_3, function_2<TNodeNumber>);
            JSGraphAssembler::select_if::<Union<Smi, HeapNumber>>(
                t.p(),
                this as *mut JSGraphAssembler,
                JSGraphAssembler::is_undefined(this as *mut JSGraphAssembler, end),
            );
            JSGraphAssemblerIfBuilder1Boolean::value_2::<{ PHI_MACHINE_REPRESENTATION_OF_NUMBER as u8 }>(
                JSGraphAssemblerIfBuilder1Boolean::expect_false(JSGraphAssemblerIfBuilder1Boolean::else_(
                    JSGraphAssemblerIfBuilder1Boolean::then(t.live(), {
                        function_2::<TNodeNumber>::construct::<
                            JSCallReducerAssemblerReduceStringPrototypeSubstringClosure,
                        >(
                            t_2.p(),
                            JSCallReducerAssemblerReduceStringPrototypeSubstringClosure { length: &raw mut length },
                        );
                        t_2.live()
                    }),
                    {
                        function_2::<TNodeNumber>::construct::<
                            JSCallReducerAssemblerReduceStringPrototypeSubstringClosure_2,
                        >(
                            t_3.p(),
                            JSCallReducerAssemblerReduceStringPrototypeSubstringClosure_2 {
                                this_: this,
                                end: &raw mut end,
                            },
                        );
                        t_3.live()
                    },
                )),
            )
        };
        let zero =
            TNodeNumber::unchecked_cast(JSGraphAssembler::zero_constant(this as *mut JSGraphAssembler).to_node_ptr());
        let final_start = JSGraphAssembler::number_min(
            this as *mut JSGraphAssembler,
            JSGraphAssembler::number_max(this as *mut JSGraphAssembler, start_smi, zero),
            length,
        );
        let final_end = JSGraphAssembler::number_min(
            this as *mut JSGraphAssembler,
            JSGraphAssembler::number_max(this as *mut JSGraphAssembler, end_smi, zero),
            length,
        );
        let from = JSGraphAssembler::number_min(this as *mut JSGraphAssembler, final_start, final_end);
        let to = JSGraphAssembler::number_max(this as *mut JSGraphAssembler, final_start, final_end);
        JSGraphAssembler::string_substring(this as *mut JSGraphAssembler, receiver_string, from, to)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssemblerReduceStringPrototypeSubstringClosure {
    pub length: *mut TNodeNumber,
}

impl JSCallReducerAssemblerReduceStringPrototypeSubstringClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNodeNumber { *(*this).length }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssemblerReduceStringPrototypeSubstringClosure_2 {
    pub this_: *mut JSCallReducerAssembler,
    pub end: *mut TNode<Object>,
}

impl JSCallReducerAssemblerReduceStringPrototypeSubstringClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Smi> {
        JSCallReducerAssembler::check_smi((*this).this_, *(*this).end)
    }
}

impl selftest_selection::Call<TNodeNumber, 0> for JSCallReducerAssemblerReduceStringPrototypeSubstringClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNodeNumber {
        JSCallReducerAssemblerReduceStringPrototypeSubstringClosure::call(this)
    }
}

impl selftest_selection::Call<TNode<Smi>, 0> for JSCallReducerAssemblerReduceStringPrototypeSubstringClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Smi> {
        JSCallReducerAssemblerReduceStringPrototypeSubstringClosure_2::call(this)
    }
}

impl JSCallReducerAssembler {
    pub unsafe fn reduce_string_prototype_starts_with_with_search_element_string(
        this: *mut Self,
        search_element_string: StringRef,
    ) -> TNode<Boolean> {
        let receiver = Self::receiver_input(this);
        let start = Self::argument_or_zero_if_undefined(this, 1);
        let receiver_string = Self::check_string(this, receiver);
        let start_smi = Self::check_smi(this, start);
        let length = JSGraphAssembler::string_length(this as *mut JSGraphAssembler, receiver_string);
        let zero = JSGraphAssembler::zero_constant(this as *mut JSGraphAssembler);
        let clamped_start = JSGraphAssembler::number_min(
            this as *mut JSGraphAssembler,
            JSGraphAssembler::number_max(this as *mut JSGraphAssembler, TNodeNumber::from_t_node_smi(start_smi), zero),
            length,
        );
        let search_string_length = StringRef::length(&raw const search_element_string) as i32;
        let mut out = rt::room!(GraphAssemblerLabel<1>);
        GraphAssembler::make_label_machine_representation(
            &raw mut out,
            this as *mut GraphAssembler,
            MachineRepresentation::Tagged,
        );
        let search_string_too_long = JSGraphAssembler::number_less_than(
            this as *mut JSGraphAssembler,
            JSGraphAssembler::number_subtract(this as *mut JSGraphAssembler, length, clamped_start),
            JSGraphAssembler::number_constant(this as *mut JSGraphAssembler, search_string_length as f64),
        );
        GraphAssembler::goto_if_with_hint::<TNode<Boolean>>(
            this as *mut GraphAssembler,
            search_string_too_long.to_node_ptr(),
            &raw mut out,
            BranchHint::False,
            JSGraphAssembler::false_constant(this as *mut JSGraphAssembler),
        );
        const { assert!(String::MAX_LENGTH <= SMI_MAX_VALUE as u32) };
        for i in 0..search_string_length {
            let k = JSGraphAssembler::number_constant(this as *mut JSGraphAssembler, i as f64);
            let receiver_string_position = TNodeNumber::unchecked_cast(
                GraphAssembler::type_guard::<Union<Smi, HeapNumber>>(
                    this as *mut GraphAssembler,
                    Type::unsigned_small(),
                    JSGraphAssembler::number_add(this as *mut JSGraphAssembler, k, clamped_start),
                )
                .to_node_ptr(),
            );
            let receiver_string_char = JSGraphAssembler::string_char_code_at(
                this as *mut JSGraphAssembler,
                receiver_string,
                receiver_string_position,
            );
            let search_string_char = JSGraph::constant_no_hole(
                JSGraphAssembler::jsgraph(this as *const JSGraphAssembler),
                *optional::<u16>::value_mut_3(&mut StringRef::get_char(
                    &raw const search_element_string,
                    JSGraphAssembler::broker(this as *const JSGraphAssembler),
                    i as u32,
                )) as f64,
            );
            let is_equal = TFGraph::new_node_node_operator_node(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::number_equal(JSGraphAssembler::simplified(this as *mut JSGraphAssembler)),
                search_string_char,
                receiver_string_char,
            );
            GraphAssembler::goto_if_not::<TNode<Boolean>>(
                this as *mut GraphAssembler,
                is_equal,
                &raw mut out,
                JSGraphAssembler::false_constant(this as *mut JSGraphAssembler),
            );
        }
        GraphAssembler::goto::<TNode<Boolean>>(
            this as *mut GraphAssembler,
            &raw mut out,
            JSGraphAssembler::true_constant(this as *mut JSGraphAssembler),
        );
        GraphAssembler::bind::<1, array<*mut Node, 1>, array<MachineRepresentation, 1>>(
            this as *mut GraphAssembler,
            &raw mut out,
        );
        <GraphAssemblerLabel<1>>::phi_at::<Boolean>(&raw mut out, 0)
    }

    pub unsafe fn reduce_string_prototype_starts_with(this: *mut Self) -> TNode<Boolean> {
        let receiver = Self::receiver_input(this);
        let search_element = Self::argument_or_undefined(this, 0);
        let start = Self::argument_or_zero_if_undefined(this, 1);
        let mut receiver_string = Self::check_string(this, receiver);
        let mut search_string = Self::check_string(this, search_element);
        let start_smi = Self::check_smi(this, start);
        let length = JSGraphAssembler::string_length(this as *mut JSGraphAssembler, receiver_string);
        let zero = JSGraphAssembler::zero_constant(this as *mut JSGraphAssembler);
        let mut clamped_start = JSGraphAssembler::number_min(
            this as *mut JSGraphAssembler,
            JSGraphAssembler::number_max(this as *mut JSGraphAssembler, TNodeNumber::from_t_node_smi(start_smi), zero),
            length,
        );
        let search_string_length = JSGraphAssembler::string_length(this as *mut JSGraphAssembler, search_string);
        let mut out = rt::room!(GraphAssemblerLabel<1>);
        GraphAssembler::make_label_machine_representation(
            &raw mut out,
            this as *mut GraphAssembler,
            MachineRepresentation::Tagged,
        );
        let search_string_too_long = JSGraphAssembler::number_less_than(
            this as *mut JSGraphAssembler,
            JSGraphAssembler::number_subtract(this as *mut JSGraphAssembler, length, clamped_start),
            search_string_length,
        );
        GraphAssembler::goto_if_with_hint::<TNode<Boolean>>(
            this as *mut GraphAssembler,
            search_string_too_long.to_node_ptr(),
            &raw mut out,
            BranchHint::False,
            JSGraphAssembler::false_constant(this as *mut JSGraphAssembler),
        );
        const { assert!(String::MAX_LENGTH <= SMI_MAX_VALUE as u32) };
        {
            rt::temp!(t, ForBuilder0);
            rt::temp!(t_2, function<*const __policy_storage, *mut TNodeNumber>);
            Self::for_zero_until(t.p(), this, search_string_length);
            ForBuilder0::do_(t.live(), {
                function::<*const __policy_storage, *mut TNodeNumber>::construct::<
                    ReduceStringPrototypeStartsWithClosure,
                >(
                    t_2.p(),
                    ReduceStringPrototypeStartsWithClosure {
                        this_: this,
                        clamped_start: &raw mut clamped_start,
                        receiver_string: &raw mut receiver_string,
                        search_string: &raw mut search_string,
                        out: &raw mut out,
                    },
                );
                t_2.live()
            });
        }
        GraphAssembler::goto::<TNode<Boolean>>(
            this as *mut GraphAssembler,
            &raw mut out,
            JSGraphAssembler::true_constant(this as *mut JSGraphAssembler),
        );
        GraphAssembler::bind::<1, array<*mut Node, 1>, array<MachineRepresentation, 1>>(
            this as *mut GraphAssembler,
            &raw mut out,
        );
        <GraphAssemblerLabel<1>>::phi_at::<Boolean>(&raw mut out, 0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceStringPrototypeStartsWithClosure {
    pub this_: *mut JSCallReducerAssembler,
    pub clamped_start: *mut TNodeNumber,
    pub receiver_string: *mut TNode<String>,
    pub search_string: *mut TNode<String>,
    pub out: *mut GraphAssemblerLabel<1>,
}

impl ReduceStringPrototypeStartsWithClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, mut k: TNodeNumber) {
        let receiver_string_position = TNodeNumber::unchecked_cast(
            GraphAssembler::type_guard::<Union<Smi, HeapNumber>>(
                (*this).this_ as *mut GraphAssembler,
                Type::unsigned_small(),
                JSGraphAssembler::number_add((*this).this_ as *mut JSGraphAssembler, k, *(*this).clamped_start),
            )
            .to_node_ptr(),
        );
        let receiver_string_char = JSGraphAssembler::string_char_code_at(
            (*this).this_ as *mut JSGraphAssembler,
            *(*this).receiver_string,
            receiver_string_position,
        );
        if !(*V8_FLAGS.p()).turbo_loop_variable.to_bool() {
            // Without loop variable analysis, Turbofan's typer is unable to derive a
            // sufficiently precise type here. This is not a soundness problem, but
            // triggers graph verification errors. So we only insert the type_guard if
            // necessary.
            k = GraphAssembler::type_guard::<Union<Smi, HeapNumber>>(
                (*this).this_ as *mut GraphAssembler,
                Type::unsigned32(),
                k,
            );
        }
        let search_string_char =
            JSGraphAssembler::string_char_code_at((*this).this_ as *mut JSGraphAssembler, *(*this).search_string, k);
        let is_equal = TFGraph::new_node_node_operator_node(
            GraphAssembler::graph((*this).this_ as *const GraphAssembler),
            SimplifiedOperatorBuilder::number_equal(JSGraphAssembler::simplified(
                (*this).this_ as *mut JSGraphAssembler,
            )),
            receiver_string_char,
            search_string_char,
        );
        GraphAssembler::goto_if_not::<TNode<Boolean>>(
            (*this).this_ as *mut GraphAssembler,
            is_equal,
            (*this).out,
            JSGraphAssembler::false_constant((*this).this_ as *mut JSGraphAssembler),
        );
    }
}

impl Call<TNodeNumber, ()> for ReduceStringPrototypeStartsWithClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, k: TNodeNumber) { ReduceStringPrototypeStartsWithClosure::call(this, k) }
}

impl JSCallReducerAssembler {
    pub unsafe fn reduce_string_prototype_ends_with_with_search_element_string(
        this: *mut Self,
        search_element_string: StringRef,
    ) -> TNode<Boolean> {
        let receiver = Self::receiver_input(this);
        let mut end_position = Self::argument_or_undefined(this, 1);
        let mut zero = JSGraphAssembler::zero_constant(this as *mut JSGraphAssembler);
        let receiver_string = Self::check_string(this, receiver);
        let mut length = JSGraphAssembler::string_length(this as *mut JSGraphAssembler, receiver_string);
        let search_string_length = StringRef::length(&raw const search_element_string) as i32;
        let clamped_end: TNodeNumber = {
            rt::temp!(t, JSGraphAssemblerIfBuilder1Boolean);
            rt::temp!(t_2, function_2<TNodeNumber>);
            rt::temp!(t_3, function_2<TNodeNumber>);
            JSGraphAssembler::select_if::<Union<Smi, HeapNumber>>(
                t.p(),
                this as *mut JSGraphAssembler,
                JSGraphAssembler::is_undefined(this as *mut JSGraphAssembler, end_position),
            );
            JSGraphAssemblerIfBuilder1Boolean::value_2::<{ PHI_MACHINE_REPRESENTATION_OF_NUMBER as u8 }>(
                JSGraphAssemblerIfBuilder1Boolean::expect_true(JSGraphAssemblerIfBuilder1Boolean::else_(
                    JSGraphAssemblerIfBuilder1Boolean::then(t.live(), {
                        function_2::<TNodeNumber>::construct::<
                            JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_3,
                        >(
                            t_2.p(),
                            JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_3 { length: &raw mut length },
                        );
                        t_2.live()
                    }),
                    {
                        function_2::<TNodeNumber>::construct::<
                            JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure,
                        >(
                            t_3.p(),
                            JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure {
                                this_: this,
                                end_position: &raw mut end_position,
                                zero: &raw mut zero,
                                length: &raw mut length,
                            },
                        );
                        t_3.live()
                    },
                )),
            )
        };
        let start = JSGraphAssembler::number_subtract(
            this as *mut JSGraphAssembler,
            clamped_end,
            JSGraphAssembler::number_constant(this as *mut JSGraphAssembler, search_string_length as f64),
        );
        let mut out = rt::room!(GraphAssemblerLabel<1>);
        GraphAssembler::make_label_machine_representation(
            &raw mut out,
            this as *mut GraphAssembler,
            MachineRepresentation::Tagged,
        );
        let search_string_too_long = JSGraphAssembler::number_less_than(this as *mut JSGraphAssembler, start, zero);
        GraphAssembler::goto_if_with_hint::<TNode<Boolean>>(
            this as *mut GraphAssembler,
            search_string_too_long.to_node_ptr(),
            &raw mut out,
            BranchHint::False,
            JSGraphAssembler::false_constant(this as *mut JSGraphAssembler),
        );
        for i in 0..search_string_length {
            let k = JSGraphAssembler::number_constant(this as *mut JSGraphAssembler, i as f64);
            let receiver_string_position = TNodeNumber::unchecked_cast(
                GraphAssembler::type_guard::<Union<Smi, HeapNumber>>(
                    this as *mut GraphAssembler,
                    Type::unsigned_small(),
                    JSGraphAssembler::number_add(this as *mut JSGraphAssembler, k, start),
                )
                .to_node_ptr(),
            );
            let receiver_string_char = JSGraphAssembler::string_char_code_at(
                this as *mut JSGraphAssembler,
                receiver_string,
                receiver_string_position,
            );
            let search_string_char = JSGraph::constant_no_hole(
                JSGraphAssembler::jsgraph(this as *const JSGraphAssembler),
                *optional::<u16>::value_mut_3(&mut StringRef::get_char(
                    &raw const search_element_string,
                    JSGraphAssembler::broker(this as *const JSGraphAssembler),
                    i as u32,
                )) as f64,
            );
            let is_equal = TFGraph::new_node_node_operator_node(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::number_equal(JSGraphAssembler::simplified(this as *mut JSGraphAssembler)),
                receiver_string_char,
                search_string_char,
            );
            GraphAssembler::goto_if_not::<TNode<Boolean>>(
                this as *mut GraphAssembler,
                is_equal,
                &raw mut out,
                JSGraphAssembler::false_constant(this as *mut JSGraphAssembler),
            );
        }
        GraphAssembler::goto::<TNode<Boolean>>(
            this as *mut GraphAssembler,
            &raw mut out,
            JSGraphAssembler::true_constant(this as *mut JSGraphAssembler),
        );
        GraphAssembler::bind::<1, array<*mut Node, 1>, array<MachineRepresentation, 1>>(
            this as *mut GraphAssembler,
            &raw mut out,
        );
        <GraphAssemblerLabel<1>>::phi_at::<Boolean>(&raw mut out, 0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_3 {
    pub length: *mut TNodeNumber,
}

impl JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNodeNumber { *(*this).length }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure {
    pub this_: *mut JSCallReducerAssembler,
    pub end_position: *mut TNode<Object>,
    pub zero: *mut TNodeNumber,
    pub length: *mut TNodeNumber,
}

impl JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNodeNumber {
        JSGraphAssembler::number_min(
            (*this).this_ as *mut JSGraphAssembler,
            JSGraphAssembler::number_max(
                (*this).this_ as *mut JSGraphAssembler,
                TNodeNumber::from_t_node_smi(JSCallReducerAssembler::check_smi((*this).this_, *(*this).end_position)),
                *(*this).zero,
            ),
            *(*this).length,
        )
    }
}

impl selftest_selection::Call<TNodeNumber, 0> for JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNodeNumber {
        JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_3::call(this)
    }
}

impl selftest_selection::Call<TNodeNumber, 0> for JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNodeNumber {
        JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure::call(this)
    }
}

impl JSCallReducerAssembler {
    pub unsafe fn reduce_string_prototype_ends_with(this: *mut Self) -> TNode<Boolean> {
        let receiver = Self::receiver_input(this);
        let search_string = Self::argument_or_undefined(this, 0);
        let mut end_position = Self::argument_or_undefined(this, 1);
        let mut zero = JSGraphAssembler::zero_constant(this as *mut JSGraphAssembler);
        let mut receiver_string = Self::check_string(this, receiver);
        let mut length = JSGraphAssembler::string_length(this as *mut JSGraphAssembler, receiver_string);
        let mut search_element_string = Self::check_string(this, search_string);
        let search_string_length =
            JSGraphAssembler::string_length(this as *mut JSGraphAssembler, search_element_string);
        let clamped_end: TNodeNumber = {
            rt::temp!(t, JSGraphAssemblerIfBuilder1Boolean);
            rt::temp!(t_2, function_2<TNodeNumber>);
            rt::temp!(t_3, function_2<TNodeNumber>);
            JSGraphAssembler::select_if::<Union<Smi, HeapNumber>>(
                t.p(),
                this as *mut JSGraphAssembler,
                JSGraphAssembler::is_undefined(this as *mut JSGraphAssembler, end_position),
            );
            JSGraphAssemblerIfBuilder1Boolean::value_2::<{ PHI_MACHINE_REPRESENTATION_OF_NUMBER as u8 }>(
                JSGraphAssemblerIfBuilder1Boolean::expect_true(JSGraphAssemblerIfBuilder1Boolean::else_(
                    JSGraphAssemblerIfBuilder1Boolean::then(t.live(), {
                        function_2::<TNodeNumber>::construct::<
                            JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_4,
                        >(
                            t_2.p(),
                            JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_4 { length: &raw mut length },
                        );
                        t_2.live()
                    }),
                    {
                        function_2::<TNodeNumber>::construct::<
                            JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_2,
                        >(
                            t_3.p(),
                            JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_2 {
                                this_: this,
                                end_position: &raw mut end_position,
                                zero: &raw mut zero,
                                length: &raw mut length,
                            },
                        );
                        t_3.live()
                    },
                )),
            )
        };
        let mut start =
            JSGraphAssembler::number_subtract(this as *mut JSGraphAssembler, clamped_end, search_string_length);
        let mut out = rt::room!(GraphAssemblerLabel<1>);
        GraphAssembler::make_label_machine_representation(
            &raw mut out,
            this as *mut GraphAssembler,
            MachineRepresentation::Tagged,
        );
        let search_string_too_long = JSGraphAssembler::number_less_than(this as *mut JSGraphAssembler, start, zero);
        GraphAssembler::goto_if_with_hint::<TNode<Boolean>>(
            this as *mut GraphAssembler,
            search_string_too_long.to_node_ptr(),
            &raw mut out,
            BranchHint::False,
            JSGraphAssembler::false_constant(this as *mut JSGraphAssembler),
        );
        {
            rt::temp!(t, ForBuilder0);
            rt::temp!(t_2, function<*const __policy_storage, *mut TNodeNumber>);
            Self::for_zero_until(t.p(), this, search_string_length);
            ForBuilder0::do_(t.live(), {
                function::<*const __policy_storage, *mut TNodeNumber>::construct::<
                    JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_5,
                >(
                    t_2.p(),
                    JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_5 {
                        this_: this,
                        start: &raw mut start,
                        receiver_string: &raw mut receiver_string,
                        search_element_string: &raw mut search_element_string,
                        out: &raw mut out,
                    },
                );
                t_2.live()
            });
        }
        GraphAssembler::goto::<TNode<Boolean>>(
            this as *mut GraphAssembler,
            &raw mut out,
            JSGraphAssembler::true_constant(this as *mut JSGraphAssembler),
        );
        GraphAssembler::bind::<1, array<*mut Node, 1>, array<MachineRepresentation, 1>>(
            this as *mut GraphAssembler,
            &raw mut out,
        );
        <GraphAssemblerLabel<1>>::phi_at::<Boolean>(&raw mut out, 0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_4 {
    pub length: *mut TNodeNumber,
}

impl JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNodeNumber { *(*this).length }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_2 {
    pub this_: *mut JSCallReducerAssembler,
    pub end_position: *mut TNode<Object>,
    pub zero: *mut TNodeNumber,
    pub length: *mut TNodeNumber,
}

impl JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNodeNumber {
        JSGraphAssembler::number_min(
            (*this).this_ as *mut JSGraphAssembler,
            JSGraphAssembler::number_max(
                (*this).this_ as *mut JSGraphAssembler,
                TNodeNumber::from_t_node_smi(JSCallReducerAssembler::check_smi((*this).this_, *(*this).end_position)),
                *(*this).zero,
            ),
            *(*this).length,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_5 {
    pub this_: *mut JSCallReducerAssembler,
    pub start: *mut TNodeNumber,
    pub receiver_string: *mut TNode<String>,
    pub search_element_string: *mut TNode<String>,
    pub out: *mut GraphAssemblerLabel<1>,
}

impl JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_5 {
    #[inline]
    pub unsafe fn call(this: *const Self, mut k: TNodeNumber) {
        let receiver_string_position = TNodeNumber::unchecked_cast(
            GraphAssembler::type_guard::<Union<Smi, HeapNumber>>(
                (*this).this_ as *mut GraphAssembler,
                Type::unsigned_small(),
                JSGraphAssembler::number_add((*this).this_ as *mut JSGraphAssembler, k, *(*this).start),
            )
            .to_node_ptr(),
        );
        let receiver_string_char = JSGraphAssembler::string_char_code_at(
            (*this).this_ as *mut JSGraphAssembler,
            *(*this).receiver_string,
            receiver_string_position,
        );
        if !(*V8_FLAGS.p()).turbo_loop_variable.to_bool() {
            // Without loop variable analysis, Turbofan's typer is unable to derive a
            // sufficiently precise type here. This is not a soundness problem, but
            // triggers graph verification errors. So we only insert the type_guard if
            // necessary.
            k = GraphAssembler::type_guard::<Union<Smi, HeapNumber>>(
                (*this).this_ as *mut GraphAssembler,
                Type::unsigned32(),
                k,
            );
        }
        let search_string_char = JSGraphAssembler::string_char_code_at(
            (*this).this_ as *mut JSGraphAssembler,
            *(*this).search_element_string,
            k,
        );
        let is_equal = TFGraph::new_node_node_operator_node(
            GraphAssembler::graph((*this).this_ as *const GraphAssembler),
            SimplifiedOperatorBuilder::number_equal(JSGraphAssembler::simplified(
                (*this).this_ as *mut JSGraphAssembler,
            )),
            receiver_string_char,
            search_string_char,
        );
        GraphAssembler::goto_if_not::<TNode<Boolean>>(
            (*this).this_ as *mut GraphAssembler,
            is_equal,
            (*this).out,
            JSGraphAssembler::false_constant((*this).this_ as *mut JSGraphAssembler),
        );
    }
}

impl selftest_selection::Call<TNodeNumber, 0> for JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_4 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNodeNumber {
        JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_4::call(this)
    }
}

impl selftest_selection::Call<TNodeNumber, 0> for JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNodeNumber {
        JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_2::call(this)
    }
}

impl Call<TNodeNumber, ()> for JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_5 {
    #[inline(always)]
    unsafe fn call(this: *const Self, k: TNodeNumber) {
        JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_5::call(this, k)
    }
}

impl JSCallReducerAssembler {
    pub unsafe fn reduce_string_prototype_char_at_string_ref(
        this: *mut Self,
        s: StringRef,
        index: u32,
    ) -> TNode<String> {
        if StringRef::is_one_byte_representation(&raw const s) {
            let elem = StringRef::get_char_as_string_or_undefined(
                &raw const s,
                JSGraphAssembler::broker(this as *const JSGraphAssembler),
                index,
            );
            let elem_string: TNode<String> = if elem.has_value() {
                TNode::<String>::unchecked_cast(JSGraph::constant_no_hole_object_ref(
                    JSGraphAssembler::jsgraph(this as *const JSGraphAssembler),
                    elem.value_object_ref(),
                    JSGraphAssembler::broker(this as *const JSGraphAssembler),
                ))
            } else {
                JSGraphAssembler::empty_string_constant(this as *mut JSGraphAssembler)
            };
            elem_string
        } else {
            let length = StringRef::length(&raw const s);
            if index >= length {
                return JSGraphAssembler::empty_string_constant(this as *mut JSGraphAssembler);
            }
            let flat = JSHeapBroker::canonical_persistent_handle_handle::<SeqTwoByteString>(
                JSGraphAssembler::broker(this as *const JSGraphAssembler),
                FactoryBase::<LocalFactory>::new_raw_two_byte_string(
                    LocalIsolate::factory(JSHeapBroker::local_isolate_or_isolate(JSGraphAssembler::broker(
                        this as *const JSGraphAssembler,
                    ))) as *mut FactoryBase<LocalFactory>,
                    1,
                    AllocationType::Old,
                    AllocationHint::new(),
                )
                .to_handle_checked(),
            );
            SeqTwoByteString::seq_two_byte_string_set(
                flat.arrow().arrow(),
                0,
                *optional::<u16>::value_mut_3(&mut StringRef::get_char(
                    &raw const s,
                    JSGraphAssembler::broker(this as *const JSGraphAssembler),
                    index,
                )),
            );
            let two_byte_elem = TNode::<String>::unchecked_cast(JSGraph::heap_constant_no_hole(
                JSGraphAssembler::jsgraph(this as *const JSGraphAssembler),
                Handle::<HeapObject>::from_handle::<SeqTwoByteString>(flat),
            ));
            two_byte_elem
        }
    }

    pub unsafe fn reduce_string_prototype_char_at(this: *mut Self, speculation_mode: SpeculationMode) -> TNode<String> {
        let receiver = Self::receiver_input(this);
        let index = Self::argument_or_zero_if_undefined(this, 0);
        let mut receiver_string = Self::check_string(this, receiver);
        let mut length = JSGraphAssembler::string_length(this as *mut JSGraphAssembler, receiver_string);
        if matches!(speculation_mode, SpeculationMode::DisallowBoundsCheckSpeculation) {
            let mut index_smi = TNodeNumber::from_t_node_smi(Self::check_smi(this, index));
            return {
                rt::temp!(t, JSGraphAssemblerIfBuilder1<String, Boolean>);
                rt::temp!(t_2, function_2<TNode<String>>);
                rt::temp!(t_3, function_2<TNode<String>>);
                JSGraphAssembler::select_if::<String>(
                    t.p(),
                    this as *mut JSGraphAssembler,
                    JSGraphAssembler::number_less_than(
                        this as *mut JSGraphAssembler,
                        index_smi,
                        JSGraphAssembler::zero_constant(this as *mut JSGraphAssembler),
                    ),
                );
                JSGraphAssemblerIfBuilder1::<String, Boolean>::value_2::<{ PHI_MACHINE_REPRESENTATION_OF_STRING as u8 }>(
                    JSGraphAssemblerIfBuilder1::<String, Boolean>::expect_false(JSGraphAssemblerIfBuilder1::<
                        String,
                        Boolean,
                    >::else_(
                        JSGraphAssemblerIfBuilder1::<String, Boolean>::then(t.live(), {
                            function_2::<TNode<String>>::construct::<
                                JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_3,
                            >(
                                t_2.p(), JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_3 { this_: this }
                            );
                            t_2.live()
                        }),
                        {
                            function_2::<TNode<String>>::construct::<
                                JSCallReducerAssemblerReduceStringPrototypeCharAtClosure,
                            >(
                                t_3.p(),
                                JSCallReducerAssemblerReduceStringPrototypeCharAtClosure {
                                    this_: this,
                                    index_smi: &raw mut index_smi,
                                    length: &raw mut length,
                                    receiver_string: &raw mut receiver_string,
                                },
                            );
                            t_3.live()
                        },
                    )),
                )
            };
        }
        let bounded_index = Self::check_bounds(this, index, length, FlagsBytecodeGraphBuilderFlag::new_3());
        JSGraphAssembler::string_from_single_char_code(
            this as *mut JSGraphAssembler,
            TNodeNumber::unchecked_cast(JSGraphAssembler::string_char_code_at(
                this as *mut JSGraphAssembler,
                receiver_string,
                bounded_index,
            )),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_3 {
    pub this_: *mut JSCallReducerAssembler,
}

impl JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<String> {
        JSGraphAssembler::empty_string_constant((*this).this_ as *mut JSGraphAssembler)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssemblerReduceStringPrototypeCharAtClosure {
    pub this_: *mut JSCallReducerAssembler,
    pub index_smi: *mut TNodeNumber,
    pub length: *mut TNodeNumber,
    pub receiver_string: *mut TNode<String>,
}

impl JSCallReducerAssemblerReduceStringPrototypeCharAtClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<String> {
        rt::temp!(t, JSGraphAssemblerIfBuilder1<String, Boolean>);
        rt::temp!(t_2, function_2<TNode<String>>);
        rt::temp!(t_3, function_2<TNode<String>>);
        JSGraphAssembler::select_if::<String>(
            t.p(),
            (*this).this_ as *mut JSGraphAssembler,
            JSGraphAssembler::number_less_than(
                (*this).this_ as *mut JSGraphAssembler,
                *(*this).index_smi,
                *(*this).length,
            ),
        );
        JSGraphAssemblerIfBuilder1::<String, Boolean>::value_2::<{ PHI_MACHINE_REPRESENTATION_OF_STRING as u8 }>(
            JSGraphAssemblerIfBuilder1::<String, Boolean>::expect_true(
                JSGraphAssemblerIfBuilder1::<String, Boolean>::else_(
                    JSGraphAssemblerIfBuilder1::<String, Boolean>::then(t.live(), {
                        function_2::<TNode<String>>::construct::<
                            JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_2,
                        >(
                            t_2.p(),
                            JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_2 {
                                this_: (*this).this_,
                                receiver_string: (*this).receiver_string,
                                index_smi: (*this).index_smi,
                            },
                        );
                        t_2.live()
                    }),
                    {
                        function_2::<TNode<String>>::construct::<
                            JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_4,
                        >(
                            t_3.p(), JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_4 { this_: (*this).this_ }
                        );
                        t_3.live()
                    },
                ),
            ),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_2 {
    pub this_: *mut JSCallReducerAssembler,
    pub receiver_string: *mut TNode<String>,
    pub index_smi: *mut TNodeNumber,
}

impl JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<String> {
        JSGraphAssembler::string_from_single_char_code(
            (*this).this_ as *mut JSGraphAssembler,
            TNodeNumber::unchecked_cast(JSGraphAssembler::string_char_code_at(
                (*this).this_ as *mut JSGraphAssembler,
                *(*this).receiver_string,
                GraphAssembler::type_guard::<Union<Smi, HeapNumber>>(
                    (*this).this_ as *mut GraphAssembler,
                    Type::unsigned32(),
                    *(*this).index_smi,
                ),
            )),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_4 {
    pub this_: *mut JSCallReducerAssembler,
}

impl JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<String> {
        JSGraphAssembler::empty_string_constant((*this).this_ as *mut JSGraphAssembler)
    }
}

impl selftest_selection::Call<TNode<String>, 0> for JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<String> {
        JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_3::call(this)
    }
}

impl selftest_selection::Call<TNode<String>, 0> for JSCallReducerAssemblerReduceStringPrototypeCharAtClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<String> {
        JSCallReducerAssemblerReduceStringPrototypeCharAtClosure::call(this)
    }
}

impl selftest_selection::Call<TNode<String>, 0> for JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<String> {
        JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_2::call(this)
    }
}

impl selftest_selection::Call<TNode<String>, 0> for JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_4 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<String> {
        JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_4::call(this)
    }
}

impl JSCallReducerAssembler {
    pub unsafe fn reduce_string_prototype_char_code_at(
        this: *mut Self,
        speculation_mode: SpeculationMode,
    ) -> TNodeNumber {
        let receiver = Self::receiver_input(this);
        let index = Self::argument_or_zero_if_undefined(this, 0);
        let mut receiver_string = Self::check_string(this, receiver);
        let mut length = JSGraphAssembler::string_length(this as *mut JSGraphAssembler, receiver_string);
        if matches!(speculation_mode, SpeculationMode::DisallowBoundsCheckSpeculation) {
            let mut index_smi = TNodeNumber::from_t_node_smi(Self::check_smi(this, index));
            return {
                rt::temp!(t, JSGraphAssemblerIfBuilder1Boolean);
                rt::temp!(t_2, function_2<TNodeNumber>);
                rt::temp!(t_3, function_2<TNodeNumber>);
                JSGraphAssembler::select_if::<Union<Smi, HeapNumber>>(
                    t.p(),
                    this as *mut JSGraphAssembler,
                    JSGraphAssembler::number_less_than(
                        this as *mut JSGraphAssembler,
                        index_smi,
                        JSGraphAssembler::zero_constant(this as *mut JSGraphAssembler),
                    ),
                );
                JSGraphAssemblerIfBuilder1Boolean::value_2::<{ PHI_MACHINE_REPRESENTATION_OF_NUMBER as u8 }>(
                    JSGraphAssemblerIfBuilder1Boolean::expect_false(JSGraphAssemblerIfBuilder1Boolean::else_(
                        JSGraphAssemblerIfBuilder1Boolean::then(t.live(), {
                            function_2::<TNodeNumber>::construct::<
                                JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_3,
                            >(
                                t_2.p(), JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_3 { this_: this }
                            );
                            t_2.live()
                        }),
                        {
                            function_2::<TNodeNumber>::construct::<
                                JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure,
                            >(
                                t_3.p(),
                                JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure {
                                    this_: this,
                                    index_smi: &raw mut index_smi,
                                    length: &raw mut length,
                                    receiver_string: &raw mut receiver_string,
                                },
                            );
                            t_3.live()
                        },
                    )),
                )
            };
        }
        let bounded_index = Self::check_bounds(this, index, length, FlagsBytecodeGraphBuilderFlag::new_3());
        TNodeNumber::unchecked_cast(JSGraphAssembler::string_char_code_at(
            this as *mut JSGraphAssembler,
            receiver_string,
            bounded_index,
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_3 {
    pub this_: *mut JSCallReducerAssembler,
}

impl JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNodeNumber {
        JSGraphAssembler::nan_constant((*this).this_ as *mut JSGraphAssembler)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure {
    pub this_: *mut JSCallReducerAssembler,
    pub index_smi: *mut TNodeNumber,
    pub length: *mut TNodeNumber,
    pub receiver_string: *mut TNode<String>,
}

impl JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNodeNumber {
        rt::temp!(t, JSGraphAssemblerIfBuilder1Boolean);
        rt::temp!(t_2, function_2<TNodeNumber>);
        rt::temp!(t_3, function_2<TNodeNumber>);
        JSGraphAssembler::select_if::<Union<Smi, HeapNumber>>(
            t.p(),
            (*this).this_ as *mut JSGraphAssembler,
            JSGraphAssembler::number_less_than(
                (*this).this_ as *mut JSGraphAssembler,
                *(*this).index_smi,
                *(*this).length,
            ),
        );
        JSGraphAssemblerIfBuilder1Boolean::value_2::<{ PHI_MACHINE_REPRESENTATION_OF_NUMBER as u8 }>(
            JSGraphAssemblerIfBuilder1Boolean::expect_true(JSGraphAssemblerIfBuilder1Boolean::else_(
                JSGraphAssemblerIfBuilder1Boolean::then(t.live(), {
                    function_2::<TNodeNumber>::construct::<
                        JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_2,
                    >(
                        t_2.p(),
                        JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_2 {
                            this_: (*this).this_,
                            receiver_string: (*this).receiver_string,
                            index_smi: (*this).index_smi,
                        },
                    );
                    t_2.live()
                }),
                {
                    function_2::<TNodeNumber>::construct::<
                        JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_4,
                    >(
                        t_3.p(), JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_4 { this_: (*this).this_ }
                    );
                    t_3.live()
                },
            )),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_2 {
    pub this_: *mut JSCallReducerAssembler,
    pub receiver_string: *mut TNode<String>,
    pub index_smi: *mut TNodeNumber,
}

impl JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNodeNumber {
        TNodeNumber::unchecked_cast(JSGraphAssembler::string_char_code_at(
            (*this).this_ as *mut JSGraphAssembler,
            *(*this).receiver_string,
            GraphAssembler::type_guard::<Union<Smi, HeapNumber>>(
                (*this).this_ as *mut GraphAssembler,
                Type::unsigned32(),
                *(*this).index_smi,
            ),
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_4 {
    pub this_: *mut JSCallReducerAssembler,
}

impl JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNodeNumber {
        JSGraphAssembler::nan_constant((*this).this_ as *mut JSGraphAssembler)
    }
}

impl selftest_selection::Call<TNodeNumber, 0> for JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNodeNumber {
        JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_3::call(this)
    }
}

impl selftest_selection::Call<TNodeNumber, 0> for JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNodeNumber {
        JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure::call(this)
    }
}

impl selftest_selection::Call<TNodeNumber, 0> for JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNodeNumber {
        JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_2::call(this)
    }
}

impl selftest_selection::Call<TNodeNumber, 0> for JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_4 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNodeNumber {
        JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_4::call(this)
    }
}

impl JSCallReducerAssembler {
    pub unsafe fn reduce_string_prototype_slice(this: *mut Self) -> TNode<String> {
        let receiver = Self::receiver_input(this);
        let mut receiver_string = Self::check_string(this, receiver);
        let mut length = JSGraphAssembler::string_length(this as *mut JSGraphAssembler, receiver_string);
        let start = Self::argument(this, 0);
        let mut end = Self::argument_or_undefined(this, 1);
        // Special case str.slice(-1) to str.charAt(str.length - 1).
        // This will not hit if the start offset is not known to be the -1 constant
        // during this reduction, nor if the end argument is explicitly rather than
        // implicitly undefined; hopefully in common cases the code will explicitly
        // use the -1 literal.
        if Self::argument_count(this) == 1 {
            let mut m = FloatMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::new(start.to_node_ptr());
            if FloatMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::is(&raw const m, &-1.0) {
                return {
                    rt::temp!(t, JSGraphAssemblerIfBuilder1<String, Boolean>);
                    rt::temp!(t_2, function_2<TNode<String>>);
                    rt::temp!(t_3, function_2<TNode<String>>);
                    JSGraphAssembler::select_if::<String>(
                        t.p(),
                        this as *mut JSGraphAssembler,
                        JSGraphAssembler::reference_equal(
                            this as *mut JSGraphAssembler,
                            TNode::<Object>::from_t_node_string(receiver_string),
                            TNode::<Object>::from_t_node_string(JSGraphAssembler::empty_string_constant(
                                this as *mut JSGraphAssembler,
                            )),
                        ),
                    );
                    JSGraphAssemblerIfBuilder1::<String, Boolean>::value_2::<
                        { PHI_MACHINE_REPRESENTATION_OF_STRING as u8 },
                    >(JSGraphAssemblerIfBuilder1::<String, Boolean>::else_(
                        JSGraphAssemblerIfBuilder1::<String, Boolean>::then(t.live(), {
                            function_2::<TNode<String>>::construct::<
                                JSCallReducerAssemblerReduceStringPrototypeSliceClosure_7,
                            >(
                                t_2.p(), JSCallReducerAssemblerReduceStringPrototypeSliceClosure_7 { this_: this }
                            );
                            t_2.live()
                        }),
                        {
                            function_2::<TNode<String>>::construct::<
                                JSCallReducerAssemblerReduceStringPrototypeSliceClosure,
                            >(
                                t_3.p(),
                                JSCallReducerAssemblerReduceStringPrototypeSliceClosure {
                                    this_: this,
                                    receiver_string: &raw mut receiver_string,
                                    length: &raw mut length,
                                    m: &raw mut m,
                                },
                            );
                            t_3.live()
                        },
                    ))
                };
            }
        }
        let mut start_smi = TNodeNumber::from_t_node_smi(Self::check_smi(this, start));
        let mut end_smi: TNodeNumber = {
            rt::temp!(t, JSGraphAssemblerIfBuilder1Boolean);
            rt::temp!(t_2, function_2<TNodeNumber>);
            rt::temp!(t_3, function_2<TNodeNumber>);
            JSGraphAssembler::select_if::<Union<Smi, HeapNumber>>(
                t.p(),
                this as *mut JSGraphAssembler,
                JSGraphAssembler::is_undefined(this as *mut JSGraphAssembler, end),
            );
            JSGraphAssemblerIfBuilder1Boolean::value_2::<{ PHI_MACHINE_REPRESENTATION_OF_NUMBER as u8 }>(
                JSGraphAssemblerIfBuilder1Boolean::expect_false(JSGraphAssemblerIfBuilder1Boolean::else_(
                    JSGraphAssemblerIfBuilder1Boolean::then(t.live(), {
                        function_2::<TNodeNumber>::construct::<JSCallReducerAssemblerReduceStringPrototypeSliceClosure_8>(
                            t_2.p(),
                            JSCallReducerAssemblerReduceStringPrototypeSliceClosure_8 { length: &raw mut length },
                        );
                        t_2.live()
                    }),
                    {
                        function_2::<TNodeNumber>::construct::<
                            JSCallReducerAssemblerReduceStringPrototypeSliceClosure_10,
                        >(
                            t_3.p(),
                            JSCallReducerAssemblerReduceStringPrototypeSliceClosure_10 {
                                this_: this,
                                end: &raw mut end,
                            },
                        );
                        t_3.live()
                    },
                )),
            )
        };
        let mut zero = JSGraphAssembler::zero_constant(this as *mut JSGraphAssembler);
        let from_untyped: TNodeNumber = {
            rt::temp!(t, JSGraphAssemblerIfBuilder1Boolean);
            rt::temp!(t_2, function_2<TNodeNumber>);
            rt::temp!(t_3, function_2<TNodeNumber>);
            JSGraphAssembler::select_if::<Union<Smi, HeapNumber>>(
                t.p(),
                this as *mut JSGraphAssembler,
                JSGraphAssembler::number_less_than(this as *mut JSGraphAssembler, start_smi, zero),
            );
            JSGraphAssemblerIfBuilder1Boolean::value_2::<{ PHI_MACHINE_REPRESENTATION_OF_NUMBER as u8 }>(
                JSGraphAssemblerIfBuilder1Boolean::expect_false(JSGraphAssemblerIfBuilder1Boolean::else_(
                    JSGraphAssemblerIfBuilder1Boolean::then(t.live(), {
                        function_2::<TNodeNumber>::construct::<JSCallReducerAssemblerReduceStringPrototypeSliceClosure_2>(
                            t_2.p(),
                            JSCallReducerAssemblerReduceStringPrototypeSliceClosure_2 {
                                this_: this,
                                length: &raw mut length,
                                start_smi: &raw mut start_smi,
                                zero: &raw mut zero,
                            },
                        );
                        t_2.live()
                    }),
                    {
                        function_2::<TNodeNumber>::construct::<JSCallReducerAssemblerReduceStringPrototypeSliceClosure_3>(
                            t_3.p(),
                            JSCallReducerAssemblerReduceStringPrototypeSliceClosure_3 {
                                this_: this,
                                start_smi: &raw mut start_smi,
                                length: &raw mut length,
                            },
                        );
                        t_3.live()
                    },
                )),
            )
        };
        // {from} is always in non-negative Smi range, but our typer cannot figure
        // that out yet.
        let mut from = Self::type_guard_unsigned_small(this, TNode::<Object>::from_t_node_number(from_untyped));
        let to_untyped: TNodeNumber = {
            rt::temp!(t, JSGraphAssemblerIfBuilder1Boolean);
            rt::temp!(t_2, function_2<TNodeNumber>);
            rt::temp!(t_3, function_2<TNodeNumber>);
            JSGraphAssembler::select_if::<Union<Smi, HeapNumber>>(
                t.p(),
                this as *mut JSGraphAssembler,
                JSGraphAssembler::number_less_than(this as *mut JSGraphAssembler, end_smi, zero),
            );
            JSGraphAssemblerIfBuilder1Boolean::value_2::<{ PHI_MACHINE_REPRESENTATION_OF_NUMBER as u8 }>(
                JSGraphAssemblerIfBuilder1Boolean::expect_false(JSGraphAssemblerIfBuilder1Boolean::else_(
                    JSGraphAssemblerIfBuilder1Boolean::then(t.live(), {
                        function_2::<TNodeNumber>::construct::<JSCallReducerAssemblerReduceStringPrototypeSliceClosure_4>(
                            t_2.p(),
                            JSCallReducerAssemblerReduceStringPrototypeSliceClosure_4 {
                                this_: this,
                                length: &raw mut length,
                                end_smi: &raw mut end_smi,
                                zero: &raw mut zero,
                            },
                        );
                        t_2.live()
                    }),
                    {
                        function_2::<TNodeNumber>::construct::<JSCallReducerAssemblerReduceStringPrototypeSliceClosure_5>(
                            t_3.p(),
                            JSCallReducerAssemblerReduceStringPrototypeSliceClosure_5 {
                                this_: this,
                                end_smi: &raw mut end_smi,
                                length: &raw mut length,
                            },
                        );
                        t_3.live()
                    },
                )),
            )
        };
        // {to} is always in non-negative Smi range, but our typer cannot figure that
        // out yet.
        let mut to = Self::type_guard_unsigned_small(this, TNode::<Object>::from_t_node_number(to_untyped));
        {
            rt::temp!(t, JSGraphAssemblerIfBuilder1<String, Boolean>);
            rt::temp!(t_2, function_2<TNode<String>>);
            rt::temp!(t_3, function_2<TNode<String>>);
            JSGraphAssembler::select_if::<String>(
                t.p(),
                this as *mut JSGraphAssembler,
                JSGraphAssembler::number_less_than(
                    this as *mut JSGraphAssembler,
                    TNodeNumber::from_t_node_smi(from),
                    TNodeNumber::from_t_node_smi(to),
                ),
            );
            JSGraphAssemblerIfBuilder1::<String, Boolean>::value_2::<{ PHI_MACHINE_REPRESENTATION_OF_STRING as u8 }>(
                JSGraphAssemblerIfBuilder1::<String, Boolean>::expect_true(
                    JSGraphAssemblerIfBuilder1::<String, Boolean>::else_(
                        JSGraphAssemblerIfBuilder1::<String, Boolean>::then(t.live(), {
                            function_2::<TNode<String>>::construct::<
                                JSCallReducerAssemblerReduceStringPrototypeSliceClosure_6,
                            >(
                                t_2.p(),
                                JSCallReducerAssemblerReduceStringPrototypeSliceClosure_6 {
                                    this_: this,
                                    receiver_string: &raw mut receiver_string,
                                    from: &raw mut from,
                                    to: &raw mut to,
                                },
                            );
                            t_2.live()
                        }),
                        {
                            function_2::<TNode<String>>::construct::<
                                JSCallReducerAssemblerReduceStringPrototypeSliceClosure_9,
                            >(
                                t_3.p(), JSCallReducerAssemblerReduceStringPrototypeSliceClosure_9 { this_: this }
                            );
                            t_3.live()
                        },
                    ),
                ),
            )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssemblerReduceStringPrototypeSliceClosure_7 {
    pub this_: *mut JSCallReducerAssembler,
}

impl JSCallReducerAssemblerReduceStringPrototypeSliceClosure_7 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<String> {
        JSGraphAssembler::empty_string_constant((*this).this_ as *mut JSGraphAssembler)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssemblerReduceStringPrototypeSliceClosure {
    pub this_: *mut JSCallReducerAssembler,
    pub receiver_string: *mut TNode<String>,
    pub length: *mut TNodeNumber,
    pub m: *mut FloatMatcher<f64, { IrOpcodeValue::NumberConstant as u32 }>,
}

impl JSCallReducerAssemblerReduceStringPrototypeSliceClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<String> {
        JSGraphAssembler::string_from_single_char_code(
            (*this).this_ as *mut JSGraphAssembler,
            TNodeNumber::unchecked_cast(JSGraphAssembler::string_char_code_at(
                (*this).this_ as *mut JSGraphAssembler,
                *(*this).receiver_string,
                GraphAssembler::type_guard::<Union<Smi, HeapNumber>>(
                    (*this).this_ as *mut GraphAssembler,
                    Type::unsigned32(),
                    JSGraphAssembler::number_add(
                        (*this).this_ as *mut JSGraphAssembler,
                        *(*this).length,
                        TNodeNumber::unchecked_cast((*(*this).m).base.base.node()),
                    ),
                ),
            )),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssemblerReduceStringPrototypeSliceClosure_8 {
    pub length: *mut TNodeNumber,
}

impl JSCallReducerAssemblerReduceStringPrototypeSliceClosure_8 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNodeNumber { *(*this).length }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssemblerReduceStringPrototypeSliceClosure_10 {
    pub this_: *mut JSCallReducerAssembler,
    pub end: *mut TNode<Object>,
}

impl JSCallReducerAssemblerReduceStringPrototypeSliceClosure_10 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Smi> {
        JSCallReducerAssembler::check_smi((*this).this_, *(*this).end)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssemblerReduceStringPrototypeSliceClosure_2 {
    pub this_: *mut JSCallReducerAssembler,
    pub length: *mut TNodeNumber,
    pub start_smi: *mut TNodeNumber,
    pub zero: *mut TNodeNumber,
}

impl JSCallReducerAssemblerReduceStringPrototypeSliceClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNodeNumber {
        JSGraphAssembler::number_max(
            (*this).this_ as *mut JSGraphAssembler,
            JSGraphAssembler::number_add((*this).this_ as *mut JSGraphAssembler, *(*this).length, *(*this).start_smi),
            *(*this).zero,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssemblerReduceStringPrototypeSliceClosure_3 {
    pub this_: *mut JSCallReducerAssembler,
    pub start_smi: *mut TNodeNumber,
    pub length: *mut TNodeNumber,
}

impl JSCallReducerAssemblerReduceStringPrototypeSliceClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNodeNumber {
        JSGraphAssembler::number_min((*this).this_ as *mut JSGraphAssembler, *(*this).start_smi, *(*this).length)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssemblerReduceStringPrototypeSliceClosure_4 {
    pub this_: *mut JSCallReducerAssembler,
    pub length: *mut TNodeNumber,
    pub end_smi: *mut TNodeNumber,
    pub zero: *mut TNodeNumber,
}

impl JSCallReducerAssemblerReduceStringPrototypeSliceClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNodeNumber {
        JSGraphAssembler::number_max(
            (*this).this_ as *mut JSGraphAssembler,
            JSGraphAssembler::number_add((*this).this_ as *mut JSGraphAssembler, *(*this).length, *(*this).end_smi),
            *(*this).zero,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssemblerReduceStringPrototypeSliceClosure_5 {
    pub this_: *mut JSCallReducerAssembler,
    pub end_smi: *mut TNodeNumber,
    pub length: *mut TNodeNumber,
}

impl JSCallReducerAssemblerReduceStringPrototypeSliceClosure_5 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNodeNumber {
        JSGraphAssembler::number_min((*this).this_ as *mut JSGraphAssembler, *(*this).end_smi, *(*this).length)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssemblerReduceStringPrototypeSliceClosure_6 {
    pub this_: *mut JSCallReducerAssembler,
    pub receiver_string: *mut TNode<String>,
    pub from: *mut TNode<Smi>,
    pub to: *mut TNode<Smi>,
}

impl JSCallReducerAssemblerReduceStringPrototypeSliceClosure_6 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<String> {
        JSGraphAssembler::string_substring(
            (*this).this_ as *mut JSGraphAssembler,
            *(*this).receiver_string,
            TNodeNumber::from_t_node_smi(*(*this).from),
            TNodeNumber::from_t_node_smi(*(*this).to),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssemblerReduceStringPrototypeSliceClosure_9 {
    pub this_: *mut JSCallReducerAssembler,
}

impl JSCallReducerAssemblerReduceStringPrototypeSliceClosure_9 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<String> {
        JSGraphAssembler::empty_string_constant((*this).this_ as *mut JSGraphAssembler)
    }
}

impl selftest_selection::Call<TNode<String>, 0> for JSCallReducerAssemblerReduceStringPrototypeSliceClosure_7 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<String> {
        JSCallReducerAssemblerReduceStringPrototypeSliceClosure_7::call(this)
    }
}

impl selftest_selection::Call<TNode<String>, 0> for JSCallReducerAssemblerReduceStringPrototypeSliceClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<String> {
        JSCallReducerAssemblerReduceStringPrototypeSliceClosure::call(this)
    }
}

impl selftest_selection::Call<TNodeNumber, 0> for JSCallReducerAssemblerReduceStringPrototypeSliceClosure_8 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNodeNumber {
        JSCallReducerAssemblerReduceStringPrototypeSliceClosure_8::call(this)
    }
}

impl selftest_selection::Call<TNode<Smi>, 0> for JSCallReducerAssemblerReduceStringPrototypeSliceClosure_10 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Smi> {
        JSCallReducerAssemblerReduceStringPrototypeSliceClosure_10::call(this)
    }
}

impl selftest_selection::Call<TNodeNumber, 0> for JSCallReducerAssemblerReduceStringPrototypeSliceClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNodeNumber {
        JSCallReducerAssemblerReduceStringPrototypeSliceClosure_2::call(this)
    }
}

impl selftest_selection::Call<TNodeNumber, 0> for JSCallReducerAssemblerReduceStringPrototypeSliceClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNodeNumber {
        JSCallReducerAssemblerReduceStringPrototypeSliceClosure_3::call(this)
    }
}

impl selftest_selection::Call<TNodeNumber, 0> for JSCallReducerAssemblerReduceStringPrototypeSliceClosure_4 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNodeNumber {
        JSCallReducerAssemblerReduceStringPrototypeSliceClosure_4::call(this)
    }
}

impl selftest_selection::Call<TNodeNumber, 0> for JSCallReducerAssemblerReduceStringPrototypeSliceClosure_5 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNodeNumber {
        JSCallReducerAssemblerReduceStringPrototypeSliceClosure_5::call(this)
    }
}

impl selftest_selection::Call<TNode<String>, 0> for JSCallReducerAssemblerReduceStringPrototypeSliceClosure_6 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<String> {
        JSCallReducerAssemblerReduceStringPrototypeSliceClosure_6::call(this)
    }
}

impl selftest_selection::Call<TNode<String>, 0> for JSCallReducerAssemblerReduceStringPrototypeSliceClosure_9 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<String> {
        JSCallReducerAssemblerReduceStringPrototypeSliceClosure_9::call(this)
    }
}

impl JSCallReducerAssembler {
    pub unsafe fn reduce_js_call_math_min_max_with_array_like(this: *mut Self, builtin: Builtin) -> TNode<Object> {
        let n = JSCallNodeBaseVtable::<999>::new(Self::node_ptr(this));
        let arguments_list = JSCallOrConstructNode::argument(&raw const n.base, 0);
        rt::local!(GraphAssemblerLabel0, call_builtin = GraphAssembler::make_label(this as *mut GraphAssembler));
        let mut done = rt::room!(GraphAssemblerLabel<1>);
        GraphAssembler::make_label_machine_representation(
            &raw mut done,
            this as *mut GraphAssembler,
            MachineRepresentation::Tagged,
        );
        // Check if {arguments_list} is a JSArray.
        GraphAssembler::goto_if_2(
            this as *mut GraphAssembler,
            JSGraphAssembler::object_is_smi(this as *mut JSGraphAssembler, arguments_list).to_node_ptr(),
            call_builtin,
        );
        let arguments_list_map = JSGraphAssembler::load_field::<Map>(
            this as *mut JSGraphAssembler,
            &AccessBuilder::for_map(
                WriteBarrierKind::MapWriteBarrier,
                StrongAlias::<SharedFlagTag, bool>::from_move(false),
            ),
            TNode::<HeapObject>::unchecked_cast(arguments_list.to_node_ptr()),
        );
        let arguments_list_instance_type = JSGraphAssembler::load_field::<Union<Smi, HeapNumber>>(
            this as *mut JSGraphAssembler,
            &AccessBuilder::for_map_instance_type(),
            TNode::<HeapObject>::from_t_node_map(arguments_list_map),
        );
        let check_instance_type = JSGraphAssembler::number_equal(
            this as *mut JSGraphAssembler,
            arguments_list_instance_type,
            JSGraphAssembler::number_constant(this as *mut JSGraphAssembler, instance_types::JS_ARRAY_TYPE as f64),
        );
        GraphAssembler::goto_if_not_node(this as *mut GraphAssembler, check_instance_type.to_node_ptr(), call_builtin);
        // Check if {arguments_list} has PACKED_DOUBLE_ELEMENTS.
        let arguments_list_elements_kind = Self::load_map_elements_kind(this, arguments_list_map);
        let check_element_kind = JSGraphAssembler::number_equal(
            this as *mut JSGraphAssembler,
            arguments_list_elements_kind,
            JSGraphAssembler::number_constant(
                this as *mut JSGraphAssembler,
                ElementsKind::PACKED_DOUBLE_ELEMENTS as u8 as f64,
            ),
        );
        GraphAssembler::goto_if_not_node(this as *mut GraphAssembler, check_element_kind.to_node_ptr(), call_builtin);
        // If {arguments_list} is a JSArray with PACKED_DOUBLE_ELEMENTS, calculate the
        // result with inlined loop.
        let array_arguments_list = TNode::<JSArray>::unchecked_cast(arguments_list.to_node_ptr());
        GraphAssembler::goto::<TNode<Object>>(
            this as *mut GraphAssembler,
            &raw mut done,
            if builtin == builtin::MathMax {
                JSGraphAssembler::double_array_max(this as *mut JSGraphAssembler, array_arguments_list)
            } else {
                JSGraphAssembler::double_array_min(this as *mut JSGraphAssembler, array_arguments_list)
            },
        );
        // Otherwise, call BuiltinMathMin/Max as usual.
        GraphAssembler::bind::<0, Array0_2<*mut Node>, Array0<MachineRepresentation, 1>>(
            this as *mut GraphAssembler,
            call_builtin,
        );
        let call = Self::copy_node(this);
        let p = JSCallNodeBaseVtable::<999>::parameters(&raw const n);
        // Set SpeculationMode to DisallowSpeculation to avoid infinite
        // recursion.
        NodeProperties::change_op(
            call.to_node_ptr(),
            JSOperatorBuilder::call_with_array_like(
                JSGraphAssembler::javascript(this as *const JSGraphAssembler),
                CallParameters::frequency(p),
                CallParameters::feedback(p),
                SpeculationMode::DisallowSpeculation,
                CallParameters::feedback_relation(p),
            ),
        );
        GraphAssembler::goto::<TNode<Object>>(this as *mut GraphAssembler, &raw mut done, call);
        GraphAssembler::bind::<1, array<*mut Node, 1>, array<MachineRepresentation, 1>>(
            this as *mut GraphAssembler,
            &raw mut done,
        );
        <GraphAssemblerLabel<1>>::phi_at::<Object>(&raw mut done, 0)
    }
}

impl IteratingArrayBuiltinReducerAssembler {
    pub unsafe fn reduce_array_prototype_at(
        this: *mut Self,
        maps: *mut ZoneVector<MapRef>,
        needs_fallback_builtin_call: bool,
    ) -> TNode<Object> {
        let mut receiver = JSCallReducerAssembler::receiver_input_as::<JSArray>(this as *const JSCallReducerAssembler);
        let mut index = JSCallReducerAssembler::argument_or_zero_if_undefined(this as *mut JSCallReducerAssembler, 0);
        let mut index_num =
            TNodeNumber::from_t_node_smi(JSCallReducerAssembler::check_smi(this as *mut JSCallReducerAssembler, index));
        let elements = Self::load_elements(this, TNode::<JSObject>::from_t_node_js_array(receiver));
        let receiver_map = TNode::<Map>::unchecked_cast(JSGraphAssembler::load_field_node(
            this as *mut JSGraphAssembler,
            &AccessBuilder::for_map(
                WriteBarrierKind::MapWriteBarrier,
                StrongAlias::<SharedFlagTag, bool>::from_move(false),
            ),
            receiver.to_node_ptr(),
        ));
        let mut out = rt::room!(GraphAssemblerLabel<1>);
        GraphAssembler::make_label_machine_representation(
            &raw mut out,
            this as *mut GraphAssembler,
            MachineRepresentation::Tagged,
        );
        for map in rt::values(ZoneVector::<MapRef>::begin(maps), ZoneVector::<MapRef>::end(maps)) {
            rt::local!(
                GraphAssemblerLabel0,
                correct_map_label = GraphAssembler::make_label(this as *mut GraphAssembler)
            );
            rt::local!(GraphAssemblerLabel0, wrong_map_label = GraphAssembler::make_label(this as *mut GraphAssembler));
            let is_map_equal = JSGraphAssembler::reference_equal(
                this as *mut JSGraphAssembler,
                TNode::<Object>::from_t_node_map(receiver_map),
                JSGraphAssembler::constant(this as *mut JSGraphAssembler, map.base.base),
            );
            GraphAssembler::branch(
                this as *mut GraphAssembler,
                is_map_equal.to_node_ptr(),
                correct_map_label,
                wrong_map_label,
            );
            GraphAssembler::bind::<0, Array0_2<*mut Node>, Array0<MachineRepresentation, 1>>(
                this as *mut GraphAssembler,
                correct_map_label,
            );
            let mut length = TNodeNumber::from_t_node_smi(Self::load_js_array_length(
                this,
                receiver,
                MapRef::elements_kind(&raw const map),
            ));
            // If index is less than 0, then subtract from length.
            let cond = JSGraphAssembler::number_less_than(
                this as *mut JSGraphAssembler,
                index_num,
                JSGraphAssembler::zero_constant(this as *mut JSGraphAssembler),
            );
            // Most common usage should be .at(-1)
            let mut real_index_num: TNodeNumber = {
                rt::temp!(t, JSGraphAssemblerIfBuilder1Boolean);
                rt::temp!(t_2, function_2<TNodeNumber>);
                rt::temp!(t_3, function_2<TNodeNumber>);
                JSGraphAssembler::select_if::<Union<Smi, HeapNumber>>(t.p(), this as *mut JSGraphAssembler, cond);
                JSGraphAssemblerIfBuilder1Boolean::value_2::<{ PHI_MACHINE_REPRESENTATION_OF_NUMBER as u8 }>(
                    JSGraphAssemblerIfBuilder1Boolean::expect_true(JSGraphAssemblerIfBuilder1Boolean::else_(
                        JSGraphAssemblerIfBuilder1Boolean::then(t.live(), {
                            function_2::<TNodeNumber>::construct::<
                                IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure,
                            >(
                                t_2.p(),
                                IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure {
                                    this_: this,
                                    length: &raw mut length,
                                    index_num: &raw mut index_num,
                                },
                            );
                            t_2.live()
                        }),
                        {
                            function_2::<TNodeNumber>::construct::<
                                IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure_3,
                            >(
                                t_3.p(),
                                IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure_3 {
                                    index_num: &raw mut index_num,
                                },
                            );
                            t_3.live()
                        },
                    )),
                )
            };
            // Bound checking.
            GraphAssembler::goto_if::<TNode<Undefined>>(
                this as *mut GraphAssembler,
                JSGraphAssembler::number_less_than(
                    this as *mut JSGraphAssembler,
                    real_index_num,
                    JSGraphAssembler::zero_constant(this as *mut JSGraphAssembler),
                )
                .to_node_ptr(),
                &raw mut out,
                JSGraphAssembler::undefined_constant(this as *mut JSGraphAssembler),
            );
            GraphAssembler::goto_if_not::<TNode<Undefined>>(
                this as *mut GraphAssembler,
                JSGraphAssembler::number_less_than(this as *mut JSGraphAssembler, real_index_num, length).to_node_ptr(),
                &raw mut out,
                JSGraphAssembler::undefined_constant(this as *mut JSGraphAssembler),
            );
            if FlagValues::TURBO_TYPER_HARDENING.to_bool() {
                real_index_num = JSCallReducerAssembler::check_bounds(
                    this as *mut JSCallReducerAssembler,
                    TNode::<Object>::from_t_node_number(real_index_num),
                    length,
                    FlagsBytecodeGraphBuilderFlag::from_flag(check_bounds_flag::ABORT_ON_OUT_OF_BOUNDS),
                );
            }
            // Retrieving element at index.
            let mut element = JSGraphAssembler::load_element(
                this as *mut JSGraphAssembler,
                &AccessBuilder::for_fixed_array_element_with_kind(MapRef::elements_kind(&raw const map)),
                TNode::<HeapObject>::from_t_node_fixed_array_base(elements),
                real_index_num,
            );
            if is_holey_elements_kind(MapRef::elements_kind(&raw const map)) {
                // This case is needed in particular for HOLEY_DOUBLE_ELEMENTS: raw
                // doubles are stored in the FixedDoubleArray, and need to be converted to
                // HeapNumber or to Smi so that this function can return an Object. The
                // automatic converstion performed by
                // RepresentationChanger::get_tagged_representation_for does not handle
                // holes, so we convert manually a potential hole here.
                element = JSCallReducerAssembler::convert_hole_to_undefined(
                    this as *mut JSCallReducerAssembler,
                    element,
                    MapRef::elements_kind(&raw const map),
                );
            }
            GraphAssembler::goto::<TNode<Object>>(this as *mut GraphAssembler, &raw mut out, element);
            GraphAssembler::bind::<0, Array0_2<*mut Node>, Array0<MachineRepresentation, 1>>(
                this as *mut GraphAssembler,
                wrong_map_label,
            );
        }
        if needs_fallback_builtin_call {
            let mut n = JSCallNodeBaseVtable::<997>::new(JSCallReducerAssembler::node_ptr(
                this as *const JSCallReducerAssembler,
            ));
            let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
            // We set SpeculationMode to DisallowSpeculation to avoid infinite
            // recursion on the node we're creating (since, after all, it's calling
            // Array.Prototype.at).
            let mut op = JSOperatorBuilder::call(
                JSGraphAssembler::javascript(this as *const JSGraphAssembler),
                JSCallOrConstructNode::arity_for_argc(1) as usize,
                CallParameters::frequency(p),
                CallParameters::feedback(p),
                ConvertReceiverMode::NotNullOrUndefined,
                SpeculationMode::DisallowSpeculation,
                CallFeedbackRelation::Target,
            );
            let mut fallback_builtin =
                Node::input_at(JSCallReducerAssembler::node_ptr(this as *const JSCallReducerAssembler), 0);
            let res: TNode<Object> = {
                rt::temp!(t, function_2<TNode<Object>>);
                function_2::<TNode<Object>>::construct::<
                    IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure_2,
                >(
                    t.p(),
                    IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure_2 {
                        this_: this,
                        op: &raw mut op,
                        fallback_builtin: &raw mut fallback_builtin,
                        receiver: &raw mut receiver,
                        index: &raw mut index,
                        n: &raw mut n,
                    },
                );
                JSGraphAssembler::may_throw(this as *mut JSGraphAssembler, t.live())
            };
            GraphAssembler::goto::<TNode<Object>>(this as *mut GraphAssembler, &raw mut out, res);
        } else {
            GraphAssembler::goto::<TNode<Undefined>>(
                this as *mut GraphAssembler,
                &raw mut out,
                JSGraphAssembler::undefined_constant(this as *mut JSGraphAssembler),
            );
        }
        GraphAssembler::bind::<1, array<*mut Node, 1>, array<MachineRepresentation, 1>>(
            this as *mut GraphAssembler,
            &raw mut out,
        );
        <GraphAssemblerLabel<1>>::phi_at::<Object>(&raw mut out, 0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure {
    pub this_: *mut IteratingArrayBuiltinReducerAssembler,
    pub length: *mut TNodeNumber,
    pub index_num: *mut TNodeNumber,
}

impl IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNodeNumber {
        JSGraphAssembler::number_add((*this).this_ as *mut JSGraphAssembler, *(*this).length, *(*this).index_num)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure_3 {
    pub index_num: *mut TNodeNumber,
}

impl IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNodeNumber { *(*this).index_num }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure_2 {
    pub this_: *mut IteratingArrayBuiltinReducerAssembler,
    pub op: *mut *const Operator,
    pub fallback_builtin: *mut *mut Node,
    pub receiver: *mut TNode<JSArray>,
    pub index: *mut TNode<Object>,
    pub n: *mut JSCallNodeBaseVtable<997>,
}

impl IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> {
        GraphAssembler::add_node::<Object>(
            (*this).this_ as *mut GraphAssembler,
            TFGraph::new_node_js_array(
                GraphAssembler::graph((*this).this_ as *const GraphAssembler),
                *(*this).op,
                *(*this).fallback_builtin,
                *(*this).receiver,
                *(*this).index,
                JSCallOrConstructNode::feedback_vector((*this).n as *const JSCallOrConstructNode),
                JSCallReducerAssembler::context_input((*this).this_ as *const JSCallReducerAssembler),
                (*(*this).n).base.base.frame_state(),
                GraphAssembler::effect((*this).this_ as *const GraphAssembler),
                GraphAssembler::control((*this).this_ as *const GraphAssembler),
            ),
        )
    }
}

impl selftest_selection::Call<TNodeNumber, 0> for IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNodeNumber {
        IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure::call(this)
    }
}

impl selftest_selection::Call<TNodeNumber, 0> for IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNodeNumber {
        IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure_3::call(this)
    }
}

impl selftest_selection::Call<TNode<Object>, 0>
    for IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure_2
{
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Object> {
        IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure_2::call(this)
    }
}

impl IteratingArrayBuiltinReducerAssembler {
    pub unsafe fn reduce_array_prototype_push(this: *mut Self, inference: *mut MapInference) -> TNodeNumber {
        let num_push_arguments = JSCallReducerAssembler::argument_count(this as *const JSCallReducerAssembler);
        let receiver_maps = MapInference::get_maps(inference);
        rt::object!(SmallVector<MachineRepresentation, 4>, argument_reps = <SmallVector<MachineRepresentation, 4>>::construct_5());
        rt::object!(SmallVector<*mut Node, 4>, argument_nodes = <SmallVector<*mut Node, 4>>::construct_5());
        for i in 0..num_push_arguments {
            <SmallVector<MachineRepresentation, 4>>::push_back_2(argument_reps, MachineRepresentation::Tagged);
            <SmallVector<*mut Node, 4>>::push_back(
                argument_nodes,
                JSCallReducerAssembler::argument(this as *const JSCallReducerAssembler, i).to_node_ptr(),
            );
        }
        let mut receiver = JSCallReducerAssembler::receiver_input_as::<JSArray>(this as *const JSCallReducerAssembler);
        let receiver_map = JSGraphAssembler::load_map(
            this as *mut JSGraphAssembler,
            TNode::<HeapObject>::from_t_node_js_array(receiver),
        );
        let mut double_label = rt::room!(GraphAssemblerLabel4294967295);
        {
            rt::temp!(t, SmallVector<MachineRepresentation, 4>);
            <SmallVector<MachineRepresentation, 4>>::construct_copy_machine_representation(t.p(), argument_reps);
            GraphAssembler::make_label_machine_representation_small_vector(
                &raw mut double_label,
                this as *mut GraphAssembler,
                t.live(),
            );
        }
        let _double_label = rt::guard(&raw mut double_label);
        let mut smi_label = rt::room!(GraphAssemblerLabel4294967295);
        {
            rt::temp!(t, SmallVector<MachineRepresentation, 4>);
            <SmallVector<MachineRepresentation, 4>>::construct_copy_machine_representation(t.p(), argument_reps);
            GraphAssembler::make_label_machine_representation_small_vector(
                &raw mut smi_label,
                this as *mut GraphAssembler,
                t.live(),
            );
        }
        let _smi_label = rt::guard(&raw mut smi_label);
        let mut object_label = rt::room!(GraphAssemblerLabel4294967295);
        {
            rt::temp!(t, SmallVector<MachineRepresentation, 4>);
            <SmallVector<MachineRepresentation, 4>>::construct_copy_machine_representation(t.p(), argument_reps);
            GraphAssembler::make_label_machine_representation_small_vector(
                &raw mut object_label,
                this as *mut GraphAssembler,
                t.live(),
            );
        }
        let _object_label = rt::guard(&raw mut object_label);
        let mut i: usize = 0;
        while i < (*receiver_maps).size() {
            let map = (*receiver_maps).index(i);
            let kind = MapRef::elements_kind(&raw const map);
            if i < (*receiver_maps).size().wrapping_sub(1) {
                let is_map_equal = JSGraphAssembler::reference_equal(
                    this as *mut JSGraphAssembler,
                    TNode::<Object>::from_t_node_map(receiver_map),
                    JSGraphAssembler::constant(this as *mut JSGraphAssembler, map.base.base),
                );
                if is_double_elements_kind(kind) {
                    {
                        rt::temp!(t, SmallVector<*mut Node, 4>);
                        GraphAssembler::goto_if_graph_assembler_dynamic_label(
                            this as *mut GraphAssembler,
                            is_map_equal.to_node_ptr(),
                            &raw mut double_label,
                            {
                                <SmallVector<*mut Node, 4>>::construct_copy::<{ INLINE_SIZE_4 }>(t.p(), argument_nodes);
                                t.live()
                            },
                        );
                    }
                } else if is_smi_elements_kind(kind) {
                    {
                        rt::temp!(t, SmallVector<*mut Node, 4>);
                        GraphAssembler::goto_if_graph_assembler_dynamic_label(
                            this as *mut GraphAssembler,
                            is_map_equal.to_node_ptr(),
                            &raw mut smi_label,
                            {
                                <SmallVector<*mut Node, 4>>::construct_copy::<{ INLINE_SIZE_4 }>(t.p(), argument_nodes);
                                t.live()
                            },
                        );
                    }
                } else {
                    {
                        rt::temp!(t, SmallVector<*mut Node, 4>);
                        GraphAssembler::goto_if_graph_assembler_dynamic_label(
                            this as *mut GraphAssembler,
                            is_map_equal.to_node_ptr(),
                            &raw mut object_label,
                            {
                                <SmallVector<*mut Node, 4>>::construct_copy::<{ INLINE_SIZE_4 }>(t.p(), argument_nodes);
                                t.live()
                            },
                        );
                    }
                }
            } else if is_double_elements_kind(kind) {
                {
                    rt::temp!(t, SmallVector<*mut Node, 4>);
                    <SmallVector<*mut Node, 4>>::construct_copy::<{ INLINE_SIZE_4 }>(t.p(), argument_nodes);
                    GraphAssembler::goto_node_ptr_small_vector(
                        this as *mut GraphAssembler,
                        &raw mut double_label,
                        t.live(),
                    );
                }
            } else if is_smi_elements_kind(kind) {
                {
                    rt::temp!(t, SmallVector<*mut Node, 4>);
                    <SmallVector<*mut Node, 4>>::construct_copy::<{ INLINE_SIZE_4 }>(t.p(), argument_nodes);
                    GraphAssembler::goto_node_ptr_small_vector(
                        this as *mut GraphAssembler,
                        &raw mut smi_label,
                        t.live(),
                    );
                }
            } else {
                {
                    rt::temp!(t, SmallVector<*mut Node, 4>);
                    <SmallVector<*mut Node, 4>>::construct_copy::<{ INLINE_SIZE_4 }>(t.p(), argument_nodes);
                    GraphAssembler::goto_node_ptr_small_vector(
                        this as *mut GraphAssembler,
                        &raw mut object_label,
                        t.live(),
                    );
                }
            }
            i += 1;
        }
        let mut return_label = rt::room!(GraphAssemblerLabel<1>);
        GraphAssembler::make_label_machine_representation(
            &raw mut return_label,
            this as *mut GraphAssembler,
            MachineRepresentation::Tagged,
        );
        let build_array_push = ReduceArrayPrototypePushClosure {
            this_: this,
            receiver: &raw mut receiver,
            num_push_arguments: &raw const num_push_arguments,
            return_label: &raw mut return_label,
        };
        if GraphAssemblerLabel4294967295::is_used(&raw const double_label) {
            GraphAssembler::bind::<0xffffffff, SmallVector<*mut Node, 4>, SmallVector<MachineRepresentation, 4>>(
                this as *mut GraphAssembler,
                &raw mut double_label,
            );
            rt::object!(
                SmallVector<*mut Node, 1>,
                push_arguments = <SmallVector<*mut Node, 1>>::construct_with_size::<{ INLINE_SIZE_1 }>(
                    num_push_arguments as usize,
                    rt::zeroed!(allocator<*mut Node>)
                )
            );
            for i in 0..num_push_arguments {
                let mut value = JSCallReducerAssembler::check_number(
                    this as *mut JSCallReducerAssembler,
                    TNode::<Object>::unchecked_cast(GraphAssemblerLabel4294967295::phi_at_2(
                        &raw mut double_label,
                        i as usize,
                    )),
                )
                .to_node_ptr();
                // Make sure we do not store signaling NaNs into double arrays.
                value = GraphAssembler::add_node::<Union<Smi, HeapNumber>>(
                    this as *mut GraphAssembler,
                    TFGraph::new_node_operator_node(
                        GraphAssembler::graph(this as *const GraphAssembler),
                        SimplifiedOperatorBuilder::number_silence_nan(
                            JSGraphAssembler::simplified(this as *mut JSGraphAssembler),
                            SilenceNanMode::SilenceUndefined,
                        ),
                        value,
                    ),
                )
                .to_node_ptr();
                *<SmallVector<*mut Node, 1>>::index(push_arguments, i as usize) = value;
            }
            ReduceArrayPrototypePushClosure::call(
                &raw const build_array_push,
                ElementsKind::PACKED_DOUBLE_ELEMENTS,
                push_arguments,
            );
        }
        if GraphAssemblerLabel4294967295::is_used(&raw const smi_label) {
            GraphAssembler::bind::<0xffffffff, SmallVector<*mut Node, 4>, SmallVector<MachineRepresentation, 4>>(
                this as *mut GraphAssembler,
                &raw mut smi_label,
            );
            rt::object!(
                SmallVector<*mut Node, 4>,
                push_arguments = <SmallVector<*mut Node, 4>>::construct_with_size::<{ INLINE_SIZE_4 }>(
                    num_push_arguments as usize,
                    rt::zeroed!(allocator<*mut Node>)
                )
            );
            for i in 0..num_push_arguments {
                let mut value = JSCallReducerAssembler::check_smi(
                    this as *mut JSCallReducerAssembler,
                    TNode::<Object>::unchecked_cast(GraphAssemblerLabel4294967295::phi_at_2(
                        &raw mut smi_label,
                        i as usize,
                    )),
                )
                .to_node_ptr();
                *<SmallVector<*mut Node, 4>>::index(push_arguments, i as usize) = value;
            }
            {
                rt::temp!(t, SmallVector<*mut Node, 4>);
                <SmallVector<*mut Node, 4>>::construct_copy::<{ INLINE_SIZE_4 }>(t.p(), push_arguments);
                GraphAssembler::goto_node_ptr_small_vector(
                    this as *mut GraphAssembler,
                    &raw mut object_label,
                    t.live(),
                );
            }
        }
        if GraphAssemblerLabel4294967295::is_used(&raw const object_label) {
            GraphAssembler::bind::<0xffffffff, SmallVector<*mut Node, 4>, SmallVector<MachineRepresentation, 4>>(
                this as *mut GraphAssembler,
                &raw mut object_label,
            );
            rt::object!(
                SmallVector<*mut Node, 1>,
                push_arguments = <SmallVector<*mut Node, 1>>::construct_with_size::<{ INLINE_SIZE_1 }>(
                    num_push_arguments as usize,
                    rt::zeroed!(allocator<*mut Node>)
                )
            );
            for i in 0..num_push_arguments {
                *<SmallVector<*mut Node, 1>>::index(push_arguments, i as usize) =
                    GraphAssemblerLabel4294967295::phi_at_2(&raw mut object_label, i as usize);
            }
            ReduceArrayPrototypePushClosure::call(
                &raw const build_array_push,
                ElementsKind::PACKED_ELEMENTS,
                push_arguments,
            );
        }
        GraphAssembler::bind::<1, array<*mut Node, 1>, array<MachineRepresentation, 1>>(
            this as *mut GraphAssembler,
            &raw mut return_label,
        );
        TNodeNumber::unchecked_cast(<GraphAssemblerLabel<1>>::phi_at_2(&raw mut return_label, 0))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceArrayPrototypePushClosure {
    pub this_: *mut IteratingArrayBuiltinReducerAssembler,
    pub receiver: *mut TNode<JSArray>,
    pub num_push_arguments: *const i32,
    pub return_label: *mut GraphAssemblerLabel<1>,
}

impl ReduceArrayPrototypePushClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, kind: ElementsKind, push_arguments: *mut SmallVector<*mut Node, 1>) {
        // Only support PACKED_ELEMENTS and PACKED_DOUBLE_ELEMENTS, as "markers" of
        // what the elements array is (a FixedArray or FixedDoubleArray).
        // Load the "length" property of the {receiver}.
        let length =
            IteratingArrayBuiltinReducerAssembler::load_js_array_length((*this).this_, *(*this).receiver, kind);
        let mut return_value = TNodeNumber::from_t_node_smi(length);
        // Check if we have any {values} to push.
        if *(*this).num_push_arguments > 0 {
            // Compute the resulting "length" of the {receiver}.
            return_value = JSGraphAssembler::number_add(
                (*this).this_ as *mut JSGraphAssembler,
                TNodeNumber::from_t_node_smi(length),
                JSGraphAssembler::number_constant(
                    (*this).this_ as *mut JSGraphAssembler,
                    *(*this).num_push_arguments as f64,
                ),
            );
            let new_length = return_value;
            // Load the elements backing store of the {receiver}.
            let mut elements = IteratingArrayBuiltinReducerAssembler::load_elements(
                (*this).this_,
                TNode::<JSObject>::from_t_node_js_array(*(*this).receiver),
            );
            let elements_length =
                IteratingArrayBuiltinReducerAssembler::load_fixed_array_base_length((*this).this_, elements);
            elements = JSGraphAssembler::maybe_grow_fast_elements(
                (*this).this_ as *mut JSGraphAssembler,
                kind,
                JSCallReducerAssembler::feedback((*this).this_ as *const JSCallReducerAssembler),
                *(*this).receiver,
                elements,
                JSGraphAssembler::number_add(
                    (*this).this_ as *mut JSGraphAssembler,
                    TNodeNumber::from_t_node_smi(length),
                    JSGraphAssembler::number_constant(
                        (*this).this_ as *mut JSGraphAssembler,
                        (*(*this).num_push_arguments).wrapping_sub(1) as f64,
                    ),
                ),
                TNodeNumber::from_t_node_smi(elements_length),
            );
            // Update the JSArray::length field. Since this is observable,
            // there must be no other check after this.
            IteratingArrayBuiltinReducerAssembler::store_js_array_length(
                (*this).this_,
                *(*this).receiver,
                new_length,
                kind,
            );
            // Append the {values} to the {elements}.
            for i in 0..*(*this).num_push_arguments {
                IteratingArrayBuiltinReducerAssembler::store_fixed_array_base_element(
                    (*this).this_,
                    elements,
                    JSGraphAssembler::number_add(
                        (*this).this_ as *mut JSGraphAssembler,
                        TNodeNumber::from_t_node_smi(length),
                        JSGraphAssembler::number_constant((*this).this_ as *mut JSGraphAssembler, i as f64),
                    ),
                    TNode::<Object>::unchecked_cast(*<SmallVector<*mut Node, 1>>::index(push_arguments, i as usize)),
                    kind,
                );
            }
        }
        GraphAssembler::goto::<TNodeNumber>((*this).this_ as *mut GraphAssembler, (*this).return_label, return_value);
    }
}

// ---- Array.prototype.sort inline insertion sort
// --------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SortFrameStateParams {
    pub jsgraph: *mut JSGraph,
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
pub unsafe fn sort_continue_from_snapshot_eager_frame_state(params: *const SortFrameStateParams) -> FrameState {
    let mut checkpoint_params: [*mut Node; 4] = [
        (*params).receiver.to_node_ptr(),
        (*params).comparefn.to_node_ptr(),
        (*params).temp_array.to_node_ptr(),
        (*params).original_length.to_node_ptr(),
    ];
    create_java_script_builtin_continuation_frame_state(
        (*params).jsgraph,
        (*params).shared,
        builtin::ArraySortContinueFromSnapshotEagerDeoptContinuation,
        (*params).target.to_node_ptr(),
        (*params).context.to_node_ptr(),
        &raw mut checkpoint_params as *const *mut Node,
        arraysize_2!(checkpoint_params),
        (*params).outer_frame_state.base.base.to_node_ptr(),
        ContinuationFrameStateMode::EAGER,
    )
}

pub unsafe fn sort_continue_from_snapshot_lazy_frame_state(params: *const SortFrameStateParams) -> FrameState {
    let mut checkpoint_params: [*mut Node; 4] = [
        (*params).receiver.to_node_ptr(),
        (*params).comparefn.to_node_ptr(),
        (*params).temp_array.to_node_ptr(),
        (*params).original_length.to_node_ptr(),
    ];
    create_java_script_builtin_continuation_frame_state(
        (*params).jsgraph,
        (*params).shared,
        builtin::ArraySortContinueFromSnapshotLazyDeoptContinuation,
        (*params).target.to_node_ptr(),
        (*params).context.to_node_ptr(),
        &raw mut checkpoint_params as *const *mut Node,
        arraysize_2!(checkpoint_params),
        (*params).outer_frame_state.base.base.to_node_ptr(),
        ContinuationFrameStateMode::LAZY,
    )
}

// ---- Array.prototype.forEach
// --------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForEachFrameStateParams {
    pub jsgraph: *mut JSGraph,
    pub shared: SharedFunctionInfoRef,
    pub context: TNode<Context>,
    pub target: TNode<Object>,
    pub outer_frame_state: FrameState,
    pub receiver: TNode<Object>,
    pub callback: TNode<Object>,
    pub this_arg: TNode<Object>,
    pub original_length: TNode<Object>,
}

pub unsafe fn for_each_loop_lazy_frame_state(params: *const ForEachFrameStateParams, k: TNode<Object>) -> FrameState {
    let builtin = builtin::ArrayForEachLoopLazyDeoptContinuation;
    let mut checkpoint_params: [*mut Node; 5] = [
        (*params).receiver.to_node_ptr(),
        (*params).callback.to_node_ptr(),
        (*params).this_arg.to_node_ptr(),
        k.to_node_ptr(),
        (*params).original_length.to_node_ptr(),
    ];
    create_java_script_builtin_continuation_frame_state(
        (*params).jsgraph,
        (*params).shared,
        builtin,
        (*params).target.to_node_ptr(),
        (*params).context.to_node_ptr(),
        &raw mut checkpoint_params as *const *mut Node,
        arraysize_2!(checkpoint_params),
        (*params).outer_frame_state.base.base.to_node_ptr(),
        ContinuationFrameStateMode::LAZY,
    )
}

pub unsafe fn for_each_loop_eager_frame_state(params: *const ForEachFrameStateParams, k: TNode<Object>) -> FrameState {
    let builtin = builtin::ArrayForEachLoopEagerDeoptContinuation;
    let mut checkpoint_params: [*mut Node; 5] = [
        (*params).receiver.to_node_ptr(),
        (*params).callback.to_node_ptr(),
        (*params).this_arg.to_node_ptr(),
        k.to_node_ptr(),
        (*params).original_length.to_node_ptr(),
    ];
    create_java_script_builtin_continuation_frame_state(
        (*params).jsgraph,
        (*params).shared,
        builtin,
        (*params).target.to_node_ptr(),
        (*params).context.to_node_ptr(),
        &raw mut checkpoint_params as *const *mut Node,
        arraysize_2!(checkpoint_params),
        (*params).outer_frame_state.base.base.to_node_ptr(),
        ContinuationFrameStateMode::EAGER,
    )
}

impl IteratingArrayBuiltinReducerAssembler {
    pub unsafe fn reduce_array_prototype_for_each(
        this: *mut Self,
        mut inference: *mut MapInference,
        has_stability_dependency: bool,
        mut kind: ElementsKind,
        shared: SharedFunctionInfoRef,
    ) -> TNode<Object> {
        let outer_frame_state = JSCallReducerAssembler::frame_state_input(this as *const JSCallReducerAssembler);
        let context = JSCallReducerAssembler::context_input(this as *const JSCallReducerAssembler);
        let target = JSCallReducerAssembler::target_input(this as *const JSCallReducerAssembler);
        let mut receiver = JSCallReducerAssembler::receiver_input_as::<JSArray>(this as *const JSCallReducerAssembler);
        let mut fncallback = JSCallReducerAssembler::argument_or_undefined(this as *mut JSCallReducerAssembler, 0);
        let mut this_arg = JSCallReducerAssembler::argument_or_undefined(this as *mut JSCallReducerAssembler, 1);
        let original_length = TNodeNumber::from_t_node_smi(Self::load_js_array_length(this, receiver, kind));
        let mut frame_state_params = ForEachFrameStateParams {
            jsgraph: JSGraphAssembler::jsgraph(this as *const JSGraphAssembler),
            shared,
            context,
            target,
            outer_frame_state,
            receiver: TNode::<Object>::from_t_node_js_array(receiver),
            callback: fncallback,
            this_arg,
            original_length: TNode::<Object>::from_t_node_number(original_length),
        };
        JSCallReducerAssembler::throw_if_not_callable(
            this as *mut JSCallReducerAssembler,
            fncallback,
            for_each_loop_lazy_frame_state(
                &raw const frame_state_params,
                TNode::<Object>::from_t_node_number(JSGraphAssembler::zero_constant(this as *mut JSGraphAssembler)),
            ),
        );
        {
            rt::temp!(t, ForBuilder0);
            rt::temp!(t_2, function<*const __policy_storage, *mut TNodeNumber>);
            JSCallReducerAssembler::for_zero_until(t.p(), this as *mut JSCallReducerAssembler, original_length);
            ForBuilder0::do_(t.live(), {
                function::<*const __policy_storage, *mut TNodeNumber>::construct::<ReduceArrayPrototypeForEachClosure>(
                    t_2.p(),
                    ReduceArrayPrototypeForEachClosure {
                        this_: this,
                        frame_state_params: &raw mut frame_state_params,
                        inference: &raw mut inference,
                        has_stability_dependency: &raw const has_stability_dependency,
                        kind: &raw mut kind,
                        receiver: &raw mut receiver,
                        fncallback: &raw mut fncallback,
                        this_arg: &raw mut this_arg,
                    },
                );
                t_2.live()
            });
        }
        TNode::from_t_node_undefined(JSGraphAssembler::undefined_constant(this as *mut JSGraphAssembler))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceArrayPrototypeForEachClosure {
    pub this_: *mut IteratingArrayBuiltinReducerAssembler,
    pub frame_state_params: *mut ForEachFrameStateParams,
    pub inference: *mut *mut MapInference,
    pub has_stability_dependency: *const bool,
    pub kind: *mut ElementsKind,
    pub receiver: *mut TNode<JSArray>,
    pub fncallback: *mut TNode<Object>,
    pub this_arg: *mut TNode<Object>,
}

impl ReduceArrayPrototypeForEachClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, mut k: TNodeNumber) {
        GraphAssembler::checkpoint(
            (*this).this_ as *mut GraphAssembler,
            for_each_loop_eager_frame_state((*this).frame_state_params, TNode::<Object>::from_t_node_number(k)),
        );
        // Deopt if the map has changed during the iteration.
        JSCallReducerAssembler::maybe_insert_map_checks(
            (*this).this_ as *mut JSCallReducerAssembler,
            *(*this).inference,
            *(*this).has_stability_dependency,
        );
        let mut element = TNode::<Object>::new();
        let mut t = IteratingArrayBuiltinReducerAssembler::safe_load_element(
            (*this).this_,
            *(*this).kind,
            *(*this).receiver,
            k,
        );
        TupleObjectTNodeRefNumber::assign_pair(
            &mut tie::<*mut TNodeNumber, *mut TNode<Object>>(&raw mut k, &raw mut element),
            &raw mut t,
        );
        rt::local!(
            GraphAssemblerLabel0,
            continue_label = GraphAssembler::make_label((*this).this_ as *mut GraphAssembler)
        );
        element = IteratingArrayBuiltinReducerAssembler::maybe_skip_hole_object(
            (*this).this_,
            element,
            *(*this).kind,
            continue_label,
        );
        let next_k = JSGraphAssembler::number_add(
            (*this).this_ as *mut JSGraphAssembler,
            k,
            JSGraphAssembler::one_constant((*this).this_ as *mut JSGraphAssembler),
        );
        JSCallReducerAssembler::js_call3(
            (*this).this_ as *mut JSCallReducerAssembler,
            *(*this).fncallback,
            *(*this).this_arg,
            element,
            TNode::<Object>::from_t_node_number(k),
            TNode::<Object>::from_t_node_js_array(*(*this).receiver),
            for_each_loop_lazy_frame_state((*this).frame_state_params, TNode::<Object>::from_t_node_number(next_k)),
        );
        GraphAssembler::goto_graph_assembler_label((*this).this_ as *mut GraphAssembler, continue_label);
        GraphAssembler::bind::<0, Array0_2<*mut Node>, Array0<MachineRepresentation, 1>>(
            (*this).this_ as *mut GraphAssembler,
            continue_label,
        );
    }
}

impl Call<TNodeNumber, ()> for ReduceArrayPrototypeForEachClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, k: TNodeNumber) { ReduceArrayPrototypeForEachClosure::call(this, k) }
}

impl IteratingArrayBuiltinReducerAssembler {
    pub unsafe fn reduce_array_prototype_sort(
        this: *mut Self,
        inference: *mut MapInference,
        has_stability_dependency: bool,
        mut kind: ElementsKind,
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
        let mut outer_frame_state = JSCallReducerAssembler::frame_state_input(this as *const JSCallReducerAssembler);
        let context = JSCallReducerAssembler::context_input(this as *const JSCallReducerAssembler);
        let target = JSCallReducerAssembler::target_input(this as *const JSCallReducerAssembler);
        let mut receiver = JSCallReducerAssembler::receiver_input_as::<JSArray>(this as *const JSCallReducerAssembler);
        let mut comparefn = JSCallReducerAssembler::argument_or_undefined(this as *mut JSCallReducerAssembler, 0);
        let mut original_length = TNodeNumber::from_t_node_smi(Self::load_js_array_length(this, receiver, kind));
        // Branch: fast path vs slow path.
        rt::local!(GraphAssemblerLabel0, slow_label = GraphAssembler::make_deferred_label(this as *mut GraphAssembler));
        rt::local!(GraphAssemblerLabel0, done_label = GraphAssembler::make_label(this as *mut GraphAssembler));
        // length > MAX_INLINE_SORT_SIZE -> slow path.
        GraphAssembler::goto_if_2(
            this as *mut GraphAssembler,
            JSGraphAssembler::number_less_than(
                this as *mut JSGraphAssembler,
                JSGraphAssembler::number_constant(this as *mut JSGraphAssembler, MAX_INLINE_SORT_SIZE as f64),
                original_length,
            )
            .to_node_ptr(),
            slow_label,
        );
        if FlagValues::TURBO_TYPER_HARDENING.to_bool() {
            original_length = JSCallReducerAssembler::check_bounds(
                this as *mut JSCallReducerAssembler,
                TNode::<Object>::from_t_node_number(original_length),
                JSGraphAssembler::number_constant(
                    this as *mut JSGraphAssembler,
                    (JSArray::MAX_INLINE_SORT_LENGTH + 1) as f64,
                ),
                FlagsBytecodeGraphBuilderFlag::from_flag(check_bounds_flag::ABORT_ON_OUT_OF_BOUNDS),
            );
        }
        // Fast path: inline insertion sort on a temporary FixedArray.
        {
            // Allocate a temporary FixedArray of MAX_INLINE_SORT_SIZE.  We always
            // allocate the max size so that the allocation is constant-sized.
            let fixed_array_map =
                JSHeapBroker::fixed_array_map(JSGraphAssembler::broker(this as *const JSGraphAssembler));
            let mut ab = AllocationBuilder::new(
                JSGraphAssembler::jsgraph(this as *const JSGraphAssembler),
                JSGraphAssembler::broker(this as *const JSGraphAssembler),
                GraphAssembler::effect(this as *const GraphAssembler).base.to_node_ptr(),
                GraphAssembler::control(this as *const GraphAssembler).base.to_node_ptr(),
            );
            check!(
                AllocationBuilder::can_allocate_array(
                    &raw mut ab,
                    MAX_INLINE_SORT_SIZE,
                    fixed_array_map,
                    AllocationType::Young
                ),
                c"ab.CanAllocateArray(kMaxInlineSortSize, fixed_array_map)"
            );
            AllocationBuilder::allocate_array(
                &raw mut ab,
                MAX_INLINE_SORT_SIZE,
                fixed_array_map,
                AllocationType::Young,
            );
            for k in 0..MAX_INLINE_SORT_SIZE {
                AllocationBuilder::store(
                    &raw mut ab,
                    &AccessBuilder::for_fixed_array_slot(k as usize, WriteBarrierKind::FullWriteBarrier),
                    JSGraph::zero_constant(JSGraphAssembler::jsgraph(this as *const JSGraphAssembler)).to_node_ptr(),
                );
            }
            let mut temp_array = TNode::<FixedArray>::unchecked_cast(AllocationBuilder::finish(&raw mut ab));
            GraphAssembler::initialize_effect_control(
                this as *mut GraphAssembler,
                temp_array.to_node_ptr(),
                GraphAssembler::control(this as *const GraphAssembler).base.to_node_ptr(),
            );
            // Deopt frame state params: temp_array (the snapshot) and original_length
            // are threaded through every continuation point so the continuation
            // builtin can hand the snapshot to the generic PowerSort tail.
            let frame_state_params = SortFrameStateParams {
                jsgraph: JSGraphAssembler::jsgraph(this as *const JSGraphAssembler),
                shared,
                context,
                target,
                outer_frame_state,
                receiver: TNode::<Object>::from_t_node_js_array(receiver),
                comparefn,
                temp_array: TNode::<Object>::from_t_node_fixed_array(temp_array),
                original_length: TNode::<Object>::from_t_node_number(original_length),
            };
            // Copy-in: temp_array[k] = elements[k] for k in [0, length).
            // No CheckBounds needed: k in [0, length) and the receiver's length is
            // original_length (no callbacks have run yet).
            let mut element_access = AccessBuilder::for_fixed_array_element_with_kind(kind);
            let mut elements = Self::load_elements(this, TNode::<JSObject>::from_t_node_js_array(receiver));
            // For PACKED_ELEMENTS the receiver may contain Undefined values, which
            // CompareArrayElements (ECMA-262 23.1.3.30) special-cases by sorting to
            // the end without invoking the comparator -- semantics the inlined
            // insertion sort cannot implement.  Deopt during the copy-in if we see
            // any; the deopt resumes at the .sort call site and the generic builtin
            // (which compacts Undefineds before sorting) handles it correctly.
            // PACKED_SMI_ELEMENTS cannot hold Undefined, so the check is omitted.
            let check_undefined = !is_smi_elements_kind(kind);
            {
                rt::temp!(t, ForBuilder0);
                rt::temp!(t_2, function<*const __policy_storage, *mut TNodeNumber>);
                JSCallReducerAssembler::for_zero_until(t.p(), this as *mut JSCallReducerAssembler, original_length);
                ForBuilder0::do_(t.live(), {
                    function::<*const __policy_storage, *mut TNodeNumber>::construct::<
                        IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure_2,
                    >(
                        t_2.p(),
                        IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure_2 {
                            this_: this,
                            element_access: &raw mut element_access,
                            elements: &raw mut elements,
                            check_undefined: &raw const check_undefined,
                            temp_array: &raw mut temp_array,
                        },
                    );
                    t_2.live()
                });
            }
            // Outer loop: for (i = 1; i < length; i++).
            rt::local!(GraphAssemblerLabel0, outer_exit = GraphAssembler::make_label(this as *mut GraphAssembler));
            {
                rt::object!(outer_scope = GraphAssemblerLoopScope::construct(this as *mut GraphAssembler));
                let outer_header = GraphAssemblerLoopScope::loop_header_label(outer_scope);
                rt::local!(GraphAssemblerLabel0, outer_body = GraphAssembler::make_label(this as *mut GraphAssembler));
                GraphAssembler::goto::<TNodeNumber>(
                    this as *mut GraphAssembler,
                    outer_header,
                    JSGraphAssembler::one_constant(this as *mut JSGraphAssembler),
                );
                GraphAssembler::bind::<1, array<*mut Node, 1>, array<MachineRepresentation, 1>>(
                    this as *mut GraphAssembler,
                    outer_header,
                );
                let mut i = <GraphAssemblerLabel<1>>::phi_at::<Union<Smi, HeapNumber>>(outer_header, 0);
                if !(*V8_FLAGS.p()).turbo_loop_variable.to_bool() {
                    // Without loop variable analysis, Turbofan's typer is unable to
                    // derive a sufficiently precise type here. This is not a soundness
                    // problem, but triggers graph verification errors. So we only
                    // insert the type_guard if necessary.
                    i = TNodeNumber::unchecked_cast(
                        GraphAssembler::type_guard::<Union<Smi, HeapNumber>>(
                            this as *mut GraphAssembler,
                            Type::unsigned_small(),
                            i,
                        )
                        .to_node_ptr(),
                    );
                }
                GraphAssembler::branch_with_hint_node(
                    this as *mut GraphAssembler,
                    JSGraphAssembler::number_less_than(this as *mut JSGraphAssembler, i, original_length).to_node_ptr(),
                    outer_body,
                    outer_exit,
                    BranchHint::None,
                );
                GraphAssembler::bind::<0, Array0_2<*mut Node>, Array0<MachineRepresentation, 1>>(
                    this as *mut GraphAssembler,
                    outer_body,
                );
                // Load pivot = temp_array[i].
                let pivot = JSGraphAssembler::load_element(
                    this as *mut JSGraphAssembler,
                    &raw const element_access,
                    TNode::<HeapObject>::from_t_node_fixed_array(temp_array),
                    i,
                );
                // Inner loop: j = i-1 downto 0.
                rt::local!(
                    GraphAssemblerLabel0,
                    inner_exit = GraphAssembler::make_deferred_label(this as *mut GraphAssembler)
                );
                {
                    rt::object!(inner_scope = GraphAssemblerLoopScope::construct(this as *mut GraphAssembler));
                    let inner_header = GraphAssemblerLoopScope::loop_header_label(inner_scope);
                    let j_init = JSGraphAssembler::number_add(
                        this as *mut JSGraphAssembler,
                        i,
                        JSGraphAssembler::number_constant(this as *mut JSGraphAssembler, -1.0),
                    );
                    GraphAssembler::goto::<TNodeNumber>(this as *mut GraphAssembler, inner_header, j_init);
                    GraphAssembler::bind::<1, array<*mut Node, 1>, array<MachineRepresentation, 1>>(
                        this as *mut GraphAssembler,
                        inner_header,
                    );
                    let mut j = <GraphAssemblerLabel<1>>::phi_at::<Union<Smi, HeapNumber>>(inner_header, 0);
                    if !(*V8_FLAGS.p()).turbo_loop_variable.to_bool() {
                        // Without loop variable analysis, Turbofan's typer is unable to
                        // derive a sufficiently precise type here. This is not a
                        // soundness problem, but triggers graph verification errors. So
                        // we only insert the type_guard if necessary.  signed_small (not
                        // unsigned_small) because j can be -1 transiently before the
                        // j < 0 exit below.
                        j = TNodeNumber::unchecked_cast(
                            GraphAssembler::type_guard::<Union<Smi, HeapNumber>>(
                                this as *mut GraphAssembler,
                                Type::signed_small(),
                                j,
                            )
                            .to_node_ptr(),
                        );
                    }
                    // Exit when j < 0 (pivot belongs at index 0).
                    GraphAssembler::goto_if_with_hint_branch_hint(
                        this as *mut GraphAssembler,
                        JSGraphAssembler::number_less_than(
                            this as *mut JSGraphAssembler,
                            j,
                            JSGraphAssembler::zero_constant(this as *mut JSGraphAssembler),
                        )
                        .to_node_ptr(),
                        inner_exit,
                        BranchHint::None,
                    );
                    // Load elem = temp_array[j].
                    let elem = JSGraphAssembler::load_element(
                        this as *mut JSGraphAssembler,
                        &raw const element_access,
                        TNode::<HeapObject>::from_t_node_fixed_array(temp_array),
                        j,
                    );
                    // Lowering the call can add eager deopts on its inputs, e.g. argument
                    // conversions for an inlined Wasm comparefn.  Earlier comparefn calls
                    // may have had side effects, so these deopts must not resume before
                    // the sort.
                    GraphAssembler::checkpoint(
                        this as *mut GraphAssembler,
                        sort_continue_from_snapshot_eager_frame_state(&raw const frame_state_params),
                    );
                    let comparefn_this = TNode::<Object>::from_t_node_undefined(JSGraphAssembler::undefined_constant(
                        this as *mut JSGraphAssembler,
                    ));
                    let cmp_result = JSCallReducerAssembler::js_call2(
                        this as *mut JSCallReducerAssembler,
                        comparefn,
                        comparefn_this,
                        pivot,
                        elem,
                        sort_continue_from_snapshot_lazy_frame_state(&raw const frame_state_params),
                    );
                    // Re-establish dominating frame state after js_call for
                    // speculative_to_number below.  Hoisting this Checkpoint out of the
                    // loop is unsafe: the js_call's effect chain wipes the dominating
                    // frame state, and Turboshaft's graph builder DCHECKs that a
                    // dominating frame state exists for speculative_to_number.
                    GraphAssembler::checkpoint(
                        this as *mut GraphAssembler,
                        sort_continue_from_snapshot_eager_frame_state(&raw const frame_state_params),
                    );
                    // Convert comparefn result to a number.
                    let cmp_num = JSCallReducerAssembler::speculative_to_number(
                        this as *mut JSCallReducerAssembler,
                        cmp_result,
                        NumberOperationHint::NumberOrOddball,
                    );
                    // If cmp >= 0: insertion point found; exit.
                    GraphAssembler::goto_if_not_node(
                        this as *mut GraphAssembler,
                        JSGraphAssembler::number_less_than(
                            this as *mut JSGraphAssembler,
                            cmp_num,
                            JSGraphAssembler::zero_constant(this as *mut JSGraphAssembler),
                        )
                        .to_node_ptr(),
                        inner_exit,
                    );
                    // cmp < 0: shift elem right: temp_array[j+1] = elem.
                    let gap = JSGraphAssembler::number_add(
                        this as *mut JSGraphAssembler,
                        j,
                        JSGraphAssembler::one_constant(this as *mut JSGraphAssembler),
                    );
                    JSGraphAssembler::store_element(
                        this as *mut JSGraphAssembler,
                        &raw const element_access,
                        temp_array.to_node_ptr(),
                        gap.to_node_ptr(),
                        elem.to_node_ptr(),
                    );
                    // Store pivot at temp_array[j] to keep temp_array a valid
                    // permutation of the original elements at every cmp call boundary.
                    // The next iteration reads temp_array[j-1], so overwriting [j] is
                    // benign; on inner-loop exit pivot is at temp_array[j_exit + 1].
                    JSGraphAssembler::store_element(
                        this as *mut JSGraphAssembler,
                        &raw const element_access,
                        temp_array.to_node_ptr(),
                        j.to_node_ptr(),
                        pivot.to_node_ptr(),
                    );
                    // j--
                    GraphAssembler::goto::<TNodeNumber>(
                        this as *mut GraphAssembler,
                        inner_header,
                        JSGraphAssembler::number_add(
                            this as *mut JSGraphAssembler,
                            j,
                            JSGraphAssembler::number_constant(this as *mut JSGraphAssembler, -1.0),
                        ),
                    );
                }
                GraphAssembler::bind::<0, Array0_2<*mut Node>, Array0<MachineRepresentation, 1>>(
                    this as *mut GraphAssembler,
                    inner_exit,
                );
                // i++
                GraphAssembler::goto::<TNodeNumber>(
                    this as *mut GraphAssembler,
                    outer_header,
                    JSGraphAssembler::number_add(
                        this as *mut JSGraphAssembler,
                        i,
                        JSGraphAssembler::one_constant(this as *mut JSGraphAssembler),
                    ),
                );
            }
            GraphAssembler::bind::<0, Array0_2<*mut Node>, Array0<MachineRepresentation, 1>>(
                this as *mut GraphAssembler,
                outer_exit,
            );
            // Guard: comparefn side effects may have changed the receiver's map or
            // length.  Check once here before the copy-back (the sort loop only
            // touches the temp array, so in-loop checks are unnecessary).
            GraphAssembler::checkpoint(
                this as *mut GraphAssembler,
                sort_continue_from_snapshot_eager_frame_state(&raw const frame_state_params),
            );
            JSCallReducerAssembler::maybe_insert_map_checks(
                this as *mut JSCallReducerAssembler,
                inference,
                has_stability_dependency,
            );
            let current_length = TNodeNumber::from_t_node_smi(Self::load_js_array_length(this, receiver, kind));
            JSGraphAssembler::check_if(
                this as *mut JSGraphAssembler,
                JSGraphAssembler::number_equal(this as *mut JSGraphAssembler, current_length, original_length)
                    .to_node_ptr(),
                DeoptimizeReason::ArrayLengthChanged,
                JSCallReducerAssembler::feedback(this as *const JSCallReducerAssembler),
            );
            // Re-load the elements pointer: comparefn may have grown/shrunk the
            // backing store via push/pop, replacing receiver.elements.  The map and
            // length checks above don't catch a same-length push-then-pop sequence.
            let mut writable_elements = Self::load_elements(this, TNode::<JSObject>::from_t_node_js_array(receiver));
            // Ensure the elements backing store isn't COW before we write into it.
            // Array literals share a COW FixedArray; writing back without copying it
            // first would corrupt every other invocation of the literal site.
            // FixedDoubleArray has no COW form, so PACKED_DOUBLE is exempt.
            if is_smi_or_object_elements_kind(kind) {
                writable_elements = GraphAssembler::add_node::<FixedArrayBase>(
                    this as *mut GraphAssembler,
                    TFGraph::new_node_t_node_effect::<JSArray, FixedArrayBase>(
                        GraphAssembler::graph(this as *const GraphAssembler),
                        SimplifiedOperatorBuilder::ensure_writable_fast_elements(JSGraphAssembler::simplified(
                            this as *mut JSGraphAssembler,
                        )),
                        receiver,
                        writable_elements,
                        GraphAssembler::effect(this as *const GraphAssembler),
                        GraphAssembler::control(this as *const GraphAssembler),
                    ),
                );
            }
            // Copy-back: elements[k] = temp_array[k] for k in [0, length).
            {
                rt::temp!(t, ForBuilder0);
                rt::temp!(t_2, function<*const __policy_storage, *mut TNodeNumber>);
                JSCallReducerAssembler::for_zero_until(t.p(), this as *mut JSCallReducerAssembler, original_length);
                ForBuilder0::do_(t.live(), {
                    function::<*const __policy_storage, *mut TNodeNumber>::construct::<
                        IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure_3,
                    >(
                        t_2.p(),
                        IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure_3 {
                            this_: this,
                            element_access: &raw mut element_access,
                            temp_array: &raw mut temp_array,
                            writable_elements: &raw mut writable_elements,
                            kind: &raw mut kind,
                        },
                    );
                    t_2.live()
                });
            }
            GraphAssembler::goto_graph_assembler_label(this as *mut GraphAssembler, done_label);
        }
        // Slow path: call the generic sort builtin.
        GraphAssembler::bind::<0, Array0_2<*mut Node>, Array0<MachineRepresentation, 1>>(
            this as *mut GraphAssembler,
            slow_label,
        );
        let mut n =
            JSCallNodeBaseVtable::<997>::new(JSCallReducerAssembler::node_ptr(this as *const JSCallReducerAssembler));
        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
        // Use DisallowSpeculation so JSCallReducer does not re-reduce this
        // call, avoiding infinite recursion.
        let mut op = JSOperatorBuilder::call(
            JSGraphAssembler::javascript(this as *const JSGraphAssembler),
            JSCallOrConstructNode::arity_for_argc(1) as usize,
            CallParameters::frequency(p),
            CallParameters::feedback(p),
            ConvertReceiverMode::NotNullOrUndefined,
            SpeculationMode::DisallowSpeculation,
            CallFeedbackRelation::Target,
        );
        let mut sort_builtin =
            Node::input_at(JSCallReducerAssembler::node_ptr(this as *const JSCallReducerAssembler), 0);
        {
            rt::temp!(t, function_2<TNode<Object>>);
            function_2::<TNode<Object>>::construct::<
                IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure,
            >(
                t.p(),
                IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure {
                    this_: this,
                    op: &raw mut op,
                    sort_builtin: &raw mut sort_builtin,
                    receiver: &raw mut receiver,
                    comparefn: &raw mut comparefn,
                    n: &raw mut n,
                    outer_frame_state: &raw mut outer_frame_state,
                },
            );
            JSGraphAssembler::may_throw(this as *mut JSGraphAssembler, t.live());
        }
        GraphAssembler::goto_graph_assembler_label(this as *mut GraphAssembler, done_label);
        GraphAssembler::bind::<0, Array0_2<*mut Node>, Array0<MachineRepresentation, 1>>(
            this as *mut GraphAssembler,
            done_label,
        );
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
pub struct IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure_2 {
    pub this_: *mut IteratingArrayBuiltinReducerAssembler,
    pub element_access: *mut ElementAccess,
    pub elements: *mut TNode<FixedArrayBase>,
    pub check_undefined: *const bool,
    pub temp_array: *mut TNode<FixedArray>,
}

impl IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, mut k: TNodeNumber) {
        if !(*V8_FLAGS.p()).turbo_loop_variable.to_bool() {
            // Without loop variable analysis, Turbofan's typer is unable to
            // derive a sufficiently precise type here. This is not a soundness
            // problem, but triggers graph verification errors. So we only
            // insert the type_guard if necessary.
            k = TNodeNumber::unchecked_cast(
                GraphAssembler::type_guard::<Union<Smi, HeapNumber>>(
                    (*this).this_ as *mut GraphAssembler,
                    Type::unsigned_small(),
                    k,
                )
                .to_node_ptr(),
            );
        }
        let element = JSGraphAssembler::load_element(
            (*this).this_ as *mut JSGraphAssembler,
            (*this).element_access,
            TNode::<HeapObject>::from_t_node_fixed_array_base(*(*this).elements),
            k,
        );
        if *(*this).check_undefined {
            JSGraphAssembler::check_if(
                (*this).this_ as *mut JSGraphAssembler,
                JSGraphAssembler::boolean_not(
                    (*this).this_ as *mut JSGraphAssembler,
                    JSGraphAssembler::is_undefined((*this).this_ as *mut JSGraphAssembler, element).to_node_ptr(),
                ),
                DeoptimizeReason::HoleOrUndefined,
                JSCallReducerAssembler::feedback((*this).this_ as *const JSCallReducerAssembler),
            );
        }
        JSGraphAssembler::store_element(
            (*this).this_ as *mut JSGraphAssembler,
            (*this).element_access,
            (*(*this).temp_array).to_node_ptr(),
            k.to_node_ptr(),
            element.to_node_ptr(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure_3 {
    pub this_: *mut IteratingArrayBuiltinReducerAssembler,
    pub element_access: *mut ElementAccess,
    pub temp_array: *mut TNode<FixedArray>,
    pub writable_elements: *mut TNode<FixedArrayBase>,
    pub kind: *mut ElementsKind,
}

impl IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, mut k: TNodeNumber) {
        if !(*V8_FLAGS.p()).turbo_loop_variable.to_bool() {
            // Without loop variable analysis, Turbofan's typer is unable to
            // derive a sufficiently precise type here. This is not a soundness
            // problem, but triggers graph verification errors. So we only
            // insert the type_guard if necessary.
            k = TNodeNumber::unchecked_cast(
                GraphAssembler::type_guard::<Union<Smi, HeapNumber>>(
                    (*this).this_ as *mut GraphAssembler,
                    Type::unsigned_small(),
                    k,
                )
                .to_node_ptr(),
            );
        }
        let val = JSGraphAssembler::load_element(
            (*this).this_ as *mut JSGraphAssembler,
            (*this).element_access,
            TNode::<HeapObject>::from_t_node_fixed_array(*(*this).temp_array),
            k,
        );
        IteratingArrayBuiltinReducerAssembler::store_fixed_array_base_element(
            (*this).this_,
            *(*this).writable_elements,
            k,
            val,
            *(*this).kind,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure {
    pub this_: *mut IteratingArrayBuiltinReducerAssembler,
    pub op: *mut *const Operator,
    pub sort_builtin: *mut *mut Node,
    pub receiver: *mut TNode<JSArray>,
    pub comparefn: *mut TNode<Object>,
    pub n: *mut JSCallNodeBaseVtable<997>,
    pub outer_frame_state: *mut FrameState,
}

impl IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> {
        GraphAssembler::add_node::<Object>(
            (*this).this_ as *mut GraphAssembler,
            TFGraph::new_node_js_array(
                GraphAssembler::graph((*this).this_ as *const GraphAssembler),
                *(*this).op,
                *(*this).sort_builtin,
                *(*this).receiver,
                *(*this).comparefn,
                JSCallOrConstructNode::feedback_vector((*this).n as *const JSCallOrConstructNode),
                JSCallReducerAssembler::context_input((*this).this_ as *const JSCallReducerAssembler),
                *(*this).outer_frame_state,
                GraphAssembler::effect((*this).this_ as *const GraphAssembler),
                GraphAssembler::control((*this).this_ as *const GraphAssembler),
            ),
        )
    }
}

impl Call<TNodeNumber, ()> for IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, k: TNodeNumber) {
        IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure_2::call(this, k)
    }
}

impl Call<TNodeNumber, ()> for IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self, k: TNodeNumber) {
        IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure_3::call(this, k)
    }
}

impl selftest_selection::Call<TNode<Object>, 0>
    for IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Object> {
        IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure::call(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceFrameStateParams {
    pub jsgraph: *mut JSGraph,
    pub shared: SharedFunctionInfoRef,
    pub direction: ArrayReduceDirection,
    pub context: TNode<Context>,
    pub target: TNode<Object>,
    pub outer_frame_state: FrameState,
}

pub unsafe fn reduce_pre_loop_lazy_frame_state(
    params: *const ReduceFrameStateParams,
    receiver: TNode<Object>,
    callback: TNode<Object>,
    k: TNode<Object>,
    original_length: TNodeNumber,
) -> FrameState {
    let builtin: Builtin = if matches!((*params).direction, ArrayReduceDirection::Left) {
        builtin::ArrayReduceLoopLazyDeoptContinuation
    } else {
        builtin::ArrayReduceRightLoopLazyDeoptContinuation
    };
    let mut checkpoint_params: [*mut Node; 4] =
        [receiver.to_node_ptr(), callback.to_node_ptr(), k.to_node_ptr(), original_length.to_node_ptr()];
    create_java_script_builtin_continuation_frame_state(
        (*params).jsgraph,
        (*params).shared,
        builtin,
        (*params).target.to_node_ptr(),
        (*params).context.to_node_ptr(),
        &raw mut checkpoint_params as *const *mut Node,
        arraysize_2!(checkpoint_params),
        (*params).outer_frame_state.base.base.to_node_ptr(),
        ContinuationFrameStateMode::LAZY,
    )
}

pub unsafe fn reduce_pre_loop_eager_frame_state(
    params: *const ReduceFrameStateParams,
    receiver: TNode<Object>,
    callback: TNode<Object>,
    original_length: TNodeNumber,
) -> FrameState {
    let builtin: Builtin = if matches!((*params).direction, ArrayReduceDirection::Left) {
        builtin::ArrayReducePreLoopEagerDeoptContinuation
    } else {
        builtin::ArrayReduceRightPreLoopEagerDeoptContinuation
    };
    let mut checkpoint_params: [*mut Node; 3] =
        [receiver.to_node_ptr(), callback.to_node_ptr(), original_length.to_node_ptr()];
    create_java_script_builtin_continuation_frame_state(
        (*params).jsgraph,
        (*params).shared,
        builtin,
        (*params).target.to_node_ptr(),
        (*params).context.to_node_ptr(),
        &raw mut checkpoint_params as *const *mut Node,
        arraysize_2!(checkpoint_params),
        (*params).outer_frame_state.base.base.to_node_ptr(),
        ContinuationFrameStateMode::EAGER,
    )
}

pub unsafe fn reduce_loop_lazy_frame_state(
    params: *const ReduceFrameStateParams,
    receiver: TNode<Object>,
    callback: TNode<Object>,
    k: TNode<Object>,
    original_length: TNodeNumber,
) -> FrameState {
    let builtin: Builtin = if matches!((*params).direction, ArrayReduceDirection::Left) {
        builtin::ArrayReduceLoopLazyDeoptContinuation
    } else {
        builtin::ArrayReduceRightLoopLazyDeoptContinuation
    };
    let mut checkpoint_params: [*mut Node; 4] =
        [receiver.to_node_ptr(), callback.to_node_ptr(), k.to_node_ptr(), original_length.to_node_ptr()];
    create_java_script_builtin_continuation_frame_state(
        (*params).jsgraph,
        (*params).shared,
        builtin,
        (*params).target.to_node_ptr(),
        (*params).context.to_node_ptr(),
        &raw mut checkpoint_params as *const *mut Node,
        arraysize_2!(checkpoint_params),
        (*params).outer_frame_state.base.base.to_node_ptr(),
        ContinuationFrameStateMode::LAZY,
    )
}

pub unsafe fn reduce_loop_eager_frame_state(
    params: *const ReduceFrameStateParams,
    receiver: TNode<Object>,
    callback: TNode<Object>,
    k: TNode<Object>,
    original_length: TNodeNumber,
    accumulator: TNode<Object>,
) -> FrameState {
    let builtin: Builtin = if matches!((*params).direction, ArrayReduceDirection::Left) {
        builtin::ArrayReduceLoopEagerDeoptContinuation
    } else {
        builtin::ArrayReduceRightLoopEagerDeoptContinuation
    };
    let mut checkpoint_params: [*mut Node; 5] = [
        receiver.to_node_ptr(),
        callback.to_node_ptr(),
        k.to_node_ptr(),
        original_length.to_node_ptr(),
        accumulator.to_node_ptr(),
    ];
    create_java_script_builtin_continuation_frame_state(
        (*params).jsgraph,
        (*params).shared,
        builtin,
        (*params).target.to_node_ptr(),
        (*params).context.to_node_ptr(),
        &raw mut checkpoint_params as *const *mut Node,
        arraysize_2!(checkpoint_params),
        (*params).outer_frame_state.base.base.to_node_ptr(),
        ContinuationFrameStateMode::EAGER,
    )
}

impl IteratingArrayBuiltinReducerAssembler {
    pub unsafe fn reduce_array_prototype_reduce(
        this: *mut Self,
        mut inference: *mut MapInference,
        has_stability_dependency: bool,
        mut kind: ElementsKind,
        direction: ArrayReduceDirection,
        shared: SharedFunctionInfoRef,
    ) -> TNode<Object> {
        let outer_frame_state = JSCallReducerAssembler::frame_state_input(this as *const JSCallReducerAssembler);
        let context = JSCallReducerAssembler::context_input(this as *const JSCallReducerAssembler);
        let target = JSCallReducerAssembler::target_input(this as *const JSCallReducerAssembler);
        let mut receiver = JSCallReducerAssembler::receiver_input_as::<JSArray>(this as *const JSCallReducerAssembler);
        let mut fncallback = JSCallReducerAssembler::argument_or_undefined(this as *mut JSCallReducerAssembler, 0);
        let mut frame_state_params = ReduceFrameStateParams {
            jsgraph: JSGraphAssembler::jsgraph(this as *const JSGraphAssembler),
            shared,
            direction,
            context,
            target,
            outer_frame_state,
        };
        let mut original_length = TNodeNumber::from_t_node_smi(Self::load_js_array_length(this, receiver, kind));
        // Set up variable behavior depending on the reduction kind (left/right).
        rt::scoped!(
            function_3<*mut TNodeNumber, TNodeNumber>,
            step = function_3::<*mut TNodeNumber, TNodeNumber>::new()
        );
        rt::scoped!(function_53, cond = function_53::new());
        let mut zero = JSGraphAssembler::zero_constant(this as *mut JSGraphAssembler);
        let mut one = JSGraphAssembler::one_constant(this as *mut JSGraphAssembler);
        let mut k: TNodeNumber;
        if matches!(direction, ArrayReduceDirection::Left) {
            k = zero;
            function_3::<*mut TNodeNumber, TNodeNumber>::assign_move_::<
                IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_3,
            >(
                &raw mut step,
                &mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_3 {
                    this_: this,
                    one: &raw mut one,
                },
            );
            function_53::assign_move_::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_4>(
                &raw mut cond,
                &mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_4 {
                    this_: this,
                    original_length: &raw mut original_length,
                },
            );
        } else {
            k = JSGraphAssembler::number_subtract(this as *mut JSGraphAssembler, original_length, one);
            function_3::<*mut TNodeNumber, TNodeNumber>::assign_move_::<
                IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_5,
            >(
                &raw mut step,
                &mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_5 {
                    this_: this,
                    one: &raw mut one,
                },
            );
            function_53::assign_move_::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_6>(
                &raw mut cond,
                &mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_6 {
                    this_: this,
                    zero: &raw mut zero,
                },
            );
        }
        JSCallReducerAssembler::throw_if_not_callable(
            this as *mut JSCallReducerAssembler,
            fncallback,
            reduce_pre_loop_lazy_frame_state(
                &raw const frame_state_params,
                TNode::<Object>::from_t_node_js_array(receiver),
                fncallback,
                TNode::<Object>::from_t_node_number(k),
                original_length,
            ),
        );
        // Set initial accumulator value.
        let accumulator: TNode<Object> =
            if JSCallReducerAssembler::argument_count(this as *const JSCallReducerAssembler) > 1 {
                JSCallReducerAssembler::argument(this as *const JSCallReducerAssembler, 1)
            } else {
                // The initial value was not specified by the user. In this case, the first
                // (or last in the case of reduceRight) non-holey value of the array is
                // used. Loop until we find it. If not found, trigger a deopt.
                // TODO(jgruber): The deopt does not seem necessary. Instead we could simply
                // throw the type_error here from optimized code.
                let mut found_initial_element = rt::room!(GraphAssemblerLabel<2>);
                GraphAssembler::make_label_machine_representation_machine_representation(
                    &raw mut found_initial_element,
                    this as *mut GraphAssembler,
                    MachineRepresentation::Tagged,
                    MachineRepresentation::Tagged,
                );
                {
                    rt::temp!(t, ForBuilder0);
                    rt::temp!(t_2, function<*const __policy_storage, *mut TNodeNumber>);
                    JSCallReducerAssembler::forever(t.p(), this as *mut JSCallReducerAssembler, k, &raw const step);
                    ForBuilder0::do_(t.live(), {
                        function::<*const __policy_storage, *mut TNodeNumber>::construct::<
                            IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure,
                        >(
                            t_2.p(),
                            IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure {
                                this_: this,
                                frame_state_params: &raw mut frame_state_params,
                                receiver: &raw mut receiver,
                                fncallback: &raw mut fncallback,
                                original_length: &raw mut original_length,
                                cond: &raw mut cond,
                                kind: &raw mut kind,
                                found_initial_element: &raw mut found_initial_element,
                            },
                        );
                        t_2.live()
                    });
                }
                GraphAssembler::unreachable(this as *mut GraphAssembler); // The loop is exited either by deopt or a jump to below.
                // TODO(jgruber): This manual fiddling with blocks could be avoided by
                // implementing a `break` mechanic for loop builders.
                GraphAssembler::bind::<2, array<*mut Node, 2>, array<MachineRepresentation, 2>>(
                    this as *mut GraphAssembler,
                    &raw mut found_initial_element,
                );
                k = function_3::<*mut TNodeNumber, TNodeNumber>::call_2(
                    &raw const step,
                    <GraphAssemblerLabel<2>>::phi_at::<Union<Smi, HeapNumber>>(&raw mut found_initial_element, 0),
                );
                <GraphAssemblerLabel<2>>::phi_at::<Object>(&raw mut found_initial_element, 1)
            };
        let result: TNode<Object> = {
            rt::temp!(t, ForBuilder1);
            rt::temp!(t_2, function_105);
            JSCallReducerAssembler::for1(
                t.p(),
                this as *mut JSCallReducerAssembler,
                k,
                &raw const cond,
                &raw const step,
                accumulator,
            );
            ForBuilder1::value(ForBuilder1::do_(t.live(), {
                function_105::construct::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_2>(
                    t_2.p(),
                    IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_2 {
                        this_: this,
                        frame_state_params: &raw mut frame_state_params,
                        receiver: &raw mut receiver,
                        fncallback: &raw mut fncallback,
                        original_length: &raw mut original_length,
                        inference: &raw mut inference,
                        has_stability_dependency: &raw const has_stability_dependency,
                        kind: &raw mut kind,
                        step: &raw mut step,
                    },
                );
                t_2.live()
            }))
        };
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_3 {
    pub this_: *mut IteratingArrayBuiltinReducerAssembler,
    pub one: *mut TNodeNumber,
}

impl IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, i: TNodeNumber) -> TNodeNumber {
        JSGraphAssembler::number_add((*this).this_ as *mut JSGraphAssembler, i, *(*this).one)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_4 {
    pub this_: *mut IteratingArrayBuiltinReducerAssembler,
    pub original_length: *mut TNodeNumber,
}

impl IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self, i: TNodeNumber) -> TNode<Boolean> {
        JSGraphAssembler::number_less_than((*this).this_ as *mut JSGraphAssembler, i, *(*this).original_length)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_5 {
    pub this_: *mut IteratingArrayBuiltinReducerAssembler,
    pub one: *mut TNodeNumber,
}

impl IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_5 {
    #[inline]
    pub unsafe fn call(this: *const Self, i: TNodeNumber) -> TNodeNumber {
        JSGraphAssembler::number_subtract((*this).this_ as *mut JSGraphAssembler, i, *(*this).one)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_6 {
    pub this_: *mut IteratingArrayBuiltinReducerAssembler,
    pub zero: *mut TNodeNumber,
}

impl IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_6 {
    #[inline]
    pub unsafe fn call(this: *const Self, i: TNodeNumber) -> TNode<Boolean> {
        JSGraphAssembler::number_less_than_or_equal((*this).this_ as *mut JSGraphAssembler, *(*this).zero, i)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure {
    pub this_: *mut IteratingArrayBuiltinReducerAssembler,
    pub frame_state_params: *mut ReduceFrameStateParams,
    pub receiver: *mut TNode<JSArray>,
    pub fncallback: *mut TNode<Object>,
    pub original_length: *mut TNodeNumber,
    pub cond: *mut function_53,
    pub kind: *mut ElementsKind,
    pub found_initial_element: *mut GraphAssemblerLabel<2>,
}

impl IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, mut k: TNodeNumber) {
        GraphAssembler::checkpoint(
            (*this).this_ as *mut GraphAssembler,
            reduce_pre_loop_eager_frame_state(
                (*this).frame_state_params,
                TNode::<Object>::from_t_node_js_array(*(*this).receiver),
                *(*this).fncallback,
                *(*this).original_length,
            ),
        );
        JSGraphAssembler::check_if(
            (*this).this_ as *mut JSGraphAssembler,
            function_53::call_2((*this).cond, k).to_node_ptr(),
            DeoptimizeReason::NoInitialElement,
            &FeedbackSource::new(),
        );
        let mut element = TNode::<Object>::new();
        let mut t = IteratingArrayBuiltinReducerAssembler::safe_load_element(
            (*this).this_,
            *(*this).kind,
            *(*this).receiver,
            k,
        );
        TupleObjectTNodeRefNumber::assign_pair(
            &mut tie::<*mut TNodeNumber, *mut TNode<Object>>(&raw mut k, &raw mut element),
            &raw mut t,
        );
        rt::local!(
            GraphAssemblerLabel0,
            continue_label = GraphAssembler::make_label((*this).this_ as *mut GraphAssembler)
        );
        GraphAssembler::goto_if_2(
            (*this).this_ as *mut GraphAssembler,
            IteratingArrayBuiltinReducerAssembler::hole_check((*this).this_, *(*this).kind, element).to_node_ptr(),
            continue_label,
        );
        GraphAssembler::goto_number(
            (*this).this_ as *mut GraphAssembler,
            (*this).found_initial_element,
            k,
            JSCallReducerAssembler::type_guard_non_internal((*this).this_ as *mut JSCallReducerAssembler, element),
        );
        GraphAssembler::bind::<0, Array0_2<*mut Node>, Array0<MachineRepresentation, 1>>(
            (*this).this_ as *mut GraphAssembler,
            continue_label,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_2 {
    pub this_: *mut IteratingArrayBuiltinReducerAssembler,
    pub frame_state_params: *mut ReduceFrameStateParams,
    pub receiver: *mut TNode<JSArray>,
    pub fncallback: *mut TNode<Object>,
    pub original_length: *mut TNodeNumber,
    pub inference: *mut *mut MapInference,
    pub has_stability_dependency: *const bool,
    pub kind: *mut ElementsKind,
    pub step: *mut function_3<*mut TNodeNumber, TNodeNumber>,
}

impl IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, mut k: TNodeNumber, accumulator: *mut TNode<Object>) {
        GraphAssembler::checkpoint(
            (*this).this_ as *mut GraphAssembler,
            reduce_loop_eager_frame_state(
                (*this).frame_state_params,
                TNode::<Object>::from_t_node_js_array(*(*this).receiver),
                *(*this).fncallback,
                TNode::<Object>::from_t_node_number(k),
                *(*this).original_length,
                *accumulator,
            ),
        );
        // Deopt if the map has changed during the iteration.
        JSCallReducerAssembler::maybe_insert_map_checks(
            (*this).this_ as *mut JSCallReducerAssembler,
            *(*this).inference,
            *(*this).has_stability_dependency,
        );
        let mut element = TNode::<Object>::new();
        let mut t = IteratingArrayBuiltinReducerAssembler::safe_load_element(
            (*this).this_,
            *(*this).kind,
            *(*this).receiver,
            k,
        );
        TupleObjectTNodeRefNumber::assign_pair(
            &mut tie::<*mut TNodeNumber, *mut TNode<Object>>(&raw mut k, &raw mut element),
            &raw mut t,
        );
        let mut continue_label = rt::room!(GraphAssemblerLabel<1>);
        GraphAssembler::make_label_machine_representation(
            &raw mut continue_label,
            (*this).this_ as *mut GraphAssembler,
            MachineRepresentation::Tagged,
        );
        element = IteratingArrayBuiltinReducerAssembler::maybe_skip_hole::<Object>(
            (*this).this_,
            element,
            *(*this).kind,
            &raw mut continue_label,
            *accumulator,
        );
        let next_k = function_3::<*mut TNodeNumber, TNodeNumber>::call_2((*this).step, k);
        let next_accumulator = JSCallReducerAssembler::js_call4(
            (*this).this_ as *mut JSCallReducerAssembler,
            *(*this).fncallback,
            TNode::<Object>::from_t_node_undefined(JSGraphAssembler::undefined_constant(
                (*this).this_ as *mut JSGraphAssembler,
            )),
            *accumulator,
            element,
            TNode::<Object>::from_t_node_number(k),
            TNode::<Object>::from_t_node_js_array(*(*this).receiver),
            reduce_loop_lazy_frame_state(
                (*this).frame_state_params,
                TNode::<Object>::from_t_node_js_array(*(*this).receiver),
                *(*this).fncallback,
                TNode::<Object>::from_t_node_number(next_k),
                *(*this).original_length,
            ),
        );
        GraphAssembler::goto::<TNode<Object>>(
            (*this).this_ as *mut GraphAssembler,
            &raw mut continue_label,
            next_accumulator,
        );
        GraphAssembler::bind::<1, array<*mut Node, 1>, array<MachineRepresentation, 1>>(
            (*this).this_ as *mut GraphAssembler,
            &raw mut continue_label,
        );
        *accumulator = <GraphAssemblerLabel<1>>::phi_at::<Object>(&raw mut continue_label, 0);
    }
}

impl minimize_command::Call<TNodeNumber, TNodeNumber, 0, (), 0>
    for IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_3
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: TNodeNumber) -> TNodeNumber {
        IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_3::call(this, i)
    }
}

impl minimize_command::Call<TNodeNumber, TNode<Boolean>, 0, (), 0>
    for IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_4
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: TNodeNumber) -> TNode<Boolean> {
        IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_4::call(this, i)
    }
}

impl minimize_command::Call<TNodeNumber, TNodeNumber, 0, (), 0>
    for IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_5
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: TNodeNumber) -> TNodeNumber {
        IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_5::call(this, i)
    }
}

impl minimize_command::Call<TNodeNumber, TNode<Boolean>, 0, (), 0>
    for IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_6
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: TNodeNumber) -> TNode<Boolean> {
        IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_6::call(this, i)
    }
}

impl Call<TNodeNumber, ()> for IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, k: TNodeNumber) {
        IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure::call(this, k)
    }
}

impl scope::Call<TNodeNumber, *mut TNode<Object>>
    for IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_2
{
    #[inline(always)]
    unsafe fn call(this: *const Self, k: TNodeNumber, accumulator: *mut TNode<Object>) {
        IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_2::call(this, k, accumulator)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapFrameStateParams {
    pub jsgraph: *mut JSGraph,
    pub shared: SharedFunctionInfoRef,
    pub context: TNode<Context>,
    pub target: TNode<Object>,
    pub outer_frame_state: FrameState,
    pub receiver: TNode<Object>,
    pub callback: TNode<Object>,
    pub this_arg: TNode<Object>,
    pub a: optional<TNode<JSArray>>,
    pub original_length: TNode<Object>,
}

pub unsafe fn map_pre_loop_lazy_frame_state(params: *const MapFrameStateParams) -> FrameState {
    let mut checkpoint_params: [*mut Node; 4] = [
        (*params).receiver.to_node_ptr(),
        (*params).callback.to_node_ptr(),
        (*params).this_arg.to_node_ptr(),
        (*params).original_length.to_node_ptr(),
    ];
    create_java_script_builtin_continuation_frame_state(
        (*params).jsgraph,
        (*params).shared,
        builtin::ArrayMapPreLoopLazyDeoptContinuation,
        (*params).target.to_node_ptr(),
        (*params).context.to_node_ptr(),
        &raw mut checkpoint_params as *const *mut Node,
        arraysize_2!(checkpoint_params),
        (*params).outer_frame_state.base.base.to_node_ptr(),
        ContinuationFrameStateMode::LAZY,
    )
}

pub unsafe fn map_loop_lazy_frame_state(params: *const MapFrameStateParams, k: TNodeNumber) -> FrameState {
    let mut checkpoint_params: [*mut Node; 6] = [
        (*params).receiver.to_node_ptr(),
        (*params).callback.to_node_ptr(),
        (*params).this_arg.to_node_ptr(),
        (*optional::<TNode<JSArray>>::deref(&raw const (*params).a)).to_node_ptr(),
        k.to_node_ptr(),
        (*params).original_length.to_node_ptr(),
    ];
    create_java_script_builtin_continuation_frame_state(
        (*params).jsgraph,
        (*params).shared,
        builtin::ArrayMapLoopLazyDeoptContinuation,
        (*params).target.to_node_ptr(),
        (*params).context.to_node_ptr(),
        &raw mut checkpoint_params as *const *mut Node,
        arraysize_2!(checkpoint_params),
        (*params).outer_frame_state.base.base.to_node_ptr(),
        ContinuationFrameStateMode::LAZY,
    )
}

pub unsafe fn map_loop_eager_frame_state(params: *const MapFrameStateParams, k: TNodeNumber) -> FrameState {
    let mut checkpoint_params: [*mut Node; 6] = [
        (*params).receiver.to_node_ptr(),
        (*params).callback.to_node_ptr(),
        (*params).this_arg.to_node_ptr(),
        (*optional::<TNode<JSArray>>::deref(&raw const (*params).a)).to_node_ptr(),
        k.to_node_ptr(),
        (*params).original_length.to_node_ptr(),
    ];
    create_java_script_builtin_continuation_frame_state(
        (*params).jsgraph,
        (*params).shared,
        builtin::ArrayMapLoopEagerDeoptContinuation,
        (*params).target.to_node_ptr(),
        (*params).context.to_node_ptr(),
        &raw mut checkpoint_params as *const *mut Node,
        arraysize_2!(checkpoint_params),
        (*params).outer_frame_state.base.base.to_node_ptr(),
        ContinuationFrameStateMode::EAGER,
    )
}

impl IteratingArrayBuiltinReducerAssembler {
    pub unsafe fn reduce_array_prototype_map(
        this: *mut Self,
        mut inference: *mut MapInference,
        has_stability_dependency: bool,
        mut kind: ElementsKind,
        shared: SharedFunctionInfoRef,
        mut native_context: NativeContextRef,
        array_ctor: ObjectRef,
    ) -> TNode<JSArray> {
        let outer_frame_state = JSCallReducerAssembler::frame_state_input(this as *const JSCallReducerAssembler);
        let context = JSCallReducerAssembler::context_input(this as *const JSCallReducerAssembler);
        let target = JSCallReducerAssembler::target_input(this as *const JSCallReducerAssembler);
        let mut receiver = JSCallReducerAssembler::receiver_input_as::<JSArray>(this as *const JSCallReducerAssembler);
        let mut fncallback = JSCallReducerAssembler::argument_or_undefined(this as *mut JSCallReducerAssembler, 0);
        let mut this_arg = JSCallReducerAssembler::argument_or_undefined(this as *mut JSCallReducerAssembler, 1);
        let mut original_length = TNodeNumber::from_t_node_smi(Self::load_js_array_length(this, receiver, kind));
        // If the array length >= MAX_FAST_ARRAY_LENGTH, then create_array
        // will create a dictionary. We should deopt in this case, and make sure
        // not to attempt inlining again.
        original_length = JSCallReducerAssembler::check_bounds(
            this as *mut JSCallReducerAssembler,
            TNode::<Object>::from_t_node_number(original_length),
            JSGraphAssembler::number_constant(this as *mut JSGraphAssembler, JSArray::MAX_FAST_ARRAY_LENGTH as f64),
            FlagsBytecodeGraphBuilderFlag::new_3(),
        );
        // Even though {JSCreateArray} is not marked as {NoThrow}, we can elide the
        // exceptional projections because it cannot throw with the given
        // parameters.

        // TBD
        let mut frame_state_params = MapFrameStateParams {
            jsgraph: JSGraphAssembler::jsgraph(this as *const JSGraphAssembler),
            shared,
            context,
            target,
            outer_frame_state,
            receiver: TNode::<Object>::from_t_node_js_array(receiver),
            callback: fncallback,
            this_arg,
            a: optional::<TNode<JSArray>>::new(),
            original_length: TNode::<Object>::from_t_node_number(original_length),
        };
        let mut a = JSCallReducerAssembler::create_array_no_throw(
            this as *mut JSCallReducerAssembler,
            JSGraphAssembler::constant(this as *mut JSGraphAssembler, array_ctor),
            original_length,
            map_pre_loop_lazy_frame_state(&raw const frame_state_params),
        );
        optional::<TNode<JSArray>>::assign_v(&raw mut frame_state_params.a, a);
        JSCallReducerAssembler::throw_if_not_callable(
            this as *mut JSCallReducerAssembler,
            fncallback,
            map_loop_lazy_frame_state(
                &raw const frame_state_params,
                JSGraphAssembler::zero_constant(this as *mut JSGraphAssembler),
            ),
        );
        {
            rt::temp!(t, ForBuilder0);
            rt::temp!(t_2, function<*const __policy_storage, *mut TNodeNumber>);
            JSCallReducerAssembler::for_zero_until(t.p(), this as *mut JSCallReducerAssembler, original_length);
            ForBuilder0::do_(t.live(), {
                function::<*const __policy_storage, *mut TNodeNumber>::construct::<ReduceArrayPrototypeMapClosure>(
                    t_2.p(),
                    ReduceArrayPrototypeMapClosure {
                        this_: this,
                        frame_state_params: &raw mut frame_state_params,
                        inference: &raw mut inference,
                        has_stability_dependency: &raw const has_stability_dependency,
                        kind: &raw mut kind,
                        receiver: &raw mut receiver,
                        fncallback: &raw mut fncallback,
                        this_arg: &raw mut this_arg,
                        native_context: &raw mut native_context,
                        a: &raw mut a,
                    },
                );
                t_2.live()
            });
        }
        a
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceArrayPrototypeMapClosure {
    pub this_: *mut IteratingArrayBuiltinReducerAssembler,
    pub frame_state_params: *mut MapFrameStateParams,
    pub inference: *mut *mut MapInference,
    pub has_stability_dependency: *const bool,
    pub kind: *mut ElementsKind,
    pub receiver: *mut TNode<JSArray>,
    pub fncallback: *mut TNode<Object>,
    pub this_arg: *mut TNode<Object>,
    pub native_context: *mut NativeContextRef,
    pub a: *mut TNode<JSArray>,
}

impl ReduceArrayPrototypeMapClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, mut k: TNodeNumber) {
        GraphAssembler::checkpoint(
            (*this).this_ as *mut GraphAssembler,
            map_loop_eager_frame_state((*this).frame_state_params, k),
        );
        JSCallReducerAssembler::maybe_insert_map_checks(
            (*this).this_ as *mut JSCallReducerAssembler,
            *(*this).inference,
            *(*this).has_stability_dependency,
        );
        let mut element = TNode::<Object>::new();
        let mut t = IteratingArrayBuiltinReducerAssembler::safe_load_element(
            (*this).this_,
            *(*this).kind,
            *(*this).receiver,
            k,
        );
        TupleObjectTNodeRefNumber::assign_pair(
            &mut tie::<*mut TNodeNumber, *mut TNode<Object>>(&raw mut k, &raw mut element),
            &raw mut t,
        );
        rt::local!(
            GraphAssemblerLabel0,
            continue_label = GraphAssembler::make_label((*this).this_ as *mut GraphAssembler)
        );
        element = IteratingArrayBuiltinReducerAssembler::maybe_skip_hole_object(
            (*this).this_,
            element,
            *(*this).kind,
            continue_label,
        );
        let v = JSCallReducerAssembler::js_call3(
            (*this).this_ as *mut JSCallReducerAssembler,
            *(*this).fncallback,
            *(*this).this_arg,
            element,
            TNode::<Object>::from_t_node_number(k),
            TNode::<Object>::from_t_node_js_array(*(*this).receiver),
            map_loop_lazy_frame_state((*this).frame_state_params, k),
        );
        // The array {a} should be HOLEY_SMI_ELEMENTS because we'd only come into
        // this loop if the input array length is non-zero, and "new Array({x > 0})"
        // always produces a HOLEY array.
        let holey_double_map = NativeContextRef::get_initial_js_array_map(
            (*this).native_context,
            JSGraphAssembler::broker((*this).this_ as *const JSGraphAssembler),
            ElementsKind::HOLEY_DOUBLE_ELEMENTS,
        );
        let holey_map = NativeContextRef::get_initial_js_array_map(
            (*this).native_context,
            JSGraphAssembler::broker((*this).this_ as *const JSGraphAssembler),
            ElementsKind::HOLEY_ELEMENTS,
        );
        JSGraphAssembler::transition_and_store_element(
            (*this).this_ as *mut JSGraphAssembler,
            holey_double_map,
            holey_map,
            TNode::<HeapObject>::from_t_node_js_array(*(*this).a),
            k,
            v,
        );
        GraphAssembler::goto_graph_assembler_label((*this).this_ as *mut GraphAssembler, continue_label);
        GraphAssembler::bind::<0, Array0_2<*mut Node>, Array0<MachineRepresentation, 1>>(
            (*this).this_ as *mut GraphAssembler,
            continue_label,
        );
    }
}

impl Call<TNodeNumber, ()> for ReduceArrayPrototypeMapClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, k: TNodeNumber) { ReduceArrayPrototypeMapClosure::call(this, k) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FilterFrameStateParams {
    pub jsgraph: *mut JSGraph,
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
    params: *const FilterFrameStateParams,
    k: TNodeNumber,
    to: TNodeNumber,
    element: TNode<Object>,
) -> FrameState {
    let mut checkpoint_params: [*mut Node; 8] = [
        (*params).receiver.to_node_ptr(),
        (*params).callback.to_node_ptr(),
        (*params).this_arg.to_node_ptr(),
        (*params).a.to_node_ptr(),
        k.to_node_ptr(),
        (*params).original_length.to_node_ptr(),
        element.to_node_ptr(),
        to.to_node_ptr(),
    ];
    create_java_script_builtin_continuation_frame_state(
        (*params).jsgraph,
        (*params).shared,
        builtin::ArrayFilterLoopLazyDeoptContinuation,
        (*params).target.to_node_ptr(),
        (*params).context.to_node_ptr(),
        &raw mut checkpoint_params as *const *mut Node,
        arraysize_2!(checkpoint_params),
        (*params).outer_frame_state.base.base.to_node_ptr(),
        ContinuationFrameStateMode::LAZY,
    )
}

pub unsafe fn filter_loop_eager_post_callback_frame_state(
    params: *const FilterFrameStateParams,
    k: TNodeNumber,
    to: TNodeNumber,
    element: TNode<Object>,
    callback_value: TNode<Object>,
) -> FrameState {
    // Note that we are intentionally reusing the
    // Builtin::kArrayFilterLoopLazyDeoptContinuation as an *eager* entry
    // point in this case. This is safe, because re-evaluating a [ToBoolean]
    // coercion is safe.
    let mut checkpoint_params: [*mut Node; 9] = [
        (*params).receiver.to_node_ptr(),
        (*params).callback.to_node_ptr(),
        (*params).this_arg.to_node_ptr(),
        (*params).a.to_node_ptr(),
        k.to_node_ptr(),
        (*params).original_length.to_node_ptr(),
        element.to_node_ptr(),
        to.to_node_ptr(),
        callback_value.to_node_ptr(),
    ];
    create_java_script_builtin_continuation_frame_state(
        (*params).jsgraph,
        (*params).shared,
        builtin::ArrayFilterLoopLazyDeoptContinuation,
        (*params).target.to_node_ptr(),
        (*params).context.to_node_ptr(),
        &raw mut checkpoint_params as *const *mut Node,
        arraysize_2!(checkpoint_params),
        (*params).outer_frame_state.base.base.to_node_ptr(),
        ContinuationFrameStateMode::EAGER,
    )
}

pub unsafe fn filter_loop_eager_frame_state(
    params: *const FilterFrameStateParams,
    k: TNodeNumber,
    to: TNodeNumber,
) -> FrameState {
    let mut checkpoint_params: [*mut Node; 7] = [
        (*params).receiver.to_node_ptr(),
        (*params).callback.to_node_ptr(),
        (*params).this_arg.to_node_ptr(),
        (*params).a.to_node_ptr(),
        k.to_node_ptr(),
        (*params).original_length.to_node_ptr(),
        to.to_node_ptr(),
    ];
    create_java_script_builtin_continuation_frame_state(
        (*params).jsgraph,
        (*params).shared,
        builtin::ArrayFilterLoopEagerDeoptContinuation,
        (*params).target.to_node_ptr(),
        (*params).context.to_node_ptr(),
        &raw mut checkpoint_params as *const *mut Node,
        arraysize_2!(checkpoint_params),
        (*params).outer_frame_state.base.base.to_node_ptr(),
        ContinuationFrameStateMode::EAGER,
    )
}

impl IteratingArrayBuiltinReducerAssembler {
    pub unsafe fn reduce_array_prototype_filter(
        this: *mut Self,
        mut inference: *mut MapInference,
        has_stability_dependency: bool,
        mut kind: ElementsKind,
        shared: SharedFunctionInfoRef,
        native_context: NativeContextRef,
    ) -> TNode<JSArray> {
        let outer_frame_state = JSCallReducerAssembler::frame_state_input(this as *const JSCallReducerAssembler);
        let context = JSCallReducerAssembler::context_input(this as *const JSCallReducerAssembler);
        let target = JSCallReducerAssembler::target_input(this as *const JSCallReducerAssembler);
        let mut receiver = JSCallReducerAssembler::receiver_input_as::<JSArray>(this as *const JSCallReducerAssembler);
        let mut fncallback = JSCallReducerAssembler::argument_or_undefined(this as *mut JSCallReducerAssembler, 0);
        let mut this_arg = JSCallReducerAssembler::argument_or_undefined(this as *mut JSCallReducerAssembler, 1);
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
        let mut a = JSCallReducerAssembler::allocate_empty_js_array(
            this as *mut JSCallReducerAssembler,
            filtered_kind,
            native_context,
        );
        let original_length = TNodeNumber::from_t_node_smi(Self::load_js_array_length(this, receiver, kind));
        let mut frame_state_params = FilterFrameStateParams {
            jsgraph: JSGraphAssembler::jsgraph(this as *const JSGraphAssembler),
            shared,
            context,
            target,
            outer_frame_state,
            receiver: TNode::<Object>::from_t_node_js_array(receiver),
            callback: fncallback,
            this_arg,
            a,
            original_length: TNode::<Object>::from_t_node_number(original_length),
        };
        // This frame state doesn't ever call the deopt continuation, it's only
        // necessary to specify a continuation in order to handle the exceptional
        // case. We don't have all the values available to completely fill out
        // the checkpoint parameters yet, but that's okay because it'll never be
        // called.
        let zero = JSGraphAssembler::zero_constant(this as *mut JSGraphAssembler);
        JSCallReducerAssembler::throw_if_not_callable(
            this as *mut JSCallReducerAssembler,
            fncallback,
            filter_loop_lazy_frame_state(
                &raw const frame_state_params,
                zero,
                zero,
                TNode::<Object>::from_t_node_number(zero),
            ),
        );
        let initial_a_length = zero;
        {
            rt::temp!(t, ForBuilder1);
            rt::temp!(t_2, function_105);
            JSCallReducerAssembler::for1_zero_until(
                t.p(),
                this as *mut JSCallReducerAssembler,
                original_length,
                TNode::<Object>::from_t_node_number(initial_a_length),
            );
            ForBuilder1::value_is_unused(ForBuilder1::do_(t.live(), {
                function_105::construct::<ReduceArrayPrototypeFilterClosure>(
                    t_2.p(),
                    ReduceArrayPrototypeFilterClosure {
                        this_: this,
                        frame_state_params: &raw mut frame_state_params,
                        inference: &raw mut inference,
                        has_stability_dependency: &raw const has_stability_dependency,
                        kind: &raw mut kind,
                        receiver: &raw mut receiver,
                        fncallback: &raw mut fncallback,
                        this_arg: &raw mut this_arg,
                        a: &raw mut a,
                    },
                );
                t_2.live()
            }));
        }
        a
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceArrayPrototypeFilterClosure {
    pub this_: *mut IteratingArrayBuiltinReducerAssembler,
    pub frame_state_params: *mut FilterFrameStateParams,
    pub inference: *mut *mut MapInference,
    pub has_stability_dependency: *const bool,
    pub kind: *mut ElementsKind,
    pub receiver: *mut TNode<JSArray>,
    pub fncallback: *mut TNode<Object>,
    pub this_arg: *mut TNode<Object>,
    pub a: *mut TNode<JSArray>,
}

impl ReduceArrayPrototypeFilterClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, mut k: TNodeNumber, a_length_object: *mut TNode<Object>) {
        let a_length = TNodeNumber::unchecked_cast((*a_length_object).to_node_ptr());
        GraphAssembler::checkpoint(
            (*this).this_ as *mut GraphAssembler,
            filter_loop_eager_frame_state((*this).frame_state_params, k, a_length),
        );
        JSCallReducerAssembler::maybe_insert_map_checks(
            (*this).this_ as *mut JSCallReducerAssembler,
            *(*this).inference,
            *(*this).has_stability_dependency,
        );
        let mut element = TNode::<Object>::new();
        let mut t = IteratingArrayBuiltinReducerAssembler::safe_load_element(
            (*this).this_,
            *(*this).kind,
            *(*this).receiver,
            k,
        );
        TupleObjectTNodeRefNumber::assign_pair(
            &mut tie::<*mut TNodeNumber, *mut TNode<Object>>(&raw mut k, &raw mut element),
            &raw mut t,
        );
        let mut continue_label = rt::room!(GraphAssemblerLabel<1>);
        GraphAssembler::make_label_machine_representation(
            &raw mut continue_label,
            (*this).this_ as *mut GraphAssembler,
            MachineRepresentation::TaggedSigned,
        );
        element = IteratingArrayBuiltinReducerAssembler::maybe_skip_hole::<Union<Smi, HeapNumber>>(
            (*this).this_,
            element,
            *(*this).kind,
            &raw mut continue_label,
            a_length,
        );
        let v = JSCallReducerAssembler::js_call3(
            (*this).this_ as *mut JSCallReducerAssembler,
            *(*this).fncallback,
            *(*this).this_arg,
            element,
            TNode::<Object>::from_t_node_number(k),
            TNode::<Object>::from_t_node_js_array(*(*this).receiver),
            filter_loop_lazy_frame_state((*this).frame_state_params, k, a_length, element),
        );
        // We need an eager frame state for right after the callback function
        // returned, just in case an attempt to grow the output array fails.
        GraphAssembler::checkpoint(
            (*this).this_ as *mut GraphAssembler,
            filter_loop_eager_post_callback_frame_state((*this).frame_state_params, k, a_length, element, v),
        );
        GraphAssembler::goto_if_not::<TNodeNumber>(
            (*this).this_ as *mut GraphAssembler,
            JSGraphAssembler::to_boolean((*this).this_ as *mut JSGraphAssembler, v).to_node_ptr(),
            &raw mut continue_label,
            a_length,
        );
        // Since the callback returned a trueish value, store the element in a.
        let a_length1 = JSCallReducerAssembler::type_guard_fixed_array_length(
            (*this).this_ as *mut JSCallReducerAssembler,
            TNode::<Object>::from_t_node_number(a_length),
        );
        let mut elements = IteratingArrayBuiltinReducerAssembler::load_elements(
            (*this).this_,
            TNode::<JSObject>::from_t_node_js_array(*(*this).a),
        );
        elements = JSGraphAssembler::maybe_grow_fast_elements(
            (*this).this_ as *mut JSGraphAssembler,
            *(*this).kind,
            &FeedbackSource::new(),
            *(*this).a,
            elements,
            a_length1,
            TNodeNumber::from_t_node_smi(IteratingArrayBuiltinReducerAssembler::load_fixed_array_base_length(
                (*this).this_,
                elements,
            )),
        );
        let new_a_length = JSCallReducerAssembler::number_inc((*this).this_ as *mut JSCallReducerAssembler, a_length1);
        IteratingArrayBuiltinReducerAssembler::store_js_array_length(
            (*this).this_,
            *(*this).a,
            new_a_length,
            *(*this).kind,
        );
        IteratingArrayBuiltinReducerAssembler::store_fixed_array_base_element(
            (*this).this_,
            elements,
            a_length1,
            element,
            *(*this).kind,
        );
        GraphAssembler::goto::<TNodeNumber>(
            (*this).this_ as *mut GraphAssembler,
            &raw mut continue_label,
            new_a_length,
        );
        GraphAssembler::bind::<1, array<*mut Node, 1>, array<MachineRepresentation, 1>>(
            (*this).this_ as *mut GraphAssembler,
            &raw mut continue_label,
        );
        *a_length_object =
            TNode::<Object>::unchecked_cast(<GraphAssemblerLabel<1>>::phi_at_2(&raw mut continue_label, 0));
    }
}

impl scope::Call<TNodeNumber, *mut TNode<Object>> for ReduceArrayPrototypeFilterClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, k: TNodeNumber, a_length_object: *mut TNode<Object>) {
        ReduceArrayPrototypeFilterClosure::call(this, k, a_length_object)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindFrameStateParams {
    pub jsgraph: *mut JSGraph,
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
    params: *const FindFrameStateParams,
    k: TNodeNumber,
    variant: ArrayFindVariant,
) -> FrameState {
    let builtin: Builtin = if matches!(variant, ArrayFindVariant::Find) {
        builtin::ArrayFindLoopLazyDeoptContinuation
    } else {
        builtin::ArrayFindIndexLoopLazyDeoptContinuation
    };
    let mut checkpoint_params: [*mut Node; 5] = [
        (*params).receiver.to_node_ptr(),
        (*params).callback.to_node_ptr(),
        (*params).this_arg.to_node_ptr(),
        k.to_node_ptr(),
        (*params).original_length.to_node_ptr(),
    ];
    create_java_script_builtin_continuation_frame_state(
        (*params).jsgraph,
        (*params).shared,
        builtin,
        (*params).target.to_node_ptr(),
        (*params).context.to_node_ptr(),
        &raw mut checkpoint_params as *const *mut Node,
        arraysize_2!(checkpoint_params),
        (*params).outer_frame_state.base.base.to_node_ptr(),
        ContinuationFrameStateMode::LAZY,
    )
}

pub unsafe fn find_loop_eager_frame_state(
    params: *const FindFrameStateParams,
    k: TNodeNumber,
    variant: ArrayFindVariant,
) -> FrameState {
    let builtin: Builtin = if matches!(variant, ArrayFindVariant::Find) {
        builtin::ArrayFindLoopEagerDeoptContinuation
    } else {
        builtin::ArrayFindIndexLoopEagerDeoptContinuation
    };
    let mut checkpoint_params: [*mut Node; 5] = [
        (*params).receiver.to_node_ptr(),
        (*params).callback.to_node_ptr(),
        (*params).this_arg.to_node_ptr(),
        k.to_node_ptr(),
        (*params).original_length.to_node_ptr(),
    ];
    create_java_script_builtin_continuation_frame_state(
        (*params).jsgraph,
        (*params).shared,
        builtin,
        (*params).target.to_node_ptr(),
        (*params).context.to_node_ptr(),
        &raw mut checkpoint_params as *const *mut Node,
        arraysize_2!(checkpoint_params),
        (*params).outer_frame_state.base.base.to_node_ptr(),
        ContinuationFrameStateMode::EAGER,
    )
}

pub unsafe fn find_loop_after_callback_lazy_frame_state(
    params: *const FindFrameStateParams,
    next_k: TNodeNumber,
    if_found_value: TNode<Object>,
    variant: ArrayFindVariant,
) -> FrameState {
    let builtin: Builtin = if matches!(variant, ArrayFindVariant::Find) {
        builtin::ArrayFindLoopAfterCallbackLazyDeoptContinuation
    } else {
        builtin::ArrayFindIndexLoopAfterCallbackLazyDeoptContinuation
    };
    let mut checkpoint_params: [*mut Node; 6] = [
        (*params).receiver.to_node_ptr(),
        (*params).callback.to_node_ptr(),
        (*params).this_arg.to_node_ptr(),
        next_k.to_node_ptr(),
        (*params).original_length.to_node_ptr(),
        if_found_value.to_node_ptr(),
    ];
    create_java_script_builtin_continuation_frame_state(
        (*params).jsgraph,
        (*params).shared,
        builtin,
        (*params).target.to_node_ptr(),
        (*params).context.to_node_ptr(),
        &raw mut checkpoint_params as *const *mut Node,
        arraysize_2!(checkpoint_params),
        (*params).outer_frame_state.base.base.to_node_ptr(),
        ContinuationFrameStateMode::LAZY,
    )
}

impl IteratingArrayBuiltinReducerAssembler {
    pub unsafe fn reduce_array_prototype_find(
        this: *mut Self,
        mut inference: *mut MapInference,
        has_stability_dependency: bool,
        mut kind: ElementsKind,
        shared: SharedFunctionInfoRef,
        native_context: NativeContextRef,
        mut variant: ArrayFindVariant,
    ) -> TNode<Object> {
        let outer_frame_state = JSCallReducerAssembler::frame_state_input(this as *const JSCallReducerAssembler);
        let context = JSCallReducerAssembler::context_input(this as *const JSCallReducerAssembler);
        let target = JSCallReducerAssembler::target_input(this as *const JSCallReducerAssembler);
        let mut receiver = JSCallReducerAssembler::receiver_input_as::<JSArray>(this as *const JSCallReducerAssembler);
        let mut fncallback = JSCallReducerAssembler::argument_or_undefined(this as *mut JSCallReducerAssembler, 0);
        let mut this_arg = JSCallReducerAssembler::argument_or_undefined(this as *mut JSCallReducerAssembler, 1);
        let original_length = TNodeNumber::from_t_node_smi(Self::load_js_array_length(this, receiver, kind));
        let mut frame_state_params = FindFrameStateParams {
            jsgraph: JSGraphAssembler::jsgraph(this as *const JSGraphAssembler),
            shared,
            context,
            target,
            outer_frame_state,
            receiver: TNode::<Object>::from_t_node_js_array(receiver),
            callback: fncallback,
            this_arg,
            original_length: TNode::<Object>::from_t_node_number(original_length),
        };
        JSCallReducerAssembler::throw_if_not_callable(
            this as *mut JSCallReducerAssembler,
            fncallback,
            find_loop_lazy_frame_state(
                &raw const frame_state_params,
                JSGraphAssembler::zero_constant(this as *mut JSGraphAssembler),
                variant,
            ),
        );
        let is_find_variant = matches!(variant, ArrayFindVariant::Find);
        let mut out = rt::room!(GraphAssemblerLabel<1>);
        GraphAssembler::make_label_machine_representation(
            &raw mut out,
            this as *mut GraphAssembler,
            MachineRepresentation::Tagged,
        );
        {
            rt::temp!(t, ForBuilder0);
            rt::temp!(t_2, function<*const __policy_storage, *mut TNodeNumber>);
            JSCallReducerAssembler::for_zero_until(t.p(), this as *mut JSCallReducerAssembler, original_length);
            ForBuilder0::do_(t.live(), {
                function::<*const __policy_storage, *mut TNodeNumber>::construct::<ReduceArrayPrototypeFindClosure>(
                    t_2.p(),
                    ReduceArrayPrototypeFindClosure {
                        this_: this,
                        frame_state_params: &raw mut frame_state_params,
                        variant: &raw mut variant,
                        inference: &raw mut inference,
                        has_stability_dependency: &raw const has_stability_dependency,
                        kind: &raw mut kind,
                        receiver: &raw mut receiver,
                        is_find_variant: &raw const is_find_variant,
                        fncallback: &raw mut fncallback,
                        this_arg: &raw mut this_arg,
                        out: &raw mut out,
                    },
                );
                t_2.live()
            });
        }
        // If the loop completed, the element was not found.
        let if_not_found_value: TNode<Object> = if is_find_variant {
            TNode::<Object>::unchecked_cast(
                JSGraphAssembler::undefined_constant(this as *mut JSGraphAssembler).to_node_ptr(),
            )
        } else {
            TNode::<Object>::unchecked_cast(
                JSGraphAssembler::minus_one_constant(this as *mut JSGraphAssembler).to_node_ptr(),
            )
        };
        GraphAssembler::goto::<TNode<Object>>(this as *mut GraphAssembler, &raw mut out, if_not_found_value);
        GraphAssembler::bind::<1, array<*mut Node, 1>, array<MachineRepresentation, 1>>(
            this as *mut GraphAssembler,
            &raw mut out,
        );
        <GraphAssemblerLabel<1>>::phi_at::<Object>(&raw mut out, 0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceArrayPrototypeFindClosure {
    pub this_: *mut IteratingArrayBuiltinReducerAssembler,
    pub frame_state_params: *mut FindFrameStateParams,
    pub variant: *mut ArrayFindVariant,
    pub inference: *mut *mut MapInference,
    pub has_stability_dependency: *const bool,
    pub kind: *mut ElementsKind,
    pub receiver: *mut TNode<JSArray>,
    pub is_find_variant: *const bool,
    pub fncallback: *mut TNode<Object>,
    pub this_arg: *mut TNode<Object>,
    pub out: *mut GraphAssemblerLabel<1>,
}

impl ReduceArrayPrototypeFindClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, mut k: TNodeNumber) {
        GraphAssembler::checkpoint(
            (*this).this_ as *mut GraphAssembler,
            find_loop_eager_frame_state((*this).frame_state_params, k, *(*this).variant),
        );
        JSCallReducerAssembler::maybe_insert_map_checks(
            (*this).this_ as *mut JSCallReducerAssembler,
            *(*this).inference,
            *(*this).has_stability_dependency,
        );
        let mut element = TNode::<Object>::new();
        let mut t = IteratingArrayBuiltinReducerAssembler::safe_load_element(
            (*this).this_,
            *(*this).kind,
            *(*this).receiver,
            k,
        );
        TupleObjectTNodeRefNumber::assign_pair(
            &mut tie::<*mut TNodeNumber, *mut TNode<Object>>(&raw mut k, &raw mut element),
            &raw mut t,
        );
        if is_holey_elements_kind(*(*this).kind) {
            element = JSCallReducerAssembler::convert_hole_to_undefined(
                (*this).this_ as *mut JSCallReducerAssembler,
                element,
                *(*this).kind,
            );
        }
        let if_found_value: TNode<Object> =
            if *(*this).is_find_variant { element } else { TNode::<Object>::from_t_node_number(k) };
        let next_k = JSCallReducerAssembler::number_inc((*this).this_ as *mut JSCallReducerAssembler, k);
        // The callback result states whether the desired element was found.
        let v = JSCallReducerAssembler::js_call3(
            (*this).this_ as *mut JSCallReducerAssembler,
            *(*this).fncallback,
            *(*this).this_arg,
            element,
            TNode::<Object>::from_t_node_number(k),
            TNode::<Object>::from_t_node_js_array(*(*this).receiver),
            find_loop_after_callback_lazy_frame_state(
                (*this).frame_state_params,
                next_k,
                if_found_value,
                *(*this).variant,
            ),
        );
        GraphAssembler::goto_if::<TNode<Object>>(
            (*this).this_ as *mut GraphAssembler,
            JSGraphAssembler::to_boolean((*this).this_ as *mut JSGraphAssembler, v).to_node_ptr(),
            (*this).out,
            if_found_value,
        );
    }
}

impl Call<TNodeNumber, ()> for ReduceArrayPrototypeFindClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, k: TNodeNumber) { ReduceArrayPrototypeFindClosure::call(this, k) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EverySomeFrameStateParams {
    pub jsgraph: *mut JSGraph,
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
    params: *const EverySomeFrameStateParams,
    k: TNodeNumber,
    variant: ArrayEverySomeVariant,
) -> FrameState {
    let builtin: Builtin = if matches!(variant, ArrayEverySomeVariant::Every) {
        builtin::ArrayEveryLoopLazyDeoptContinuation
    } else {
        builtin::ArraySomeLoopLazyDeoptContinuation
    };
    let mut checkpoint_params: [*mut Node; 5] = [
        (*params).receiver.to_node_ptr(),
        (*params).callback.to_node_ptr(),
        (*params).this_arg.to_node_ptr(),
        k.to_node_ptr(),
        (*params).original_length.to_node_ptr(),
    ];
    create_java_script_builtin_continuation_frame_state(
        (*params).jsgraph,
        (*params).shared,
        builtin,
        (*params).target.to_node_ptr(),
        (*params).context.to_node_ptr(),
        &raw mut checkpoint_params as *const *mut Node,
        arraysize_2!(checkpoint_params),
        (*params).outer_frame_state.base.base.to_node_ptr(),
        ContinuationFrameStateMode::LAZY,
    )
}

pub unsafe fn every_some_loop_eager_frame_state(
    params: *const EverySomeFrameStateParams,
    k: TNodeNumber,
    variant: ArrayEverySomeVariant,
) -> FrameState {
    let builtin: Builtin = if matches!(variant, ArrayEverySomeVariant::Every) {
        builtin::ArrayEveryLoopEagerDeoptContinuation
    } else {
        builtin::ArraySomeLoopEagerDeoptContinuation
    };
    let mut checkpoint_params: [*mut Node; 5] = [
        (*params).receiver.to_node_ptr(),
        (*params).callback.to_node_ptr(),
        (*params).this_arg.to_node_ptr(),
        k.to_node_ptr(),
        (*params).original_length.to_node_ptr(),
    ];
    create_java_script_builtin_continuation_frame_state(
        (*params).jsgraph,
        (*params).shared,
        builtin,
        (*params).target.to_node_ptr(),
        (*params).context.to_node_ptr(),
        &raw mut checkpoint_params as *const *mut Node,
        arraysize_2!(checkpoint_params),
        (*params).outer_frame_state.base.base.to_node_ptr(),
        ContinuationFrameStateMode::EAGER,
    )
}

impl IteratingArrayBuiltinReducerAssembler {
    pub unsafe fn reduce_array_prototype_every_some(
        this: *mut Self,
        mut inference: *mut MapInference,
        has_stability_dependency: bool,
        mut kind: ElementsKind,
        shared: SharedFunctionInfoRef,
        native_context: NativeContextRef,
        mut variant: ArrayEverySomeVariant,
    ) -> TNode<Boolean> {
        let outer_frame_state = JSCallReducerAssembler::frame_state_input(this as *const JSCallReducerAssembler);
        let context = JSCallReducerAssembler::context_input(this as *const JSCallReducerAssembler);
        let target = JSCallReducerAssembler::target_input(this as *const JSCallReducerAssembler);
        let mut receiver = JSCallReducerAssembler::receiver_input_as::<JSArray>(this as *const JSCallReducerAssembler);
        let mut fncallback = JSCallReducerAssembler::argument_or_undefined(this as *mut JSCallReducerAssembler, 0);
        let mut this_arg = JSCallReducerAssembler::argument_or_undefined(this as *mut JSCallReducerAssembler, 1);
        let original_length = TNodeNumber::from_t_node_smi(Self::load_js_array_length(this, receiver, kind));
        let mut frame_state_params = EverySomeFrameStateParams {
            jsgraph: JSGraphAssembler::jsgraph(this as *const JSGraphAssembler),
            shared,
            context,
            target,
            outer_frame_state,
            receiver: TNode::<Object>::from_t_node_js_array(receiver),
            callback: fncallback,
            this_arg,
            original_length: TNode::<Object>::from_t_node_number(original_length),
        };
        JSCallReducerAssembler::throw_if_not_callable(
            this as *mut JSCallReducerAssembler,
            fncallback,
            every_some_loop_lazy_frame_state(
                &raw const frame_state_params,
                JSGraphAssembler::zero_constant(this as *mut JSGraphAssembler),
                variant,
            ),
        );
        let mut out = rt::room!(GraphAssemblerLabel<1>);
        GraphAssembler::make_label_machine_representation(
            &raw mut out,
            this as *mut GraphAssembler,
            MachineRepresentation::Tagged,
        );
        {
            rt::temp!(t, ForBuilder0);
            rt::temp!(t_2, function<*const __policy_storage, *mut TNodeNumber>);
            JSCallReducerAssembler::for_zero_until(t.p(), this as *mut JSCallReducerAssembler, original_length);
            ForBuilder0::do_(t.live(), {
                function::<*const __policy_storage, *mut TNodeNumber>::construct::<ReduceArrayPrototypeEverySomeClosure>(
                    t_2.p(),
                    ReduceArrayPrototypeEverySomeClosure {
                        this_: this,
                        frame_state_params: &raw mut frame_state_params,
                        variant: &raw mut variant,
                        inference: &raw mut inference,
                        has_stability_dependency: &raw const has_stability_dependency,
                        kind: &raw mut kind,
                        receiver: &raw mut receiver,
                        fncallback: &raw mut fncallback,
                        this_arg: &raw mut this_arg,
                        out: &raw mut out,
                    },
                );
                t_2.live()
            });
        }
        GraphAssembler::goto::<TNode<Boolean>>(
            this as *mut GraphAssembler,
            &raw mut out,
            if matches!(variant, ArrayEverySomeVariant::Every) {
                JSGraphAssembler::true_constant(this as *mut JSGraphAssembler)
            } else {
                JSGraphAssembler::false_constant(this as *mut JSGraphAssembler)
            },
        );
        GraphAssembler::bind::<1, array<*mut Node, 1>, array<MachineRepresentation, 1>>(
            this as *mut GraphAssembler,
            &raw mut out,
        );
        <GraphAssemblerLabel<1>>::phi_at::<Boolean>(&raw mut out, 0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceArrayPrototypeEverySomeClosure {
    pub this_: *mut IteratingArrayBuiltinReducerAssembler,
    pub frame_state_params: *mut EverySomeFrameStateParams,
    pub variant: *mut ArrayEverySomeVariant,
    pub inference: *mut *mut MapInference,
    pub has_stability_dependency: *const bool,
    pub kind: *mut ElementsKind,
    pub receiver: *mut TNode<JSArray>,
    pub fncallback: *mut TNode<Object>,
    pub this_arg: *mut TNode<Object>,
    pub out: *mut GraphAssemblerLabel<1>,
}

impl ReduceArrayPrototypeEverySomeClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, mut k: TNodeNumber) {
        GraphAssembler::checkpoint(
            (*this).this_ as *mut GraphAssembler,
            every_some_loop_eager_frame_state((*this).frame_state_params, k, *(*this).variant),
        );
        JSCallReducerAssembler::maybe_insert_map_checks(
            (*this).this_ as *mut JSCallReducerAssembler,
            *(*this).inference,
            *(*this).has_stability_dependency,
        );
        let mut element = TNode::<Object>::new();
        let mut t = IteratingArrayBuiltinReducerAssembler::safe_load_element(
            (*this).this_,
            *(*this).kind,
            *(*this).receiver,
            k,
        );
        TupleObjectTNodeRefNumber::assign_pair(
            &mut tie::<*mut TNodeNumber, *mut TNode<Object>>(&raw mut k, &raw mut element),
            &raw mut t,
        );
        rt::local!(
            GraphAssemblerLabel0,
            continue_label = GraphAssembler::make_label((*this).this_ as *mut GraphAssembler)
        );
        element = IteratingArrayBuiltinReducerAssembler::maybe_skip_hole_object(
            (*this).this_,
            element,
            *(*this).kind,
            continue_label,
        );
        let v = JSCallReducerAssembler::js_call3(
            (*this).this_ as *mut JSCallReducerAssembler,
            *(*this).fncallback,
            *(*this).this_arg,
            element,
            TNode::<Object>::from_t_node_number(k),
            TNode::<Object>::from_t_node_js_array(*(*this).receiver),
            every_some_loop_lazy_frame_state((*this).frame_state_params, k, *(*this).variant),
        );
        if matches!(*(*this).variant, ArrayEverySomeVariant::Every) {
            GraphAssembler::goto_if_not::<TNode<Boolean>>(
                (*this).this_ as *mut GraphAssembler,
                JSGraphAssembler::to_boolean((*this).this_ as *mut JSGraphAssembler, v).to_node_ptr(),
                (*this).out,
                JSGraphAssembler::false_constant((*this).this_ as *mut JSGraphAssembler),
            );
        } else {
            GraphAssembler::goto_if::<TNode<Boolean>>(
                (*this).this_ as *mut GraphAssembler,
                JSGraphAssembler::to_boolean((*this).this_ as *mut JSGraphAssembler, v).to_node_ptr(),
                (*this).out,
                JSGraphAssembler::true_constant((*this).this_ as *mut JSGraphAssembler),
            );
        }
        GraphAssembler::goto_graph_assembler_label((*this).this_ as *mut GraphAssembler, continue_label);
        GraphAssembler::bind::<0, Array0_2<*mut Node>, Array0<MachineRepresentation, 1>>(
            (*this).this_ as *mut GraphAssembler,
            continue_label,
        );
    }
}

impl Call<TNodeNumber, ()> for ReduceArrayPrototypeEverySomeClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, k: TNodeNumber) { ReduceArrayPrototypeEverySomeClosure::call(this, k) }
}

pub unsafe fn get_callable_for_array_index_of_includes(
    variant: ArrayIndexOfIncludesVariant,
    elements_kind: ElementsKind,
    isolate: *mut Isolate,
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
            _ => Builtins::CallableFor(isolate, builtin::ArrayIndexOfHoleyDoubles),
        }
    } else {
        match elements_kind {
            ElementsKind::PACKED_SMI_ELEMENTS | ElementsKind::HOLEY_SMI_ELEMENTS => {
                Builtins::CallableFor(isolate, builtin::ArrayIncludesSmi)
            }
            ElementsKind::PACKED_ELEMENTS | ElementsKind::HOLEY_ELEMENTS => {
                Builtins::CallableFor(isolate, builtin::ArrayIncludesSmiOrObject)
            }
            ElementsKind::PACKED_DOUBLE_ELEMENTS => Builtins::CallableFor(isolate, builtin::ArrayIncludesPackedDoubles),
            _ => Builtins::CallableFor(isolate, builtin::ArrayIncludesHoleyDoubles),
        }
    }
}

impl IteratingArrayBuiltinReducerAssembler {
    pub unsafe fn reduce_array_prototype_index_of_includes(
        this: *mut Self,
        kind: ElementsKind,
        variant: ArrayIndexOfIncludesVariant,
    ) -> TNode<Object> {
        let context = JSCallReducerAssembler::context_input(this as *const JSCallReducerAssembler);
        let receiver = JSCallReducerAssembler::receiver_input_as::<JSArray>(this as *const JSCallReducerAssembler);
        let search_element = JSCallReducerAssembler::argument_or_undefined(this as *mut JSCallReducerAssembler, 0);
        let mut from_index =
            JSCallReducerAssembler::argument_or_zero_if_undefined(this as *mut JSCallReducerAssembler, 1);
        // TODO(jgruber): This currently only reduces to a stub call. Create a full
        // reduction (similar to other higher-order array builtins) instead of
        // lowering to a builtin call. E.g. Array.p.every and Array.p.some have almost
        // identical functionality.

        let mut length = TNodeNumber::from_t_node_smi(Self::load_js_array_length(this, receiver, kind));
        let elements = Self::load_elements(this, TNode::<JSObject>::from_t_node_js_array(receiver));
        let have_from_index = JSCallReducerAssembler::argument_count(this as *const JSCallReducerAssembler) > 1;
        if have_from_index {
            let mut from_index_smi = JSCallReducerAssembler::check_smi(this as *mut JSCallReducerAssembler, from_index);
            // If the index is negative, it means the offset from the end and
            // therefore needs to be added to the length. If the result is still
            // negative, it needs to be clamped to 0.
            let cond = JSGraphAssembler::number_less_than(
                this as *mut JSGraphAssembler,
                TNodeNumber::from_t_node_smi(from_index_smi),
                JSGraphAssembler::zero_constant(this as *mut JSGraphAssembler),
            );
            {
                rt::temp!(t, JSGraphAssemblerIfBuilder1Boolean);
                rt::temp!(t_2, function_2<TNodeNumber>);
                rt::temp!(t_3, function_2<TNodeNumber>);
                JSGraphAssembler::select_if::<Union<Smi, HeapNumber>>(t.p(), this as *mut JSGraphAssembler, cond);
                from_index = TNode::<Object>::from_t_node_number(JSGraphAssemblerIfBuilder1Boolean::value_2::<
                    { PHI_MACHINE_REPRESENTATION_OF_NUMBER as u8 },
                >(
                    JSGraphAssemblerIfBuilder1Boolean::expect_false(JSGraphAssemblerIfBuilder1Boolean::else_(
                        JSGraphAssemblerIfBuilder1Boolean::then(t.live(), {
                            function_2::<TNodeNumber>::construct::<
                                IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeIndexOfIncludesClosure,
                            >(
                                t_2.p(),
                                IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeIndexOfIncludesClosure {
                                    this_: this,
                                    length: &raw mut length,
                                    from_index_smi: &raw mut from_index_smi,
                                },
                            );
                            t_2.live()
                        }),
                        {
                            function_2::<TNodeNumber>::construct::<
                                IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeIndexOfIncludesClosure_2,
                            >(
                                t_3.p(),
                                IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeIndexOfIncludesClosure_2 {
                                    from_index_smi: &raw mut from_index_smi,
                                },
                            );
                            t_3.live()
                        },
                    )),
                ));
            }
        }
        JSCallReducerAssembler::call4(
            this as *mut JSCallReducerAssembler,
            &get_callable_for_array_index_of_includes(
                variant,
                kind,
                JSGraphAssembler::isolate(this as *const JSGraphAssembler),
            ),
            context,
            TNode::<Object>::from_t_node_fixed_array_base(elements),
            search_element,
            TNode::<Object>::from_t_node_number(length),
            from_index,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeIndexOfIncludesClosure {
    pub this_: *mut IteratingArrayBuiltinReducerAssembler,
    pub length: *mut TNodeNumber,
    pub from_index_smi: *mut TNode<Smi>,
}

impl IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeIndexOfIncludesClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNodeNumber {
        JSGraphAssembler::number_max(
            (*this).this_ as *mut JSGraphAssembler,
            JSGraphAssembler::number_add(
                (*this).this_ as *mut JSGraphAssembler,
                *(*this).length,
                TNodeNumber::from_t_node_smi(*(*this).from_index_smi),
            ),
            JSGraphAssembler::zero_constant((*this).this_ as *mut JSGraphAssembler),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeIndexOfIncludesClosure_2 {
    pub from_index_smi: *mut TNode<Smi>,
}

impl IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeIndexOfIncludesClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Smi> { *(*this).from_index_smi }
}

impl selftest_selection::Call<TNodeNumber, 0>
    for IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeIndexOfIncludesClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNodeNumber {
        IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeIndexOfIncludesClosure::call(this)
    }
}

impl selftest_selection::Call<TNode<Smi>, 0>
    for IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeIndexOfIncludesClosure_2
{
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Smi> {
        IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeIndexOfIncludesClosure_2::call(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromiseCtorFrameStateParams {
    pub jsgraph: *mut JSGraph,
    pub shared: SharedFunctionInfoRef,
    pub node_ptr: *mut Node,
    pub context: TNode<Context>,
    pub target: TNode<Object>,
    pub outer_frame_state: FrameState,
}

/// Remnant of old-style JSCallReducer code. Could be ported to graph assembler,
/// but probably not worth the effort.
pub unsafe fn create_construct_invoke_stub_frame_state(
    node: *mut Node,
    outer_frame_state: *mut Node,
    shared: SharedFunctionInfoRef,
    context: *mut Node,
    common: *mut CommonOperatorBuilder,
    graph: *mut TFGraph,
) -> FrameState {
    let state_info = CommonOperatorBuilder::create_frame_state_function_info(
        common,
        FrameStateType::ConstructInvokeStub,
        1,
        0,
        0,
        SharedFunctionInfoRef::object(&raw const shared),
        Handle::<BytecodeArray>::new(),
    );
    let op = CommonOperatorBuilder::frame_state(
        common,
        BytecodeOffset::none(),
        OutputFrameStateCombine::ignore(),
        state_info,
    );
    let op0 = CommonOperatorBuilder::state_values(common, 0, SparseInputMask::dense());
    let node0 = TFGraph::new_node_2(graph, op0);
    rt::scoped!(VectorNodePtrAllocator_2, params = VectorNodePtrAllocator_2::new());
    VectorNodePtrAllocator_2::push_back_move_move(&raw mut params, Node::input_at(node, RECEIVER_INPUT_INDEX));
    let op_param = CommonOperatorBuilder::state_values(
        common,
        VectorNodePtrAllocator_2::size(&raw const params) as i32,
        SparseInputMask::dense(),
    );
    let params_node = TFGraph::new_node_with_input_count(
        graph,
        op_param,
        VectorNodePtrAllocator_2::size(&raw const params) as i32,
        VectorNodePtrAllocator_2::front(&raw mut params),
        false,
    );
    FrameState::new(TFGraph::new_node_node_node_node_14(
        graph,
        op,
        params_node,
        node0,
        node0,
        context,
        Node::input_at(node, TARGET_INPUT_INDEX),
        outer_frame_state,
    ))
}

pub const TARGET_INPUT_INDEX: i32 = 0;

pub const RECEIVER_INPUT_INDEX: i32 = 1;

pub unsafe fn promise_constructor_frame_state(
    params: *const PromiseCtorFrameStateParams,
    common: *mut CommonOperatorBuilder,
    graph: *mut TFGraph,
) -> FrameState {
    create_construct_invoke_stub_frame_state(
        (*params).node_ptr,
        (*params).outer_frame_state.base.base.to_node_ptr(),
        (*params).shared,
        (*params).context.to_node_ptr(),
        common,
        graph,
    )
}

pub unsafe fn promise_constructor_lazy_frame_state(
    params: *const PromiseCtorFrameStateParams,
    constructor_frame_state: FrameState,
) -> FrameState {
    // The deopt continuation of this frame state is never called; the frame state
    // is only necessary to obtain the right stack trace.
    let jsgraph = (*params).jsgraph;
    let mut checkpoint_params: [*mut Node; 4] = [
        /* receiver */ JSGraph::undefined_constant(jsgraph).to_node_ptr(),
        /* promise */ JSGraph::undefined_constant(jsgraph).to_node_ptr(),
        /* reject function */ JSGraph::undefined_constant(jsgraph).to_node_ptr(),
        /* exception */ JSGraph::the_hole_constant(jsgraph).to_node_ptr(),
    ];
    create_java_script_builtin_continuation_frame_state(
        jsgraph,
        (*params).shared,
        builtin::PromiseConstructorLazyDeoptContinuation,
        (*params).target.to_node_ptr(),
        (*params).context.to_node_ptr(),
        &raw mut checkpoint_params as *const *mut Node,
        arraysize_2!(checkpoint_params),
        constructor_frame_state.base.base.to_node_ptr(),
        ContinuationFrameStateMode::LAZY,
    )
}

pub unsafe fn promise_constructor_lazy_with_catch_frame_state(
    params: *const PromiseCtorFrameStateParams,
    constructor_frame_state: FrameState,
    promise: TNode<JSPromise>,
    reject: TNode<JSFunction>,
) -> FrameState {
    // This continuation just returns the created promise and takes care of
    // exceptions thrown by the executor.
    let mut checkpoint_params: [*mut Node; 3] = [
        /* receiver */ JSGraph::undefined_constant((*params).jsgraph).to_node_ptr(),
        promise.to_node_ptr(),
        reject.to_node_ptr(),
    ];
    create_java_script_builtin_continuation_frame_state(
        (*params).jsgraph,
        (*params).shared,
        builtin::PromiseConstructorLazyDeoptContinuation,
        (*params).target.to_node_ptr(),
        (*params).context.to_node_ptr(),
        &raw mut checkpoint_params as *const *mut Node,
        arraysize_2!(checkpoint_params),
        constructor_frame_state.base.base.to_node_ptr(),
        ContinuationFrameStateMode::LAZY_WITH_CATCH,
    )
}

impl PromiseBuiltinReducerAssembler {
    pub unsafe fn reduce_promise_constructor(this: *mut Self, native_context: NativeContextRef) -> TNode<Object> {
        let n = JSConstructNodeBaseVtable::<1004>::new(JSCallReducerAssembler::node_ptr(
            this as *const JSCallReducerAssembler,
        ));
        let outer_frame_state = JSCallReducerAssembler::frame_state_input(this as *const JSCallReducerAssembler);
        let mut context = JSCallReducerAssembler::context_input(this as *const JSCallReducerAssembler);
        let target = Self::target_input(this);
        let mut executor = JSCallOrConstructNode::argument(&raw const n.base, 0);
        let promise_shared = JSFunctionRef::shared(
            &NativeContextRef::promise_function(
                &raw const native_context,
                JSGraphAssembler::broker(this as *const JSGraphAssembler),
            ),
            JSGraphAssembler::broker(this as *const JSGraphAssembler),
        );
        let mut frame_state_params = PromiseCtorFrameStateParams {
            jsgraph: JSGraphAssembler::jsgraph(this as *const JSGraphAssembler),
            shared: promise_shared,
            node_ptr: JSCallReducerAssembler::node_ptr(this as *const JSCallReducerAssembler),
            context,
            target,
            outer_frame_state,
        };
        // Insert a construct stub frame into the chain of frame states. This will
        // reconstruct the proper frame when deoptimizing within the constructor.
        // For the frame state, we only provide the executor parameter, even if more
        // arguments were passed. This is not observable from JS.
        let mut constructor_frame_state = promise_constructor_frame_state(
            &raw const frame_state_params,
            GraphAssembler::common(this as *const GraphAssembler),
            GraphAssembler::graph(this as *const GraphAssembler),
        );
        {
            rt::temp!(t, IfBuilder0);
            rt::temp!(t_2, function_6);
            JSGraphAssembler::if_not(
                t.p(),
                this as *mut JSGraphAssembler,
                JSGraphAssembler::object_is_callable(this as *mut JSGraphAssembler, executor),
            );
            IfBuilder0::expect_true(IfBuilder0::then(t.live(), {
                function_6::construct::<PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure_2>(
                    t_2.p(),
                    PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure_2 {
                        this_: this,
                        executor: &raw mut executor,
                        context: &raw mut context,
                        frame_state_params: &raw mut frame_state_params,
                        constructor_frame_state: &raw mut constructor_frame_state,
                    },
                );
                t_2.live()
            }));
        }
        let promise = Self::create_promise(this, context);
        // 8. CreatePromiseResolvingFunctions
        // Allocate a promise context for the closures below.
        let promise_context = Self::create_function_context(
            this,
            native_context,
            context,
            PromiseBuiltins::PROMISE_CONTEXT_LENGTH as i32,
        );
        Self::store_context_no_cell_slot(
            this,
            promise_context,
            PromiseBuiltins::PROMISE_IF_NOT_RESOLVED_SLOT as usize,
            TNode::<Object>::from_t_node_js_promise(promise),
        );
        Self::store_context_no_cell_slot(
            this,
            promise_context,
            PromiseBuiltins::DEBUG_EVENT_SLOT as usize,
            TNode::<Object>::from_t_node_boolean(JSGraphAssembler::true_constant(this as *mut JSGraphAssembler)),
        );
        // Allocate closures for the resolve and reject cases.
        let resolve_sfi = make_ref_handle::<SharedFunctionInfo, SharedFunctionInfoRef>(
            JSGraphAssembler::broker(this as *const JSGraphAssembler),
            Factory::promise_capability_default_resolve_shared_fun(Isolate::factory(JSHeapBroker::isolate(
                JSGraphAssembler::broker(this as *const JSGraphAssembler),
            ))),
        );
        let mut resolve = Self::create_closure_from_builtin_shared_function_info(this, resolve_sfi, promise_context);
        let reject_sfi = make_ref_handle::<SharedFunctionInfo, SharedFunctionInfoRef>(
            JSGraphAssembler::broker(this as *const JSGraphAssembler),
            Factory::promise_capability_default_reject_shared_fun(Isolate::factory(JSHeapBroker::isolate(
                JSGraphAssembler::broker(this as *const JSGraphAssembler),
            ))),
        );
        let mut reject = Self::create_closure_from_builtin_shared_function_info(this, reject_sfi, promise_context);
        let mut lazy_with_catch_frame_state = promise_constructor_lazy_with_catch_frame_state(
            &raw const frame_state_params,
            constructor_frame_state,
            promise,
            reject,
        );
        // 9. Call executor with both resolving functions.
        // 10a. Call reject if the call to executor threw.
        {
            rt::temp!(t, function_6);
            rt::temp!(t_2, TryCatchBuilder0);
            rt::temp!(t_3, function_95);
            JSCallReducerAssembler::try_(t_2.p(), this as *mut JSCallReducerAssembler, {
                function_6::construct::<PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure>(
                    t.p(),
                    PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure {
                        this_: this,
                        executor: &raw mut executor,
                        resolve: &raw mut resolve,
                        reject: &raw mut reject,
                        lazy_with_catch_frame_state: &raw mut lazy_with_catch_frame_state,
                    },
                );
                t.live()
            });
            TryCatchBuilder0::catch(t_2.live(), {
                function_95::construct::<PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure_3>(
                    t_3.p(),
                    PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure_3 {
                        this_: this,
                        reject: &raw mut reject,
                        lazy_with_catch_frame_state: &raw mut lazy_with_catch_frame_state,
                    },
                );
                t_3.live()
            });
        }
        TNode::from_t_node_js_promise(promise)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure_2 {
    pub this_: *mut PromiseBuiltinReducerAssembler,
    pub executor: *mut TNode<Object>,
    pub context: *mut TNode<Context>,
    pub frame_state_params: *mut PromiseCtorFrameStateParams,
    pub constructor_frame_state: *mut FrameState,
}

impl PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        JSGraphAssembler::js_call_runtime2(
            (*this).this_ as *mut JSGraphAssembler,
            FunctionId::ThrowTypeError,
            TNode::<Object>::from_t_node_smi(JSGraphAssembler::smi_constant(
                (*this).this_ as *mut JSGraphAssembler,
                Smi::from_enum_message_template(MessageTemplate::ResolverNotAFunction).value(),
            )),
            *(*this).executor,
            *(*this).context,
            promise_constructor_lazy_frame_state((*this).frame_state_params, *(*this).constructor_frame_state),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure {
    pub this_: *mut PromiseBuiltinReducerAssembler,
    pub executor: *mut TNode<Object>,
    pub resolve: *mut TNode<JSFunction>,
    pub reject: *mut TNode<JSFunction>,
    pub lazy_with_catch_frame_state: *mut FrameState,
}

impl PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        PromiseBuiltinReducerAssembler::call_promise_executor(
            (*this).this_,
            *(*this).executor,
            *(*this).resolve,
            *(*this).reject,
            *(*this).lazy_with_catch_frame_state,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure_3 {
    /// Clear pending message since the exception is not going to be rethrown.
    pub this_: *mut PromiseBuiltinReducerAssembler,
    pub reject: *mut TNode<JSFunction>,
    pub lazy_with_catch_frame_state: *mut FrameState,
}

impl PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, exception: TNode<Object>) {
        // Clear pending message since the exception is not going to be rethrown.
        JSGraphAssembler::clear_pending_message((*this).this_ as *mut JSGraphAssembler);
        PromiseBuiltinReducerAssembler::call_promise_reject(
            (*this).this_,
            *(*this).reject,
            exception,
            *(*this).lazy_with_catch_frame_state,
        );
    }
}

impl roundtrip_command::Call for PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) { PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure_2::call(this) }
}

impl roundtrip_command::Call for PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) { PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure::call(this) }
}

impl Call<TNode<Object>, ()> for PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self, exception: TNode<Object>) {
        PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure_3::call(this, exception)
    }
}

impl JSCallReducer {
    pub unsafe fn release_effect_and_control_from_assembler(
        this: *mut Self,
        gasm: *mut JSCallReducerAssembler,
    ) -> pair<*mut Node, *mut Node> {
        let catch_scope = JSGraphAssembler::catch_scope(gasm as *const JSGraphAssembler);
        if CatchScope::has_handler(catch_scope) && CatchScope::has_exceptional_control_flow(catch_scope) {
            let mut handler_exception = TNode::<Object>::new();
            let mut handler_effect = Effect::new(std::ptr::null_mut::<Node>());
            let mut handler_control = Control::new(std::ptr::null_mut::<Node>());
            CatchScope::merge_exceptional_paths(
                JSGraphAssembler::catch_scope(gasm as *const JSGraphAssembler),
                &raw mut handler_exception,
                &raw mut handler_effect,
                &raw mut handler_control,
            );
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                JSGraphAssembler::outermost_handler(gasm as *const JSGraphAssembler),
                handler_exception.to_node_ptr(),
                handler_effect.base.to_node_ptr(),
                handler_control.base.to_node_ptr(),
            );
        }
        pair::<*mut Node, *mut Node>::with_u1_effect(
            GraphAssembler::effect(gasm as *const GraphAssembler),
            GraphAssembler::control(gasm as *const GraphAssembler),
        )
    }

    /// The pendant to replace_with_value when using GraphAssembler-based reductions.
    pub unsafe fn replace_with_subgraph(
        this: *mut Self,
        gasm: *mut JSCallReducerAssembler,
        subgraph: *mut Node,
    ) -> Reduction {
        // TODO(jgruber): Consider a less fiddly way of integrating the new subgraph
        // into the outer graph. For instance, the subgraph could be created in
        // complete isolation, and then plugged into the outer graph in one go.
        // Instead of manually tracking if_exception nodes, we could iterate the
        // subgraph.

        // Replace the Call node with the newly-produced subgraph.
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            JSCallReducerAssembler::node_ptr(gasm),
            subgraph,
            GraphAssembler::effect(gasm as *const GraphAssembler).base.to_node_ptr(),
            GraphAssembler::control(gasm as *const GraphAssembler).base.to_node_ptr(),
        );
        // Wire exception edges contained in the newly-produced subgraph into the
        // outer graph.
        let catch_scope = JSGraphAssembler::catch_scope(gasm as *const JSGraphAssembler);
        if CatchScope::has_handler(catch_scope) && CatchScope::has_exceptional_control_flow(catch_scope) {
            let mut handler_exception = TNode::<Object>::new();
            let mut handler_effect = Effect::new(std::ptr::null_mut::<Node>());
            let mut handler_control = Control::new(std::ptr::null_mut::<Node>());
            CatchScope::merge_exceptional_paths(
                JSGraphAssembler::catch_scope(gasm as *const JSGraphAssembler),
                &raw mut handler_exception,
                &raw mut handler_effect,
                &raw mut handler_control,
            );
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                JSGraphAssembler::outermost_handler(gasm as *const JSGraphAssembler),
                handler_exception.to_node_ptr(),
                handler_effect.base.to_node_ptr(),
                handler_control.base.to_node_ptr(),
            );
        }
        AdvancedReducer::replace(subgraph)
    }

    pub unsafe fn reduce_math_unary(this: *mut Self, node: *mut Node, op: *const Operator) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
        if !matches!(CallParameters::speculation_mode(p), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        if JSCallNodeBaseVtable::<997>::argument_count(&raw const n) < 1 {
            let value = JSGraph::nan_constant(Self::jsgraph(this)).to_node_ptr();
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                value,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::replace(value);
        }
        rt::object!(
            a = JSCallReducerAssembler::construct(
                this,
                node,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>()
            )
        );
        let subgraph = JSCallReducerAssembler::reduce_math_unary(a, op).to_node_ptr();
        Self::replace_with_subgraph(this, a, subgraph)
    }

    pub unsafe fn reduce_math_binary(this: *mut Self, node: *mut Node, op: *const Operator) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
        if !matches!(CallParameters::speculation_mode(p), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        if JSCallNodeBaseVtable::<997>::argument_count(&raw const n) < 1 {
            let value = JSGraph::nan_constant(Self::jsgraph(this)).to_node_ptr();
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                value,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::replace(value);
        }
        rt::object!(
            a = JSCallReducerAssembler::construct(
                this,
                node,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>()
            )
        );
        let subgraph = JSCallReducerAssembler::reduce_math_binary(a, op).to_node_ptr();
        Self::replace_with_subgraph(this, a, subgraph)
    }

    /// ES6 section 20.2.2.19 Math.imul ( x, y )
    pub unsafe fn reduce_math_imul(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
        if !matches!(CallParameters::speculation_mode(p), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        if JSCallNodeBaseVtable::<997>::argument_count(&raw const n) < 1 {
            let value = JSGraph::zero_constant(Self::jsgraph(this)).to_node_ptr();
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                value,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::replace(value);
        }
        let mut left = JSCallOrConstructNode::argument(&raw const n.base, 0).to_node_ptr();
        let mut right = JSCallOrConstructNode::argument_or(
            &raw const n.base,
            1,
            TNode::<Object>::from_t_node_number(JSGraph::zero_constant(Self::jsgraph(this))),
        )
        .to_node_ptr();
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        left = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_effect_node_control(
                Self::graph(this),
                SimplifiedOperatorBuilder::speculative_to_number(
                    Self::simplified(this),
                    NumberOperationHint::NumberOrOddball,
                    CallParameters::feedback(p),
                ),
                left,
                effect,
                control,
            ),
        );
        right = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_effect_node_control(
                Self::graph(this),
                SimplifiedOperatorBuilder::speculative_to_number(
                    Self::simplified(this),
                    NumberOperationHint::NumberOrOddball,
                    CallParameters::feedback(p),
                ),
                right,
                effect,
                control,
            ),
        );
        left = TFGraph::new_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_to_uint32(Self::simplified(this)),
            left,
        );
        right = TFGraph::new_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_to_uint32(Self::simplified(this)),
            right,
        );
        let value = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_imul(Self::simplified(this)),
            left,
            right,
        );
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            value,
            effect.base.to_node_ptr(),
            std::ptr::null_mut::<Node>(),
        );
        AdvancedReducer::replace(value)
    }

    /// ES6 section 20.2.2.11 Math.clz32 ( x )
    pub unsafe fn reduce_math_clz32(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
        if !matches!(CallParameters::speculation_mode(p), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        if JSCallNodeBaseVtable::<997>::argument_count(&raw const n) < 1 {
            let value = JSGraph::constant_no_hole(Self::jsgraph(this), 32.0);
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                value,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::replace(value);
        }
        let mut input = JSCallOrConstructNode::argument(&raw const n.base, 0).to_node_ptr();
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        input = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_effect_node_control(
                Self::graph(this),
                SimplifiedOperatorBuilder::speculative_to_number(
                    Self::simplified(this),
                    NumberOperationHint::NumberOrOddball,
                    CallParameters::feedback(p),
                ),
                input,
                effect,
                control,
            ),
        );
        input = TFGraph::new_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_to_uint32(Self::simplified(this)),
            input,
        );
        let value = TFGraph::new_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_clz32(Self::simplified(this)),
            input,
        );
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            value,
            effect.base.to_node_ptr(),
            std::ptr::null_mut::<Node>(),
        );
        AdvancedReducer::replace(value)
    }

    /// ES6 section 20.2.2.24 Math.max ( value1, value2, ...values )
    /// ES6 section 20.2.2.25 Math.min ( value1, value2, ...values )
    pub unsafe fn reduce_math_min_max(
        this: *mut Self,
        node: *mut Node,
        op: *const Operator,
        empty_value: *mut Node,
    ) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
        if !matches!(CallParameters::speculation_mode(p), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        if JSCallNodeBaseVtable::<997>::argument_count(&raw const n) < 1 {
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                empty_value,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::replace(empty_value);
        }
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        effect = TFGraph::new_node_node_node_operator::<Object>(
            Self::graph(this),
            SimplifiedOperatorBuilder::speculative_to_number(
                Self::simplified(this),
                NumberOperationHint::NumberOrOddball,
                CallParameters::feedback(p),
            ),
            JSCallOrConstructNode::argument(&raw const n.base, 0),
            effect,
            control,
        );
        let mut value = effect;
        let mut i: i32 = 1;
        while i < JSCallNodeBaseVtable::<997>::argument_count(&raw const n) {
            effect = TFGraph::new_node_node_node_operator::<Object>(
                Self::graph(this),
                SimplifiedOperatorBuilder::speculative_to_number(
                    Self::simplified(this),
                    NumberOperationHint::NumberOrOddball,
                    CallParameters::feedback(p),
                ),
                JSCallOrConstructNode::argument(&raw const n.base, i),
                effect,
                control,
            );
            let input = effect;
            value = TFGraph::new_node_node_operator_node(Self::graph(this), op, value, input);
            i += 1;
        }
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            value,
            effect,
            std::ptr::null_mut::<Node>(),
        );
        AdvancedReducer::replace(value)
    }

    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction {
        match Node::opcode(node) {
            IrOpcodeValue::JSConstruct => return Self::reduce_js_construct(this, node),
            IrOpcodeValue::JSConstructWithArrayLike => return Self::reduce_js_construct_with_array_like(this, node),
            IrOpcodeValue::JSConstructWithSpread => return Self::reduce_js_construct_with_spread(this, node),
            IrOpcodeValue::JSConstructForwardAllArgs => return Self::reduce_js_construct_forward_all_args(this, node),
            IrOpcodeValue::JSCall => return Self::reduce_js_call(this, node),
            IrOpcodeValue::JSCallWithArrayLike => return Self::reduce_js_call_with_array_like(this, node),
            IrOpcodeValue::JSCallWithSpread => return Self::reduce_js_call_with_spread(this, node),
            _ => {}
        }
        Reducer::no_change()
    }

    /// Processes the waitlist gathered while the reducer was running,
    /// and does a final attempt to reduce the nodes in the waitlist.
    pub unsafe fn finalize(this: *mut Self) {
        // TODO(turbofan): This is not the best solution; ideally we would be able
        // to teach the GraphReducer about arbitrary dependencies between different
        // nodes, even if they don't show up in the use list of the other node.
        rt::object!(waitlist = SetNodePtrAllocator::construct_move(&raw mut (*this).waitlist));
        let mut begin = SetNodePtrAllocator::begin_const(waitlist);
        let end = SetNodePtrAllocator::end_const(waitlist);
        while ne_tree_const_iterator::<*mut Node, __tree_node<*mut Node, *mut Node>>(begin, end) {
            let node = *TreeConstIteratorNodePtr::deref::<*mut Node>(&raw const begin);
            if !Node::is_dead(node) {
                // Remember the max node id before reduction.
                let max_id = TFGraph::node_count(Self::graph(this)).wrapping_sub(1) as u32;
                let reduction = Self::reduce(this, node);
                if reduction.changed() {
                    let replacement = reduction.replacement();
                    if replacement == node {
                        AdvancedReducer::revisit(this as *mut AdvancedReducer, node);
                    } else {
                        AdvancedReducer::replace_with_replacement_and_max_id(
                            this as *mut AdvancedReducer,
                            node,
                            replacement,
                            max_id,
                        );
                    }
                }
            }
            TreeConstIteratorNodePtr::inc(&raw mut begin);
        }
    }

    /// ES6 section 22.1.1 The Array Constructor
    pub unsafe fn reduce_array_constructor(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
        if matches!(CallParameters::speculation_mode(p), SpeculationMode::DisallowSpeculation) {
            return Reducer::no_change();
        }
        // Turn the {node} into a {JSCreateArray} call.
        let target = JSCallNodeBaseVtable::<997>::target(&raw const n).to_node_ptr();
        let arity = CallParameters::arity_without_implicit_args(p) as usize;
        Node::remove_input(node, JSCallOrConstructNode::feedback_vector_index(&raw const n.base));
        NodeProperties::replace_value_input(node, target, 0);
        NodeProperties::replace_value_input(node, target, 1);
        NodeProperties::change_op(
            node,
            JSOperatorBuilder::create_array(
                Self::javascript(this),
                arity,
                OptionalRef::<AllocationSiteRef>::from_nullopt_t(NULLOPT),
                CallParameters::feedback(JSCallNodeBaseVtable::<997>::parameters(&raw const n)),
            ),
        );
        Reducer::changed(node)
    }

    /// ES6 section 19.3.1.1 Boolean ( value )
    pub unsafe fn reduce_boolean_constructor(this: *mut Self, node: *mut Node) -> Reduction {
        // Replace the {node} with a proper {ToBoolean} operator.
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let mut value =
            JSCallOrConstructNode::argument_or_undefined(&raw const n.base, 0, Self::jsgraph(this)).to_node_ptr();
        value = TFGraph::new_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::to_boolean(Self::simplified(this)),
            value,
        );
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            value,
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<Node>(),
        );
        AdvancedReducer::replace(value)
    }

    /// https://tc39.es/ecma262/#sec-object-constructor
    pub unsafe fn reduce_object_constructor(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        if JSCallNodeBaseVtable::<997>::argument_count(&raw const n) < 1 {
            return Reducer::no_change();
        }
        let value = JSCallOrConstructNode::argument(&raw const n.base, 0).to_node_ptr();
        let effect = n.base.base.effect();
        // We can fold away the Tagged<Object>(x) call if |x| is definitely not a
        // primitive.
        if NodeProperties::can_be_primitive(Self::broker(this), value, effect) {
            if !NodeProperties::can_be_null_or_undefined(Self::broker(this), value, effect) {
                // Turn the {node} into a {JSToObject} call if we know that
                // the {value} cannot be null or undefined.
                NodeProperties::replace_value_inputs(node, value);
                NodeProperties::change_op(node, JSOperatorBuilder::to_object(Self::javascript(this)));
                return Reducer::changed(node);
            }
        } else {
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                value,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::replace(value);
        }
        Reducer::no_change()
    }

    /// ES6 section 19.2.3.1 Function.prototype.apply ( thisArg, argArray )
    pub unsafe fn reduce_function_prototype_apply(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
        let new_feedback_relation: CallFeedbackRelation =
            if matches!(CallParameters::feedback_relation(p), CallFeedbackRelation::Receiver) {
                CallFeedbackRelation::Target
            } else {
                CallFeedbackRelation::Unrelated
            };
        let mut arity = CallParameters::arity_without_implicit_args(p);
        if arity < 2 {
            // Degenerate cases.
            let mut convert_mode = ConvertReceiverMode::NullOrUndefined;
            if arity == 0 {
                // Neither thisArg nor argArray was provided.
                convert_mode = ConvertReceiverMode::NullOrUndefined;
                Node::replace_input(
                    node,
                    JSCallNodeBaseVtable::<997>::target_index(),
                    JSCallNodeBaseVtable::<997>::receiver(&raw const n).to_node_ptr(),
                );
                Node::replace_input(
                    node,
                    JSCallNodeBaseVtable::<997>::receiver_index(),
                    JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr(),
                );
            } else {
                // The argArray was not provided, just remove the {target}.
                convert_mode = ConvertReceiverMode::Any;
                Node::remove_input(node, JSCallNodeBaseVtable::<997>::target_index());
                arity = arity.wrapping_sub(1);
            }
            // Change {node} to a {js_call} and try to reduce further.
            NodeProperties::change_op(
                node,
                JSOperatorBuilder::call(
                    Self::javascript(this),
                    JSCallOrConstructNode::arity_for_argc(arity) as usize,
                    CallParameters::frequency(p),
                    CallParameters::feedback(p),
                    convert_mode,
                    CallParameters::speculation_mode(p),
                    new_feedback_relation,
                ),
            );
            return Reducer::changed(node).followed_by(Self::reduce_js_call(this, node));
        }
        // Turn the js_call into a JSCallWithArrayLike.
        // If {argArray} can be null or undefined, we have to generate branches since
        // JSCallWithArrayLike would throw for null or undefined.

        let target = JSCallNodeBaseVtable::<997>::receiver(&raw const n).to_node_ptr();
        let this_argument = JSCallOrConstructNode::argument(&raw const n.base, 0).to_node_ptr();
        let arguments_list = JSCallOrConstructNode::argument(&raw const n.base, 1).to_node_ptr();
        let context = n.base.base.context().to_node_ptr();
        let frame_state = n.base.base.frame_state();
        let mut effect = n.base.base.effect();
        let mut control = n.base.base.control();
        // If {arguments_list} cannot be null or undefined, we don't need
        // to expand this {node} to control-flow.
        if !NodeProperties::can_be_null_or_undefined(Self::broker(this), arguments_list, effect) {
            // Massage the value inputs appropriately.
            Node::replace_input(node, JSCallNodeBaseVtable::<997>::target_index(), target);
            Node::replace_input(node, JSCallNodeBaseVtable::<997>::receiver_index(), this_argument);
            Node::replace_input(node, JSCallOrConstructNode::argument_index(0), arguments_list);
            while {
                let v = arity;
                arity = v.wrapping_sub(1);
                v
            } > 1
            {
                Node::remove_input(node, JSCallOrConstructNode::argument_index(1));
            }
            // Morph the {node} to a {JSCallWithArrayLike}.
            NodeProperties::change_op(
                node,
                JSOperatorBuilder::call_with_array_like(
                    Self::javascript(this),
                    CallParameters::frequency(p),
                    CallParameters::feedback(p),
                    CallParameters::speculation_mode(p),
                    new_feedback_relation,
                ),
            );
            return Reducer::changed(node).followed_by(Self::reduce_js_call_with_array_like(this, node));
        }
        // Check whether {arguments_list} is null.
        let check_null = TFGraph::new_node::<Null>(
            Self::graph(this),
            SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
            arguments_list,
            JSGraph::null_constant(Self::jsgraph(this)),
        );
        Control::assign(
            &raw mut control,
            TFGraph::new_node_control_node(
                Self::graph(this),
                CommonOperatorBuilder::branch(Self::common(this), BranchHint::False, BranchSemantics::Unspecified),
                check_null,
                control,
            ),
        );
        let if_null = TFGraph::new_node_operator_control(
            Self::graph(this),
            CommonOperatorBuilder::if_true(Self::common(this)),
            control,
        );
        Control::assign(
            &raw mut control,
            TFGraph::new_node_operator_control(
                Self::graph(this),
                CommonOperatorBuilder::if_false(Self::common(this)),
                control,
            ),
        );
        // Check whether {arguments_list} is undefined.
        let check_undefined = TFGraph::new_node::<Undefined>(
            Self::graph(this),
            SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
            arguments_list,
            JSGraph::undefined_constant(Self::jsgraph(this)),
        );
        Control::assign(
            &raw mut control,
            TFGraph::new_node_control_node(
                Self::graph(this),
                CommonOperatorBuilder::branch(Self::common(this), BranchHint::False, BranchSemantics::Unspecified),
                check_undefined,
                control,
            ),
        );
        let if_undefined = TFGraph::new_node_operator_control(
            Self::graph(this),
            CommonOperatorBuilder::if_true(Self::common(this)),
            control,
        );
        Control::assign(
            &raw mut control,
            TFGraph::new_node_operator_control(
                Self::graph(this),
                CommonOperatorBuilder::if_false(Self::common(this)),
                control,
            ),
        );
        // Lower to {JSCallWithArrayLike} if {arguments_list} is neither null
        // nor undefined.
        let mut effect0 = effect.base.to_node_ptr();
        let mut control0 = control.base.to_node_ptr();
        control0 = TFGraph::new_node_node_node_heap_object(
            Self::graph(this),
            JSOperatorBuilder::call_with_array_like(
                Self::javascript(this),
                CallParameters::frequency(p),
                CallParameters::feedback(p),
                CallParameters::speculation_mode(p),
                new_feedback_relation,
            ),
            target,
            this_argument,
            arguments_list,
            JSCallOrConstructNode::feedback_vector(&raw const n.base),
            context,
            frame_state,
            effect0,
            control0,
        );
        effect0 = control0;
        let value0 = effect0;
        // Lower to {js_call} if {arguments_list} is either null or undefined.
        let mut effect1 = effect.base.to_node_ptr();
        let mut control1 = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::merge(Self::common(this), 2),
            if_null,
            if_undefined,
        );
        control1 = TFGraph::new_node_node_t_node_node::<HeapObject>(
            Self::graph(this),
            JSOperatorBuilder::call(
                Self::javascript(this),
                JSCallOrConstructNode::arity_for_argc(0) as usize,
                &CallFrequency::new(),
                &FeedbackSource::new(),
                ConvertReceiverMode::Any,
                SpeculationMode::DisallowSpeculation,
                CallFeedbackRelation::Unrelated,
            ),
            target,
            this_argument,
            JSCallOrConstructNode::feedback_vector(&raw const n.base),
            context,
            frame_state,
            effect1,
            control1,
        );
        effect1 = control1;
        let value1 = effect1;
        // Rewire potential exception edges.
        let mut if_exception: *mut Node = std::ptr::null_mut::<Node>();
        if NodeProperties::is_exceptional_call(node, &raw mut if_exception) {
            // Create appropriate {if_exception} and {if_success} nodes.
            let if_exception0 = TFGraph::new_node_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_exception(Self::common(this)),
                control0,
                effect0,
            );
            control0 = TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_success(Self::common(this)),
                control0,
            );
            let if_exception1 = TFGraph::new_node_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_exception(Self::common(this)),
                control1,
                effect1,
            );
            control1 = TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_success(Self::common(this)),
                control1,
            );
            // Join the exception edges.
            let merge = TFGraph::new_node_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::merge(Self::common(this), 2),
                if_exception0,
                if_exception1,
            );
            let ephi = TFGraph::new_node_node_node_operator_3(
                Self::graph(this),
                CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                if_exception0,
                if_exception1,
                merge,
            );
            let phi = TFGraph::new_node_node_node_operator_3(
                Self::graph(this),
                CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Tagged, 2),
                if_exception0,
                if_exception1,
                merge,
            );
            AdvancedReducer::replace_with_value(this as *mut AdvancedReducer, if_exception, phi, ephi, merge);
        }
        // Join control paths.
        Control::assign(
            &raw mut control,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::merge(Self::common(this), 2),
                control0,
                control1,
            ),
        );
        Effect::assign(
            &raw mut effect,
            TFGraph::new_node_node_control_node(
                Self::graph(this),
                CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                effect0,
                effect1,
                control,
            ),
        );
        let value = TFGraph::new_node_node_control_node(
            Self::graph(this),
            CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Tagged, 2),
            value0,
            value1,
            control,
        );
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            value,
            effect.base.to_node_ptr(),
            control.base.to_node_ptr(),
        );
        AdvancedReducer::replace(value)
    }

    /// https://tc39.es/ecma262/#sec-function.prototype.bind
    pub unsafe fn reduce_function_prototype_bind(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
        if !matches!(CallParameters::speculation_mode(p), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        // Value inputs to the {node} are as follows:
        //
        //  - target, which is Function.prototype.bind JSFunction
        //  - receiver, which is the [[BoundTargetFunction]]
        //  - bound_this (optional), which is the [[BoundThis]]
        //  - and all the remaining value inputs are [[BoundArguments]]
        let receiver = JSCallNodeBaseVtable::<997>::receiver(&raw const n).to_node_ptr();
        let context = n.base.base.context().to_node_ptr();
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        // Ensure that the {receiver} is known to be a JSBoundFunction or
        // a JSFunction with the same [[Prototype]], and all maps we've
        // seen for the {receiver} so far indicate that {receiver} is
        // definitely a constructor or not a constructor.
        rt::object!(inference = MapInference::construct(Self::broker(this), receiver, effect));
        if !MapInference::have_maps(inference) {
            return Reducer::no_change();
        }
        let receiver_maps = MapInference::get_maps(inference);
        let first_receiver_map = (*receiver_maps).index(0);
        let is_constructor = MapRef::is_constructor(&raw const first_receiver_map);
        let prototype = MapRef::prototype(&raw const first_receiver_map, Self::broker(this));
        let mut begin = ZoneCompactSet::<MapRef>::begin(receiver_maps);
        let end = ZoneCompactSet::<MapRef>::end(receiver_maps);
        while begin.ne(end) {
            let receiver_map = begin.deref();
            let map_prototype = MapRef::prototype(&raw const receiver_map, Self::broker(this));
            // Check for consistency among the {receiver_maps}.
            if !ObjectRef::equals(&raw const map_prototype.base, prototype.base)
                || MapRef::is_constructor(&raw const receiver_map) != is_constructor
                || !is_js_function_or_bound_function_or_wrapped_function(MapRef::instance_type(&raw const receiver_map))
            {
                return MapInference::no_change(inference);
            }
            // Disallow binding of slow-mode functions. We need to figure out
            // whether the length and name property are in the original state.
            if MapRef::is_dictionary_map(&raw const receiver_map) {
                return MapInference::no_change(inference);
            }
            // Check whether the length and name properties are still present
            // as AccessorInfo objects. In that case, their values can be
            // recomputed even if the actual value of the object changes.
            // This mirrors the checks done in builtins-function-gen.cc at
            // runtime otherwise.
            let minimum_nof_descriptors = JSFunctionOrBoundFunctionOrWrappedFunction::LENGTH_DESCRIPTOR_INDEX
                .max(JSFunctionOrBoundFunctionOrWrappedFunction::NAME_DESCRIPTOR_INDEX)
                .wrapping_add(1);
            if MapRef::number_of_own_descriptors(&raw const receiver_map) < minimum_nof_descriptors {
                return MapInference::no_change(inference);
            }
            let length_index =
                InternalIndex::new(JSFunctionOrBoundFunctionOrWrappedFunction::LENGTH_DESCRIPTOR_INDEX as usize);
            let name_index =
                InternalIndex::new(JSFunctionOrBoundFunctionOrWrappedFunction::NAME_DESCRIPTOR_INDEX as usize);
            let length_string = JSHeapBroker::length_string(Self::broker(this)).base;
            let name_string = JSHeapBroker::name_string(Self::broker(this)).base;
            let length_value = MapRef::get_strong_value(&raw const receiver_map, Self::broker(this), length_index);
            let name_value = MapRef::get_strong_value(&raw const receiver_map, Self::broker(this), name_index);
            if !length_value.to_bool() || !name_value.to_bool() {
                if JSHeapBroker::tracing_enabled(Self::broker(this)) {
                    {
                        rt::temp!(t, StdoutStream);
                        rt::temp!(t_2, basic_string<i8>);
                        StdoutStream::construct(t.p());
                        basic_ostream::shl(
                            shl::<StdoutStream, 2>(
                                shl_3::<StdoutStream, i32>(
                                    shl::<StdoutStream, 2>(
                                        shl::<StdoutStream, 38>(
                                            shl::<StdoutStream, 3>(
                                                shl_map_ref(
                                                    shl::<StdoutStream, 35>(
                                                        shl::<StdoutStream, 9>(
                                                            shl_string_2(t.live(), {
                                                                JSHeapBroker::trace(t_2.p(), Self::broker(this));
                                                                t_2.live()
                                                            }),
                                                            rt::literal(b"Missing \0"),
                                                        ),
                                                        rt::literal(b"name or length descriptors on map \0"),
                                                    ),
                                                    receiver_map,
                                                ),
                                                rt::literal(b" (\0"),
                                            ),
                                            rt::literal(b"../../src/compiler/js-call-reducer.cc\0"),
                                        ),
                                        rt::literal(b":\0"),
                                    ),
                                    3422,
                                ),
                                rt::literal(b")\0"),
                            ) as *mut basic_ostream,
                            Some(endl),
                        );
                    }
                }
                return MapInference::no_change(inference);
            }
            if !ObjectRef::equals(
                &MapRef::get_property_key(&raw const receiver_map, Self::broker(this), length_index).base.base,
                length_string.base.base.base,
            ) || !ObjectRef::is_accessor_info(ArrowOperatorHelper::<ObjectRef>::arrow(
                &mut length_value.arrow_object_ref(),
            )) || !ObjectRef::equals(
                &MapRef::get_property_key(&raw const receiver_map, Self::broker(this), name_index).base.base,
                name_string.base.base.base,
            ) || !ObjectRef::is_accessor_info(ArrowOperatorHelper::<ObjectRef>::arrow(
                &mut name_value.arrow_object_ref(),
            )) {
                return MapInference::no_change(inference);
            }
            ZoneCompactSetConstIterator::inc(&raw mut begin);
        }
        // Choose the map for the resulting JSBoundFunction (but bail out in case of a
        // custom prototype).
        let map: MapRef = if is_constructor {
            NativeContextRef::bound_function_with_constructor_map(&Self::native_context(this), Self::broker(this))
        } else {
            NativeContextRef::bound_function_without_constructor_map(&Self::native_context(this), Self::broker(this))
        };
        if !ObjectRef::equals(&MapRef::prototype(&raw const map, Self::broker(this)).base, prototype.base) {
            return MapInference::no_change(inference);
        }
        MapInference::rely_on_maps_prefer_stability(
            inference,
            Self::dependencies(this),
            Self::jsgraph(this),
            &raw mut effect,
            control,
            CallParameters::feedback(p),
        );
        // Replace the {node} with a JSCreateBoundFunction.
        let arity = JSCallNodeBaseVtable::<997>::argument_count(&raw const n);
        if arity > 0 {
            let fixed_array_map = JSHeapBroker::fixed_array_map(Self::broker(this));
            let mut ab = AllocationBuilder::new(
                Self::jsgraph(this),
                Self::broker(this),
                effect.base.to_node_ptr(),
                control.base.to_node_ptr(),
            );
            if !AllocationBuilder::can_allocate_array(&raw mut ab, arity, fixed_array_map, AllocationType::Young) {
                return Reducer::no_change();
            }
        }
        let arity_with_bound_this = arity.max(BOUND_THIS);
        let input_count = arity_with_bound_this.wrapping_add(RECEIVER_CONTEXT_EFFECT_AND_CONTROL);
        let inputs = Zone::allocate_array::<*mut Node>(TFGraph::zone(Self::graph(this)), input_count as usize);
        let mut cursor: i32 = 0;
        let v = cursor;
        cursor = v.wrapping_add(1);
        *inputs.offset(v as isize) = receiver;
        *inputs.offset({
            let v_2 = cursor;
            cursor = v_2.wrapping_add(1);
            v_2
        } as isize) =
            JSCallOrConstructNode::argument_or_undefined(&raw const n.base, 0, Self::jsgraph(this)).to_node_ptr(); // bound_this.
        for i in 1..arity {
            let v_2 = cursor;
            cursor = v_2.wrapping_add(1);
            *inputs.offset(v_2 as isize) = JSCallOrConstructNode::argument(&raw const n.base, i).to_node_ptr();
        }
        let v_2 = cursor;
        cursor = v_2.wrapping_add(1);
        *inputs.offset(v_2 as isize) = context;
        let v_3 = cursor;
        cursor = v_3.wrapping_add(1);
        *inputs.offset(v_3 as isize) = effect.base.to_node_ptr();
        let v_4 = cursor;
        cursor = v_4.wrapping_add(1);
        *inputs.offset(v_4 as isize) = control.base.to_node_ptr();
        let value = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_with_input_count(
                Self::graph(this),
                JSOperatorBuilder::create_bound_function(
                    Self::javascript(this),
                    arity_with_bound_this.wrapping_sub(BOUND_THIS) as usize,
                    map,
                ),
                input_count,
                inputs,
                false,
            ),
        );
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            value,
            effect.base.to_node_ptr(),
            control.base.to_node_ptr(),
        );
        AdvancedReducer::replace(value)
    }
}

/// Replace the {node} with a JSCreateBoundFunction.
pub const BOUND_THIS: i32 = 1;

pub const RECEIVER_CONTEXT_EFFECT_AND_CONTROL: i32 = 4;

impl JSCallReducer {
    /// ES6 section 19.2.3.3 Function.prototype.call (thisArg, ...args)
    pub unsafe fn reduce_function_prototype_call(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
        let target = JSCallNodeBaseVtable::<997>::target(&raw const n).to_node_ptr();
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        // Change context of {node} to the Function.prototype.call context,
        // to ensure any exception is thrown in the correct context.
        let m = HeapObjectMatcherImpl::new(target);
        let context: *mut Node = if ValueMatcherHeapObject::has_resolved_value(&raw const m.base)
            && ObjectRef::is_js_function(&HeapObjectMatcherImpl::ref_(&raw const m, Self::broker(this)).base)
        {
            let function =
                ObjectRef::as_js_function(&HeapObjectMatcherImpl::ref_(&raw const m, Self::broker(this)).base);
            JSGraph::constant_no_hole_object_ref(
                Self::jsgraph(this),
                JSFunctionRef::context(&raw const function, Self::broker(this)).base.base,
                Self::broker(this),
            )
        } else {
            Effect::assign(
                &raw mut effect,
                TFGraph::new_node_effect_node_control(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::load_field(
                        Self::simplified(this),
                        &AccessBuilder::for_js_function_context(),
                    ),
                    target,
                    effect,
                    control,
                ),
            )
        };
        NodeProperties::replace_context_input(node, context);
        NodeProperties::replace_effect_input(node, effect.base.to_node_ptr(), 0);
        // Remove the target from {node} and use the receiver as target instead, and
        // the thisArg becomes the new target.  If thisArg was not provided, insert
        // undefined instead.
        let mut arity = CallParameters::arity_without_implicit_args(p);
        let mut convert_mode = ConvertReceiverMode::NullOrUndefined;
        if arity == 0 {
            // The thisArg was not provided, use undefined as receiver.
            convert_mode = ConvertReceiverMode::NullOrUndefined;
            Node::replace_input(
                node,
                JSCallNodeBaseVtable::<997>::target_index(),
                JSCallNodeBaseVtable::<997>::receiver(&raw const n).to_node_ptr(),
            );
            Node::replace_input(
                node,
                JSCallNodeBaseVtable::<997>::receiver_index(),
                JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr(),
            );
        } else {
            // Just remove the target, which is the first value input.
            convert_mode = ConvertReceiverMode::Any;
            Node::remove_input(node, JSCallNodeBaseVtable::<997>::target_index());
            arity = arity.wrapping_sub(1);
        }
        NodeProperties::change_op(
            node,
            JSOperatorBuilder::call(
                Self::javascript(this),
                JSCallOrConstructNode::arity_for_argc(arity) as usize,
                CallParameters::frequency(p),
                CallParameters::feedback(p),
                convert_mode,
                CallParameters::speculation_mode(p),
                CallFeedbackRelation::Unrelated,
            ),
        );
        // Try to further reduce the js_call {node}.
        Reducer::changed(node).followed_by(Self::reduce_js_call(this, node))
    }

    /// ES6 section 19.2.3.6 Function.prototype [ @@hasInstance ] (V)
    pub unsafe fn reduce_function_prototype_has_instance(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let receiver = JSCallNodeBaseVtable::<997>::receiver(&raw const n).to_node_ptr();
        let object =
            JSCallOrConstructNode::argument_or_undefined(&raw const n.base, 0, Self::jsgraph(this)).to_node_ptr();
        let context = n.base.base.context().to_node_ptr();
        let frame_state = n.base.base.frame_state();
        let effect = n.base.base.effect();
        let control = n.base.base.control();
        // TODO(turbofan): If JSOrdinaryToInstance raises an exception, the
        // stack trace doesn't contain the @@hasInstance call; we have the
        // corresponding bug in the baseline case. Some massaging of the frame
        // state would be necessary here.

        // Morph this {node} into a JSOrdinaryHasInstance node.
        Node::replace_input(node, 0, receiver);
        Node::replace_input(node, 1, object);
        Node::replace_input(node, 2, context);
        Node::replace_input(node, 3, frame_state.base.base.to_node_ptr());
        Node::replace_input(node, 4, effect.base.to_node_ptr());
        Node::replace_input(node, 5, control.base.to_node_ptr());
        Node::trim_input_count(node, 6);
        NodeProperties::change_op(node, JSOperatorBuilder::ordinary_has_instance(Self::javascript(this)));
        Reducer::changed(node)
    }

    pub unsafe fn reduce_object_get_prototype(this: *mut Self, node: *mut Node, object: *mut Node) -> Reduction {
        let effect = Effect::new(NodeProperties::get_effect_input(node, 0));
        // Try to determine the {object} map.
        rt::object!(inference = MapInference::construct(Self::broker(this), object, effect));
        if !MapInference::have_maps(inference) {
            return Reducer::no_change();
        }
        let object_maps = MapInference::get_maps(inference);
        let candidate_map = (*object_maps).index(0);
        let candidate_prototype = MapRef::prototype(&raw const candidate_map, Self::broker(this));
        // Check if we can constant-fold the {candidate_prototype}.
        let mut i: usize = 0;
        while i < (*object_maps).size() {
            let object_map = (*object_maps).index(i);
            let map_prototype = MapRef::prototype(&raw const object_map, Self::broker(this));
            if is_special_receiver_instance_type(MapRef::instance_type(&raw const object_map))
                || !ObjectRef::equals(&raw const map_prototype.base, candidate_prototype.base)
            {
                // We exclude special receivers, like JSProxy or API objects that
                // might require access checks here; we also don't want to deal
                // with hidden prototypes at this point.
                return MapInference::no_change(inference);
            }
            // The above check also excludes maps for primitive values, which is
            // important because we are not applying [[ToObject]] here as expected.
            i += 1;
        }
        if !MapInference::rely_on_maps_via_stability(inference, Self::dependencies(this)) {
            return MapInference::no_change(inference);
        }
        let value =
            JSGraph::constant_no_hole_object_ref(Self::jsgraph(this), candidate_prototype.base, Self::broker(this));
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            value,
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<Node>(),
        );
        AdvancedReducer::replace(value)
    }

    /// ES6 section 19.1.2.11 Object.getPrototypeOf ( O )
    pub unsafe fn reduce_object_get_prototype_of(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let object =
            JSCallOrConstructNode::argument_or_undefined(&raw const n.base, 0, Self::jsgraph(this)).to_node_ptr();
        Self::reduce_object_get_prototype(this, node, object)
    }

    /// https://tc39.es/ecma262/#sec-object.is
    pub unsafe fn reduce_object_is(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let lhs = JSCallOrConstructNode::argument_or_undefined(&raw const n.base, 0, Self::jsgraph(this)).to_node_ptr();
        let rhs = JSCallOrConstructNode::argument_or_undefined(&raw const n.base, 1, Self::jsgraph(this)).to_node_ptr();
        let value = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::same_value(Self::simplified(this)),
            lhs,
            rhs,
        );
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            value,
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<Node>(),
        );
        AdvancedReducer::replace(value)
    }

    /// ES6 section B.2.2.1.1 get Object.prototype.__proto__
    pub unsafe fn reduce_object_prototype_get_proto(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        Self::reduce_object_get_prototype(this, node, JSCallNodeBaseVtable::<997>::receiver(&raw const n).to_node_ptr())
    }

    /// https://tc39.es/ecma262/#sec-object.prototype.hasownproperty
    pub unsafe fn reduce_object_prototype_has_own_property(this: *mut Self, node: *mut Node) -> Reduction {
        let call_node = JSCallNodeBaseVtable::<997>::new(node);
        let mut receiver = JSCallNodeBaseVtable::<997>::receiver(&raw const call_node).to_node_ptr();
        let name = JSCallOrConstructNode::argument_or_undefined(&raw const call_node.base, 0, Self::jsgraph(this))
            .to_node_ptr();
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
        if matches!(Node::opcode(name), IrOpcodeValue::JSForInNext) {
            let n = JSForInNextNode::new(name);
            if !matches!(ForInParameters::mode(n.parameters()), ForInMode::Generic) {
                let mut object = n.receiver().to_node_ptr();
                let cache_type = n.cache_type().to_node_ptr();
                let mut check_receiver = false;
                if matches!(Node::opcode(object), IrOpcodeValue::JSToObject)
                    && NodeProperties::get_value_input(object, 0) == receiver
                {
                    if !NodeProperties::can_be_primitive(Self::broker(this), receiver, effect) {
                        object = receiver;
                    } else if matches!(to_object_mode_of(Node::op(object)), ToObjectMode::ForInOrWith) {
                        object = receiver;
                        check_receiver = true;
                    }
                }
                if object == receiver {
                    if check_receiver {
                        receiver = Effect::assign(
                            &raw mut effect,
                            TFGraph::new_node_effect_node_control(
                                Self::graph(this),
                                SimplifiedOperatorBuilder::check_receiver(Self::simplified(this)),
                                receiver,
                                effect,
                                control,
                            ),
                        );
                    }
                    // No need to repeat the map check if we can prove that there's no
                    // observable side effect between {effect} and {name].
                    if !NodeProperties::no_observable_side_effect_between(effect.base.to_node_ptr(), name) {
                        let receiver_map = Effect::assign(
                            &raw mut effect,
                            TFGraph::new_node_effect_node_control(
                                Self::graph(this),
                                SimplifiedOperatorBuilder::load_field(
                                    Self::simplified(this),
                                    &AccessBuilder::for_map(
                                        WriteBarrierKind::MapWriteBarrier,
                                        StrongAlias::<SharedFlagTag, bool>::from_move(false),
                                    ),
                                ),
                                receiver,
                                effect,
                                control,
                            ),
                        );
                        let check = TFGraph::new_node_node_operator_node(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
                            receiver_map,
                            cache_type,
                        );
                        Effect::assign(
                            &raw mut effect,
                            TFGraph::new_node_effect_node_control(
                                Self::graph(this),
                                SimplifiedOperatorBuilder::check_if(
                                    Self::simplified(this),
                                    DeoptimizeReason::WrongMap,
                                    &FeedbackSource::new(),
                                ),
                                check,
                                effect,
                                control,
                            ),
                        );
                    }
                    let value = JSGraph::true_constant(Self::jsgraph(this)).to_node_ptr();
                    AdvancedReducer::replace_with_value(
                        this as *mut AdvancedReducer,
                        node,
                        value,
                        effect.base.to_node_ptr(),
                        control.base.to_node_ptr(),
                    );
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

                if matches!(Node::opcode(receiver), IrOpcodeValue::HeapConstant) {
                    rt::object!(inference = MapInference::construct(Self::broker(this), receiver, effect));
                    if !MapInference::have_maps(inference) {
                        return MapInference::no_change(inference);
                    }
                    let receiver_maps = MapInference::get_maps(inference);
                    if (*receiver_maps).size() == 1 {
                        let receiver_map = ZoneCompactSet::<MapRef>::begin(receiver_maps).deref();
                        let instance_type = MapRef::instance_type(&raw const receiver_map);
                        let nof = MapRef::number_of_own_descriptors(&raw const receiver_map);
                        // We set a heuristic value to limit the compare instructions number.
                        if nof > 4
                            || instance_type <= instance_types::LAST_SPECIAL_RECEIVER_TYPE
                            || MapRef::is_dictionary_map(&raw const receiver_map)
                        {
                            return MapInference::no_change(inference);
                        }
                        // Replace builtin call with several internalized string comparisons.
                        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const call_node);
                        MapInference::rely_on_maps_prefer_stability(
                            inference,
                            Self::dependencies(this),
                            Self::jsgraph(this),
                            &raw mut effect,
                            control,
                            CallParameters::feedback(p),
                        );
                        rt::object!(
                            gasm = JSGraphAssembler::construct(
                                Self::broker(this),
                                Self::jsgraph(this),
                                MachineGraph::zone(Self::jsgraph(this) as *const MachineGraph),
                                BranchSemantics::JS,
                                &mut rt::scoped(OptionalFn_20::from_nullopt_t(NULLOPT)).0,
                                false
                            )
                        );
                        GraphAssembler::initialize_effect_control(
                            gasm as *mut GraphAssembler,
                            effect.base.to_node_ptr(),
                            control.base.to_node_ptr(),
                        );
                        let mut done = rt::room!(GraphAssemblerLabel<1>);
                        GraphAssembler::make_label_machine_representation(
                            &raw mut done,
                            gasm as *mut GraphAssembler,
                            MachineRepresentation::Tagged,
                        );
                        let descriptor_array =
                            MapRef::instance_descriptors(&raw const receiver_map, Self::broker(this));
                        let mut range = InternalIndexRange::new(nof as usize);
                        let mut begin = InternalIndexRange::begin(&raw mut range);
                        let end = InternalIndexRange::end(&raw mut range);
                        while begin.ne(end) {
                            let key_index = InternalIndex::deref(&raw mut begin);
                            let receiver_key = DescriptorArrayRef::get_property_key(
                                &raw const descriptor_array,
                                Self::broker(this),
                                key_index,
                            );
                            let lhs = JSGraph::heap_constant_no_hole(
                                Self::jsgraph(this),
                                Handle::<HeapObject>::from_handle::<Name>(NameRef::object(&raw const receiver_key)),
                            );
                            GraphAssembler::goto_if::<TNode<Boolean>>(
                                gasm as *mut GraphAssembler,
                                JSGraphAssembler::reference_equal(
                                    gasm,
                                    TNode::<Object>::unchecked_cast(lhs),
                                    TNode::<Object>::unchecked_cast(name),
                                )
                                .to_node_ptr(),
                                &raw mut done,
                                JSGraphAssembler::true_constant(gasm),
                            );
                            InternalIndex::inc(&raw mut begin);
                        }
                        GraphAssembler::goto::<TNode<Boolean>>(
                            gasm as *mut GraphAssembler,
                            &raw mut done,
                            JSGraphAssembler::false_constant(gasm),
                        );
                        GraphAssembler::bind::<1, array<*mut Node, 1>, array<MachineRepresentation, 1>>(
                            gasm as *mut GraphAssembler,
                            &raw mut done,
                        );
                        let value = <GraphAssemblerLabel<1>>::phi_at_2(&raw mut done, 0);
                        AdvancedReducer::replace_with_value(
                            this as *mut AdvancedReducer,
                            node,
                            value,
                            GraphAssembler::effect(gasm as *const GraphAssembler).base.to_node_ptr(),
                            GraphAssembler::control(gasm as *const GraphAssembler).base.to_node_ptr(),
                        );
                        return AdvancedReducer::replace(value);
                    }
                    return MapInference::no_change(inference);
                }
            }
        }
        Reducer::no_change()
    }

    /// https://tc39.es/ecma262/#sec-object.prototype.isprototypeof
    pub unsafe fn reduce_object_prototype_is_prototype_of(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let receiver = JSCallNodeBaseVtable::<997>::receiver(&raw const n).to_node_ptr();
        let value =
            JSCallOrConstructNode::argument_or_undefined(&raw const n.base, 0, Self::jsgraph(this)).to_node_ptr();
        let effect = n.base.base.effect();
        // Ensure that the {receiver} is known to be a JSReceiver (so that
        // the ToObject step of Object.prototype.isPrototypeOf is a no-op).
        rt::object!(inference = MapInference::construct(Self::broker(this), receiver, effect));
        if !MapInference::have_maps(inference) || !MapInference::all_of_instance_types_are_js_receiver(inference) {
            return Reducer::no_change();
        }
        // We don't check whether {value} is a proper JSReceiver here explicitly,
        // and don't explicitly rule out Primitive {value}s, since all of them
        // have null as their prototype, so the prototype chain walk inside the
        // JSHasInPrototypeChain operator immediately aborts and yields false.
        NodeProperties::replace_value_input(node, value, JSCallNodeBaseVtable::<997>::target_index());
        let mut i = Operator::value_input_count(Node::op(node));
        while i > 2 {
            Node::remove_input(node, 2);
            i -= 1;
        }
        NodeProperties::change_op(node, JSOperatorBuilder::has_in_prototype_chain(Self::javascript(this)));
        Reducer::changed(node)
    }

    /// ES6 section 26.1.1 Reflect.apply ( target, thisArgument, argumentsList )
    pub unsafe fn reduce_reflect_apply(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
        let mut arity = CallParameters::arity_without_implicit_args(p);
        // Massage value inputs appropriately.
        Node::remove_input(node, JSCallNodeBaseVtable::<997>::receiver_index());
        Node::remove_input(node, JSCallNodeBaseVtable::<997>::target_index());
        while arity < 3 {
            Node::insert_input(
                node,
                TFGraph::zone(Self::graph(this)),
                arity,
                JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr(),
            );
            arity += 1;
        }
        while {
            let v = arity;
            arity = v.wrapping_sub(1);
            v
        } > 3
        {
            Node::remove_input(node, arity);
        }
        NodeProperties::change_op(
            node,
            JSOperatorBuilder::call_with_array_like(
                Self::javascript(this),
                CallParameters::frequency(p),
                CallParameters::feedback(p),
                CallParameters::speculation_mode(p),
                CallFeedbackRelation::Unrelated,
            ),
        );
        Reducer::changed(node).followed_by(Self::reduce_js_call_with_array_like(this, node))
    }

    /// ES6 section 26.1.2 Reflect.construct ( target, argumentsList [, newTarget] )
    pub unsafe fn reduce_reflect_construct(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
        let mut arity = CallParameters::arity_without_implicit_args(p);
        // Massage value inputs appropriately.
        let arg_target = JSCallOrConstructNode::argument_or_undefined(&raw const n.base, 0, Self::jsgraph(this));
        let arg_argument_list = JSCallOrConstructNode::argument_or_undefined(&raw const n.base, 1, Self::jsgraph(this));
        let arg_new_target = JSCallOrConstructNode::argument_or(&raw const n.base, 2, arg_target);
        Node::remove_input(node, JSCallNodeBaseVtable::<997>::receiver_index());
        Node::remove_input(node, JSCallNodeBaseVtable::<997>::target_index());
        // TODO(jgruber): This pattern essentially ensures that we have the correct
        // number of inputs for a given argument count. Wrap it in a helper function.
        while arity < 3 {
            Node::insert_input(
                node,
                TFGraph::zone(Self::graph(this)),
                arity,
                JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr(),
            );
            arity += 1;
        }
        while {
            let v = arity;
            arity = v.wrapping_sub(1);
            v
        } > 3
        {
            Node::remove_input(node, arity);
        }
        Node::replace_input(node, JSConstructNodeBaseVtable::<1004>::target_index(), arg_target.to_node_ptr());
        Node::replace_input(node, JSConstructNodeBaseVtable::<1004>::new_target_index(), arg_new_target.to_node_ptr());
        Node::replace_input(node, JSCallOrConstructNode::argument_index(0), arg_argument_list.to_node_ptr());
        NodeProperties::change_op(
            node,
            JSOperatorBuilder::construct_with_array_like(
                Self::javascript(this),
                CallParameters::frequency(p),
                CallParameters::feedback(p),
            ),
        );
        Reducer::changed(node).followed_by(Self::reduce_js_construct_with_array_like(this, node))
    }

    /// ES6 section 26.1.7 Reflect.getPrototypeOf ( target )
    pub unsafe fn reduce_reflect_get_prototype_of(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let target =
            JSCallOrConstructNode::argument_or_undefined(&raw const n.base, 0, Self::jsgraph(this)).to_node_ptr();
        Self::reduce_object_get_prototype(this, node, target)
    }

    /// ES6 section https://tc39.es/ecma262/#sec-object.create Object.create(proto,
    /// properties)
    pub unsafe fn reduce_object_create(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let properties =
            JSCallOrConstructNode::argument_or_undefined(&raw const n.base, 1, Self::jsgraph(this)).to_node_ptr();
        if properties != JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr() {
            return Reducer::no_change();
        }
        let context = n.base.base.context().to_node_ptr();
        let frame_state = n.base.base.frame_state();
        let effect = n.base.base.effect();
        let control = n.base.base.control();
        let prototype =
            JSCallOrConstructNode::argument_or_undefined(&raw const n.base, 0, Self::jsgraph(this)).to_node_ptr();
        Node::replace_input(node, 0, prototype);
        Node::replace_input(node, 1, context);
        Node::replace_input(node, 2, frame_state.base.base.to_node_ptr());
        Node::replace_input(node, 3, effect.base.to_node_ptr());
        Node::replace_input(node, 4, control.base.to_node_ptr());
        Node::trim_input_count(node, 5);
        NodeProperties::change_op(node, JSOperatorBuilder::create_object(Self::javascript(this)));
        Reducer::changed(node)
    }

    /// https://tc39.es/ecma262/#sec-reflect.get
    pub unsafe fn reduce_reflect_get(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
        let arity = CallParameters::arity_without_implicit_args(p);
        if arity != 2 && arity != 3 {
            return Reducer::no_change();
        }
        let target = JSCallOrConstructNode::argument(&raw const n.base, 0).to_node_ptr();
        let key = JSCallOrConstructNode::argument(&raw const n.base, 1).to_node_ptr();
        let mut receiver: *mut Node = std::ptr::null_mut::<Node>();
        if arity == 3 {
            receiver = JSCallOrConstructNode::argument(&raw const n.base, 2).to_node_ptr();
        }
        let context = n.base.base.context().to_node_ptr();
        let frame_state = n.base.base.frame_state();
        let effect = n.base.base.effect();
        let control = n.base.base.control();
        // Check whether {target} is a JSReceiver.
        let check = TFGraph::new_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::object_is_receiver(Self::simplified(this)),
            target,
        );
        let branch = TFGraph::new_node_control_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::True, BranchSemantics::Unspecified),
            check,
            control,
        );
        // Throw an appropriate type_error if the {target} is not a JSReceiver.
        let mut if_false = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            branch,
        );
        let mut efalse = effect.base.to_node_ptr();
        efalse = TFGraph::new_node_node_node_frame_state_2(
            Self::graph(this),
            JSOperatorBuilder::call_runtime_with_arity(
                Self::javascript(this),
                FunctionId::ThrowTypeError,
                2,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            ),
            JSGraph::constant_no_hole(Self::jsgraph(this), MessageTemplate::CalledOnNonObject as i32 as f64),
            JSGraph::heap_constant_no_hole(
                Self::jsgraph(this),
                Handle::<HeapObject>::from_handle::<InternalizedString>(FactoryBase::<Factory>::reflect_get_string::<
                    Isolate,
                >(
                    Self::factory(this) as *mut FactoryBase<Factory>
                )),
            ),
            context,
            frame_state,
            efalse,
            if_false,
        );
        if_false = efalse;
        // Otherwise just use the existing GetPropertyStub or GetPropertyWithReceiver.
        let mut if_true = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_true(Self::common(this)),
            branch,
        );
        let mut etrue = effect.base.to_node_ptr();
        let vtrue: *mut Node = if arity == 3 {
            let callable = Builtins::CallableFor(Self::isolate(this), builtin::GetPropertyWithReceiver);
            let call_descriptor = Linkage::get_stub_call_descriptor(
                TFGraph::zone(Self::graph(this)),
                &callable.descriptor(),
                callable.descriptor().get_stack_parameter_count(),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NeedsFrameState),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                StubCallMode::CallCodeObject,
            );
            let stub_code = JSGraph::heap_constant_no_hole(
                Self::jsgraph(this),
                Handle::<HeapObject>::from_handle::<Code>(callable.code()),
            );
            let on_non_existent = JSGraph::smi_constant(Self::jsgraph(this), 1); // ReturnUndefined
            if_true = TFGraph::new_node_node_node_node_7(
                Self::graph(this),
                CommonOperatorBuilder::call(Self::common(this), call_descriptor),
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
            let callable = Builtins::CallableFor(Self::isolate(this), builtin::GetProperty);
            let call_descriptor = Linkage::get_stub_call_descriptor(
                TFGraph::zone(Self::graph(this)),
                &callable.descriptor(),
                callable.descriptor().get_stack_parameter_count(),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NeedsFrameState),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                StubCallMode::CallCodeObject,
            );
            let stub_code = JSGraph::heap_constant_no_hole(
                Self::jsgraph(this),
                Handle::<HeapObject>::from_handle::<Code>(callable.code()),
            );
            if_true = TFGraph::new_node_node_node_node_3(
                Self::graph(this),
                CommonOperatorBuilder::call(Self::common(this), call_descriptor),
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
        let mut on_exception: *mut Node = std::ptr::null_mut::<Node>();
        if NodeProperties::is_exceptional_call(node, &raw mut on_exception) {
            // Create appropriate {if_exception} and {if_success} nodes.
            let extrue = TFGraph::new_node_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_exception(Self::common(this)),
                etrue,
                if_true,
            );
            if_true = TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_success(Self::common(this)),
                if_true,
            );
            let exfalse = TFGraph::new_node_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_exception(Self::common(this)),
                efalse,
                if_false,
            );
            if_false = TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_success(Self::common(this)),
                if_false,
            );
            // Join the exception edges.
            let merge = TFGraph::new_node_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::merge(Self::common(this), 2),
                extrue,
                exfalse,
            );
            let ephi = TFGraph::new_node_node_node_operator_3(
                Self::graph(this),
                CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                extrue,
                exfalse,
                merge,
            );
            let phi = TFGraph::new_node_node_node_operator_3(
                Self::graph(this),
                CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Tagged, 2),
                extrue,
                exfalse,
                merge,
            );
            AdvancedReducer::replace_with_value(this as *mut AdvancedReducer, on_exception, phi, ephi, merge);
        }
        // Connect the throwing path to end.
        if_false = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::throw(Self::common(this)),
            efalse,
            if_false,
        );
        AdvancedReducer::merge_control_to_end(
            this as *mut AdvancedReducer,
            Self::graph(this),
            Self::common(this),
            if_false,
        );
        // Continue on the regular path.
        AdvancedReducer::replace_with_value(this as *mut AdvancedReducer, node, vtrue, etrue, if_true);
        Reducer::changed(vtrue)
    }

    /// https://tc39.es/ecma262/#sec-reflect.has
    pub unsafe fn reduce_reflect_has(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let target =
            JSCallOrConstructNode::argument_or_undefined(&raw const n.base, 0, Self::jsgraph(this)).to_node_ptr();
        let key = JSCallOrConstructNode::argument_or_undefined(&raw const n.base, 1, Self::jsgraph(this)).to_node_ptr();
        let context = n.base.base.context().to_node_ptr();
        let effect = n.base.base.effect();
        let control = n.base.base.control();
        let frame_state = n.base.base.frame_state();
        // Check whether {target} is a JSReceiver.
        let check = TFGraph::new_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::object_is_receiver(Self::simplified(this)),
            target,
        );
        let branch = TFGraph::new_node_control_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::True, BranchSemantics::Unspecified),
            check,
            control,
        );
        // Throw an appropriate type_error if the {target} is not a JSReceiver.
        let mut if_false = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            branch,
        );
        let mut efalse = effect.base.to_node_ptr();
        efalse = TFGraph::new_node_node_node_frame_state_2(
            Self::graph(this),
            JSOperatorBuilder::call_runtime_with_arity(
                Self::javascript(this),
                FunctionId::ThrowTypeError,
                2,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            ),
            JSGraph::constant_no_hole(Self::jsgraph(this), MessageTemplate::CalledOnNonObject as i32 as f64),
            JSGraph::heap_constant_no_hole(
                Self::jsgraph(this),
                Handle::<HeapObject>::from_handle::<InternalizedString>(FactoryBase::<Factory>::reflect_has_string::<
                    Isolate,
                >(
                    Self::factory(this) as *mut FactoryBase<Factory>
                )),
            ),
            context,
            frame_state,
            efalse,
            if_false,
        );
        if_false = efalse;
        // Otherwise just use the existing {JSHasProperty} logic.
        let mut if_true = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_true(Self::common(this)),
            branch,
        );
        let mut etrue = effect.base.to_node_ptr();
        // TODO(magardn): collect feedback so this can be optimized
        if_true = TFGraph::new_node_node_t_node_node::<Undefined>(
            Self::graph(this),
            JSOperatorBuilder::has_property(Self::javascript(this), &FeedbackSource::new()),
            target,
            key,
            JSGraph::undefined_constant(Self::jsgraph(this)),
            context,
            frame_state,
            etrue,
            if_true,
        );
        etrue = if_true;
        let vtrue = etrue;
        // Rewire potential exception edges.
        let mut on_exception: *mut Node = std::ptr::null_mut::<Node>();
        if NodeProperties::is_exceptional_call(node, &raw mut on_exception) {
            // Create appropriate {if_exception} and {if_success} nodes.
            let extrue = TFGraph::new_node_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_exception(Self::common(this)),
                etrue,
                if_true,
            );
            if_true = TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_success(Self::common(this)),
                if_true,
            );
            let exfalse = TFGraph::new_node_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_exception(Self::common(this)),
                efalse,
                if_false,
            );
            if_false = TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_success(Self::common(this)),
                if_false,
            );
            // Join the exception edges.
            let merge = TFGraph::new_node_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::merge(Self::common(this), 2),
                extrue,
                exfalse,
            );
            let ephi = TFGraph::new_node_node_node_operator_3(
                Self::graph(this),
                CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                extrue,
                exfalse,
                merge,
            );
            let phi = TFGraph::new_node_node_node_operator_3(
                Self::graph(this),
                CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Tagged, 2),
                extrue,
                exfalse,
                merge,
            );
            AdvancedReducer::replace_with_value(this as *mut AdvancedReducer, on_exception, phi, ephi, merge);
        }
        // Connect the throwing path to end.
        if_false = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::throw(Self::common(this)),
            efalse,
            if_false,
        );
        AdvancedReducer::merge_control_to_end(
            this as *mut AdvancedReducer,
            Self::graph(this),
            Self::common(this),
            if_false,
        );
        // Continue on the regular path.
        AdvancedReducer::replace_with_value(this as *mut AdvancedReducer, node, vtrue, etrue, if_true);
        Reducer::changed(vtrue)
    }
}

pub unsafe fn can_inline_array_iterating_builtin(
    broker: *mut JSHeapBroker,
    receiver_maps: *const ZoneCompactSet<MapRef>,
    kind_return: *mut ElementsKind,
) -> bool {
    *kind_return = MapRef::elements_kind(&(*receiver_maps).index(0));
    let mut begin = ZoneCompactSet::<MapRef>::begin(receiver_maps);
    let end = ZoneCompactSet::<MapRef>::end(receiver_maps);
    while begin.ne(end) {
        let map = begin.deref();
        if !MapRef::supports_fast_array_iteration(&raw const map, broker)
            || !union_elements_kind_upto_size(kind_return, MapRef::elements_kind(&raw const map))
        {
            return false;
        }
        ZoneCompactSetConstIterator::inc(&raw mut begin);
    }
    true
}

pub unsafe fn can_inline_array_resizing_builtin(
    broker: *mut JSHeapBroker,
    receiver_maps: *const ZoneCompactSet<MapRef>,
    kinds: *mut VectorElementsKind,
    builtin_is_push: bool,
) -> bool {
    let mut begin = ZoneCompactSet::<MapRef>::begin(receiver_maps);
    let end = ZoneCompactSet::<MapRef>::end(receiver_maps);
    while begin.ne(end) {
        let map = begin.deref();
        if !MapRef::supports_fast_array_resize(&raw const map, broker) {
            return false;
        }
        // TODO(turbofan): We should also handle fast holey double elements once
        // we got the hole NaN mess sorted out in TurboFan/V8.
        if matches!(MapRef::elements_kind(&raw const map), ElementsKind::HOLEY_DOUBLE_ELEMENTS) && !builtin_is_push {
            return false;
        }
        let current_kind = MapRef::elements_kind(&raw const map);
        let mut kind_ptr = VectorElementsKind::data(kinds);
        let mut i: usize = 0;
        while i < VectorElementsKind::size(kinds) {
            if union_elements_kind_upto_packedness(kind_ptr, current_kind) {
                break;
            }
            i += 1;
            kind_ptr = kind_ptr.add(1);
        }
        if i == VectorElementsKind::size(kinds) {
            VectorElementsKind::push_back_3(kinds, current_kind);
        }
        ZoneCompactSetConstIterator::inc(&raw mut begin);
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
    pub receiver: *mut Node,
    pub effect: Effect,
    pub control: Control,
    pub inference: MapInference,
    pub elements_kind: ElementsKind,
}

impl IteratingArrayBuiltinHelper {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MapInference::destroy(&raw mut (*this).inference); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        node: *mut Node,
        broker: *mut JSHeapBroker,
        jsgraph: *mut JSGraph,
        dependencies: *mut CompilationDependencies,
    ) {
        (*this).can_reduce = false;
        (*this).has_stability_dependency = false;
        (*this).all_elements_kinds_equal = false;
        (*this).receiver = NodeProperties::get_value_input(node, 1);
        (*this).effect = Effect::new(NodeProperties::get_effect_input(node, 0));
        (*this).control = Control::new(NodeProperties::get_control_input(node, 0));
        MapInference::construct(&raw mut (*this).inference, broker, (*this).receiver, (*this).effect);
        if !(*V8_FLAGS.p()).turbo_inline_array_builtins.to_bool() {
            return;
        }
        let p = call_parameters_of(Node::op(node));
        if !matches!(CallParameters::speculation_mode(p), SpeculationMode::AllowSpeculation) {
            return;
        }
        // Try to determine the {receiver} map.
        if !MapInference::have_maps(&raw const (*this).inference) {
            return;
        }
        let receiver_maps = MapInference::get_maps(&raw mut (*this).inference);
        if !can_inline_array_iterating_builtin(broker, receiver_maps, &raw mut (*this).elements_kind) {
            return;
        }
        (*this).all_elements_kinds_equal = all_of_2::<ZoneCompactSetConstIterator, IteratingArrayBuiltinHelperClosure>(
            ZoneCompactSet::<MapRef>::begin(receiver_maps),
            ZoneCompactSet::<MapRef>::end(receiver_maps),
            IteratingArrayBuiltinHelperClosure { this_: this },
        );
        // TODO(jgruber): May only be needed for holey elements kinds.
        if !CompilationDependencies::depend_on_no_elements_protector(dependencies) {
            return;
        }
        (*this).has_stability_dependency = MapInference::rely_on_maps_prefer_stability(
            &raw mut (*this).inference,
            dependencies,
            jsgraph,
            &raw mut (*this).effect,
            (*this).control,
            CallParameters::feedback(p),
        );
        (*this).can_reduce = true;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratingArrayBuiltinHelperClosure {
    pub this_: *mut IteratingArrayBuiltinHelper,
}

impl IteratingArrayBuiltinHelperClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, map: MapRef) -> bool {
        MapRef::elements_kind(&raw const map) == (*(*this).this_).elements_kind
    }
}

impl IteratingArrayBuiltinHelper {
    #[inline]
    pub unsafe fn can_reduce(this: *const Self) -> bool { (*this).can_reduce }

    #[inline]
    pub unsafe fn has_stability_dependency(this: *const Self) -> bool { (*this).has_stability_dependency }

    #[inline]
    pub unsafe fn effect(this: *const Self) -> Effect { (*this).effect }

    #[inline]
    pub unsafe fn control(this: *const Self) -> Control { (*this).control }

    #[inline]
    pub unsafe fn inference(this: *mut Self) -> *mut MapInference { &raw mut (*this).inference }

    #[inline]
    pub unsafe fn elements_kind(this: *const Self) -> ElementsKind { (*this).elements_kind }

    /// False when elements_kind() is a union over differing receiver kinds.
    #[inline]
    pub unsafe fn all_elements_kinds_equal(this: *const Self) -> bool { (*this).all_elements_kinds_equal }
}

impl rt::Destroy for IteratingArrayBuiltinHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut IteratingArrayBuiltinHelper) { IteratingArrayBuiltinHelper::destroy(this) }
}

impl minimize_command::Call<MapRef, bool, 0, (), 0> for IteratingArrayBuiltinHelperClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, map: MapRef) -> bool { IteratingArrayBuiltinHelperClosure::call(this, map) }
}

impl JSCallReducer {
    pub unsafe fn reduce_array_for_each(this: *mut Self, node: *mut Node, shared: SharedFunctionInfoRef) -> Reduction {
        rt::object!(
            h = IteratingArrayBuiltinHelper::construct(
                node,
                Self::broker(this),
                Self::jsgraph(this),
                Self::dependencies(this)
            )
        );
        if !IteratingArrayBuiltinHelper::can_reduce(h) {
            return MapInference::no_change(IteratingArrayBuiltinHelper::inference(h));
        }
        rt::object!(a = IteratingArrayBuiltinReducerAssembler::construct(this, node));
        GraphAssembler::initialize_effect_control(
            a as *mut GraphAssembler,
            IteratingArrayBuiltinHelper::effect(h).base.to_node_ptr(),
            IteratingArrayBuiltinHelper::control(h).base.to_node_ptr(),
        );
        let subgraph = IteratingArrayBuiltinReducerAssembler::reduce_array_prototype_for_each(
            a,
            IteratingArrayBuiltinHelper::inference(h),
            IteratingArrayBuiltinHelper::has_stability_dependency(h),
            IteratingArrayBuiltinHelper::elements_kind(h),
            shared,
        );
        Self::replace_with_subgraph(this, a as *mut JSCallReducerAssembler, subgraph.to_node_ptr())
    }

    pub unsafe fn reduce_array_sort(this: *mut Self, node: *mut Node, shared: SharedFunctionInfoRef) -> Reduction {
        // Suppress for correctness fuzzing (different behavior vs. builtin).
        if (*V8_FLAGS.p()).correctness_fuzzer_suppressions.to_bool() {
            return Reducer::no_change();
        }
        let n = JSCallNodeBaseVtable::<997>::new(node);
        if JSCallNodeBaseVtable::<997>::argument_count(&raw const n) < 1 {
            return Reducer::no_change();
        }
        // Only reduce when comparefn is statically known to be callable.
        let m = HeapObjectMatcherImpl::new(JSCallOrConstructNode::argument(&raw const n.base, 0).to_node_ptr());
        let comparefn_is_callable = (ValueMatcherHeapObject::has_resolved_value(&raw const m.base)
            && MapRef::is_callable(&HeapObjectRef::map(
                &HeapObjectMatcherImpl::ref_(&raw const m, Self::broker(this)),
                Self::broker(this),
            )))
            || m.base.base.is_js_create_closure()
            || m.base.base.is_check_closure();
        if !comparefn_is_callable {
            return Reducer::no_change();
        }
        rt::object!(
            h = IteratingArrayBuiltinHelper::construct(
                node,
                Self::broker(this),
                Self::jsgraph(this),
                Self::dependencies(this)
            )
        );
        if !IteratingArrayBuiltinHelper::can_reduce(h) {
            return MapInference::no_change(IteratingArrayBuiltinHelper::inference(h));
        }
        // The union kind is only an upper bound on each receiver's own kind. Loads
        // through it widen and are sound; stores narrow and are not. Unlike the
        // iterating builtins, sort writes its snapshot back into the receiver.
        if !IteratingArrayBuiltinHelper::all_elements_kinds_equal(h) {
            return MapInference::no_change(IteratingArrayBuiltinHelper::inference(h));
        }
        // Only non-holey, non-double PACKED kinds are supported.  Holey arrays need
        // hole handling; double arrays need a FixedDoubleArray temp copy.
        if is_holey_elements_kind(IteratingArrayBuiltinHelper::elements_kind(h)) {
            return MapInference::no_change(IteratingArrayBuiltinHelper::inference(h));
        }
        if is_double_elements_kind(IteratingArrayBuiltinHelper::elements_kind(h)) {
            return MapInference::no_change(IteratingArrayBuiltinHelper::inference(h));
        }
        rt::object!(a = IteratingArrayBuiltinReducerAssembler::construct(this, node));
        GraphAssembler::initialize_effect_control(
            a as *mut GraphAssembler,
            IteratingArrayBuiltinHelper::effect(h).base.to_node_ptr(),
            IteratingArrayBuiltinHelper::control(h).base.to_node_ptr(),
        );
        let subgraph = IteratingArrayBuiltinReducerAssembler::reduce_array_prototype_sort(
            a,
            IteratingArrayBuiltinHelper::inference(h),
            IteratingArrayBuiltinHelper::has_stability_dependency(h),
            IteratingArrayBuiltinHelper::elements_kind(h),
            shared,
        );
        Self::replace_with_subgraph(this, a as *mut JSCallReducerAssembler, subgraph.to_node_ptr())
    }

    pub unsafe fn reduce_array_reduce(this: *mut Self, node: *mut Node, shared: SharedFunctionInfoRef) -> Reduction {
        rt::object!(
            h = IteratingArrayBuiltinHelper::construct(
                node,
                Self::broker(this),
                Self::jsgraph(this),
                Self::dependencies(this)
            )
        );
        if !IteratingArrayBuiltinHelper::can_reduce(h) {
            return MapInference::no_change(IteratingArrayBuiltinHelper::inference(h));
        }
        rt::object!(a = IteratingArrayBuiltinReducerAssembler::construct(this, node));
        GraphAssembler::initialize_effect_control(
            a as *mut GraphAssembler,
            IteratingArrayBuiltinHelper::effect(h).base.to_node_ptr(),
            IteratingArrayBuiltinHelper::control(h).base.to_node_ptr(),
        );
        let subgraph = IteratingArrayBuiltinReducerAssembler::reduce_array_prototype_reduce(
            a,
            IteratingArrayBuiltinHelper::inference(h),
            IteratingArrayBuiltinHelper::has_stability_dependency(h),
            IteratingArrayBuiltinHelper::elements_kind(h),
            ArrayReduceDirection::Left,
            shared,
        );
        Self::replace_with_subgraph(this, a as *mut JSCallReducerAssembler, subgraph.to_node_ptr())
    }

    pub unsafe fn reduce_array_reduce_right(
        this: *mut Self,
        node: *mut Node,
        shared: SharedFunctionInfoRef,
    ) -> Reduction {
        rt::object!(
            h = IteratingArrayBuiltinHelper::construct(
                node,
                Self::broker(this),
                Self::jsgraph(this),
                Self::dependencies(this)
            )
        );
        if !IteratingArrayBuiltinHelper::can_reduce(h) {
            return MapInference::no_change(IteratingArrayBuiltinHelper::inference(h));
        }
        rt::object!(a = IteratingArrayBuiltinReducerAssembler::construct(this, node));
        GraphAssembler::initialize_effect_control(
            a as *mut GraphAssembler,
            IteratingArrayBuiltinHelper::effect(h).base.to_node_ptr(),
            IteratingArrayBuiltinHelper::control(h).base.to_node_ptr(),
        );
        let subgraph = IteratingArrayBuiltinReducerAssembler::reduce_array_prototype_reduce(
            a,
            IteratingArrayBuiltinHelper::inference(h),
            IteratingArrayBuiltinHelper::has_stability_dependency(h),
            IteratingArrayBuiltinHelper::elements_kind(h),
            ArrayReduceDirection::Right,
            shared,
        );
        Self::replace_with_subgraph(this, a as *mut JSCallReducerAssembler, subgraph.to_node_ptr())
    }

    pub unsafe fn reduce_array_map(this: *mut Self, node: *mut Node, shared: SharedFunctionInfoRef) -> Reduction {
        rt::object!(
            h = IteratingArrayBuiltinHelper::construct(
                node,
                Self::broker(this),
                Self::jsgraph(this),
                Self::dependencies(this)
            )
        );
        if !IteratingArrayBuiltinHelper::can_reduce(h) {
            return MapInference::no_change(IteratingArrayBuiltinHelper::inference(h));
        }
        // Calls create_array and thus requires this additional protector dependency.
        if !CompilationDependencies::depend_on_array_species_protector(Self::dependencies(this)) {
            return MapInference::no_change(IteratingArrayBuiltinHelper::inference(h));
        }
        let array_ctor = MapRef::get_constructor(
            &NativeContextRef::get_initial_js_array_map(
                &Self::native_context(this),
                Self::broker(this),
                IteratingArrayBuiltinHelper::elements_kind(h),
            ),
            Self::broker(this),
        );
        if !array_ctor.has_value() {
            return MapInference::no_change(IteratingArrayBuiltinHelper::inference(h));
        }
        rt::object!(a = IteratingArrayBuiltinReducerAssembler::construct(this, node));
        GraphAssembler::initialize_effect_control(
            a as *mut GraphAssembler,
            IteratingArrayBuiltinHelper::effect(h).base.to_node_ptr(),
            IteratingArrayBuiltinHelper::control(h).base.to_node_ptr(),
        );
        let subgraph =
            TNode::<Object>::from_t_node_js_array(IteratingArrayBuiltinReducerAssembler::reduce_array_prototype_map(
                a,
                IteratingArrayBuiltinHelper::inference(h),
                IteratingArrayBuiltinHelper::has_stability_dependency(h),
                IteratingArrayBuiltinHelper::elements_kind(h),
                shared,
                Self::native_context(this),
                array_ctor.value_object_ref(),
            ));
        Self::replace_with_subgraph(this, a as *mut JSCallReducerAssembler, subgraph.to_node_ptr())
    }

    pub unsafe fn reduce_array_filter(this: *mut Self, node: *mut Node, shared: SharedFunctionInfoRef) -> Reduction {
        rt::object!(
            h = IteratingArrayBuiltinHelper::construct(
                node,
                Self::broker(this),
                Self::jsgraph(this),
                Self::dependencies(this)
            )
        );
        if !IteratingArrayBuiltinHelper::can_reduce(h) {
            return MapInference::no_change(IteratingArrayBuiltinHelper::inference(h));
        }
        // Calls create_array and thus requires this additional protector dependency.
        if !CompilationDependencies::depend_on_array_species_protector(Self::dependencies(this)) {
            return MapInference::no_change(IteratingArrayBuiltinHelper::inference(h));
        }
        rt::object!(a = IteratingArrayBuiltinReducerAssembler::construct(this, node));
        GraphAssembler::initialize_effect_control(
            a as *mut GraphAssembler,
            IteratingArrayBuiltinHelper::effect(h).base.to_node_ptr(),
            IteratingArrayBuiltinHelper::control(h).base.to_node_ptr(),
        );
        let subgraph = TNode::<Object>::from_t_node_js_array(
            IteratingArrayBuiltinReducerAssembler::reduce_array_prototype_filter(
                a,
                IteratingArrayBuiltinHelper::inference(h),
                IteratingArrayBuiltinHelper::has_stability_dependency(h),
                IteratingArrayBuiltinHelper::elements_kind(h),
                shared,
                Self::native_context(this),
            ),
        );
        Self::replace_with_subgraph(this, a as *mut JSCallReducerAssembler, subgraph.to_node_ptr())
    }

    pub unsafe fn reduce_array_find(this: *mut Self, node: *mut Node, shared: SharedFunctionInfoRef) -> Reduction {
        rt::object!(
            h = IteratingArrayBuiltinHelper::construct(
                node,
                Self::broker(this),
                Self::jsgraph(this),
                Self::dependencies(this)
            )
        );
        if !IteratingArrayBuiltinHelper::can_reduce(h) {
            return MapInference::no_change(IteratingArrayBuiltinHelper::inference(h));
        }
        rt::object!(a = IteratingArrayBuiltinReducerAssembler::construct(this, node));
        GraphAssembler::initialize_effect_control(
            a as *mut GraphAssembler,
            IteratingArrayBuiltinHelper::effect(h).base.to_node_ptr(),
            IteratingArrayBuiltinHelper::control(h).base.to_node_ptr(),
        );
        let subgraph = IteratingArrayBuiltinReducerAssembler::reduce_array_prototype_find(
            a,
            IteratingArrayBuiltinHelper::inference(h),
            IteratingArrayBuiltinHelper::has_stability_dependency(h),
            IteratingArrayBuiltinHelper::elements_kind(h),
            shared,
            Self::native_context(this),
            ArrayFindVariant::Find,
        );
        Self::replace_with_subgraph(this, a as *mut JSCallReducerAssembler, subgraph.to_node_ptr())
    }

    pub unsafe fn reduce_array_find_index(
        this: *mut Self,
        node: *mut Node,
        shared: SharedFunctionInfoRef,
    ) -> Reduction {
        rt::object!(
            h = IteratingArrayBuiltinHelper::construct(
                node,
                Self::broker(this),
                Self::jsgraph(this),
                Self::dependencies(this)
            )
        );
        if !IteratingArrayBuiltinHelper::can_reduce(h) {
            return MapInference::no_change(IteratingArrayBuiltinHelper::inference(h));
        }
        rt::object!(a = IteratingArrayBuiltinReducerAssembler::construct(this, node));
        GraphAssembler::initialize_effect_control(
            a as *mut GraphAssembler,
            IteratingArrayBuiltinHelper::effect(h).base.to_node_ptr(),
            IteratingArrayBuiltinHelper::control(h).base.to_node_ptr(),
        );
        let subgraph = IteratingArrayBuiltinReducerAssembler::reduce_array_prototype_find(
            a,
            IteratingArrayBuiltinHelper::inference(h),
            IteratingArrayBuiltinHelper::has_stability_dependency(h),
            IteratingArrayBuiltinHelper::elements_kind(h),
            shared,
            Self::native_context(this),
            ArrayFindVariant::FindIndex,
        );
        Self::replace_with_subgraph(this, a as *mut JSCallReducerAssembler, subgraph.to_node_ptr())
    }

    pub unsafe fn reduce_array_every(this: *mut Self, node: *mut Node, shared: SharedFunctionInfoRef) -> Reduction {
        rt::object!(
            h = IteratingArrayBuiltinHelper::construct(
                node,
                Self::broker(this),
                Self::jsgraph(this),
                Self::dependencies(this)
            )
        );
        if !IteratingArrayBuiltinHelper::can_reduce(h) {
            return MapInference::no_change(IteratingArrayBuiltinHelper::inference(h));
        }
        rt::object!(a = IteratingArrayBuiltinReducerAssembler::construct(this, node));
        GraphAssembler::initialize_effect_control(
            a as *mut GraphAssembler,
            IteratingArrayBuiltinHelper::effect(h).base.to_node_ptr(),
            IteratingArrayBuiltinHelper::control(h).base.to_node_ptr(),
        );
        let subgraph = TNode::<Object>::from_t_node_boolean(
            IteratingArrayBuiltinReducerAssembler::reduce_array_prototype_every_some(
                a,
                IteratingArrayBuiltinHelper::inference(h),
                IteratingArrayBuiltinHelper::has_stability_dependency(h),
                IteratingArrayBuiltinHelper::elements_kind(h),
                shared,
                Self::native_context(this),
                ArrayEverySomeVariant::Every,
            ),
        );
        Self::replace_with_subgraph(this, a as *mut JSCallReducerAssembler, subgraph.to_node_ptr())
    }

    /// ES7 Array.prototype.inludes(searchElement[, fromIndex])
    /// https://tc39.es/ecma262/#sec-array.prototype.includes
    pub unsafe fn reduce_array_includes(this: *mut Self, node: *mut Node) -> Reduction {
        rt::object!(
            h = IteratingArrayBuiltinHelper::construct(
                node,
                Self::broker(this),
                Self::jsgraph(this),
                Self::dependencies(this)
            )
        );
        if !IteratingArrayBuiltinHelper::can_reduce(h) {
            return MapInference::no_change(IteratingArrayBuiltinHelper::inference(h));
        }
        rt::object!(a = IteratingArrayBuiltinReducerAssembler::construct(this, node));
        GraphAssembler::initialize_effect_control(
            a as *mut GraphAssembler,
            IteratingArrayBuiltinHelper::effect(h).base.to_node_ptr(),
            IteratingArrayBuiltinHelper::control(h).base.to_node_ptr(),
        );
        let subgraph = IteratingArrayBuiltinReducerAssembler::reduce_array_prototype_index_of_includes(
            a,
            IteratingArrayBuiltinHelper::elements_kind(h),
            ArrayIndexOfIncludesVariant::Includes,
        );
        Self::replace_with_subgraph(this, a as *mut JSCallReducerAssembler, subgraph.to_node_ptr())
    }

    /// ES6 Array.prototype.indexOf(searchElement[, fromIndex])
    /// https://tc39.es/ecma262/#sec-array.prototype.indexof
    pub unsafe fn reduce_array_index_of(this: *mut Self, node: *mut Node) -> Reduction {
        rt::object!(
            h = IteratingArrayBuiltinHelper::construct(
                node,
                Self::broker(this),
                Self::jsgraph(this),
                Self::dependencies(this)
            )
        );
        if !IteratingArrayBuiltinHelper::can_reduce(h) {
            return MapInference::no_change(IteratingArrayBuiltinHelper::inference(h));
        }
        rt::object!(a = IteratingArrayBuiltinReducerAssembler::construct(this, node));
        GraphAssembler::initialize_effect_control(
            a as *mut GraphAssembler,
            IteratingArrayBuiltinHelper::effect(h).base.to_node_ptr(),
            IteratingArrayBuiltinHelper::control(h).base.to_node_ptr(),
        );
        let subgraph = IteratingArrayBuiltinReducerAssembler::reduce_array_prototype_index_of_includes(
            a,
            IteratingArrayBuiltinHelper::elements_kind(h),
            ArrayIndexOfIncludesVariant::IndexOf,
        );
        Self::replace_with_subgraph(this, a as *mut JSCallReducerAssembler, subgraph.to_node_ptr())
    }

    pub unsafe fn reduce_array_some(this: *mut Self, node: *mut Node, shared: SharedFunctionInfoRef) -> Reduction {
        rt::object!(
            h = IteratingArrayBuiltinHelper::construct(
                node,
                Self::broker(this),
                Self::jsgraph(this),
                Self::dependencies(this)
            )
        );
        if !IteratingArrayBuiltinHelper::can_reduce(h) {
            return MapInference::no_change(IteratingArrayBuiltinHelper::inference(h));
        }
        rt::object!(a = IteratingArrayBuiltinReducerAssembler::construct(this, node));
        GraphAssembler::initialize_effect_control(
            a as *mut GraphAssembler,
            IteratingArrayBuiltinHelper::effect(h).base.to_node_ptr(),
            IteratingArrayBuiltinHelper::control(h).base.to_node_ptr(),
        );
        let subgraph = TNode::<Object>::from_t_node_boolean(
            IteratingArrayBuiltinReducerAssembler::reduce_array_prototype_every_some(
                a,
                IteratingArrayBuiltinHelper::inference(h),
                IteratingArrayBuiltinHelper::has_stability_dependency(h),
                IteratingArrayBuiltinHelper::elements_kind(h),
                shared,
                Self::native_context(this),
                ArrayEverySomeVariant::Some,
            ),
        );
        Self::replace_with_subgraph(this, a as *mut JSCallReducerAssembler, subgraph.to_node_ptr())
    }

    pub unsafe fn reduce_wasm_method_wrapper(
        this: *mut Self,
        node: *mut Node,
        function: JSFunctionRef,
        shared: SharedFunctionInfoRef,
    ) -> Reduction {
        if !SharedFunctionInfoRef::has_builtin_id(&raw const shared)
            || SharedFunctionInfoRef::builtin_id(&raw const shared) != builtin::WasmMethodWrapper
        {
            return Reducer::no_change();
        }
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
        if (*CallParameters::feedback(p)).is_valid()
            && !matches!(CallParameters::speculation_mode(p), SpeculationMode::AllowSpeculation)
        {
            return Reducer::no_change();
        }
        // Duplicate the receiver into the first argument slot...
        Node::insert_input(
            node,
            TFGraph::zone(Self::graph(this)),
            JSCallOrConstructNode::first_argument_index(),
            JSCallNodeBaseVtable::<997>::receiver(&raw const n).to_node_ptr(),
        );
        NodeProperties::change_op(
            node,
            JSOperatorBuilder::call(
                Self::javascript(this),
                JSCallOrConstructNode::arity_for_argc(
                    JSCallNodeBaseVtable::<997>::argument_count(&raw const n).wrapping_add(1),
                ) as usize,
                CallParameters::frequency(p),
                CallParameters::feedback(p),
                ConvertReceiverMode::Any,
                CallParameters::speculation_mode(p),
                CallFeedbackRelation::Unrelated,
            ),
        );
        // ...and call the target function directly.
        let context = JSFunctionRef::context(&raw const function, Self::broker(this));
        let target = ContextRef::get(&raw const context, Self::broker(this), METHOD_WRAPPER_CONTEXT_SLOT);
        if !target.has_value() {
            // This is unexpected; if you see this happening please tell
            // jkummerow@chromium.org how to reproduce it.
            if JSHeapBroker::tracing_enabled(Self::broker(this)) {
                {
                    rt::temp!(t, StdoutStream);
                    rt::temp!(t_2, basic_string<i8>);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl::<StdoutStream, 2>(
                            shl_3::<StdoutStream, i32>(
                                shl::<StdoutStream, 2>(
                                    shl::<StdoutStream, 38>(
                                        shl::<StdoutStream, 3>(
                                            shl_context_ref(
                                                shl::<StdoutStream, 26>(
                                                    shl::<StdoutStream, 9>(
                                                        shl_string_2(t.live(), {
                                                            JSHeapBroker::trace(t_2.p(), Self::broker(this));
                                                            t_2.live()
                                                        }),
                                                        rt::literal(b"Missing \0"),
                                                    ),
                                                    rt::literal(b"target value for context \0"),
                                                ),
                                                context,
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        rt::literal(b"../../src/compiler/js-call-reducer.cc\0"),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                4364,
                            ),
                            rt::literal(b")\0"),
                        ) as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
            return Reducer::no_change();
        }
        Node::replace_input(
            node,
            JSCallNodeBaseVtable::<997>::target_index(),
            JSGraph::constant_no_hole_object_ref(Self::jsgraph(this), target.value_object_ref(), Self::broker(this)),
        );
        Reducer::changed(node).followed_by(Self::reduce_js_call(this, node))
    }
}

pub unsafe fn can_inline_js_to_wasm_call(wasm_signature: *const CanonicalSig) -> bool {
    if Signature::<CanonicalValueType>::return_count(wasm_signature as *const Signature<CanonicalValueType>) > 1 {
        return false;
    }
    let range = Signature::<CanonicalValueType>::all(wasm_signature as *const Signature<CanonicalValueType>);
    for type_ in rt::values(range.begin(), range.end()) {
        if !WASM_I32.eq_canonical_value_type(type_)
            && !WASM_I64.eq_canonical_value_type(type_)
            && !WASM_F32.eq_canonical_value_type(type_)
            && !WASM_F64.eq_canonical_value_type(type_)
            && !WASM_EXTERN_REF.base.eq_canonical_value_type(type_)
        {
            return false;
        }
    }
    true
}

impl JSCallReducer {
    pub unsafe fn reduce_call_wasm_function(
        this: *mut Self,
        node: *mut Node,
        shared: SharedFunctionInfoRef,
        function_data: Tagged<WasmExportedFunctionData>,
    ) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
        // Avoid deoptimization loops if feedback says we should be conservative.
        if (*CallParameters::feedback(p)).is_valid()
            && !matches!(CallParameters::speculation_mode(p), SpeculationMode::AllowSpeculation)
        {
            return Reducer::no_change();
        }
        if WasmExportedFunctionData::is_promising(function_data.arrow()) {
            return Reducer::no_change();
        }
        let instance_data = WasmExportedFunctionData::instance_data(function_data.arrow());
        let wasm_signature = WasmInternalFunction::sig(
            WasmFunctionData::internal(function_data.arrow() as *const WasmFunctionData).arrow(),
        );
        if !can_inline_js_to_wasm_call(wasm_signature) {
            return Reducer::no_change();
        }
        let native_module = WasmTrustedInstanceData::native_module(instance_data.arrow());
        let wasm_function_index = WasmExportedFunctionData::function_index(function_data.arrow());
        if (*this).wasm_native_module_for_inlining.is_null() {
            (*this).wasm_native_module_for_inlining = native_module;
        }
        // Keep the instance data (and thus the NativeModule) alive via a GC root.
        JSHeapBroker::canonical_persistent_handle::<WasmTrustedInstanceData>(Self::broker(this), instance_data);
        let internal_function = JSHeapBroker::canonical_persistent_handle::<WasmInternalFunction>(
            Self::broker(this),
            WasmFunctionData::internal(function_data.arrow() as *const WasmFunctionData),
        );
        // TODO(mliedtke): We should be able to remove module, signature, native
        // module and function index from the SharedFunctionInfoRef. However, for some
        // reason I may dereference the SharedFunctionInfoRef here but not in
        // JSInliningHeuristic later on.
        let op = JSOperatorBuilder::call_wasm(
            Self::javascript(this),
            native_module,
            wasm_function_index,
            shared,
            CallParameters::feedback(p),
            internal_function,
        );
        let mut actual_arity = JSCallNodeBaseVtable::<997>::argument_count(&raw const n) as usize;
        let expected_arity =
            Signature::<CanonicalValueType>::parameter_count(wasm_signature as *const Signature<CanonicalValueType>);
        // Remove additional inputs.
        while actual_arity > expected_arity {
            let removal_index = JSCallOrConstructNode::first_argument_index().wrapping_add(expected_arity as i32);
            Node::remove_input(node, removal_index);
            actual_arity -= 1;
        }
        // Add missing inputs.
        while actual_arity < expected_arity {
            let insertion_index =
                JSCallOrConstructNode::argument_index(JSCallNodeBaseVtable::<997>::argument_count(&raw const n));
            Node::insert_input(
                node,
                TFGraph::zone(Self::graph(this)),
                insertion_index,
                JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr(),
            );
            actual_arity += 1;
        }
        NodeProperties::change_op(node, op);
        Reducer::changed(node)
    }

    pub unsafe fn reduce_call_api_function(
        this: *mut Self,
        node: *mut Node,
        shared: SharedFunctionInfoRef,
    ) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
        let argc = CallParameters::arity_without_implicit_args(p);
        let target = JSCallNodeBaseVtable::<997>::target(&raw const n).to_node_ptr();
        let global_proxy = JSGraph::constant_no_hole_object_ref(
            Self::jsgraph(this),
            NativeContextRef::global_proxy_object(&Self::native_context(this), Self::broker(this)).base.base.base.base,
            Self::broker(this),
        );
        let mut receiver: *mut Node = if matches!(CallParameters::convert_mode(p), ConvertReceiverMode::NullOrUndefined)
        {
            global_proxy
        } else {
            JSCallNodeBaseVtable::<997>::receiver(&raw const n).to_node_ptr()
        };
        let context = n.base.base.context().to_node_ptr();
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        let frame_state = n.base.base.frame_state();
        if !SharedFunctionInfoRef::function_template_info(&raw const shared, Self::broker(this)).has_value() {
            if JSHeapBroker::tracing_enabled(Self::broker(this)) {
                {
                    rt::temp!(t, StdoutStream);
                    rt::temp!(t_2, basic_string<i8>);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl::<StdoutStream, 2>(
                            shl_3::<StdoutStream, i32>(
                                shl::<StdoutStream, 2>(
                                    shl::<StdoutStream, 38>(
                                        shl::<StdoutStream, 3>(
                                            shl_shared_function_info_ref(
                                                shl::<StdoutStream, 44>(
                                                    shl::<StdoutStream, 9>(
                                                        shl_string_2(t.live(), {
                                                            JSHeapBroker::trace(t_2.p(), Self::broker(this));
                                                            t_2.live()
                                                        }),
                                                        rt::literal(b"Missing \0"),
                                                    ),
                                                    rt::literal(b"FunctionTemplateInfo for function with SFI \0"),
                                                ),
                                                shared,
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        rt::literal(b"../../src/compiler/js-call-reducer.cc\0"),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                4481,
                            ),
                            rt::literal(b")\0"),
                        ) as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
            return Reducer::no_change();
        }
        // See if we can optimize this API call to {shared}.
        let mut function_template_info =
            SharedFunctionInfoRef::function_template_info(&raw const shared, Self::broker(this)).value();
        if FunctionTemplateInfoRef::accept_any_receiver(&raw const function_template_info)
            && FunctionTemplateInfoRef::is_signature_undefined(&raw const function_template_info, Self::broker(this))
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
            receiver = Effect::assign(
                &raw mut effect,
                TFGraph::new_node_node_node_effect_2(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::convert_receiver(
                        Self::simplified(this),
                        CallParameters::convert_mode(p),
                    ),
                    receiver,
                    JSGraph::constant_no_hole_object_ref(
                        Self::jsgraph(this),
                        Self::native_context(this).base.base.base,
                        Self::broker(this),
                    ),
                    global_proxy,
                    effect,
                    control,
                ),
            );
        } else {
            // Try to infer the {receiver} maps from the graph.
            rt::object!(inference = MapInference::construct(Self::broker(this), receiver, effect));
            if MapInference::have_maps(inference) {
                let receiver_maps = MapInference::get_maps(inference);
                let first_receiver_map = (*receiver_maps).index(0);
                // See if we can constant-fold the compatible receiver checks.
                let api_holder = FunctionTemplateInfoRef::lookup_holder_of_expected_type(
                    &raw mut function_template_info,
                    Self::broker(this),
                    first_receiver_map,
                );
                if matches!(api_holder.lookup, HolderLookup::HolderNotFound) {
                    return MapInference::no_change(inference);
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
                check!(
                    MapRef::is_js_receiver_map(&raw const first_receiver_map),
                    c"first_receiver_map.IsJSReceiverMap()"
                );
                check!(
                    !MapRef::is_access_check_needed(&raw const first_receiver_map)
                        || FunctionTemplateInfoRef::accept_any_receiver(&raw const function_template_info),
                    c"!first_receiver_map.is_access_check_needed() || function_template_info.accept_any_receiver()"
                );
                let mut i: usize = 1;
                while i < (*receiver_maps).size() {
                    let receiver_map = (*receiver_maps).index(i);
                    let holder_i = FunctionTemplateInfoRef::lookup_holder_of_expected_type(
                        &raw mut function_template_info,
                        Self::broker(this),
                        receiver_map,
                    );
                    if api_holder.lookup != holder_i.lookup {
                        return MapInference::no_change(inference);
                    }
                    if matches!(holder_i.lookup, HolderLookup::HolderFound) {
                        if !ObjectRef::equals(
                            ArrowOperatorHelper::<JSObjectRef>::arrow(&mut api_holder.holder.arrow())
                                as *const ObjectRef,
                            holder_i.holder.deref().base.base.base,
                        ) {
                            return MapInference::no_change(inference);
                        }
                    }
                    check!(MapRef::is_js_receiver_map(&raw const receiver_map), c"receiver_map.IsJSReceiverMap()");
                    check!(
                        !MapRef::is_access_check_needed(&raw const receiver_map)
                            || FunctionTemplateInfoRef::accept_any_receiver(&raw const function_template_info),
                        c"!receiver_map.is_access_check_needed() || function_template_info.accept_any_receiver()"
                    );
                    i += 1;
                }
                if !matches!(CallParameters::speculation_mode(p), SpeculationMode::AllowSpeculation)
                    && !MapInference::rely_on_maps_via_stability(inference, Self::dependencies(this))
                {
                    // We were not able to make the receiver maps reliable without map
                    // checks but doing map checks would lead to deopt loops, so give up.
                    return MapInference::no_change(inference);
                }
                // TODO(neis): The maps were used in a way that does not actually require
                // map checks or stability dependencies.
                MapInference::rely_on_maps_prefer_stability(
                    inference,
                    Self::dependencies(this),
                    Self::jsgraph(this),
                    &raw mut effect,
                    control,
                    CallParameters::feedback(p),
                );
            } else {
                // We don't have enough information to eliminate the access check
                // and/or the compatible receiver check, so use the generic builtin
                // that does those checks dynamically. This is still significantly
                // faster than the generic call sequence.
                let builtin_name: Builtin =
                    if FunctionTemplateInfoRef::accept_any_receiver(&raw const function_template_info) {
                        builtin::CallFunctionTemplate_CheckCompatibleReceiver
                    } else if FunctionTemplateInfoRef::is_signature_undefined(
                        &raw const function_template_info,
                        Self::broker(this),
                    ) {
                        builtin::CallFunctionTemplate_CheckAccess
                    } else {
                        builtin::CallFunctionTemplate_CheckAccessAndCompatibleReceiver
                    };
                // The call_function_template builtin requires the {receiver} to be
                // an actual JSReceiver, so make sure we do the proper conversion
                // first if necessary.
                receiver = Effect::assign(
                    &raw mut effect,
                    TFGraph::new_node_node_node_effect_2(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::convert_receiver(
                            Self::simplified(this),
                            CallParameters::convert_mode(p),
                        ),
                        receiver,
                        JSGraph::constant_no_hole_object_ref(
                            Self::jsgraph(this),
                            Self::native_context(this).base.base.base,
                            Self::broker(this),
                        ),
                        global_proxy,
                        effect,
                        control,
                    ),
                );
                let callable = Builtins::CallableFor(Self::isolate(this), builtin_name);
                // implicit receiver
                let call_descriptor = Linkage::get_stub_call_descriptor(
                    TFGraph::zone(Self::graph(this)),
                    &callable.descriptor(),
                    argc.wrapping_add(1),
                    <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                        CallDescriptorFlag::NeedsFrameState,
                    ),
                    <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                    StubCallMode::CallCodeObject,
                );
                Node::remove_input(node, JSCallOrConstructNode::feedback_vector_index(&raw const n.base));
                Node::insert_input(
                    node,
                    TFGraph::zone(Self::graph(this)),
                    0,
                    JSGraph::heap_constant_no_hole(
                        Self::jsgraph(this),
                        Handle::<HeapObject>::from_handle::<Code>(callable.code()),
                    ),
                );
                Node::replace_input(
                    node,
                    1,
                    JSGraph::constant_no_hole_object_ref(
                        Self::jsgraph(this),
                        function_template_info.base.base,
                        Self::broker(this),
                    ),
                );
                Node::insert_input(
                    node,
                    TFGraph::zone(Self::graph(this)),
                    2,
                    MachineGraph::int32_constant(Self::jsgraph(this) as *mut MachineGraph, js_parameter_count(argc)),
                );
                Node::replace_input(node, 3, receiver); // Update receiver input.
                Node::replace_input(node, 6i32.wrapping_add(argc), effect.base.to_node_ptr()); // Update effect input.
                NodeProperties::change_op(node, CommonOperatorBuilder::call(Self::common(this), call_descriptor));
                return Reducer::changed(node);
            }
        }
        // TODO(turbofan): Consider introducing a JSCallApiCallback operator for
        // this and lower it during JSGenericLowering, and unify this with the
        // JSNativeContextSpecialization::inline_api_call method a bit.
        let maybe_callback_data =
            FunctionTemplateInfoRef::callback_data(&raw const function_template_info, Self::broker(this));
        // Check if the function has an associated C++ code to execute.
        if !maybe_callback_data.has_value() {
            // TODO(ishell): consider generating "return undefined" for empty function
            // instead of failing.
            if JSHeapBroker::tracing_enabled(Self::broker(this)) {
                {
                    rt::temp!(t, StdoutStream);
                    rt::temp!(t_2, basic_string<i8>);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl::<StdoutStream, 2>(
                            shl_3::<StdoutStream, i32>(
                                shl::<StdoutStream, 2>(
                                    shl::<StdoutStream, 38>(
                                        shl::<StdoutStream, 3>(
                                            shl_function_template_info_ref(
                                                shl::<StdoutStream, 38>(
                                                    shl::<StdoutStream, 9>(
                                                        shl_string_2(t.live(), {
                                                            JSHeapBroker::trace(t_2.p(), Self::broker(this));
                                                            t_2.live()
                                                        }),
                                                        rt::literal(b"Missing \0"),
                                                    ),
                                                    rt::literal(b"call code for function template info \0"),
                                                ),
                                                function_template_info,
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        rt::literal(b"../../src/compiler/js-call-reducer.cc\0"),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                4632,
                            ),
                            rt::literal(b")\0"),
                        ) as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
            return Reducer::no_change();
        }
        // Handles overloaded functions.
        let c_function = get_fast_api_call_target(Self::broker(this), function_template_info, argc as usize);
        if c_function.address != 0 {
            rt::object!(
                a = FastApiCallReducerAssembler::construct(
                    this,
                    node,
                    function_template_info,
                    c_function,
                    receiver,
                    shared,
                    target,
                    argc,
                    effect.base.to_node_ptr()
                )
            );
            let fast_call_subgraph = FastApiCallReducerAssembler::reduce_fast_api_call(a).to_node_ptr();
            return AdvancedReducer::replace(fast_call_subgraph);
        }
        // Slow call

        let no_profiling =
            CompilationDependencies::depend_on_no_profiling_protector(JSHeapBroker::dependencies(Self::broker(this)));
        let call_api_callback = Builtins::CallableFor(
            Self::isolate(this),
            if no_profiling { builtin::CallApiCallbackOptimizedNoProfiling } else { builtin::CallApiCallbackOptimized },
        );
        let cid = call_api_callback.descriptor();
        // implicit receiver
        let call_descriptor = Linkage::get_stub_call_descriptor(
            TFGraph::zone(Self::graph(this)),
            &raw const cid,
            argc.wrapping_add(1),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NeedsFrameState),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            StubCallMode::CallCodeObject,
        );
        let mut api_function =
            ApiFunction::new(FunctionTemplateInfoRef::callback(&raw const function_template_info, Self::broker(this)));
        let function_reference =
            ExternalReference::create_api_function(&raw mut api_function, ExternalReferenceType::DIRECT_API_CALL);
        let continuation_frame_state = create_inlined_api_function_frame_state(
            Self::jsgraph(this),
            shared,
            target,
            context,
            receiver,
            frame_state.base.base.to_node_ptr(),
        );
        Node::remove_input(node, JSCallOrConstructNode::feedback_vector_index(&raw const n.base));
        Node::insert_input(
            node,
            TFGraph::zone(Self::graph(this)),
            0,
            JSGraph::heap_constant_no_hole(
                Self::jsgraph(this),
                Handle::<HeapObject>::from_handle::<Code>(call_api_callback.code()),
            ),
        );
        Node::replace_input(
            node,
            1,
            MachineGraph::external_constant(Self::jsgraph(this) as *mut MachineGraph, function_reference),
        );
        Node::insert_input(
            node,
            TFGraph::zone(Self::graph(this)),
            2,
            JSGraph::constant_no_hole(Self::jsgraph(this), argc as f64),
        );
        Node::insert_input(
            node,
            TFGraph::zone(Self::graph(this)),
            3,
            JSGraph::heap_constant_no_hole(
                Self::jsgraph(this),
                Handle::<HeapObject>::from_handle::<FunctionTemplateInfo>(FunctionTemplateInfoRef::object(
                    &raw const function_template_info,
                )),
            ),
        );
        Node::replace_input(node, 4, receiver); // Update receiver input.
        // 6 + argc is context input.
        Node::replace_input(node, 5i32.wrapping_add(argc).wrapping_add(1), continuation_frame_state);
        Node::replace_input(node, 5i32.wrapping_add(argc).wrapping_add(2), effect.base.to_node_ptr());
        NodeProperties::change_op(node, CommonOperatorBuilder::call(Self::common(this), call_descriptor));
        Reducer::changed(node)
    }
}

/// Check whether elements aren't mutated; we play it extremely safe here by
/// explicitly checking that {node} is only used by {load_field} or
/// {load_element}.
pub unsafe fn is_safe_arguments_elements(node: *mut Node) -> bool {
    let range = Node::use_edges(node);
    let mut begin = range.begin();
    let end = range.end();
    while begin.ne(end) {
        'next: {
            let edge = begin.deref();
            if !NodeProperties::is_value_edge(edge) {
                break 'next;
            }
            if !matches!(Node::opcode(edge.from()), IrOpcodeValue::LoadField)
                && !matches!(Node::opcode(edge.from()), IrOpcodeValue::LoadElement)
            {
                return false;
            }
        }
        UseEdgesIterator::inc(&raw mut begin);
    }
    true
}

pub unsafe fn is_call_or_construct_with_spread(node: *mut Node) -> bool {
    matches!(Node::opcode(node), IrOpcodeValue::JSCallWithSpread)
        || matches!(Node::opcode(node), IrOpcodeValue::JSConstructWithSpread)
}

pub unsafe fn is_call_with_array_like_or_spread(node: *mut Node) -> bool {
    matches!(Node::opcode(node), IrOpcodeValue::JSCallWithArrayLike)
        || matches!(Node::opcode(node), IrOpcodeValue::JSCallWithSpread)
}

impl JSCallReducer {
    pub unsafe fn convert_hole_to_undefined(this: *mut Self, value: *mut Node, kind: ElementsKind) -> *mut Node {
        if matches!(kind, ElementsKind::HOLEY_DOUBLE_ELEMENTS) {
            return TFGraph::new_node_operator_node(
                Self::graph(this),
                SimplifiedOperatorBuilder::change_float64_or_undefined_or_hole_to_tagged(Self::simplified(this)),
                value,
            );
        }
        TFGraph::new_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::convert_tagged_hole_to_undefined(Self::simplified(this)),
            value,
        )
    }

    /// Check whether the given new target value is a constructor function.
    pub unsafe fn check_if_constructor(this: *mut Self, construct: *mut Node) {
        let n = JSConstructNodeBaseVtable::<1004>::new(construct);
        let new_target = JSConstructNodeBaseVtable::<1004>::new_target(&raw const n).to_node_ptr();
        let mut control = n.base.base.control();
        let check = TFGraph::new_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::object_is_constructor(Self::simplified(this)),
            new_target,
        );
        let check_branch = TFGraph::new_node_control_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::True, BranchSemantics::Unspecified),
            check,
            control,
        );
        let mut check_fail = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            check_branch,
        );
        check_fail = TFGraph::new_node_node_object_effect(
            Self::graph(this),
            JSOperatorBuilder::call_runtime_with_arity(
                Self::javascript(this),
                FunctionId::ThrowTypeError,
                2,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            ),
            JSGraph::constant_no_hole(Self::jsgraph(this), MessageTemplate::NotConstructor as i32 as f64),
            new_target,
            n.base.base.context(),
            n.base.base.frame_state(),
            n.base.base.effect(),
            check_fail,
        );
        let check_throw = check_fail;
        Control::assign(
            &raw mut control,
            TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_true(Self::common(this)),
                check_branch,
            ),
        );
        NodeProperties::replace_control_input(construct, control.base.to_node_ptr(), 0);
        // Rewire potential exception edges.
        let mut on_exception: *mut Node = std::ptr::null_mut::<Node>();
        if NodeProperties::is_exceptional_call(construct, &raw mut on_exception) {
            // Create appropriate {if_exception}  and {if_success} nodes.
            let if_exception = TFGraph::new_node_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_exception(Self::common(this)),
                check_throw,
                check_fail,
            );
            check_fail = TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_success(Self::common(this)),
                check_fail,
            );
            // Join the exception edges.
            let merge = TFGraph::new_node_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::merge(Self::common(this), 2),
                if_exception,
                on_exception,
            );
            let ephi = TFGraph::new_node_node_node_operator_3(
                Self::graph(this),
                CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                if_exception,
                on_exception,
                merge,
            );
            let phi = TFGraph::new_node_node_node_operator_3(
                Self::graph(this),
                CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Tagged, 2),
                if_exception,
                on_exception,
                merge,
            );
            AdvancedReducer::replace_with_value(this as *mut AdvancedReducer, on_exception, phi, ephi, merge);
            Node::replace_input(merge, 1, on_exception);
            Node::replace_input(ephi, 1, on_exception);
            Node::replace_input(phi, 1, on_exception);
        }
        // The above %ThrowTypeError runtime call is an unconditional throw,
        // making it impossible to return a successful completion in this case. We
        // simply connect the successful completion to the graph end.
        let throw_node = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::throw(Self::common(this)),
            check_throw,
            check_fail,
        );
        AdvancedReducer::merge_control_to_end(
            this as *mut AdvancedReducer,
            Self::graph(this),
            Self::common(this),
            throw_node,
        );
    }
}

pub unsafe fn should_use_call_ic_feedback(node: *mut Node) -> bool {
    let m = HeapObjectMatcherImpl::new(node);
    if ValueMatcherHeapObject::has_resolved_value(&raw const m.base)
        || m.base.base.is_check_closure()
        || m.base.base.is_js_create_closure()
    {
        // Don't use CallIC feedback when we know the function
        // being called, i.e. either know the closure itself or
        // at least the SharedFunctionInfo.
        return false;
    } else if m.base.base.is_phi() {
        // Protect against endless loops here.
        let control = NodeProperties::get_control_input(node, 0);
        if matches!(Node::opcode(control), IrOpcodeValue::Loop) || matches!(Node::opcode(control), IrOpcodeValue::Dead)
        {
            return true;
        }
        // Check if {node} is a Phi of nodes which shouldn't
        // use CallIC feedback (not looking through loops).
        let value_input_count = Operator::value_input_count(Node::op(m.base.base.node()));
        for n in 0..value_input_count {
            if should_use_call_ic_feedback(Node::input_at(node, n)) {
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
        this: *mut Self,
        array: *mut Node,
        elements_kind: ElementsKind,
        array_length: u32,
        feedback_source: *const FeedbackSource,
        mut effect: Effect,
        control: Control,
    ) -> *mut Node {
        let length = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_effect_node_control(
                Self::graph(this),
                SimplifiedOperatorBuilder::load_field(
                    Self::simplified(this),
                    &AccessBuilder::for_js_array_length_with_elements_kind(elements_kind),
                ),
                array,
                effect,
                control,
            ),
        );
        let check = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
            length,
            JSGraph::constant_no_hole(Self::jsgraph(this), array_length as f64),
        );
        TFGraph::new_node_effect_node_control(
            Self::graph(this),
            SimplifiedOperatorBuilder::check_if(
                Self::simplified(this),
                DeoptimizeReason::ArrayLengthChanged,
                feedback_source,
            ),
            check,
            effect,
            control,
        )
    }

    pub unsafe fn reduce_call_or_construct_with_array_like_or_spread_of_create_arguments(
        this: *mut Self,
        node: *mut Node,
        arguments_list: *mut Node,
        arraylike_or_spread_index: i32,
        frequency: *const CallFrequency,
        feedback: *const FeedbackSource,
        speculation_mode: SpeculationMode,
        feedback_relation: CallFeedbackRelation,
    ) -> Reduction {
        // Check if {node} is the only value user of {arguments_list} (except for
        // value uses in frame states). If not, we give up for now.
        let range = Node::use_edges(arguments_list);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let edge = begin.deref();
                if !NodeProperties::is_value_edge(edge) {
                    break 'next;
                }
                let user = edge.from();
                match Node::opcode(user) {
                    IrOpcodeValue::CheckMaps
                    | IrOpcodeValue::FrameState
                    | IrOpcodeValue::StateValues
                    | IrOpcodeValue::ReferenceEqual
                    | IrOpcodeValue::Return => {
                        // Ignore safe uses that definitely don't mess with the arguments.
                        break 'next;
                    }
                    IrOpcodeValue::LoadField => {
                        let access = field_access_of(Node::op(user));
                        if (*access).offset as usize == offset_of!(JSArray, length) {
                            // Ignore uses for arguments#length.
                            const { assert!(offset_of!(JSArray, length) as i32 == JSStrictArgumentsObject::LENGTH_OFFSET) };
                            const { assert!(offset_of!(JSArray, length) as i32 == JSSloppyArgumentsObject::LENGTH_OFFSET) };
                            break 'next;
                        } else if (*access).offset as usize == offset_of!(JSObject, elements) {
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
                        let n = JSCallNodeBaseVtable::<1000>::new(user);
                        if edge.index() == JSCallOrConstructNode::last_argument_index(&raw const n.base) {
                            break 'next;
                        }
                    }
                    IrOpcodeValue::JSConstructWithSpread => {
                        // Ignore uses as spread input to construct with spread.
                        let n = JSConstructNodeBaseVtable::<1006>::new(user);
                        if edge.index() == JSCallOrConstructNode::last_argument_index(&raw const n.base) {
                            break 'next;
                        }
                    }
                    _ => {}
                }
                // We cannot currently reduce the {node} to something better than what
                // it already is, but we might be able to do something about the {node}
                // later, so put it on the waitlist and try again during finalization.
                SetNodePtrAllocator::insert_2(&raw mut (*this).waitlist, &raw const node);
                return Reducer::no_change();
            }
            UseEdgesIterator::inc(&raw mut begin);
        }
        // Get to the actual frame state from which to extract the arguments;
        // we can only optimize this in case the {node} was already inlined into
        // some other function (and same for the {arguments_list}).
        let type_ = *create_arguments_type_of(Node::op(arguments_list));
        let frame_state_node = NodeProperties::get_frame_state_input(arguments_list);
        if matches!(Node::opcode(frame_state_node), IrOpcodeValue::DeadValue) {
            // {arguments_list} may still be on the GraphReducer stack while its
            // FrameState input has already been replaced with DeadValue by
            // DeadCodeElimination.
            return Reducer::no_change();
        }
        let mut frame_state = FrameState::new(frame_state_node);
        let mut shared = Handle::<SharedFunctionInfo>::new();
        if !FrameStateInfo::shared_info(frame_state.frame_state_info()).to_handle(&raw mut shared) {
            return Reducer::no_change();
        }
        let formal_parameter_count =
            SharedFunctionInfoRef::internal_formal_parameter_count_without_receiver_deprecated(&make_ref_handle::<
                SharedFunctionInfo,
                SharedFunctionInfoRef,
            >(
                Self::broker(this),
                shared,
            ));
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
            if !CompilationDependencies::depend_on_array_iterator_protector(Self::dependencies(this)) {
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
        if !matches!(Node::opcode(frame_state.outer_frame_state()), IrOpcodeValue::FrameState) {
            // Remove the {arguments_list} input from the {node}.
            Node::remove_input(node, arraylike_or_spread_index);
            let op: *const Operator = if is_call_with_array_like_or_spread(node) {
                JSOperatorBuilder::call_forward_varargs(
                    Self::javascript(this),
                    argc.wrapping_add(TARGET_AND_RECEIVER) as usize,
                    start_index as u32,
                )
            } else {
                JSOperatorBuilder::construct_forward_varargs(
                    Self::javascript(this),
                    argc.wrapping_add(TARGET_AND_NEW_TARGET) as usize,
                    start_index as u32,
                )
            };
            Node::remove_input(node, JSCallOrConstructNode::feedback_vector_index_for_argc(argc));
            NodeProperties::change_op(node, op);
            return Reducer::changed(node);
        }
        // Get to the actual frame state from which to extract the arguments;
        // we can only optimize this in case the {node} was already inlined into
        // some other function (and same for the {arg_array}).
        let outer_state = FrameState::new(frame_state.outer_frame_state());
        let outer_info = *outer_state.frame_state_info();
        if matches!(FrameStateInfo::type_(&raw const outer_info), FrameStateType::InlinedExtraArguments) {
            // Need to take the parameters from the inlined extra arguments frame state.
            frame_state = outer_state;
        }
        if matches!(Node::opcode(frame_state.parameters()), IrOpcodeValue::DeadValue) {
            return Reducer::no_change();
        }
        // Remove the {arguments_list} input from the {node}.
        Node::remove_input(node, arraylike_or_spread_index);
        // Add the actual parameters to the {node}, skipping the receiver.
        let mut parameters_access = StateValuesAccess::new(frame_state.parameters());
        let mut it = StateValuesAccess::begin_without_receiver_and_skip(&raw mut parameters_access, start_index);
        while !StateValuesAccessIterator::done(&raw const it) {
            Node::insert_input(
                node,
                TFGraph::zone(Self::graph(this)),
                JSCallOrConstructNode::argument_index(argc),
                StateValuesAccessIterator::node(&raw mut it),
            );
            argc = argc.wrapping_add(1);
            StateValuesAccessIterator::inc(&raw mut it);
        }
        if is_call_with_array_like_or_spread(node) {
            NodeProperties::change_op(
                node,
                JSOperatorBuilder::call(
                    Self::javascript(this),
                    JSCallOrConstructNode::arity_for_argc(argc) as usize,
                    frequency,
                    feedback,
                    ConvertReceiverMode::Any,
                    speculation_mode,
                    feedback_relation,
                ),
            );
            Reducer::changed(node).followed_by(Self::reduce_js_call(this, node))
        } else {
            NodeProperties::change_op(
                node,
                JSOperatorBuilder::construct_u32(
                    Self::javascript(this),
                    JSCallOrConstructNode::arity_for_argc(argc) as u32,
                    frequency,
                    feedback,
                ),
            );
            // Check whether the given new target value is a constructor function. The
            // replacement {JSConstruct} operator only checks the passed target value
            // but relies on the new target value to be implicitly valid.
            Self::check_if_constructor(this, node);
            Reducer::changed(node).followed_by(Self::reduce_js_construct(this, node))
        }
    }
}

pub const TARGET_AND_RECEIVER: i32 = 2;

pub const TARGET_AND_NEW_TARGET: i32 = 2;

impl JSCallReducer {
    pub unsafe fn reduce_call_or_construct_with_array_like_or_spread(
        this: *mut Self,
        node: *mut Node,
        argument_count: i32,
        arraylike_or_spread_index: i32,
        frequency: *const CallFrequency,
        feedback_source: *const FeedbackSource,
        speculation_mode: SpeculationMode,
        feedback_relation: CallFeedbackRelation,
        target: *mut Node,
        mut effect: Effect,
        control: Control,
    ) -> Reduction {
        // Let's not add instructions to the graph (like e.g., check_if_constructor
        // does) if the resulting call might be dead.
        if (*feedback_source).is_valid() {
            let call_feedback = JSHeapBroker::get_feedback_for_call(Self::broker(this), feedback_source);
            if (*call_feedback).is_insufficient() {
                return Self::reduce_for_insufficient_feedback(
                    this,
                    node,
                    DeoptimizeReason::InsufficientTypeFeedbackForCall,
                );
            }
        }
        let arguments_list = NodeProperties::get_value_input(node, arraylike_or_spread_index);
        if matches!(Node::opcode(arguments_list), IrOpcodeValue::JSCreateArguments) {
            return Self::reduce_call_or_construct_with_array_like_or_spread_of_create_arguments(
                this,
                node,
                arguments_list,
                arraylike_or_spread_index,
                frequency,
                feedback_source,
                speculation_mode,
                feedback_relation,
            );
        }
        if !(*V8_FLAGS.p()).turbo_optimize_apply.to_bool() {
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
        if !matches!(Node::opcode(arguments_list), IrOpcodeValue::JSCreateLiteralArray)
            && !matches!(Node::opcode(arguments_list), IrOpcodeValue::JSCreateEmptyLiteralArray)
            && !matches!(Node::opcode(arguments_list), IrOpcodeValue::HeapConstant)
        {
            return Reducer::no_change();
        }
        // For call/construct with spread, we need to also install a code
        // dependency on the array iterator lookup protector cell to ensure
        // that no one messed with the %ArrayIteratorPrototype%.next method.
        if is_call_or_construct_with_spread(node) {
            if !CompilationDependencies::depend_on_array_iterator_protector(Self::dependencies(this)) {
                return Reducer::no_change();
            }
        }
        if matches!(Node::opcode(arguments_list), IrOpcodeValue::JSCreateEmptyLiteralArray) {
            if UnorderedSetNodeNodePtrAllocator::count(
                &raw const (*this).generated_calls_with_array_like_or_spread,
                &raw const node,
            ) != 0
            {
                // Avoid infinite recursion.
                return Reducer::no_change();
            }
            rt::object!(
                a = JSCallReducerAssembler::construct(
                    this,
                    node,
                    std::ptr::null_mut::<Node>(),
                    std::ptr::null_mut::<Node>()
                )
            );
            let subgraph = JSCallReducerAssembler::reduce_js_call_with_array_like_or_spread_of_empty(
                a,
                &raw mut (*this).generated_calls_with_array_like_or_spread,
            )
            .to_node_ptr();
            return Self::replace_with_subgraph(this, a, subgraph);
        }
        let mut array_map = optional::<MapRef>::new();
        let array_length: i32;
        if matches!(Node::opcode(arguments_list), IrOpcodeValue::HeapConstant) {
            let m = HeapObjectMatcherImpl::new(arguments_list);
            if !ValueMatcherHeapObject::has_resolved_value(&raw const m.base)
                || !ObjectRef::is_js_array(&HeapObjectMatcherImpl::ref_(&raw const m, Self::broker(this)).base)
            {
                return Reducer::no_change();
            }
            let constant_array =
                ObjectRef::as_js_array(&HeapObjectMatcherImpl::ref_(&raw const m, Self::broker(this)).base);
            // Using `length_unsafe` is safe here because we will emit a
            // check_array_length node later to validate the dynamic length at runtime.
            let len_ref = JSArrayRef::length_unsafe(&raw const constant_array, Self::broker(this));
            if !len_ref.has_value()
                || !ObjectRef::is_smi(ArrowOperatorHelper::<ObjectRef>::arrow(&mut len_ref.arrow_object_ref()))
            {
                return Reducer::no_change();
            }
            array_length = ObjectRef::as_smi(ArrowOperatorHelper::<ObjectRef>::arrow(&mut len_ref.arrow_object_ref()));
            optional::<MapRef>::assign_v(
                &raw mut array_map,
                HeapObjectRef::map(&raw const constant_array.base.base.base, Self::broker(this)),
            );
        } else {
            // Find array length and elements' kind from the feedback's allocation
            // site's boilerplate JSArray.
            let args_node = JSCreateLiteralOpNode::new(arguments_list);
            let args_params = args_node.parameters();
            let array_feedback = CreateLiteralParameters::feedback(args_params);
            let feedback = JSHeapBroker::get_feedback_for_array_or_object_literal(Self::broker(this), array_feedback);
            if (*feedback).is_insufficient() {
                return Reducer::no_change();
            }
            let site = (*ProcessedFeedback::as_literal(feedback)).base.value();
            if !AllocationSiteRef::boilerplate(&raw const site, Self::broker(this)).has_value() {
                return Reducer::no_change();
            }
            let boilerplate_array = ObjectRef::as_js_array(ArrowOperatorHelper::<JSObjectRef>::arrow(
                &mut AllocationSiteRef::boilerplate(&raw const site, Self::broker(this)).arrow(),
            ) as *const ObjectRef);
            array_length = ObjectRef::as_smi(&JSArrayRef::get_boilerplate_length(
                &raw const boilerplate_array,
                Self::broker(this),
            ));
            optional::<MapRef>::assign_v(
                &raw mut array_map,
                HeapObjectRef::map(&raw const boilerplate_array.base.base.base, Self::broker(this)),
            );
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
        if !MapRef::supports_fast_array_iteration(
            optional::<MapRef>::arrow_mut_2(&raw mut array_map),
            Self::broker(this),
        ) {
            return Reducer::no_change();
        }
        // Check and depend on NoElementsProtector.
        if !CompilationDependencies::depend_on_no_elements_protector(Self::dependencies(this)) {
            return Reducer::no_change();
        }
        // Remove the {arguments_list} node which will be replaced by a sequence of
        // load_element nodes.
        Node::remove_input(node, arraylike_or_spread_index);
        // Speculate on that array's map is still equal to the dynamic map of
        // arguments_list; generate a map check.
        Effect::assign(
            &raw mut effect,
            TFGraph::new_node_effect_node_control(
                Self::graph(this),
                SimplifiedOperatorBuilder::check_maps(
                    Self::simplified(this),
                    <Flags<CheckMapsFlag, u8>>::from_flag_check_maps_flag(CheckMapsFlag::None),
                    ZoneCompactSet::<MapRef>::with_handle(*optional::<MapRef>::deref_mut(&raw mut array_map)),
                    feedback_source,
                ),
                arguments_list,
                effect,
                control,
            ),
        );
        // Speculate on that array's length being equal to the dynamic length of
        // arguments_list; generate a deopt check.
        let elements_kind = MapRef::elements_kind(optional::<MapRef>::arrow_mut_2(&raw mut array_map));
        Effect::assign(
            &raw mut effect,
            Self::check_array_length(
                this,
                arguments_list,
                elements_kind,
                array_length as u32,
                feedback_source,
                effect,
                control,
            ),
        );
        // Generate N element loads to replace the {arguments_list} node with a set
        // of arguments loaded from it.
        let elements = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_effect_node_control(
                Self::graph(this),
                SimplifiedOperatorBuilder::load_field(Self::simplified(this), &AccessBuilder::for_js_object_elements()),
                arguments_list,
                effect,
                control,
            ),
        );
        for i in 0..array_length {
            // Load the i-th element from the array.
            let index = JSGraph::constant_no_hole(Self::jsgraph(this), i as f64);
            let mut load = Effect::assign(
                &raw mut effect,
                TFGraph::new_node_node_effect(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::load_element(
                        Self::simplified(this),
                        &AccessBuilder::for_fixed_array_element_with_kind(elements_kind),
                    ),
                    elements,
                    index,
                    effect,
                    control,
                ),
            );
            // In "holey" arrays some arguments might be missing and we pass
            // 'undefined' instead.
            if is_holey_elements_kind(elements_kind) {
                load = Self::convert_hole_to_undefined(this, load, elements_kind);
            }
            Node::insert_input(node, TFGraph::zone(Self::graph(this)), arraylike_or_spread_index.wrapping_add(i), load);
        }
        NodeProperties::change_op(
            node,
            JSOperatorBuilder::call(
                Self::javascript(this),
                JSCallOrConstructNode::arity_for_argc(new_argument_count as i32) as usize,
                frequency,
                feedback_source,
                ConvertReceiverMode::Any,
                speculation_mode,
                CallFeedbackRelation::Unrelated,
            ),
        );
        NodeProperties::replace_effect_input(node, effect.base.to_node_ptr(), 0);
        Reducer::changed(node).followed_by(Self::reduce_js_call(this, node))
    }

    pub unsafe fn is_builtin_or_api_function(this: *const Self, function: JSFunctionRef) -> bool {
        // TODO(neis): Add a way to check if function template info isn't serialized
        // and add a warning in such cases. Currently we can't tell if function
        // template info doesn't exist or wasn't serialized.
        SharedFunctionInfoRef::has_builtin_id(&JSFunctionRef::shared(&raw const function, Self::broker(this)))
            || SharedFunctionInfoRef::function_template_info(
                &JSFunctionRef::shared(&raw const function, Self::broker(this)),
                Self::broker(this),
            )
            .has_value()
    }

    pub unsafe fn reduce_js_call(this: *mut Self, mut node: *mut Node) -> Reduction {
        if JSHeapBroker::stack_has_overflowed(Self::broker(this)) {
            return Reducer::no_change();
        }
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
        let target = JSCallNodeBaseVtable::<997>::target(&raw const n).to_node_ptr();
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        let mut arity = CallParameters::arity_without_implicit_args(p);
        let no_change_or_soft_deopt = ReduceJSCallClosure { p, this_: this, node: &raw mut node };
        // Try to specialize js_call {node}s with constant {target}s.
        let m = HeapObjectMatcherImpl::new(target);
        if ValueMatcherHeapObject::has_resolved_value(&raw const m.base) {
            let target_ref = HeapObjectMatcherImpl::ref_(&raw const m, Self::broker(this)).base;
            if ObjectRef::is_js_function(&raw const target_ref) {
                let function = ObjectRef::as_js_function(&raw const target_ref);
                // Don't inline cross native context.
                if !ObjectRef::equals(
                    &JSFunctionRef::native_context(&raw const function, Self::broker(this)).base.base.base,
                    Self::native_context(this).base.base.base,
                ) {
                    return Reducer::no_change();
                }
                let shared = JSFunctionRef::shared(&raw const function, Self::broker(this));
                let mut res = Self::reduce_js_call_with_shared(this, node, shared);
                if !res.changed() {
                    res = Self::reduce_wasm_method_wrapper(this, node, function, shared);
                }
                if !res.changed() {
                    return ReduceJSCallClosure::call(&raw const no_change_or_soft_deopt);
                }
                return res;
            } else if ObjectRef::is_js_bound_function(&raw const target_ref) {
                let function = ObjectRef::as_js_bound_function(&raw const target_ref);
                let bound_this = JSBoundFunctionRef::bound_this(&raw const function, Self::broker(this));
                let convert_mode: ConvertReceiverMode = if ObjectRef::is_null_or_undefined(&raw const bound_this) {
                    ConvertReceiverMode::NullOrUndefined
                } else {
                    ConvertReceiverMode::NotNullOrUndefined
                };
                // TODO(jgruber): Inline this block below once try_get is guaranteed to
                // succeed.
                let bound_arguments = JSBoundFunctionRef::bound_arguments(&raw const function, Self::broker(this));
                let bound_arguments_length = FixedArrayBaseRef::length(&raw const bound_arguments.base);
                // receiver
                if (arity as u32).wrapping_add(bound_arguments_length).wrapping_add(1) > Code::MAX_ARGUMENTS as u32 {
                    return Reducer::no_change();
                }
                rt::object!(SmallVector<*mut Node, 16>, args = <SmallVector<*mut Node, 16>>::construct());
                for i in 0..bound_arguments_length {
                    let maybe_arg = FixedArrayRef::try_get(&raw const bound_arguments, Self::broker(this), i);
                    if !maybe_arg.has_value() {
                        if JSHeapBroker::tracing_enabled(Self::broker(this)) {
                            {
                                rt::temp!(t, StdoutStream);
                                rt::temp!(t_2, basic_string<i8>);
                                StdoutStream::construct(t.p());
                                basic_ostream::shl(
                                    shl::<StdoutStream, 2>(
                                        shl_3::<StdoutStream, i32>(
                                            shl::<StdoutStream, 2>(
                                                shl::<StdoutStream, 38>(
                                                    shl::<StdoutStream, 3>(
                                                        shl::<StdoutStream, 15>(
                                                            shl::<StdoutStream, 9>(
                                                                shl_string_2(t.live(), {
                                                                    JSHeapBroker::trace(t_2.p(), Self::broker(this));
                                                                    t_2.live()
                                                                }),
                                                                rt::literal(b"Missing \0"),
                                                            ),
                                                            rt::literal(b"bound argument\0"),
                                                        ),
                                                        rt::literal(b" (\0"),
                                                    ),
                                                    rt::literal(b"../../src/compiler/js-call-reducer.cc\0"),
                                                ),
                                                rt::literal(b":\0"),
                                            ),
                                            5253,
                                        ),
                                        rt::literal(b")\0"),
                                    ) as *mut basic_ostream,
                                    Some(endl),
                                );
                            }
                        }
                        return ReduceJSCallClosure::call(&raw const no_change_or_soft_deopt);
                    }
                    <SmallVector<*mut Node, 16>>::emplace_back(
                        args,
                        &mut JSGraph::constant_no_hole_object_ref(
                            Self::jsgraph(this),
                            maybe_arg.value_object_ref(),
                            Self::broker(this),
                        ),
                    );
                }
                // Patch {node} to use [[BoundTargetFunction]] and [[BoundThis]].
                NodeProperties::replace_value_input(
                    node,
                    JSGraph::constant_no_hole_object_ref(
                        Self::jsgraph(this),
                        JSBoundFunctionRef::bound_target_function(&raw const function, Self::broker(this)).base.base,
                        Self::broker(this),
                    ),
                    JSCallNodeBaseVtable::<997>::target_index(),
                );
                NodeProperties::replace_value_input(
                    node,
                    JSGraph::constant_no_hole_object_ref(Self::jsgraph(this), bound_this, Self::broker(this)),
                    JSCallNodeBaseVtable::<997>::receiver_index(),
                );
                // Insert the [[BoundArguments]] for {node}.
                for i in 0..bound_arguments_length {
                    Node::insert_input(
                        node,
                        TFGraph::zone(Self::graph(this)),
                        i.wrapping_add(2) as i32,
                        *<SmallVector<*mut Node, 16>>::index(args, i as usize),
                    );
                    arity = arity.wrapping_add(1);
                }
                NodeProperties::change_op(
                    node,
                    JSOperatorBuilder::call(
                        Self::javascript(this),
                        JSCallOrConstructNode::arity_for_argc(arity) as usize,
                        CallParameters::frequency(p),
                        CallParameters::feedback(p),
                        convert_mode,
                        CallParameters::speculation_mode(p),
                        CallFeedbackRelation::Unrelated,
                    ),
                );
                // Try to further reduce the js_call {node}.
                return Reducer::changed(node).followed_by(Self::reduce_js_call(this, node));
            }
            // Don't mess with other {node}s that have a constant {target}.
            // TODO(bmeurer): Also support proxies here.
            return ReduceJSCallClosure::call(&raw const no_change_or_soft_deopt);
        }
        // If {target} is the result of a JSCreateClosure operation, we can
        // just immediately try to inline based on the SharedFunctionInfo,
        // since TurboFan generally doesn't inline cross-context, and hence
        // the {target} must have the same native context as the call site.
        // Same if the {target} is the result of a check_closure operation.
        if matches!(Node::opcode(target), IrOpcodeValue::JSCreateClosure) {
            let mut res = Self::reduce_js_call_with_shared(this, node, JSCreateClosureNode::new(target).shared_info());
            if !res.changed() {
                return ReduceJSCallClosure::call(&raw const no_change_or_soft_deopt);
            }
            return res;
        } else if matches!(Node::opcode(target), IrOpcodeValue::CheckClosure) {
            let cell = make_ref_handle::<FeedbackCell, FeedbackCellRef>(
                Self::broker(this),
                feedback_cell_of(Node::op(target)),
            );
            let shared = FeedbackCellRef::shared_function_info(&raw const cell, Self::broker(this));
            if !shared.has_value() {
                if JSHeapBroker::tracing_enabled(Self::broker(this)) {
                    {
                        rt::temp!(t, StdoutStream);
                        rt::temp!(t_2, basic_string<i8>);
                        StdoutStream::construct(t.p());
                        basic_ostream::shl(
                            shl::<StdoutStream, 2>(
                                shl_3::<StdoutStream, i32>(
                                    shl::<StdoutStream, 2>(
                                        shl::<StdoutStream, 38>(
                                            shl::<StdoutStream, 3>(
                                                shl::<StdoutStream, 23>(
                                                    shl_feedback_cell_ref(
                                                        shl::<StdoutStream, 39>(
                                                            shl::<StdoutStream, 9>(
                                                                shl_string_2(t.live(), {
                                                                    JSHeapBroker::trace(t_2.p(), Self::broker(this));
                                                                    t_2.live()
                                                                }),
                                                                rt::literal(b"Missing \0"),
                                                            ),
                                                            rt::literal(b"Unable to reduce JSCall. FeedbackCell \0"),
                                                        ),
                                                        cell,
                                                    ),
                                                    rt::literal(b" has no FeedbackVector\0"),
                                                ),
                                                rt::literal(b" (\0"),
                                            ),
                                            rt::literal(b"../../src/compiler/js-call-reducer.cc\0"),
                                        ),
                                        rt::literal(b":\0"),
                                    ),
                                    5306,
                                ),
                                rt::literal(b")\0"),
                            ) as *mut basic_ostream,
                            Some(endl),
                        );
                    }
                }
                return ReduceJSCallClosure::call(&raw const no_change_or_soft_deopt);
            }
            let mut res = Self::reduce_js_call_with_shared(this, node, shared.deref());
            if !res.changed() {
                return ReduceJSCallClosure::call(&raw const no_change_or_soft_deopt);
            }
            return res;
        }
        // If {target} is the result of a JSCreateBoundFunction operation,
        // we can just fold the construction and call the bound target
        // function directly instead.
        if matches!(Node::opcode(target), IrOpcodeValue::JSCreateBoundFunction) {
            let bound_target_function = NodeProperties::get_value_input(target, 0);
            let bound_this = NodeProperties::get_value_input(target, 1);
            let bound_arguments_length = (*create_bound_function_parameters_of(Node::op(target))).arity() as u32;
            // Patch the {node} to use [[BoundTargetFunction]] and [[BoundThis]].
            NodeProperties::replace_value_input(
                node,
                bound_target_function,
                JSCallNodeBaseVtable::<997>::target_index(),
            );
            NodeProperties::replace_value_input(node, bound_this, JSCallNodeBaseVtable::<997>::receiver_index());
            // Insert the [[BoundArguments]] for {node}.
            for i in 0..bound_arguments_length {
                let value = NodeProperties::get_value_input(target, 2u32.wrapping_add(i) as i32);
                Node::insert_input(
                    node,
                    TFGraph::zone(Self::graph(this)),
                    JSCallOrConstructNode::argument_index(i as i32),
                    value,
                );
                arity = arity.wrapping_add(1);
            }
            // Update the js_call operator on {node}.
            let convert_mode: ConvertReceiverMode =
                if NodeProperties::can_be_null_or_undefined(Self::broker(this), bound_this, effect) {
                    ConvertReceiverMode::Any
                } else {
                    ConvertReceiverMode::NotNullOrUndefined
                };
            NodeProperties::change_op(
                node,
                JSOperatorBuilder::call(
                    Self::javascript(this),
                    JSCallOrConstructNode::arity_for_argc(arity) as usize,
                    CallParameters::frequency(p),
                    CallParameters::feedback(p),
                    convert_mode,
                    CallParameters::speculation_mode(p),
                    CallFeedbackRelation::Unrelated,
                ),
            );
            // Try to further reduce the js_call {node}.
            return Reducer::changed(node).followed_by(Self::reduce_js_call(this, node));
        }
        if !should_use_call_ic_feedback(target)
            || matches!(CallParameters::feedback_relation(p), CallFeedbackRelation::Unrelated)
            || !(*CallParameters::feedback(p)).is_valid()
        {
            return Reducer::no_change();
        }
        let feedback = JSHeapBroker::get_feedback_for_call(Self::broker(this), CallParameters::feedback(p));
        if (*feedback).is_insufficient() {
            return Self::reduce_for_insufficient_feedback(
                this,
                node,
                DeoptimizeReason::InsufficientTypeFeedbackForCall,
            );
        }
        let feedback_target: OptionalRef<HeapObjectRef> =
            if matches!(CallParameters::feedback_relation(p), CallFeedbackRelation::Target) {
                CallFeedback::target(ProcessedFeedback::as_call(feedback))
            } else {
                OptionalRef::<HeapObjectRef>::from_ref_js_function_ref(NativeContextRef::function_prototype_apply(
                    &Self::native_context(this),
                    Self::broker(this),
                ))
            };
        if feedback_target.has_value()
            && MapRef::is_callable(&HeapObjectRef::map(
                ArrowOperatorHelper::<HeapObjectRef>::arrow(&mut feedback_target.arrow()),
                Self::broker(this),
            ))
        {
            let target_function = JSGraph::constant_no_hole_object_ref(
                Self::jsgraph(this),
                feedback_target.deref().base,
                Self::broker(this),
            );
            // Check that the {target} is still the {target_function}.
            let check = TFGraph::new_node_node_operator_node(
                Self::graph(this),
                SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
                target,
                target_function,
            );
            Effect::assign(
                &raw mut effect,
                TFGraph::new_node_effect_node_control(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::check_if(
                        Self::simplified(this),
                        DeoptimizeReason::WrongCallTarget,
                        &FeedbackSource::new(),
                    ),
                    check,
                    effect,
                    control,
                ),
            );
            // Specialize the js_call node to the {target_function}.
            NodeProperties::replace_value_input(node, target_function, JSCallNodeBaseVtable::<997>::target_index());
            NodeProperties::replace_effect_input(node, effect.base.to_node_ptr(), 0);
            // Try to further reduce the js_call {node}.
            return Reducer::changed(node).followed_by(Self::reduce_js_call(this, node));
        } else if feedback_target.has_value()
            && ObjectRef::is_feedback_cell(
                ArrowOperatorHelper::<HeapObjectRef>::arrow(&mut feedback_target.arrow()) as *const ObjectRef
            )
        {
            let feedback_cell =
                ObjectRef::as_feedback_cell(&mut feedback_target.value() as *mut HeapObjectRef as *const ObjectRef);
            // TODO(neis): This check seems unnecessary.
            if FeedbackCellRef::feedback_vector(&raw const feedback_cell, Self::broker(this)).has_value() {
                // Check that {target} is a closure with given {feedback_cell},
                // which uniquely identifies a given function inside a native context.
                let target_closure = Effect::assign(
                    &raw mut effect,
                    TFGraph::new_node_effect_node_control(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::check_closure(
                            Self::simplified(this),
                            &FeedbackCellRef::object(&raw const feedback_cell),
                        ),
                        target,
                        effect,
                        control,
                    ),
                );
                // Specialize the js_call node to the {target_closure}.
                NodeProperties::replace_value_input(node, target_closure, JSCallNodeBaseVtable::<997>::target_index());
                NodeProperties::replace_effect_input(node, effect.base.to_node_ptr(), 0);
                // Try to further reduce the js_call {node}.
                return Reducer::changed(node).followed_by(Self::reduce_js_call(this, node));
            }
        }
        Reducer::no_change()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceJSCallClosure {
    pub p: *const CallParameters,
    pub this_: *mut JSCallReducer,
    pub node: *mut *mut Node,
}

impl ReduceJSCallClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> Reduction {
        if (*CallParameters::feedback((*this).p)).is_valid() {
            let feedback = JSHeapBroker::get_feedback_for_call(
                JSCallReducer::broker((*this).this_),
                CallParameters::feedback((*this).p),
            );
            if (*feedback).is_insufficient() {
                return JSCallReducer::reduce_for_insufficient_feedback(
                    (*this).this_,
                    *(*this).node,
                    DeoptimizeReason::InsufficientTypeFeedbackForCall,
                );
            }
        }
        Reducer::no_change()
    }
}

impl JSCallReducer {
    pub unsafe fn reduce_js_call_with_shared(
        this: *mut Self,
        node: *mut Node,
        shared: SharedFunctionInfoRef,
    ) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let target = JSCallNodeBaseVtable::<997>::target(&raw const n).to_node_ptr();
        // Do not reduce calls to functions with break points.
        // If this state changes during background compilation, the compilation
        // job will be aborted from the main thread (see
        // Debug::prepare_function_for_debug_execution()).
        if SharedFunctionInfoRef::has_break_info(&raw const shared, Self::broker(this)) {
            return Reducer::no_change();
        }
        // Class constructors are callable, but [[Call]] will raise an exception.
        // See ES6 section 9.2.1 [[Call]] ( thisArgument, argumentsList ).
        if is_class_constructor(SharedFunctionInfoRef::kind(&raw const shared)) {
            NodeProperties::replace_value_inputs(node, target);
            NodeProperties::change_op(
                node,
                JSOperatorBuilder::call_runtime_with_arity(
                    Self::javascript(this),
                    FunctionId::ThrowConstructorNonCallableError,
                    1,
                    <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                ),
            );
            return Reducer::changed(node);
        }
        // Check for known builtin functions.

        let builtin: Builtin = if SharedFunctionInfoRef::has_builtin_id(&raw const shared) {
            SharedFunctionInfoRef::builtin_id(&raw const shared)
        } else {
            builtin::NoBuiltinId
        };
        match builtin {
            builtin::ArrayConstructor => return Self::reduce_array_constructor(this, node),
            builtin::BooleanConstructor => return Self::reduce_boolean_constructor(this, node),
            builtin::FunctionPrototypeApply => return Self::reduce_function_prototype_apply(this, node),
            builtin::FastFunctionPrototypeBind => return Self::reduce_function_prototype_bind(this, node),
            builtin::FunctionPrototypeCall => return Self::reduce_function_prototype_call(this, node),
            builtin::FunctionPrototypeHasInstance => return Self::reduce_function_prototype_has_instance(this, node),
            builtin::ObjectConstructor => return Self::reduce_object_constructor(this, node),
            builtin::ObjectCreate => return Self::reduce_object_create(this, node),
            builtin::ObjectGetPrototypeOf => return Self::reduce_object_get_prototype_of(this, node),
            builtin::ObjectIs => return Self::reduce_object_is(this, node),
            builtin::ObjectPrototypeGetProto => return Self::reduce_object_prototype_get_proto(this, node),
            builtin::ObjectPrototypeHasOwnProperty => {
                return Self::reduce_object_prototype_has_own_property(this, node);
            }
            builtin::ObjectPrototypeIsPrototypeOf => return Self::reduce_object_prototype_is_prototype_of(this, node),
            builtin::ReflectApply => return Self::reduce_reflect_apply(this, node),
            builtin::ReflectConstruct => return Self::reduce_reflect_construct(this, node),
            builtin::ReflectGet => return Self::reduce_reflect_get(this, node),
            builtin::ReflectGetPrototypeOf => return Self::reduce_reflect_get_prototype_of(this, node),
            builtin::ReflectHas => return Self::reduce_reflect_has(this, node),
            builtin::ArrayForEach => return Self::reduce_array_for_each(this, node, shared),
            builtin::ArrayPrototypeSort => return Self::reduce_array_sort(this, node, shared),
            builtin::ArrayMap => return Self::reduce_array_map(this, node, shared),
            builtin::ArrayFilter => return Self::reduce_array_filter(this, node, shared),
            builtin::ArrayReduce => return Self::reduce_array_reduce(this, node, shared),
            builtin::ArrayReduceRight => return Self::reduce_array_reduce_right(this, node, shared),
            builtin::ArrayPrototypeFind => return Self::reduce_array_find(this, node, shared),
            builtin::ArrayPrototypeFindIndex => return Self::reduce_array_find_index(this, node, shared),
            builtin::ArrayEvery => return Self::reduce_array_every(this, node, shared),
            builtin::ArrayIndexOf => return Self::reduce_array_index_of(this, node),
            builtin::ArrayIncludes => return Self::reduce_array_includes(this, node),
            builtin::ArraySome => return Self::reduce_array_some(this, node, shared),
            builtin::ArrayPrototypeAt => return Self::reduce_array_prototype_at(this, node),
            builtin::ArrayPrototypePush => return Self::reduce_array_prototype_push(this, node),
            builtin::ArrayPrototypePop => return Self::reduce_array_prototype_pop(this, node),
            // TODO(v8:14409): The current implementation of the inlined
            // ArrayPrototypeShift version doesn't seem to be beneficial and even
            // counter-productive at least for Object ElementsKinds. Disable it until
            // improvements/better heuristics have been implemented.
            // case Builtin::kArrayPrototypeShift:
            //   return reduce_array_prototype_shift(node);
            builtin::ArrayPrototypeSlice => return Self::reduce_array_prototype_slice(this, node),
            builtin::ArrayPrototypeEntries => {
                return Self::reduce_array_iterator(this, node, ArrayIteratorKind::ArrayLike, IterationKind::Entries);
            }
            builtin::ArrayPrototypeKeys => {
                return Self::reduce_array_iterator(this, node, ArrayIteratorKind::ArrayLike, IterationKind::Keys);
            }
            builtin::ArrayPrototypeValues => {
                return Self::reduce_array_iterator(this, node, ArrayIteratorKind::ArrayLike, IterationKind::Values);
            }
            builtin::ArrayIteratorPrototypeNext => return Self::reduce_array_iterator_prototype_next(this, node),
            builtin::GeneratorPrototypeNext => return Self::reduce_generator_prototype_next(this, node),
            builtin::ArrayIsArray => return Self::reduce_array_is_array(this, node),
            builtin::ArrayBufferIsView => return Self::reduce_array_buffer_is_view(this, node),
            builtin::DataViewPrototypeGetByteLength => {
                // TODO(v8:11111): Optimize for JS_RAB_GSAB_DATA_VIEW_TYPE too.
                return Self::reduce_array_buffer_view_byte_length_accessor(
                    this,
                    node,
                    instance_types::JS_DATA_VIEW_TYPE,
                    builtin,
                );
            }
            builtin::DataViewPrototypeGetByteOffset => {
                // TODO(v8:11111): Optimize for JS_RAB_GSAB_DATA_VIEW_TYPE too.
                return Self::reduce_array_buffer_view_byte_offset_accessor(
                    this,
                    node,
                    instance_types::JS_DATA_VIEW_TYPE,
                    builtin,
                );
            }
            builtin::DataViewPrototypeGetUint8 => {
                return Self::reduce_data_view_access(this, node, DataViewAccess::Get, EXTERNAL_UINT8_ARRAY);
            }
            builtin::DataViewPrototypeGetInt8 => {
                return Self::reduce_data_view_access(this, node, DataViewAccess::Get, EXTERNAL_INT8_ARRAY);
            }
            builtin::DataViewPrototypeGetUint16 => {
                return Self::reduce_data_view_access(this, node, DataViewAccess::Get, EXTERNAL_UINT16_ARRAY);
            }
            builtin::DataViewPrototypeGetInt16 => {
                return Self::reduce_data_view_access(this, node, DataViewAccess::Get, EXTERNAL_INT16_ARRAY);
            }
            builtin::DataViewPrototypeGetUint32 => {
                return Self::reduce_data_view_access(this, node, DataViewAccess::Get, EXTERNAL_UINT32_ARRAY);
            }
            builtin::DataViewPrototypeGetInt32 => {
                return Self::reduce_data_view_access(this, node, DataViewAccess::Get, EXTERNAL_INT32_ARRAY);
            }
            builtin::DataViewPrototypeGetFloat16 => {
                return Self::reduce_data_view_access(this, node, DataViewAccess::Get, EXTERNAL_FLOAT16_ARRAY);
            }
            builtin::DataViewPrototypeGetFloat32 => {
                return Self::reduce_data_view_access(this, node, DataViewAccess::Get, EXTERNAL_FLOAT32_ARRAY);
            }
            builtin::DataViewPrototypeGetFloat64 => {
                return Self::reduce_data_view_access(this, node, DataViewAccess::Get, EXTERNAL_FLOAT64_ARRAY);
            }
            builtin::DataViewPrototypeGetBigInt64 => {
                return Self::reduce_data_view_access(this, node, DataViewAccess::Get, EXTERNAL_BIGINT64_ARRAY);
            }
            builtin::DataViewPrototypeGetBigUint64 => {
                return Self::reduce_data_view_access(this, node, DataViewAccess::Get, EXTERNAL_BIG_UINT64_ARRAY);
            }
            builtin::DataViewPrototypeSetUint8 => {
                return Self::reduce_data_view_access(this, node, DataViewAccess::Set, EXTERNAL_UINT8_ARRAY);
            }
            builtin::DataViewPrototypeSetInt8 => {
                return Self::reduce_data_view_access(this, node, DataViewAccess::Set, EXTERNAL_INT8_ARRAY);
            }
            builtin::DataViewPrototypeSetUint16 => {
                return Self::reduce_data_view_access(this, node, DataViewAccess::Set, EXTERNAL_UINT16_ARRAY);
            }
            builtin::DataViewPrototypeSetInt16 => {
                return Self::reduce_data_view_access(this, node, DataViewAccess::Set, EXTERNAL_INT16_ARRAY);
            }
            builtin::DataViewPrototypeSetUint32 => {
                return Self::reduce_data_view_access(this, node, DataViewAccess::Set, EXTERNAL_UINT32_ARRAY);
            }
            builtin::DataViewPrototypeSetInt32 => {
                return Self::reduce_data_view_access(this, node, DataViewAccess::Set, EXTERNAL_INT32_ARRAY);
            }
            builtin::DataViewPrototypeSetFloat16 => {
                return Self::reduce_data_view_access(this, node, DataViewAccess::Set, EXTERNAL_FLOAT16_ARRAY);
            }
            builtin::DataViewPrototypeSetFloat32 => {
                return Self::reduce_data_view_access(this, node, DataViewAccess::Set, EXTERNAL_FLOAT32_ARRAY);
            }
            builtin::DataViewPrototypeSetFloat64 => {
                return Self::reduce_data_view_access(this, node, DataViewAccess::Set, EXTERNAL_FLOAT64_ARRAY);
            }
            builtin::DataViewPrototypeSetBigInt64 => {
                return Self::reduce_data_view_access(this, node, DataViewAccess::Set, EXTERNAL_BIGINT64_ARRAY);
            }
            builtin::DataViewPrototypeSetBigUint64 => {
                return Self::reduce_data_view_access(this, node, DataViewAccess::Set, EXTERNAL_BIG_UINT64_ARRAY);
            }
            builtin::DatePrototypeGetFullYear => {
                return Self::reduce_date_prototype_get_field(this, node, JSDateFieldIndex::Year);
            }
            builtin::DatePrototypeGetMonth => {
                return Self::reduce_date_prototype_get_field(this, node, JSDateFieldIndex::Month);
            }
            builtin::DatePrototypeGetDate => {
                return Self::reduce_date_prototype_get_field(this, node, JSDateFieldIndex::Day);
            }
            builtin::DatePrototypeGetDay => {
                return Self::reduce_date_prototype_get_field(this, node, JSDateFieldIndex::Weekday);
            }
            builtin::DatePrototypeGetHours => {
                return Self::reduce_date_prototype_get_field(this, node, JSDateFieldIndex::Hour);
            }
            builtin::DatePrototypeGetMinutes => {
                return Self::reduce_date_prototype_get_field(this, node, JSDateFieldIndex::Minute);
            }
            builtin::DatePrototypeGetSeconds => {
                return Self::reduce_date_prototype_get_field(this, node, JSDateFieldIndex::Second);
            }
            builtin::TypedArrayPrototypeByteLength => {
                return Self::reduce_array_buffer_view_byte_length_accessor(
                    this,
                    node,
                    instance_types::JS_TYPED_ARRAY_TYPE,
                    builtin,
                );
            }
            builtin::TypedArrayPrototypeByteOffset => {
                return Self::reduce_array_buffer_view_byte_offset_accessor(
                    this,
                    node,
                    instance_types::JS_TYPED_ARRAY_TYPE,
                    builtin,
                );
            }
            builtin::TypedArrayPrototypeLength => return Self::reduce_typed_array_prototype_length(this, node),
            builtin::TypedArrayPrototypeToStringTag => {
                return Self::reduce_typed_array_prototype_to_string_tag(this, node);
            }
            builtin::MathAbs => {
                return Self::reduce_math_unary(
                    this,
                    node,
                    SimplifiedOperatorBuilder::number_abs(Self::simplified(this)),
                );
            }
            builtin::MathAcos => {
                return Self::reduce_math_unary(
                    this,
                    node,
                    SimplifiedOperatorBuilder::number_acos(Self::simplified(this)),
                );
            }
            builtin::MathAcosh => {
                return Self::reduce_math_unary(
                    this,
                    node,
                    SimplifiedOperatorBuilder::number_acosh(Self::simplified(this)),
                );
            }
            builtin::MathAsin => {
                return Self::reduce_math_unary(
                    this,
                    node,
                    SimplifiedOperatorBuilder::number_asin(Self::simplified(this)),
                );
            }
            builtin::MathAsinh => {
                return Self::reduce_math_unary(
                    this,
                    node,
                    SimplifiedOperatorBuilder::number_asinh(Self::simplified(this)),
                );
            }
            builtin::MathAtan => {
                return Self::reduce_math_unary(
                    this,
                    node,
                    SimplifiedOperatorBuilder::number_atan(Self::simplified(this)),
                );
            }
            builtin::MathAtanh => {
                return Self::reduce_math_unary(
                    this,
                    node,
                    SimplifiedOperatorBuilder::number_atanh(Self::simplified(this)),
                );
            }
            builtin::MathCbrt => {
                return Self::reduce_math_unary(
                    this,
                    node,
                    SimplifiedOperatorBuilder::number_cbrt(Self::simplified(this)),
                );
            }
            builtin::MathCeil => {
                return Self::reduce_math_unary(
                    this,
                    node,
                    SimplifiedOperatorBuilder::number_ceil(Self::simplified(this)),
                );
            }
            builtin::MathCos => {
                return Self::reduce_math_unary(
                    this,
                    node,
                    SimplifiedOperatorBuilder::number_cos(Self::simplified(this)),
                );
            }
            builtin::MathCosh => {
                return Self::reduce_math_unary(
                    this,
                    node,
                    SimplifiedOperatorBuilder::number_cosh(Self::simplified(this)),
                );
            }
            builtin::MathExp => {
                return Self::reduce_math_unary(
                    this,
                    node,
                    SimplifiedOperatorBuilder::number_exp(Self::simplified(this)),
                );
            }
            builtin::MathExpm1 => {
                return Self::reduce_math_unary(
                    this,
                    node,
                    SimplifiedOperatorBuilder::number_expm1(Self::simplified(this)),
                );
            }
            builtin::MathFloor => {
                return Self::reduce_math_unary(
                    this,
                    node,
                    SimplifiedOperatorBuilder::number_floor(Self::simplified(this)),
                );
            }
            builtin::MathFround => {
                return Self::reduce_math_unary(
                    this,
                    node,
                    SimplifiedOperatorBuilder::number_fround(Self::simplified(this)),
                );
            }
            builtin::MathLog => {
                return Self::reduce_math_unary(
                    this,
                    node,
                    SimplifiedOperatorBuilder::number_log(Self::simplified(this)),
                );
            }
            builtin::MathLog1p => {
                return Self::reduce_math_unary(
                    this,
                    node,
                    SimplifiedOperatorBuilder::number_log1p(Self::simplified(this)),
                );
            }
            builtin::MathLog10 => {
                return Self::reduce_math_unary(
                    this,
                    node,
                    SimplifiedOperatorBuilder::number_log10(Self::simplified(this)),
                );
            }
            builtin::MathLog2 => {
                return Self::reduce_math_unary(
                    this,
                    node,
                    SimplifiedOperatorBuilder::number_log2(Self::simplified(this)),
                );
            }
            builtin::MathRound => {
                return Self::reduce_math_unary(
                    this,
                    node,
                    SimplifiedOperatorBuilder::number_round(Self::simplified(this)),
                );
            }
            builtin::MathSign => {
                return Self::reduce_math_unary(
                    this,
                    node,
                    SimplifiedOperatorBuilder::number_sign(Self::simplified(this)),
                );
            }
            builtin::MathSin => {
                return Self::reduce_math_unary(
                    this,
                    node,
                    SimplifiedOperatorBuilder::number_sin(Self::simplified(this)),
                );
            }
            builtin::MathSinh => {
                return Self::reduce_math_unary(
                    this,
                    node,
                    SimplifiedOperatorBuilder::number_sinh(Self::simplified(this)),
                );
            }
            builtin::MathSqrt => {
                return Self::reduce_math_unary(
                    this,
                    node,
                    SimplifiedOperatorBuilder::number_sqrt(Self::simplified(this)),
                );
            }
            builtin::MathTan => {
                return Self::reduce_math_unary(
                    this,
                    node,
                    SimplifiedOperatorBuilder::number_tan(Self::simplified(this)),
                );
            }
            builtin::MathTanh => {
                return Self::reduce_math_unary(
                    this,
                    node,
                    SimplifiedOperatorBuilder::number_tanh(Self::simplified(this)),
                );
            }
            builtin::MathTrunc => {
                return Self::reduce_math_unary(
                    this,
                    node,
                    SimplifiedOperatorBuilder::number_trunc(Self::simplified(this)),
                );
            }
            builtin::MathAtan2 => {
                return Self::reduce_math_binary(
                    this,
                    node,
                    SimplifiedOperatorBuilder::number_atan2(Self::simplified(this)),
                );
            }
            builtin::MathPow => {
                return Self::reduce_math_binary(
                    this,
                    node,
                    SimplifiedOperatorBuilder::number_pow(Self::simplified(this)),
                );
            }
            builtin::MathClz32 => return Self::reduce_math_clz32(this, node),
            builtin::MathImul => return Self::reduce_math_imul(this, node),
            builtin::MathMax => {
                return Self::reduce_math_min_max(
                    this,
                    node,
                    SimplifiedOperatorBuilder::number_max(Self::simplified(this)),
                    JSGraph::constant_no_hole(Self::jsgraph(this), -f64::INFINITY),
                );
            }
            builtin::MathMin => {
                return Self::reduce_math_min_max(
                    this,
                    node,
                    SimplifiedOperatorBuilder::number_min(Self::simplified(this)),
                    JSGraph::constant_no_hole(Self::jsgraph(this), f64::INFINITY),
                );
            }
            builtin::NumberIsFinite => return Self::reduce_number_is_finite(this, node),
            builtin::NumberIsInteger => return Self::reduce_number_is_integer(this, node),
            builtin::NumberIsSafeInteger => return Self::reduce_number_is_safe_integer(this, node),
            builtin::NumberIsNaN => return Self::reduce_number_is_nan(this, node),
            builtin::NumberParseInt => return Self::reduce_number_parse_int(this, node),
            builtin::GlobalIsFinite => return Self::reduce_global_is_finite(this, node),
            builtin::GlobalIsNaN => return Self::reduce_global_is_nan(this, node),
            builtin::MapPrototypeGet => return Self::reduce_map_prototype_get(this, node),
            builtin::MapPrototypeHas => return Self::reduce_map_prototype_has(this, node),
            builtin::WeakMapPrototypeGet => return Self::reduce_weak_map_prototype_get(this, node),
            builtin::SetPrototypeHas => return Self::reduce_set_prototype_has(this, node),
            builtin::RegExpPrototypeTest => return Self::reduce_regexp_prototype_test(this, node),
            builtin::ReturnReceiver => return Self::reduce_return_receiver(this, node),
            builtin::StringPrototypeIndexOf => {
                return Self::reduce_string_prototype_index_of_includes(
                    this,
                    node,
                    StringIndexOfIncludesVariant::IndexOf,
                );
            }
            builtin::StringPrototypeIncludes => {
                return Self::reduce_string_prototype_index_of_includes(
                    this,
                    node,
                    StringIndexOfIncludesVariant::Includes,
                );
            }
            builtin::StringPrototypeCharAt => return Self::reduce_string_prototype_char_at(this, node),
            builtin::StringPrototypeCharCodeAt => return Self::reduce_string_prototype_string_char_code_at(this, node),
            builtin::StringPrototypeCodePointAt => {
                return Self::reduce_string_prototype_string_code_point_at(this, node);
            }
            builtin::StringPrototypeSubstring => return Self::reduce_string_prototype_substring(this, node),
            builtin::StringPrototypeSlice => return Self::reduce_string_prototype_slice(this, node),
            builtin::StringPrototypeSubstr => return Self::reduce_string_prototype_substr(this, node),
            builtin::StringPrototypeStartsWith => return Self::reduce_string_prototype_starts_with(this, node),
            builtin::StringPrototypeEndsWith => return Self::reduce_string_prototype_ends_with(this, node),
            builtin::StringPrototypeLocaleCompareIntl => {
                return Self::reduce_string_prototype_locale_compare_intl(this, node);
            }
            builtin::StringPrototypeToLowerCaseIntl => {
                return Self::reduce_string_prototype_to_lower_case_intl(this, node);
            }
            builtin::StringPrototypeToUpperCaseIntl => {
                return Self::reduce_string_prototype_to_upper_case_intl(this, node);
            }
            builtin::StringFromCharCode => return Self::reduce_string_from_char_code(this, node),
            builtin::StringFromCodePoint => return Self::reduce_string_from_code_point(this, node),
            builtin::StringPrototypeIterator => return Self::reduce_string_prototype_iterator(this, node),
            builtin::StringIteratorPrototypeNext => return Self::reduce_string_iterator_prototype_next(this, node),
            builtin::StringPrototypeConcat => return Self::reduce_string_prototype_concat(this, node),
            builtin::TypedArrayPrototypeEntries => {
                return Self::reduce_array_iterator(this, node, ArrayIteratorKind::TypedArray, IterationKind::Entries);
            }
            builtin::TypedArrayPrototypeKeys => {
                return Self::reduce_array_iterator(this, node, ArrayIteratorKind::TypedArray, IterationKind::Keys);
            }
            builtin::TypedArrayPrototypeValues => {
                return Self::reduce_array_iterator(this, node, ArrayIteratorKind::TypedArray, IterationKind::Values);
            }
            builtin::PromisePrototypeCatch => return Self::reduce_promise_prototype_catch(this, node),
            builtin::PromisePrototypeFinally => return Self::reduce_promise_prototype_finally(this, node),
            builtin::PromisePrototypeThen => return Self::reduce_promise_prototype_then(this, node),
            builtin::PromiseResolveTrampoline => return Self::reduce_promise_resolve_trampoline(this, node),
            builtin::MapPrototypeEntries => {
                return Self::reduce_collection_iteration(this, node, CollectionKind::Map, IterationKind::Entries);
            }
            builtin::MapPrototypeKeys => {
                return Self::reduce_collection_iteration(this, node, CollectionKind::Map, IterationKind::Keys);
            }
            builtin::MapPrototypeGetSize => {
                return Self::reduce_collection_prototype_size(this, node, CollectionKind::Map);
            }
            builtin::MapPrototypeValues => {
                return Self::reduce_collection_iteration(this, node, CollectionKind::Map, IterationKind::Values);
            }
            builtin::MapIteratorPrototypeNext => {
                return Self::reduce_collection_iterator_prototype_next(
                    this,
                    node,
                    OrderedHashTable::<OrderedHashMap, 2>::ENTRY_SIZE,
                    Handle::<HeapObject>::from_handle::<OrderedHashMap>(
                        FactoryBase::<Factory>::empty_ordered_hash_map::<Isolate>(
                            Self::factory(this) as *mut FactoryBase<Factory>
                        ),
                    ),
                    instance_types::FIRST_JS_MAP_ITERATOR_TYPE,
                    instance_types::LAST_JS_MAP_ITERATOR_TYPE,
                );
            }
            builtin::SetPrototypeEntries => {
                return Self::reduce_collection_iteration(this, node, CollectionKind::Set, IterationKind::Entries);
            }
            builtin::SetPrototypeGetSize => {
                return Self::reduce_collection_prototype_size(this, node, CollectionKind::Set);
            }
            builtin::SetPrototypeValues => {
                return Self::reduce_collection_iteration(this, node, CollectionKind::Set, IterationKind::Values);
            }
            builtin::SetIteratorPrototypeNext => {
                return Self::reduce_collection_iterator_prototype_next(
                    this,
                    node,
                    OrderedHashTable::<OrderedHashSet, 1>::ENTRY_SIZE,
                    Handle::<HeapObject>::from_handle::<OrderedHashSet>(
                        FactoryBase::<Factory>::empty_ordered_hash_set::<Isolate>(
                            Self::factory(this) as *mut FactoryBase<Factory>
                        ),
                    ),
                    instance_types::FIRST_JS_SET_ITERATOR_TYPE,
                    instance_types::LAST_JS_SET_ITERATOR_TYPE,
                );
            }
            builtin::DatePrototypeGetTime => return Self::reduce_date_prototype_get_time(this, node),
            builtin::DateNow => return Self::reduce_date_now(this, node),
            builtin::NumberConstructor => return Self::reduce_number_constructor(this, node),
            builtin::BigIntConstructor => return Self::reduce_bigint_constructor(this, node),
            builtin::BigIntAsIntN | builtin::BigIntAsUintN => return Self::reduce_bigint_as_n(this, node, builtin),
            builtin::GetContinuationPreservedEmbedderData => {
                return Self::reduce_get_continuation_preserved_embedder_data(this, node);
            }
            builtin::SetContinuationPreservedEmbedderData => {
                return Self::reduce_set_continuation_preserved_embedder_data(this, node);
            }
            _ => {}
        }
        if SharedFunctionInfoRef::function_template_info(&raw const shared, Self::broker(this)).has_value() {
            return Self::reduce_call_api_function(this, node, shared);
        }
        if bitand_4::<JSCallReducerFlag, u32>(Self::flags(this), JSCallReducerFlag::InlineJSToWasmCalls).to_u32() != 0 {
            // Read the trusted object only once and pass it into
            // `reduce_call_wasm_function` to ensure a consistent view on it.
            let trusted_data = SharedFunctionInfo::get_trusted_data_2(
                SharedFunctionInfoRef::object(&raw const shared).arrow().arrow(),
                IsolateForSandbox::new::<Isolate>(Self::isolate(this)),
            );
            let mut function_data = <Tagged<WasmExportedFunctionData>>::new();
            if try_cast_tagged_union::<
                Union<Smi, TrustedObject>,
                TaggedObject,
                Tagged<WasmExportedFunctionData>,
                WasmExportedFunctionData,
                CastTraitsWasmExportedFunctionData,
                (),
            >(trusted_data, &raw mut function_data)
            {
                return Self::reduce_call_wasm_function(this, node, shared, function_data);
            }
        }
        Reducer::no_change()
    }
}

impl JSCallReducerAssembler {
    pub unsafe fn reduce_js_call_with_array_like_or_spread_of_empty(
        this: *mut Self,
        mut generated_calls_with_array_like_or_spread: *mut UnorderedSetNodeNodePtrAllocator,
    ) -> TNode<Object> {
        let mut n = JSCallNodeBaseVtable999::new(Self::node_ptr(this));
        let p = JSCallNodeBaseVtable999::parameters(&raw const n);
        let arguments_list = JSCallOrConstructNode::last_argument(&raw const n.base);
        // Check that arguments_list's prototype is still an array prototype.
        let map = JSGraphAssembler::load_map(
            this as *mut JSGraphAssembler,
            TNode::<HeapObject>::unchecked_cast(arguments_list.to_node_ptr()),
        );
        let proto = TNode::<HeapObject>::unchecked_cast(JSGraphAssembler::load_field_node(
            this as *mut JSGraphAssembler,
            &AccessBuilder::for_map_prototype(),
            map.to_node_ptr(),
        ));
        let initial_array_prototype = JSGraphAssembler::heap_constant(
            this as *mut JSGraphAssembler,
            Handle::<HeapObject>::from_handle::<JSObject>(JSObjectRef::object(
                &NativeContextRef::initial_array_prototype(
                    &JSHeapBroker::target_native_context(JSGraphAssembler::broker(this as *const JSGraphAssembler)),
                    JSGraphAssembler::broker(this as *const JSGraphAssembler),
                ),
            )),
        );
        let check = JSGraphAssembler::reference_equal(
            this as *mut JSGraphAssembler,
            TNode::<Object>::from_t_node_heap_object(proto),
            TNode::<Object>::from_t_node_heap_object(initial_array_prototype),
        );
        JSGraphAssembler::check_if(
            this as *mut JSGraphAssembler,
            check.to_node_ptr(),
            DeoptimizeReason::WrongMap,
            CallParameters::feedback(p),
        );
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

        let length = TNodeNumber::unchecked_cast(JSGraphAssembler::load_field_node(
            this as *mut JSGraphAssembler,
            &AccessBuilder::for_js_array_length_with_elements_kind(ElementsKind::NO_ELEMENTS),
            arguments_list.to_node_ptr(),
        ));
        {
            rt::temp!(t, JSGraphAssemblerIfBuilder1<Object, Boolean>);
            rt::temp!(t_2, function_2<TNode<Object>>);
            rt::temp!(t_3, function_2<TNode<Object>>);
            JSGraphAssembler::select_if::<Object>(
                t.p(),
                this as *mut JSGraphAssembler,
                JSGraphAssembler::number_equal(
                    this as *mut JSGraphAssembler,
                    length,
                    JSGraphAssembler::zero_constant(this as *mut JSGraphAssembler),
                ),
            );
            JSGraphAssemblerIfBuilder1::<Object, Boolean>::value_2::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                JSGraphAssemblerIfBuilder1::<Object, Boolean>::expect_false(JSGraphAssemblerIfBuilder1::<
                    Object,
                    Boolean,
                >::else_(
                    JSGraphAssemblerIfBuilder1::<Object, Boolean>::then(t.live(), {
                        function_2::<TNode<Object>>::construct::<
                            JSCallReducerAssemblerReduceJSCallWithArrayLikeOrSpreadOfEmptyClosure,
                        >(
                            t_2.p(),
                            JSCallReducerAssemblerReduceJSCallWithArrayLikeOrSpreadOfEmptyClosure {
                                this_: this,
                                n: &raw mut n,
                                p,
                            },
                        );
                        t_2.live()
                    }),
                    {
                        function_2::<TNode<Object>>::construct::<
                            JSCallReducerAssemblerReduceJSCallWithArrayLikeOrSpreadOfEmptyClosure_2,
                        >(
                            t_3.p(),
                            JSCallReducerAssemblerReduceJSCallWithArrayLikeOrSpreadOfEmptyClosure_2 {
                                this_: this,
                                generated_calls_with_array_like_or_spread:
                                    &raw mut generated_calls_with_array_like_or_spread,
                            },
                        );
                        t_3.live()
                    },
                )),
            )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssemblerReduceJSCallWithArrayLikeOrSpreadOfEmptyClosure {
    pub this_: *mut JSCallReducerAssembler,
    pub n: *mut JSCallNodeBaseVtable999,
    pub p: *const CallParameters,
}

impl JSCallReducerAssemblerReduceJSCallWithArrayLikeOrSpreadOfEmptyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> {
        let call = JSCallReducerAssembler::copy_node((*this).this_);
        Node::remove_input(
            call.to_node_ptr(),
            JSCallOrConstructNode::last_argument_index((*this).n as *const JSCallOrConstructNode),
        );
        NodeProperties::change_op(
            call.to_node_ptr(),
            JSOperatorBuilder::call(
                JSGraphAssembler::javascript((*this).this_ as *const JSGraphAssembler),
                CallParameters::arity((*this).p).wrapping_sub(1),
                CallParameters::frequency((*this).p),
                CallParameters::feedback((*this).p),
                CallParameters::convert_mode((*this).p),
                CallParameters::speculation_mode((*this).p),
                CallParameters::feedback_relation((*this).p),
            ),
        );
        call
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerAssemblerReduceJSCallWithArrayLikeOrSpreadOfEmptyClosure_2 {
    pub this_: *mut JSCallReducerAssembler,
    pub generated_calls_with_array_like_or_spread: *mut *mut UnorderedSetNodeNodePtrAllocator,
}

impl JSCallReducerAssemblerReduceJSCallWithArrayLikeOrSpreadOfEmptyClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> {
        let call = JSCallReducerAssembler::copy_node((*this).this_);
        UnorderedSetNodeNodePtrAllocator::insert(
            *(*this).generated_calls_with_array_like_or_spread,
            &mut call.to_node_ptr(),
        );
        call
    }
}

impl selftest_selection::Call<TNode<Object>, 0>
    for JSCallReducerAssemblerReduceJSCallWithArrayLikeOrSpreadOfEmptyClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Object> {
        JSCallReducerAssemblerReduceJSCallWithArrayLikeOrSpreadOfEmptyClosure::call(this)
    }
}

impl selftest_selection::Call<TNode<Object>, 0>
    for JSCallReducerAssemblerReduceJSCallWithArrayLikeOrSpreadOfEmptyClosure_2
{
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Object> {
        JSCallReducerAssemblerReduceJSCallWithArrayLikeOrSpreadOfEmptyClosure_2::call(this)
    }
}

/// Check if the target is a class constructor.
/// We need to check all cases where the target will be typed as Function
/// to prevent later optimizations from using the call_function trampoline,
/// skipping the instance type check.
pub unsafe fn target_is_class_constructor(node: *mut Node, broker: *mut JSHeapBroker) -> bool {
    let target = NodeProperties::get_value_input(node, 0);
    let mut shared = OptionalRef::<SharedFunctionInfoRef>::new();
    let m = HeapObjectMatcherImpl::new(target);
    if ValueMatcherHeapObject::has_resolved_value(&raw const m.base) {
        let target_ref = HeapObjectMatcherImpl::ref_(&raw const m, broker).base;
        if ObjectRef::is_js_function(&raw const target_ref) {
            let function = ObjectRef::as_js_function(&raw const target_ref);
            shared = OptionalRef::<SharedFunctionInfoRef>::from_ref_shared_function_info_ref(JSFunctionRef::shared(
                &raw const function,
                broker,
            ));
        }
    } else if matches!(Node::opcode(target), IrOpcodeValue::JSCreateClosure) {
        shared = OptionalRef::<SharedFunctionInfoRef>::from_ref_shared_function_info_ref(
            JSCreateClosureNode::new(target).shared_info(),
        );
    } else if matches!(Node::opcode(target), IrOpcodeValue::CheckClosure) {
        let cell = make_ref_handle::<FeedbackCell, FeedbackCellRef>(broker, feedback_cell_of(Node::op(target)));
        shared = FeedbackCellRef::shared_function_info(&raw const cell, broker);
    }
    if shared.has_value()
        && is_class_constructor(SharedFunctionInfoRef::kind(ArrowOperatorHelper::<SharedFunctionInfoRef>::arrow(
            &mut shared.arrow(),
        )))
    {
        return true;
    }
    false
}

impl JSCallReducer {
    pub unsafe fn reduce_js_call_with_array_like(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<999>::new(node);
        let p = JSCallNodeBaseVtable::<999>::parameters(&raw const n);
        // Class constructors are callable, but [[Call]] will raise an exception.
        // See ES6 section 9.2.1 [[Call]] ( thisArgument, argumentsList ).
        if target_is_class_constructor(node, Self::broker(this)) {
            return Reducer::no_change();
        }
        let mut maybe_result = Self::try_reduce_js_call_math_min_max_with_array_like(this, node);
        if maybe_result.base.base.base.base.base.has_value() {
            return *optional::<Reduction>::value_mut(&raw mut maybe_result);
        }
        Self::reduce_call_or_construct_with_array_like_or_spread(
            this,
            node,
            JSCallNodeBaseVtable::<999>::argument_count(&raw const n),
            JSCallOrConstructNode::last_argument_index(&raw const n.base),
            CallParameters::frequency(p),
            CallParameters::feedback(p),
            CallParameters::speculation_mode(p),
            CallParameters::feedback_relation(p),
            JSCallNodeBaseVtable::<999>::target(&raw const n).to_node_ptr(),
            n.base.base.effect(),
            n.base.base.control(),
        )
    }

    pub unsafe fn reduce_js_call_with_spread(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<1000>::new(node);
        let p = JSCallNodeBaseVtable::<1000>::parameters(&raw const n);
        // Class constructors are callable, but [[Call]] will raise an exception.
        // See ES6 section 9.2.1 [[Call]] ( thisArgument, argumentsList ).
        if target_is_class_constructor(node, Self::broker(this)) {
            return Reducer::no_change();
        }
        Self::reduce_call_or_construct_with_array_like_or_spread(
            this,
            node,
            JSCallNodeBaseVtable::<1000>::argument_count(&raw const n),
            JSCallOrConstructNode::last_argument_index(&raw const n.base),
            CallParameters::frequency(p),
            CallParameters::feedback(p),
            CallParameters::speculation_mode(p),
            CallParameters::feedback_relation(p),
            JSCallNodeBaseVtable::<1000>::target(&raw const n).to_node_ptr(),
            n.base.base.effect(),
            n.base.base.control(),
        )
    }

    pub unsafe fn reduce_js_construct(this: *mut Self, node: *mut Node) -> Reduction {
        if JSHeapBroker::stack_has_overflowed(Self::broker(this)) {
            return Reducer::no_change();
        }
        let n = JSConstructNodeBaseVtable::<1004>::new(node);
        let p = JSConstructNodeBaseVtable::<1004>::parameters(&raw const n);
        let mut arity = ConstructParameters::arity_without_implicit_args(p);
        let target = JSConstructNodeBaseVtable::<1004>::target(&raw const n).to_node_ptr();
        let new_target = JSConstructNodeBaseVtable::<1004>::new_target(&raw const n).to_node_ptr();
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        if (*ConstructParameters::feedback(p)).is_valid() {
            let feedback = JSHeapBroker::get_feedback_for_call(Self::broker(this), ConstructParameters::feedback(p));
            if (*feedback).is_insufficient() {
                return Self::reduce_for_insufficient_feedback(
                    this,
                    node,
                    DeoptimizeReason::InsufficientTypeFeedbackForConstruct,
                );
            }
            let feedback_target = CallFeedback::target(ProcessedFeedback::as_call(feedback));
            if feedback_target.has_value()
                && ObjectRef::is_allocation_site(ArrowOperatorHelper::<HeapObjectRef>::arrow(
                    &mut feedback_target.arrow(),
                ) as *const ObjectRef)
            {
                // The feedback is an AllocationSite, which means we have called the
                // Array function and collected transition feedback for the resulting
                // arrays.  This has to be kept in sync with the implementation in
                // Ignition.

                let array_function = JSGraph::constant_no_hole_object_ref(
                    Self::jsgraph(this),
                    NativeContextRef::array_function(&Self::native_context(this), Self::broker(this))
                        .base
                        .base
                        .base
                        .base,
                    Self::broker(this),
                );
                // Check that the {target} is still the {array_function}.
                let check = TFGraph::new_node_node_operator_node(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
                    target,
                    array_function,
                );
                Effect::assign(
                    &raw mut effect,
                    TFGraph::new_node_effect_node_control(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::check_if(
                            Self::simplified(this),
                            DeoptimizeReason::WrongCallTarget,
                            &FeedbackSource::new(),
                        ),
                        check,
                        effect,
                        control,
                    ),
                );
                // Turn the {node} into a {JSCreateArray} call.
                NodeProperties::replace_effect_input(node, effect.base.to_node_ptr(), 0);
                // TODO(jgruber): What we really want to check here is the layout of
                // create_array, not JSConstructNode. Coincidentally, the new_target_index
                // also 1 there.
                Node::replace_input(node, JSConstructNodeBaseVtable::<1004>::new_target_index(), array_function);
                Node::remove_input(node, JSCallOrConstructNode::feedback_vector_index(&raw const n.base));
                NodeProperties::change_op(
                    node,
                    JSOperatorBuilder::create_array(
                        Self::javascript(this),
                        arity as usize,
                        OptionalRef::<AllocationSiteRef>::from_ref_allocation_site_ref(ObjectRef::as_allocation_site(
                            ArrowOperatorHelper::<HeapObjectRef>::arrow(&mut feedback_target.arrow())
                                as *const ObjectRef,
                        )),
                        &FeedbackSource::new(),
                    ),
                );
                return Reducer::changed(node);
            } else if feedback_target.has_value()
                && !ValueMatcherHeapObject::has_resolved_value(&HeapObjectMatcherImpl::new(new_target).base)
                && MapRef::is_constructor(&HeapObjectRef::map(
                    ArrowOperatorHelper::<HeapObjectRef>::arrow(&mut feedback_target.arrow()),
                    Self::broker(this),
                ))
            {
                let new_target_feedback = JSGraph::constant_no_hole_object_ref(
                    Self::jsgraph(this),
                    feedback_target.deref().base,
                    Self::broker(this),
                );
                // Check that the {new_target} is still the {new_target_feedback}.
                let check = TFGraph::new_node_node_operator_node(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
                    new_target,
                    new_target_feedback,
                );
                Effect::assign(
                    &raw mut effect,
                    TFGraph::new_node_effect_node_control(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::check_if(
                            Self::simplified(this),
                            DeoptimizeReason::WrongCallTarget,
                            &FeedbackSource::new(),
                        ),
                        check,
                        effect,
                        control,
                    ),
                );
                // Specialize the JSConstruct node to the {new_target_feedback}.
                Node::replace_input(node, JSConstructNodeBaseVtable::<1004>::new_target_index(), new_target_feedback);
                NodeProperties::replace_effect_input(node, effect.base.to_node_ptr(), 0);
                if target == new_target {
                    Node::replace_input(node, JSConstructNodeBaseVtable::<1004>::target_index(), new_target_feedback);
                }
                // Try to further reduce the JSConstruct {node}.
                return Reducer::changed(node).followed_by(Self::reduce_js_construct(this, node));
            }
        }
        // Try to specialize JSConstruct {node}s with constant {target}s.
        let m = HeapObjectMatcherImpl::new(target);
        if ValueMatcherHeapObject::has_resolved_value(&raw const m.base) {
            let target_ref = HeapObjectMatcherImpl::ref_(&raw const m, Self::broker(this));
            // Raise a type_error if the {target} is not a constructor.
            if !MapRef::is_constructor(&HeapObjectRef::map(&raw const target_ref, Self::broker(this))) {
                NodeProperties::replace_value_inputs(node, target);
                NodeProperties::change_op(
                    node,
                    JSOperatorBuilder::call_runtime(
                        Self::javascript(this),
                        FunctionId::ThrowConstructedNonConstructable,
                    ),
                );
                return Reducer::changed(node);
            }
            if ObjectRef::is_js_function(&raw const target_ref.base) {
                let function = ObjectRef::as_js_function(&raw const target_ref.base);
                // Do not reduce constructors with break points.
                // If this state changes during background compilation, the compilation
                // job will be aborted from the main thread (see
                // Debug::prepare_function_for_debug_execution()).
                let sfi = JSFunctionRef::shared(&raw const function, Self::broker(this));
                if SharedFunctionInfoRef::has_break_info(&raw const sfi, Self::broker(this)) {
                    return Reducer::no_change();
                }
                // Don't inline cross native context.
                if !ObjectRef::equals(
                    &JSFunctionRef::native_context(&raw const function, Self::broker(this)).base.base.base,
                    Self::native_context(this).base.base.base,
                ) {
                    return Reducer::no_change();
                }
                // Check for known builtin functions.
                let builtin: Builtin = if SharedFunctionInfoRef::has_builtin_id(&raw const sfi) {
                    SharedFunctionInfoRef::builtin_id(&raw const sfi)
                } else {
                    builtin::NoBuiltinId
                };
                match builtin {
                    builtin::ArrayConstructor => {
                        // Turn the {node} into a {JSCreateArray} call.
                        // TODO(bmeurer): Deal with Array subclasses here.
                        // TODO(jgruber): What we really want to check here is the layout of
                        // create_array, not JSConstructNode. Coincidentally, the
                        // new_target_index also 1 there. Also, there's no point in the
                        // replace_input call below since it replaces new_target with itself.
                        Node::replace_input(node, JSConstructNodeBaseVtable::<1004>::new_target_index(), new_target);
                        Node::remove_input(node, JSCallOrConstructNode::feedback_vector_index(&raw const n.base));
                        NodeProperties::change_op(
                            node,
                            JSOperatorBuilder::create_array(
                                Self::javascript(this),
                                arity as usize,
                                OptionalRef::<AllocationSiteRef>::from_nullopt_t(NULLOPT),
                                ConstructParameters::feedback(p),
                            ),
                        );
                        return Reducer::changed(node);
                    }
                    builtin::ObjectConstructor => {
                        // If no value is passed, we can immediately lower to a simple
                        // JSCreate and don't need to do any massaging of the {node}.
                        if arity == 0 {
                            Node::remove_input(node, JSCallOrConstructNode::feedback_vector_index(&raw const n.base));
                            NodeProperties::change_op(node, JSOperatorBuilder::create(Self::javascript(this)));
                            return Reducer::changed(node);
                        }
                        // If {target} is not the same as {new_target} (i.e. the Object
                        // constructor), {value} will be ignored and therefore we can lower
                        // to {JSCreate}. See https://tc39.es/ecma262/#sec-object-value.
                        let mnew_target = HeapObjectMatcherImpl::new(new_target);
                        if ValueMatcherHeapObject::has_resolved_value(&raw const mnew_target.base)
                            && !ObjectRef::equals(
                                &HeapObjectMatcherImpl::ref_(&raw const mnew_target, Self::broker(this)).base,
                                function.base.base.base.base,
                            )
                        {
                            // Drop the value inputs.
                            Node::remove_input(node, JSCallOrConstructNode::feedback_vector_index(&raw const n.base));
                            let mut i = JSConstructNodeBaseVtable::<1004>::argument_count(&raw const n).wrapping_sub(1);
                            while i >= 0 {
                                Node::remove_input(node, JSCallOrConstructNode::argument_index(i));
                                i -= 1;
                            }
                            NodeProperties::change_op(node, JSOperatorBuilder::create(Self::javascript(this)));
                            return Reducer::changed(node);
                        }
                    }
                    builtin::PromiseConstructor => return Self::reduce_promise_constructor(this, node),
                    builtin::StringConstructor => return Self::reduce_string_constructor(this, node, function),
                    builtin::TypedArrayConstructor => {
                        return Self::reduce_typed_array_constructor(
                            this,
                            node,
                            JSFunctionRef::shared(&raw const function, Self::broker(this)),
                        );
                    }
                    _ => {}
                }
            } else if ObjectRef::is_js_bound_function(&raw const target_ref.base) {
                let function = ObjectRef::as_js_bound_function(&raw const target_ref.base);
                let bound_target_function =
                    JSBoundFunctionRef::bound_target_function(&raw const function, Self::broker(this));
                let bound_arguments = JSBoundFunctionRef::bound_arguments(&raw const function, Self::broker(this));
                let bound_arguments_length = FixedArrayBaseRef::length(&raw const bound_arguments.base);
                // TODO(jgruber): Inline this block below once try_get is guaranteed to
                // succeed.
                rt::object!(SmallVector<*mut Node, 16>, args = <SmallVector<*mut Node, 16>>::construct());
                for i in 0..bound_arguments_length {
                    let maybe_arg = FixedArrayRef::try_get(&raw const bound_arguments, Self::broker(this), i);
                    if !maybe_arg.has_value() {
                        if JSHeapBroker::tracing_enabled(Self::broker(this)) {
                            {
                                rt::temp!(t, StdoutStream);
                                rt::temp!(t_2, basic_string<i8>);
                                StdoutStream::construct(t.p());
                                basic_ostream::shl(
                                    shl::<StdoutStream, 2>(
                                        shl_3::<StdoutStream, i32>(
                                            shl::<StdoutStream, 2>(
                                                shl::<StdoutStream, 38>(
                                                    shl::<StdoutStream, 3>(
                                                        shl::<StdoutStream, 15>(
                                                            shl::<StdoutStream, 9>(
                                                                shl_string_2(t.live(), {
                                                                    JSHeapBroker::trace(t_2.p(), Self::broker(this));
                                                                    t_2.live()
                                                                }),
                                                                rt::literal(b"Missing \0"),
                                                            ),
                                                            rt::literal(b"bound argument\0"),
                                                        ),
                                                        rt::literal(b" (\0"),
                                                    ),
                                                    rt::literal(b"../../src/compiler/js-call-reducer.cc\0"),
                                                ),
                                                rt::literal(b":\0"),
                                            ),
                                            6147,
                                        ),
                                        rt::literal(b")\0"),
                                    ) as *mut basic_ostream,
                                    Some(endl),
                                );
                            }
                        }
                        return Reducer::no_change();
                    }
                    <SmallVector<*mut Node, 16>>::emplace_back(
                        args,
                        &mut JSGraph::constant_no_hole_object_ref(
                            Self::jsgraph(this),
                            maybe_arg.value_object_ref(),
                            Self::broker(this),
                        ),
                    );
                }
                // Patch {node} to use [[BoundTargetFunction]].
                Node::replace_input(
                    node,
                    JSConstructNodeBaseVtable::<1004>::target_index(),
                    JSGraph::constant_no_hole_object_ref(
                        Self::jsgraph(this),
                        bound_target_function.base.base,
                        Self::broker(this),
                    ),
                );
                // Patch {node} to use [[BoundTargetFunction]]
                // as new.target if {new_target} equals {target}.
                if target == new_target {
                    Node::replace_input(
                        node,
                        JSConstructNodeBaseVtable::<1004>::new_target_index(),
                        JSGraph::constant_no_hole_object_ref(
                            Self::jsgraph(this),
                            bound_target_function.base.base,
                            Self::broker(this),
                        ),
                    );
                } else {
                    Node::replace_input(
                        node,
                        JSConstructNodeBaseVtable::<1004>::new_target_index(),
                        TFGraph::new_node_node_node_operator_3(
                            Self::graph(this),
                            CommonOperatorBuilder::select(
                                Self::common(this),
                                MachineRepresentation::Tagged,
                                BranchHint::None,
                                BranchSemantics::Unspecified,
                            ),
                            TFGraph::new_node_node_operator_node(
                                Self::graph(this),
                                SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
                                target,
                                new_target,
                            ),
                            JSGraph::constant_no_hole_object_ref(
                                Self::jsgraph(this),
                                bound_target_function.base.base,
                                Self::broker(this),
                            ),
                            new_target,
                        ),
                    );
                }
                // Insert the [[BoundArguments]] for {node}.
                for i in 0..bound_arguments_length {
                    Node::insert_input(
                        node,
                        TFGraph::zone(Self::graph(this)),
                        JSCallOrConstructNode::argument_index(i as i32),
                        *<SmallVector<*mut Node, 16>>::index(args, i as usize),
                    );
                    arity = arity.wrapping_add(1);
                }
                // Update the JSConstruct operator on {node}.
                NodeProperties::change_op(
                    node,
                    JSOperatorBuilder::construct_u32(
                        Self::javascript(this),
                        JSCallOrConstructNode::arity_for_argc(arity) as u32,
                        ConstructParameters::frequency(p),
                        &FeedbackSource::new(),
                    ),
                );
                // Try to further reduce the JSConstruct {node}.
                return Reducer::changed(node).followed_by(Self::reduce_js_construct(this, node));
            }
            // TODO(bmeurer): Also support optimizing proxies here.
        }
        // If {target} is the result of a JSCreateBoundFunction operation,
        // we can just fold the construction and construct the bound target
        // function directly instead.
        if matches!(Node::opcode(target), IrOpcodeValue::JSCreateBoundFunction) {
            let bound_target_function = NodeProperties::get_value_input(target, 0);
            let bound_arguments_length = (*create_bound_function_parameters_of(Node::op(target))).arity() as u32;
            // Patch the {node} to use [[BoundTargetFunction]].
            Node::replace_input(node, JSConstructNodeBaseVtable::<1004>::target_index(), bound_target_function);
            // Patch {node} to use [[BoundTargetFunction]]
            // as new.target if {new_target} equals {target}.
            if target == new_target {
                Node::replace_input(node, JSConstructNodeBaseVtable::<1004>::new_target_index(), bound_target_function);
            } else {
                Node::replace_input(
                    node,
                    JSConstructNodeBaseVtable::<1004>::new_target_index(),
                    TFGraph::new_node_node_node_operator_3(
                        Self::graph(this),
                        CommonOperatorBuilder::select(
                            Self::common(this),
                            MachineRepresentation::Tagged,
                            BranchHint::None,
                            BranchSemantics::Unspecified,
                        ),
                        TFGraph::new_node_node_operator_node(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
                            target,
                            new_target,
                        ),
                        bound_target_function,
                        new_target,
                    ),
                );
            }
            // Insert the [[BoundArguments]] for {node}.
            for i in 0..bound_arguments_length {
                let value = NodeProperties::get_value_input(target, 2u32.wrapping_add(i) as i32);
                Node::insert_input(
                    node,
                    TFGraph::zone(Self::graph(this)),
                    JSCallOrConstructNode::argument_index(i as i32),
                    value,
                );
                arity = arity.wrapping_add(1);
            }
            // Update the JSConstruct operator on {node}.
            NodeProperties::change_op(
                node,
                JSOperatorBuilder::construct_u32(
                    Self::javascript(this),
                    JSCallOrConstructNode::arity_for_argc(arity) as u32,
                    ConstructParameters::frequency(p),
                    &FeedbackSource::new(),
                ),
            );
            // Try to further reduce the JSConstruct {node}.
            return Reducer::changed(node).followed_by(Self::reduce_js_construct(this, node));
        }
        Reducer::no_change()
    }

    /// https://tc39.es/ecma262/#sec-string.prototype.indexof
    /// https://tc39.es/ecma262/#sec-string.prototype.includes
    pub unsafe fn reduce_string_prototype_index_of_includes(
        this: *mut Self,
        node: *mut Node,
        variant: StringIndexOfIncludesVariant,
    ) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
        if !matches!(CallParameters::speculation_mode(p), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        if JSCallNodeBaseVtable::<997>::argument_count(&raw const n) > 0 {
            let receiver = JSCallNodeBaseVtable::<997>::receiver(&raw const n).to_node_ptr();
            let new_receiver = Effect::assign(
                &raw mut effect,
                TFGraph::new_node_effect_node_control(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::check_string(Self::simplified(this), CallParameters::feedback(p)),
                    receiver,
                    effect,
                    control,
                ),
            );
            let search_string = JSCallOrConstructNode::argument(&raw const n.base, 0).to_node_ptr();
            let new_search_string = Effect::assign(
                &raw mut effect,
                TFGraph::new_node_effect_node_control(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::check_string(Self::simplified(this), CallParameters::feedback(p)),
                    search_string,
                    effect,
                    control,
                ),
            );
            let mut new_position = get_argument_or_zero_if_undefined(&raw const n, 1, Self::jsgraph(this));
            if JSCallNodeBaseVtable::<997>::argument_count(&raw const n) > 1 {
                new_position = Effect::assign(
                    &raw mut effect,
                    TFGraph::new_node_effect_node_control(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::check_smi(Self::simplified(this), CallParameters::feedback(p)),
                        new_position,
                        effect,
                        control,
                    ),
                );
                let receiver_length = TFGraph::new_node_operator_node(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::string_length(Self::simplified(this)),
                    new_receiver,
                );
                new_position = TFGraph::new_node_node_operator_node(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::number_min(Self::simplified(this)),
                    TFGraph::new_node::<Union<Smi, HeapNumber>>(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::number_max(Self::simplified(this)),
                        new_position,
                        JSGraph::zero_constant(Self::jsgraph(this)),
                    ),
                    receiver_length,
                );
            }
            NodeProperties::replace_effect_input(node, effect.base.to_node_ptr(), 0);
            AdvancedReducer::relax_effects_and_controls(this as *mut AdvancedReducer, node);
            Node::replace_input(node, 0, new_receiver);
            Node::replace_input(node, 1, new_search_string);
            Node::replace_input(node, 2, new_position);
            Node::trim_input_count(node, 3);
            NodeProperties::change_op(node, SimplifiedOperatorBuilder::string_index_of(Self::simplified(this)));
            if matches!(variant, StringIndexOfIncludesVariant::IndexOf) {
                return Reducer::changed(node);
            } else {
                let result = TFGraph::new_node_operator_node(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::boolean_not(Self::simplified(this)),
                    TFGraph::new_node_node_operator_node(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
                        node,
                        JSGraph::smi_constant(Self::jsgraph(this), -1),
                    ),
                );
                return AdvancedReducer::replace(result);
            }
        }
        Reducer::no_change()
    }

    /// https://tc39.es/ecma262/#sec-string.prototype.substring
    pub unsafe fn reduce_string_prototype_substring(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
        if JSCallNodeBaseVtable::<997>::argument_count(&raw const n) < 1 {
            return Reducer::no_change();
        }
        if !matches!(CallParameters::speculation_mode(p), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        rt::object!(
            a = JSCallReducerAssembler::construct(
                this,
                node,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>()
            )
        );
        let subgraph = JSCallReducerAssembler::reduce_string_prototype_substring(a).to_node_ptr();
        Self::replace_with_subgraph(this, a, subgraph)
    }

    /// https://tc39.es/ecma262/#sec-string.prototype.slice
    pub unsafe fn reduce_string_prototype_slice(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
        if JSCallNodeBaseVtable::<997>::argument_count(&raw const n) < 1 {
            return Reducer::no_change();
        }
        if !matches!(CallParameters::speculation_mode(p), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        rt::object!(
            a = JSCallReducerAssembler::construct(
                this,
                node,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>()
            )
        );
        let subgraph = JSCallReducerAssembler::reduce_string_prototype_slice(a).to_node_ptr();
        Self::replace_with_subgraph(this, a, subgraph)
    }

    /// https://tc39.es/ecma262/#sec-string.prototype.substr
    pub unsafe fn reduce_string_prototype_substr(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
        if JSCallNodeBaseVtable::<997>::argument_count(&raw const n) < 1 {
            return Reducer::no_change();
        }
        if !matches!(CallParameters::speculation_mode(p), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        let mut effect = n.base.base.effect();
        let mut control = n.base.base.control();
        let mut receiver = JSCallNodeBaseVtable::<997>::receiver(&raw const n).to_node_ptr();
        let mut start = JSCallOrConstructNode::argument(&raw const n.base, 0).to_node_ptr();
        let mut end =
            JSCallOrConstructNode::argument_or_undefined(&raw const n.base, 1, Self::jsgraph(this)).to_node_ptr();
        receiver = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_effect_node_control(
                Self::graph(this),
                SimplifiedOperatorBuilder::check_string(Self::simplified(this), CallParameters::feedback(p)),
                receiver,
                effect,
                control,
            ),
        );
        start = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_effect_node_control(
                Self::graph(this),
                SimplifiedOperatorBuilder::check_smi(Self::simplified(this), CallParameters::feedback(p)),
                start,
                effect,
                control,
            ),
        );
        let length = TFGraph::new_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::string_length(Self::simplified(this)),
            receiver,
        );
        // Replace {end} argument with {length} if it is undefined.
        let check = TFGraph::new_node::<Undefined>(
            Self::graph(this),
            SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
            end,
            JSGraph::undefined_constant(Self::jsgraph(this)),
        );
        let branch = TFGraph::new_node_control_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::False, BranchSemantics::Unspecified),
            check,
            control,
        );
        let if_true = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_true(Self::common(this)),
            branch,
        );
        let mut etrue = effect.base.to_node_ptr();
        let vtrue = length;
        let if_false = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            branch,
        );
        let mut efalse = effect.base.to_node_ptr();
        efalse = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            SimplifiedOperatorBuilder::check_smi(Self::simplified(this), CallParameters::feedback(p)),
            end,
            efalse,
            if_false,
        );
        let vfalse = efalse;
        Control::assign(
            &raw mut control,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::merge(Self::common(this), 2),
                if_true,
                if_false,
            ),
        );
        Effect::assign(
            &raw mut effect,
            TFGraph::new_node_node_control_node(
                Self::graph(this),
                CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                etrue,
                efalse,
                control,
            ),
        );
        end = TFGraph::new_node_node_control_node(
            Self::graph(this),
            CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Tagged, 2),
            vtrue,
            vfalse,
            control,
        );
        let mut init_start = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            CommonOperatorBuilder::select(
                Self::common(this),
                MachineRepresentation::Tagged,
                BranchHint::False,
                BranchSemantics::Unspecified,
            ),
            TFGraph::new_node::<Union<Smi, HeapNumber>>(
                Self::graph(this),
                SimplifiedOperatorBuilder::number_less_than(Self::simplified(this)),
                start,
                JSGraph::zero_constant(Self::jsgraph(this)),
            ),
            TFGraph::new_node::<Union<Smi, HeapNumber>>(
                Self::graph(this),
                SimplifiedOperatorBuilder::number_max(Self::simplified(this)),
                TFGraph::new_node_node_operator_node(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::number_add(Self::simplified(this)),
                    length,
                    start,
                ),
                JSGraph::zero_constant(Self::jsgraph(this)),
            ),
            start,
        );
        // The select above guarantees that initStart is non-negative, but
        // our typer can't figure that out yet.
        init_start = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_effect_node_control(
                Self::graph(this),
                CommonOperatorBuilder::type_guard(Self::common(this), Type::unsigned_small()),
                init_start,
                effect,
                control,
            ),
        );
        let result_length = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_min(Self::simplified(this)),
            TFGraph::new_node::<Union<Smi, HeapNumber>>(
                Self::graph(this),
                SimplifiedOperatorBuilder::number_max(Self::simplified(this)),
                end,
                JSGraph::zero_constant(Self::jsgraph(this)),
            ),
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                SimplifiedOperatorBuilder::number_subtract(Self::simplified(this)),
                length,
                init_start,
            ),
        );
        // The select below uses {resultLength} only if {resultLength > 0},
        // but our typer can't figure that out yet.
        let to = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_effect_node_control(
                Self::graph(this),
                CommonOperatorBuilder::type_guard(Self::common(this), Type::unsigned_small()),
                TFGraph::new_node_node_operator_node(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::number_add(Self::simplified(this)),
                    init_start,
                    result_length,
                ),
                effect,
                control,
            ),
        );
        // Return empty string if {from} is smaller than {to}.
        let check = TFGraph::new_node_node_operator_t_node::<Union<Smi, HeapNumber>>(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_less_than(Self::simplified(this)),
            JSGraph::zero_constant(Self::jsgraph(this)),
            result_length,
        );
        let branch = TFGraph::new_node_control_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::True, BranchSemantics::Unspecified),
            check,
            control,
        );
        let if_true = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_true(Self::common(this)),
            branch,
        );
        let mut etrue = effect.base.to_node_ptr();
        etrue = TFGraph::new_node_node_node_node_15(
            Self::graph(this),
            SimplifiedOperatorBuilder::string_substring(Self::simplified(this)),
            receiver,
            init_start,
            to,
            etrue,
            if_true,
        );
        let vtrue = etrue;
        let if_false = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            branch,
        );
        let mut efalse = effect.base.to_node_ptr();
        let vfalse = JSGraph::empty_string_constant(Self::jsgraph(this)).to_node_ptr();
        Control::assign(
            &raw mut control,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::merge(Self::common(this), 2),
                if_true,
                if_false,
            ),
        );
        Effect::assign(
            &raw mut effect,
            TFGraph::new_node_node_control_node(
                Self::graph(this),
                CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                etrue,
                efalse,
                control,
            ),
        );
        let result_string = TFGraph::new_node_node_control_node(
            Self::graph(this),
            CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Tagged, 2),
            vtrue,
            vfalse,
            control,
        );
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            result_string,
            effect.base.to_node_ptr(),
            control.base.to_node_ptr(),
        );
        AdvancedReducer::replace(result_string)
    }

    pub unsafe fn reduce_js_construct_with_array_like(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSConstructNodeBaseVtable::<1005>::new(node);
        let p = JSConstructNodeBaseVtable::<1005>::parameters(&raw const n);
        let arraylike_index = JSCallOrConstructNode::last_argument_index(&raw const n.base);
        Self::reduce_call_or_construct_with_array_like_or_spread(
            this,
            node,
            JSConstructNodeBaseVtable::<1005>::argument_count(&raw const n),
            arraylike_index,
            ConstructParameters::frequency(p),
            ConstructParameters::feedback(p),
            SpeculationMode::DisallowSpeculation,
            CallFeedbackRelation::Target,
            JSConstructNodeBaseVtable::<1005>::target(&raw const n).to_node_ptr(),
            n.base.base.effect(),
            n.base.base.control(),
        )
    }

    pub unsafe fn reduce_js_construct_with_spread(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSConstructNodeBaseVtable::<1006>::new(node);
        let p = JSConstructNodeBaseVtable::<1006>::parameters(&raw const n);
        let spread_index = JSCallOrConstructNode::last_argument_index(&raw const n.base);
        Self::reduce_call_or_construct_with_array_like_or_spread(
            this,
            node,
            JSConstructNodeBaseVtable::<1006>::argument_count(&raw const n),
            spread_index,
            ConstructParameters::frequency(p),
            ConstructParameters::feedback(p),
            SpeculationMode::DisallowSpeculation,
            CallFeedbackRelation::Target,
            JSConstructNodeBaseVtable::<1006>::target(&raw const n).to_node_ptr(),
            n.base.base.effect(),
            n.base.base.control(),
        )
    }

    pub unsafe fn reduce_js_construct_forward_all_args(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSConstructNodeBaseVtable::<1003>::new(node);
        // If this frame is not being inlined, JSConstructForwardAllArgs will be
        // lowered later in JSGenericLowering to a builtin call.
        let mut frame_state = n.base.base.frame_state();
        if !matches!(Node::opcode(frame_state.outer_frame_state()), IrOpcodeValue::FrameState) {
            return Reducer::no_change();
        }
        // Hook up the arguments directly when forwarding arguments of inlined frames.
        let outer_state = FrameState::new(frame_state.outer_frame_state());
        let outer_info = *outer_state.frame_state_info();
        if matches!(FrameStateInfo::type_(&raw const outer_info), FrameStateType::InlinedExtraArguments) {
            frame_state = outer_state;
        }
        if matches!(Node::opcode(frame_state.parameters()), IrOpcodeValue::DeadValue) {
            return Reducer::no_change();
        }
        let mut argc: i32 = 0;
        let parameters_access = StateValuesAccess::new(frame_state.parameters());
        let mut it = parameters_access.begin_without_receiver();
        while !StateValuesAccessIterator::done(&raw const it) {
            Node::insert_input(
                node,
                TFGraph::zone(Self::graph(this)),
                JSCallOrConstructNode::argument_index(argc),
                StateValuesAccessIterator::node(&raw mut it),
            );
            argc = argc.wrapping_add(1);
            StateValuesAccessIterator::inc(&raw mut it);
        }
        let p = JSConstructNodeBaseVtable::<1003>::parameters(&raw const n);
        NodeProperties::change_op(
            node,
            JSOperatorBuilder::construct_u32(
                Self::javascript(this),
                JSCallOrConstructNode::arity_for_argc(argc) as u32,
                ConstructParameters::frequency(p),
                ConstructParameters::feedback(p),
            ),
        );
        Self::check_if_constructor(this, node);
        Reducer::changed(node).followed_by(Self::reduce_js_construct(this, node))
    }

    pub unsafe fn reduce_return_receiver(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let receiver = JSCallNodeBaseVtable::<997>::receiver(&raw const n).to_node_ptr();
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            receiver,
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<Node>(),
        );
        AdvancedReducer::replace(receiver)
    }

    pub unsafe fn reduce_for_insufficient_feedback(
        this: *mut Self,
        node: *mut Node,
        reason: DeoptimizeReason,
    ) -> Reduction {
        if bitand_4::<JSCallReducerFlag, u32>(Self::flags(this), JSCallReducerFlag::BailoutOnUninitialized).not_3() {
            return Reducer::no_change();
        }
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let frame_state =
            NodeProperties::find_frame_state_before(node, MachineGraph::dead(Self::jsgraph(this) as *mut MachineGraph));
        let deoptimize = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            CommonOperatorBuilder::deoptimize(Self::common(this), reason, &FeedbackSource::new()),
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

    pub unsafe fn load_receiver_elements_kind(
        this: *mut Self,
        receiver: *mut Node,
        effect: *mut Effect,
        control: Control,
    ) -> *mut Node {
        let mut effect_node = (*effect).base.to_node_ptr();
        effect_node = TFGraph::new_node_node_control_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::load_field(
                Self::simplified(this),
                &AccessBuilder::for_map(
                    WriteBarrierKind::MapWriteBarrier,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                ),
            ),
            receiver,
            effect_node,
            control,
        );
        let receiver_map = effect_node;
        effect_node = TFGraph::new_node_node_control_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::load_field(Self::simplified(this), &AccessBuilder::for_map_bit_field2()),
            receiver_map,
            effect_node,
            control,
        );
        let receiver_bit_field2 = effect_node;
        let receiver_elements_kind = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_shift_right_logical(Self::simplified(this)),
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                SimplifiedOperatorBuilder::number_bitwise_and(Self::simplified(this)),
                receiver_bit_field2,
                JSGraph::constant_no_hole(Self::jsgraph(this), BitFieldElementsKind2::MASK_ELEMENTS_KIND as f64),
            ),
            JSGraph::constant_no_hole(Self::jsgraph(this), BIT_FIELD_SHIFT_2 as f64),
        );
        Effect::assign(effect, effect_node);
        receiver_elements_kind
    }

    pub unsafe fn check_if_elements_kind(
        this: *mut Self,
        receiver_elements_kind: *mut Node,
        kind: ElementsKind,
        control: *mut Node,
        if_true: *mut *mut Node,
        if_false: *mut *mut Node,
    ) {
        let is_packed_kind = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
            receiver_elements_kind,
            JSGraph::constant_no_hole(Self::jsgraph(this), get_packed_elements_kind(kind) as u8 as f64),
        );
        let packed_branch = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::None, BranchSemantics::Unspecified),
            is_packed_kind,
            control,
        );
        let if_packed = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_true(Self::common(this)),
            packed_branch,
        );
        if is_holey_elements_kind(kind) {
            let if_not_packed = TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_false(Self::common(this)),
                packed_branch,
            );
            let is_holey_kind = TFGraph::new_node_node_operator_node(
                Self::graph(this),
                SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
                receiver_elements_kind,
                JSGraph::constant_no_hole(Self::jsgraph(this), get_holey_elements_kind(kind) as u8 as f64),
            );
            let holey_branch = TFGraph::new_node_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::branch(Self::common(this), BranchHint::None, BranchSemantics::Unspecified),
                is_holey_kind,
                if_not_packed,
            );
            let if_holey = TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_true(Self::common(this)),
                holey_branch,
            );
            let if_not_packed_not_holey = TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_false(Self::common(this)),
                holey_branch,
            );
            *if_true = TFGraph::new_node_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::merge(Self::common(this), 2),
                if_packed,
                if_holey,
            );
            *if_false = if_not_packed_not_holey;
        } else {
            *if_true = if_packed;
            *if_false = TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_false(Self::common(this)),
                packed_branch,
            );
        }
    }

    /// ES6 section 23.1.3.1 Array.prototype.at ( )
    pub unsafe fn reduce_array_prototype_at(this: *mut Self, node: *mut Node) -> Reduction {
        if !(*V8_FLAGS.p()).turbo_inline_array_builtins.to_bool() {
            return Reducer::no_change();
        }
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
        if !matches!(CallParameters::speculation_mode(p), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        let receiver = JSCallNodeBaseVtable::<997>::receiver(&raw const n).to_node_ptr();
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        rt::object!(inference = MapInference::construct(Self::broker(this), receiver, effect));
        if !MapInference::have_maps(inference) {
            return Reducer::no_change();
        }
        // Collecting maps, and checking if a fallback builtin call will be required
        // (it is required if at least one map doesn't support fast array iteration).
        let mut maps = ZoneVector::<MapRef>::new(JSHeapBroker::zone(Self::broker(this)));
        let mut needs_fallback_builtin_call = false;
        let range = MapInference::get_maps(inference);
        let mut begin = ZoneCompactSet::<MapRef>::begin(range);
        let end = ZoneCompactSet::<MapRef>::end(range);
        while begin.ne(end) {
            let map = begin.deref();
            if MapRef::supports_fast_array_iteration(&raw const map, Self::broker(this)) {
                ZoneVector::<MapRef>::push_back(&raw mut maps, &raw const map);
            } else {
                needs_fallback_builtin_call = true;
            }
            ZoneCompactSetConstIterator::inc(&raw mut begin);
        }
        MapInference::rely_on_maps_prefer_stability(
            inference,
            Self::dependencies(this),
            Self::jsgraph(this),
            &raw mut effect,
            control,
            CallParameters::feedback(p),
        );
        if ZoneVector::<MapRef>::empty(&raw const maps) {
            // No map in the feedback supports fast iteration. Keeping the builtin call.
            return Reducer::no_change();
        }
        if !CompilationDependencies::depend_on_no_elements_protector(Self::dependencies(this)) {
            return Reducer::no_change();
        }
        rt::object!(a = IteratingArrayBuiltinReducerAssembler::construct(this, node));
        GraphAssembler::initialize_effect_control(
            a as *mut GraphAssembler,
            effect.base.to_node_ptr(),
            control.base.to_node_ptr(),
        );
        let subgraph: TNode<Object> = {
            rt::local!(t = ZoneVector::<MapRef>::construct_copy(&raw const maps));
            IteratingArrayBuiltinReducerAssembler::reduce_array_prototype_at(a, t, needs_fallback_builtin_call)
        };
        Self::replace_with_subgraph(this, a as *mut JSCallReducerAssembler, subgraph.to_node_ptr())
    }

    /// ES6 section 22.1.3.18 Array.prototype.push ( )
    /// Inlined even with --no-turbo-inline-array-builtins, which gates the iterating
    /// array builtins; push is hot enough to always be worth inlining.
    pub unsafe fn reduce_array_prototype_push(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
        if !matches!(CallParameters::speculation_mode(p), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        let receiver = JSCallNodeBaseVtable::<997>::receiver(&raw const n).to_node_ptr();
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        rt::object!(inference = MapInference::construct(Self::broker(this), receiver, effect));
        if !MapInference::have_maps(inference) {
            return Reducer::no_change();
        }
        let receiver_maps = MapInference::get_maps(inference);
        rt::scoped!(VectorElementsKind, kinds = VectorElementsKind::new());
        if !can_inline_array_resizing_builtin(Self::broker(this), receiver_maps, &raw mut kinds, true) {
            return MapInference::no_change(inference);
        }
        if !CompilationDependencies::depend_on_no_elements_protector(Self::dependencies(this)) {
            return MapInference::no_change(inference);
        }
        MapInference::rely_on_maps_prefer_stability(
            inference,
            Self::dependencies(this),
            Self::jsgraph(this),
            &raw mut effect,
            control,
            CallParameters::feedback(p),
        );
        rt::object!(a = IteratingArrayBuiltinReducerAssembler::construct(this, node));
        GraphAssembler::initialize_effect_control(
            a as *mut GraphAssembler,
            effect.base.to_node_ptr(),
            control.base.to_node_ptr(),
        );
        let subgraph = TNode::<Object>::from_t_node_number(
            IteratingArrayBuiltinReducerAssembler::reduce_array_prototype_push(a, inference),
        );
        Self::replace_with_subgraph(this, a as *mut JSCallReducerAssembler, subgraph.to_node_ptr())
    }

    /// ES6 section 22.1.3.17 Array.prototype.pop ( )
    pub unsafe fn reduce_array_prototype_pop(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
        if !matches!(CallParameters::speculation_mode(p), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        let mut effect = n.base.base.effect();
        let mut control = n.base.base.control();
        let receiver = JSCallNodeBaseVtable::<997>::receiver(&raw const n).to_node_ptr();
        rt::object!(inference = MapInference::construct(Self::broker(this), receiver, effect));
        if !MapInference::have_maps(inference) {
            return Reducer::no_change();
        }
        let receiver_maps = MapInference::get_maps(inference);
        rt::scoped!(VectorElementsKind, kinds = VectorElementsKind::new());
        if !can_inline_array_resizing_builtin(Self::broker(this), receiver_maps, &raw mut kinds, false) {
            return MapInference::no_change(inference);
        }
        if !CompilationDependencies::depend_on_no_elements_protector(Self::dependencies(this)) {
            return MapInference::no_change(inference);
        }
        MapInference::rely_on_maps_prefer_stability(
            inference,
            Self::dependencies(this),
            Self::jsgraph(this),
            &raw mut effect,
            control,
            CallParameters::feedback(p),
        );
        rt::scoped!(VectorNodePtrAllocator_2, controls_to_merge = VectorNodePtrAllocator_2::new());
        rt::scoped!(VectorNodePtrAllocator_2, effects_to_merge = VectorNodePtrAllocator_2::new());
        rt::scoped!(VectorNodePtrAllocator_2, values_to_merge = VectorNodePtrAllocator_2::new());
        let mut value = JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr();
        let receiver_elements_kind = Self::load_receiver_elements_kind(this, receiver, &raw mut effect, control);
        let mut next_control = control.base.to_node_ptr();
        let next_effect = effect.base.to_node_ptr();
        let mut i: usize = 0;
        while i < VectorElementsKind::size(&raw const kinds) {
            let kind = *VectorElementsKind::index(&raw mut kinds, i);
            Control::assign(&raw mut control, next_control);
            Effect::assign(&raw mut effect, next_effect);
            // We do not need branch for the last elements kind.
            if i != VectorElementsKind::size(&raw const kinds).wrapping_sub(1) {
                let mut control_node = control.base.to_node_ptr();
                Self::check_if_elements_kind(
                    this,
                    receiver_elements_kind,
                    kind,
                    control_node,
                    &raw mut control_node,
                    &raw mut next_control,
                );
                Control::assign(&raw mut control, control_node);
            }
            // Load the "length" property of the {receiver}.
            let length = Effect::assign(
                &raw mut effect,
                TFGraph::new_node_effect_node_control(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::load_field(
                        Self::simplified(this),
                        &AccessBuilder::for_js_array_length_with_elements_kind(kind),
                    ),
                    receiver,
                    effect,
                    control,
                ),
            );
            // Check if the {receiver} has any elements.
            let check = TFGraph::new_node::<Union<Smi, HeapNumber>>(
                Self::graph(this),
                SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
                length,
                JSGraph::zero_constant(Self::jsgraph(this)),
            );
            let branch = TFGraph::new_node_control_node(
                Self::graph(this),
                CommonOperatorBuilder::branch(Self::common(this), BranchHint::False, BranchSemantics::Unspecified),
                check,
                control,
            );
            let if_true = TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_true(Self::common(this)),
                branch,
            );
            let etrue = effect.base.to_node_ptr();
            let vtrue = JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr();
            let if_false = TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_false(Self::common(this)),
                branch,
            );
            let mut efalse = effect.base.to_node_ptr();
            // TODO(turbofan): We should trim the backing store if the capacity is too
            // big, as implemented in elements.cc:ElementsAccessorBase::SetLengthImpl.

            // Load the elements backing store from the {receiver}.
            efalse = TFGraph::new_node_node_node_operator_3(
                Self::graph(this),
                SimplifiedOperatorBuilder::load_field(Self::simplified(this), &AccessBuilder::for_js_object_elements()),
                receiver,
                efalse,
                if_false,
            );
            let mut elements = efalse;
            // Ensure that we aren't popping from a copy-on-write backing store.
            if is_smi_or_object_elements_kind(kind) {
                efalse = TFGraph::new_node_node_node_node_16(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::ensure_writable_fast_elements(Self::simplified(this)),
                    receiver,
                    elements,
                    efalse,
                    if_false,
                );
                elements = efalse;
            }
            // Compute the new {length}.
            let mut new_length = TFGraph::new_node::<Union<Smi, HeapNumber>>(
                Self::graph(this),
                SimplifiedOperatorBuilder::number_subtract(Self::simplified(this)),
                length,
                JSGraph::one_constant(Self::jsgraph(this)),
            );
            if FlagValues::TURBO_TYPER_HARDENING.to_bool() {
                efalse = TFGraph::new_node_node_node_node_16(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::check_bounds(
                        Self::simplified(this),
                        CallParameters::feedback(p),
                        FlagsBytecodeGraphBuilderFlag::from_flag(check_bounds_flag::ABORT_ON_OUT_OF_BOUNDS),
                    ),
                    new_length,
                    length,
                    efalse,
                    if_false,
                );
                new_length = efalse;
            }
            // Store the new {length} to the {receiver}.
            efalse = TFGraph::new_node_node_node_node_16(
                Self::graph(this),
                SimplifiedOperatorBuilder::store_field(
                    Self::simplified(this),
                    &AccessBuilder::for_js_array_length_with_elements_kind(kind),
                    true,
                ),
                receiver,
                new_length,
                efalse,
                if_false,
            );
            // Load the last entry from the {elements}.
            efalse = TFGraph::new_node_node_node_node_16(
                Self::graph(this),
                SimplifiedOperatorBuilder::load_element(
                    Self::simplified(this),
                    &AccessBuilder::for_fixed_array_element_with_kind(kind),
                ),
                elements,
                new_length,
                efalse,
                if_false,
            );
            let vfalse = efalse;
            // Store a hole to the element we just removed from the {receiver}.
            efalse = TFGraph::new_node_node_hole(
                Self::graph(this),
                SimplifiedOperatorBuilder::store_element(
                    Self::simplified(this),
                    &AccessBuilder::for_fixed_array_element_with_kind(get_holey_elements_kind(kind)),
                ),
                elements,
                new_length,
                JSGraph::the_hole_constant(Self::jsgraph(this)),
                efalse,
                if_false,
            );
            Control::assign(
                &raw mut control,
                TFGraph::new_node_node_operator_node(
                    Self::graph(this),
                    CommonOperatorBuilder::merge(Self::common(this), 2),
                    if_true,
                    if_false,
                ),
            );
            Effect::assign(
                &raw mut effect,
                TFGraph::new_node_node_control_node(
                    Self::graph(this),
                    CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                    etrue,
                    efalse,
                    control,
                ),
            );
            value = TFGraph::new_node_node_control_node(
                Self::graph(this),
                CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Tagged, 2),
                vtrue,
                vfalse,
                control,
            );
            // Convert the hole to undefined. Do this last, so that we can optimize
            // conversion operator via some smart strength reduction in many cases.
            if is_holey_elements_kind(kind) {
                value = TFGraph::new_node_operator_node(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::convert_tagged_hole_to_undefined(Self::simplified(this)),
                    value,
                );
            }
            VectorNodePtrAllocator_2::push_back_move_move(&raw mut controls_to_merge, control.base.to_node_ptr());
            VectorNodePtrAllocator_2::push_back_move_move(&raw mut effects_to_merge, effect.base.to_node_ptr());
            VectorNodePtrAllocator_2::push_back(&raw mut values_to_merge, value);
            i += 1;
        }
        if VectorNodePtrAllocator_2::size(&raw const controls_to_merge) > 1 {
            let count = VectorNodePtrAllocator_2::size(&raw const controls_to_merge) as i32;
            Control::assign(
                &raw mut control,
                TFGraph::new_node_with_input_count(
                    Self::graph(this),
                    CommonOperatorBuilder::merge(Self::common(this), count),
                    count,
                    VectorNodePtrAllocator_2::front(&raw mut controls_to_merge),
                    false,
                ),
            );
            VectorNodePtrAllocator_2::push_back_move_move(&raw mut effects_to_merge, control.base.to_node_ptr());
            Effect::assign(
                &raw mut effect,
                TFGraph::new_node_with_input_count(
                    Self::graph(this),
                    CommonOperatorBuilder::effect_phi(Self::common(this), count),
                    count.wrapping_add(1),
                    VectorNodePtrAllocator_2::front(&raw mut effects_to_merge),
                    false,
                ),
            );
            VectorNodePtrAllocator_2::push_back_move_move(&raw mut values_to_merge, control.base.to_node_ptr());
            value = TFGraph::new_node_with_input_count(
                Self::graph(this),
                CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Tagged, count),
                count.wrapping_add(1),
                VectorNodePtrAllocator_2::front(&raw mut values_to_merge),
                false,
            );
        }
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            value,
            effect.base.to_node_ptr(),
            control.base.to_node_ptr(),
        );
        AdvancedReducer::replace(value)
    }

    /// ES6 section 22.1.3.22 Array.prototype.shift ( )
    /// Currently disabled. See https://crbug.com/v8/14409
    pub unsafe fn reduce_array_prototype_shift(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
        if !matches!(CallParameters::speculation_mode(p), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        let target = JSCallNodeBaseVtable::<997>::target(&raw const n).to_node_ptr();
        let receiver = JSCallNodeBaseVtable::<997>::receiver(&raw const n).to_node_ptr();
        let context = n.base.base.context().to_node_ptr();
        let frame_state = n.base.base.frame_state();
        let mut effect = n.base.base.effect();
        let mut control = n.base.base.control();
        rt::object!(inference = MapInference::construct(Self::broker(this), receiver, effect));
        if !MapInference::have_maps(inference) {
            return Reducer::no_change();
        }
        let receiver_maps = MapInference::get_maps(inference);
        rt::scoped!(VectorElementsKind, kinds = VectorElementsKind::new());
        if !can_inline_array_resizing_builtin(Self::broker(this), receiver_maps, &raw mut kinds, false) {
            return MapInference::no_change(inference);
        }
        if !CompilationDependencies::depend_on_no_elements_protector(Self::dependencies(this)) {
            return MapInference::no_change(inference);
        }
        MapInference::rely_on_maps_prefer_stability(
            inference,
            Self::dependencies(this),
            Self::jsgraph(this),
            &raw mut effect,
            control,
            CallParameters::feedback(p),
        );
        rt::scoped!(VectorNodePtrAllocator_2, controls_to_merge = VectorNodePtrAllocator_2::new());
        rt::scoped!(VectorNodePtrAllocator_2, effects_to_merge = VectorNodePtrAllocator_2::new());
        rt::scoped!(VectorNodePtrAllocator_2, values_to_merge = VectorNodePtrAllocator_2::new());
        let mut value = JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr();
        let receiver_elements_kind = Self::load_receiver_elements_kind(this, receiver, &raw mut effect, control);
        let mut next_control = control.base.to_node_ptr();
        let next_effect = effect.base.to_node_ptr();
        let mut i: usize = 0;
        while i < VectorElementsKind::size(&raw const kinds) {
            let kind = *VectorElementsKind::index(&raw mut kinds, i);
            Control::assign(&raw mut control, next_control);
            Effect::assign(&raw mut effect, next_effect);
            // We do not need branch for the last elements kind.
            if i != VectorElementsKind::size(&raw const kinds).wrapping_sub(1) {
                let mut control_node = control.base.to_node_ptr();
                Self::check_if_elements_kind(
                    this,
                    receiver_elements_kind,
                    kind,
                    control_node,
                    &raw mut control_node,
                    &raw mut next_control,
                );
                Control::assign(&raw mut control, control_node);
            }
            // Load length of the {receiver}.
            let length = Effect::assign(
                &raw mut effect,
                TFGraph::new_node_effect_node_control(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::load_field(
                        Self::simplified(this),
                        &AccessBuilder::for_js_array_length_with_elements_kind(kind),
                    ),
                    receiver,
                    effect,
                    control,
                ),
            );
            // Return undefined if {receiver} has no elements.
            let check0 = TFGraph::new_node::<Union<Smi, HeapNumber>>(
                Self::graph(this),
                SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
                length,
                JSGraph::zero_constant(Self::jsgraph(this)),
            );
            let branch0 = TFGraph::new_node_control_node(
                Self::graph(this),
                CommonOperatorBuilder::branch(Self::common(this), BranchHint::False, BranchSemantics::Unspecified),
                check0,
                control,
            );
            let if_true0 = TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_true(Self::common(this)),
                branch0,
            );
            let etrue0 = effect.base.to_node_ptr();
            let vtrue0 = JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr();
            let mut if_false0 = TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_false(Self::common(this)),
                branch0,
            );
            let mut efalse0 = effect.base.to_node_ptr();
            // Check if we should take the fast-path.
            let check1 = TFGraph::new_node_node_operator_node(
                Self::graph(this),
                SimplifiedOperatorBuilder::number_less_than_or_equal(Self::simplified(this)),
                length,
                JSGraph::constant_no_hole(Self::jsgraph(this), JSArray::MAX_COPY_ELEMENTS as f64),
            );
            let branch1 = TFGraph::new_node_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::branch(Self::common(this), BranchHint::True, BranchSemantics::Unspecified),
                check1,
                if_false0,
            );
            let mut if_true1 = TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_true(Self::common(this)),
                branch1,
            );
            let mut etrue1 = efalse0;
            etrue1 = TFGraph::new_node_node_node_operator_3(
                Self::graph(this),
                SimplifiedOperatorBuilder::load_field(Self::simplified(this), &AccessBuilder::for_js_object_elements()),
                receiver,
                etrue1,
                if_true1,
            );
            let mut elements = etrue1;
            // Load the first element here, which we return below.
            etrue1 = TFGraph::new_node_t_node_node_node::<Union<Smi, HeapNumber>>(
                Self::graph(this),
                SimplifiedOperatorBuilder::load_element(
                    Self::simplified(this),
                    &AccessBuilder::for_fixed_array_element_with_kind(kind),
                ),
                elements,
                JSGraph::zero_constant(Self::jsgraph(this)),
                etrue1,
                if_true1,
            );
            let vtrue1 = etrue1;
            // Ensure that we aren't shifting a copy-on-write backing store.
            if is_smi_or_object_elements_kind(kind) {
                etrue1 = TFGraph::new_node_node_node_node_16(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::ensure_writable_fast_elements(Self::simplified(this)),
                    receiver,
                    elements,
                    etrue1,
                    if_true1,
                );
                elements = etrue1;
            }
            // Shift the remaining {elements} by one towards the start.
            let loop_ = TFGraph::new_node_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::loop_(Self::common(this), 2, &FeedbackSource::new()),
                if_true1,
                if_true1,
            );
            let eloop = TFGraph::new_node_node_node_operator_3(
                Self::graph(this),
                CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                etrue1,
                etrue1,
                loop_,
            );
            let terminate = TFGraph::new_node_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::terminate(Self::common(this)),
                eloop,
                loop_,
            );
            AdvancedReducer::merge_control_to_end(
                this as *mut AdvancedReducer,
                Self::graph(this),
                Self::common(this),
                terminate,
            );
            let index = TFGraph::new_node_node_node_operator::<Union<Smi, HeapNumber>>(
                Self::graph(this),
                CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Tagged, 2),
                JSGraph::one_constant(Self::jsgraph(this)),
                JSGraph::constant_no_hole(Self::jsgraph(this), (JSArray::MAX_COPY_ELEMENTS - 1) as f64),
                loop_,
            );
            let check2 = TFGraph::new_node_node_operator_node(
                Self::graph(this),
                SimplifiedOperatorBuilder::number_less_than(Self::simplified(this)),
                index,
                length,
            );
            let branch2 = TFGraph::new_node_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::branch(Self::common(this), BranchHint::None, BranchSemantics::Unspecified),
                check2,
                loop_,
            );
            if_true1 = TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_false(Self::common(this)),
                branch2,
            );
            etrue1 = eloop;
            let control2 = TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_true(Self::common(this)),
                branch2,
            );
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
            effect2 = TFGraph::new_node_node_node_operator_3(
                Self::graph(this),
                CommonOperatorBuilder::type_guard(Self::common(this), Type::unsigned_small()),
                index,
                effect2,
                control2,
            );
            let index_retyped = effect2;
            effect2 = TFGraph::new_node_node_node_node_16(
                Self::graph(this),
                SimplifiedOperatorBuilder::load_element(Self::simplified(this), &raw const access),
                elements,
                index_retyped,
                effect2,
                control2,
            );
            let value2 = effect2;
            effect2 = TFGraph::new_node_node_node_node_15(
                Self::graph(this),
                SimplifiedOperatorBuilder::store_element(Self::simplified(this), &raw const access),
                elements,
                TFGraph::new_node::<Union<Smi, HeapNumber>>(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::number_subtract(Self::simplified(this)),
                    index_retyped,
                    JSGraph::one_constant(Self::jsgraph(this)),
                ),
                value2,
                effect2,
                control2,
            );
            Node::replace_input(loop_, 1, control2);
            Node::replace_input(eloop, 1, effect2);
            Node::replace_input(
                index,
                1,
                TFGraph::new_node::<Union<Smi, HeapNumber>>(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::number_add(Self::simplified(this)),
                    index,
                    JSGraph::one_constant(Self::jsgraph(this)),
                ),
            );
            // Compute the new {length}.
            let mut new_length = TFGraph::new_node::<Union<Smi, HeapNumber>>(
                Self::graph(this),
                SimplifiedOperatorBuilder::number_subtract(Self::simplified(this)),
                length,
                JSGraph::one_constant(Self::jsgraph(this)),
            );
            if FlagValues::TURBO_TYPER_HARDENING.to_bool() {
                etrue1 = TFGraph::new_node_node_node_node_16(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::check_bounds(
                        Self::simplified(this),
                        CallParameters::feedback(p),
                        FlagsBytecodeGraphBuilderFlag::from_flag(check_bounds_flag::ABORT_ON_OUT_OF_BOUNDS),
                    ),
                    new_length,
                    length,
                    etrue1,
                    if_true1,
                );
                new_length = etrue1;
            }
            // Store the new {length} to the {receiver}.
            etrue1 = TFGraph::new_node_node_node_node_16(
                Self::graph(this),
                SimplifiedOperatorBuilder::store_field(
                    Self::simplified(this),
                    &AccessBuilder::for_js_array_length_with_elements_kind(kind),
                    true,
                ),
                receiver,
                new_length,
                etrue1,
                if_true1,
            );
            // Store a hole to the element we just removed from the {receiver}.
            etrue1 = TFGraph::new_node_node_hole(
                Self::graph(this),
                SimplifiedOperatorBuilder::store_element(
                    Self::simplified(this),
                    &AccessBuilder::for_fixed_array_element_with_kind(get_holey_elements_kind(kind)),
                ),
                elements,
                new_length,
                JSGraph::the_hole_constant(Self::jsgraph(this)),
                etrue1,
                if_true1,
            );
            let mut if_false1 = TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_false(Self::common(this)),
                branch1,
            );
            let mut efalse1 = efalse0;
            // Call the generic C++ implementation.
            let builtin = builtin::ArrayShift;
            let call_descriptor = Linkage::get_cpp_builtin_call_descriptor(
                TFGraph::zone(Self::graph(this)),
                BuiltinArguments::NUM_EXTRA_ARGS_WITH_RECEIVER,
                Builtins::name(builtin),
                Operator::properties(Node::op(node)),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NeedsFrameState),
            );
            let has_builtin_exit_frame = true;
            let stub_code =
                JSGraph::c_entry_stub_constant(Self::jsgraph(this), 1, ArgvMode::Stack, has_builtin_exit_frame);
            let builtin_entry = Builtins::CppEntryOf(builtin);
            let entry = MachineGraph::external_constant(
                Self::jsgraph(this) as *mut MachineGraph,
                ExternalReference::create_usize(builtin_entry, ExternalReferenceType::BUILTIN_CALL),
            );
            let argc =
                JSGraph::constant_no_hole(Self::jsgraph(this), BuiltinArguments::NUM_EXTRA_ARGS_WITH_RECEIVER as f64);
            const { assert!(BuiltinArguments::NEW_TARGET_INDEX == 0) };
            const { assert!(BuiltinArguments::TARGET_INDEX == 1) };
            // No padding required.
            const { assert!(BuiltinArguments::NUM_EXTRA_ARGS == 3) };
            // Extra CPP builtin arguments.
            // JS arguments.
            // c_entry arguments.
            let vfalse1 = TFGraph::new_node_undefined_node(
                Self::graph(this),
                CommonOperatorBuilder::call(Self::common(this), call_descriptor),
                stub_code,
                /* new.target */ JSGraph::undefined_constant(Self::jsgraph(this)),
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
            if_false0 = TFGraph::new_node_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::merge(Self::common(this), 2),
                if_true1,
                if_false1,
            );
            efalse0 = TFGraph::new_node_node_node_operator_3(
                Self::graph(this),
                CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                etrue1,
                efalse1,
                if_false0,
            );
            let vfalse0 = TFGraph::new_node_node_node_operator_3(
                Self::graph(this),
                CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Tagged, 2),
                vtrue1,
                vfalse1,
                if_false0,
            );
            Control::assign(
                &raw mut control,
                TFGraph::new_node_node_operator_node(
                    Self::graph(this),
                    CommonOperatorBuilder::merge(Self::common(this), 2),
                    if_true0,
                    if_false0,
                ),
            );
            Effect::assign(
                &raw mut effect,
                TFGraph::new_node_node_control_node(
                    Self::graph(this),
                    CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                    etrue0,
                    efalse0,
                    control,
                ),
            );
            value = TFGraph::new_node_node_control_node(
                Self::graph(this),
                CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Tagged, 2),
                vtrue0,
                vfalse0,
                control,
            );
            // Convert the hole to undefined. Do this last, so that we can optimize
            // conversion operator via some smart strength reduction in many cases.
            if is_holey_elements_kind(kind) {
                value = TFGraph::new_node_operator_node(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::convert_tagged_hole_to_undefined(Self::simplified(this)),
                    value,
                );
            }
            VectorNodePtrAllocator_2::push_back_move_move(&raw mut controls_to_merge, control.base.to_node_ptr());
            VectorNodePtrAllocator_2::push_back_move_move(&raw mut effects_to_merge, effect.base.to_node_ptr());
            VectorNodePtrAllocator_2::push_back(&raw mut values_to_merge, value);
            i += 1;
        }
        if VectorNodePtrAllocator_2::size(&raw const controls_to_merge) > 1 {
            let count = VectorNodePtrAllocator_2::size(&raw const controls_to_merge) as i32;
            Control::assign(
                &raw mut control,
                TFGraph::new_node_with_input_count(
                    Self::graph(this),
                    CommonOperatorBuilder::merge(Self::common(this), count),
                    count,
                    VectorNodePtrAllocator_2::front(&raw mut controls_to_merge),
                    false,
                ),
            );
            VectorNodePtrAllocator_2::push_back_move_move(&raw mut effects_to_merge, control.base.to_node_ptr());
            Effect::assign(
                &raw mut effect,
                TFGraph::new_node_with_input_count(
                    Self::graph(this),
                    CommonOperatorBuilder::effect_phi(Self::common(this), count),
                    count.wrapping_add(1),
                    VectorNodePtrAllocator_2::front(&raw mut effects_to_merge),
                    false,
                ),
            );
            VectorNodePtrAllocator_2::push_back_move_move(&raw mut values_to_merge, control.base.to_node_ptr());
            value = TFGraph::new_node_with_input_count(
                Self::graph(this),
                CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Tagged, count),
                count.wrapping_add(1),
                VectorNodePtrAllocator_2::front(&raw mut values_to_merge),
                false,
            );
        }
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            value,
            effect.base.to_node_ptr(),
            control.base.to_node_ptr(),
        );
        AdvancedReducer::replace(value)
    }

    /// ES6 section 22.1.3.23 Array.prototype.slice ( )
    pub unsafe fn reduce_array_prototype_slice(this: *mut Self, node: *mut Node) -> Reduction {
        if !(*V8_FLAGS.p()).turbo_inline_array_builtins.to_bool() {
            return Reducer::no_change();
        }
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
        if !matches!(CallParameters::speculation_mode(p), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        let receiver = JSCallNodeBaseVtable::<997>::receiver(&raw const n).to_node_ptr();
        let start = JSCallOrConstructNode::argument_or(
            &raw const n.base,
            0,
            TNode::<Object>::from_t_node_number(JSGraph::zero_constant(Self::jsgraph(this))),
        )
        .to_node_ptr();
        let end = JSCallOrConstructNode::argument_or_undefined(&raw const n.base, 1, Self::jsgraph(this)).to_node_ptr();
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
        if !FloatMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::is(
            &FloatMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::new(start),
            &0.0,
        ) || !HeapObjectMatcherImpl::is(
            &HeapObjectMatcherImpl::new(end),
            &Handle::<HeapObject>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
                Self::factory(this) as *mut FactoryBase<Factory>,
            )),
        ) {
            return Reducer::no_change();
        }
        // LINT.ThenChange(/src/builtins/array-slice.tq:ArrayPrototypeSlice)

        rt::object!(inference = MapInference::construct(Self::broker(this), receiver, effect));
        if !MapInference::have_maps(inference) {
            return Reducer::no_change();
        }
        let receiver_maps = MapInference::get_maps(inference);
        // Check that the maps are of JSArray (and more).
        // TODO(turbofan): Consider adding special case for the common pattern
        // `slice.call(arguments)`, for example jQuery makes heavy use of that.
        let mut can_be_holey = false;
        let mut begin = ZoneCompactSet::<MapRef>::begin(receiver_maps);
        let end_2 = ZoneCompactSet::<MapRef>::end(receiver_maps);
        while begin.ne(end_2) {
            let receiver_map = begin.deref();
            if !MapRef::supports_fast_array_iteration(&raw const receiver_map, Self::broker(this)) {
                return MapInference::no_change(inference);
            }
            if is_holey_elements_kind(MapRef::elements_kind(&raw const receiver_map)) {
                can_be_holey = true;
            }
            ZoneCompactSetConstIterator::inc(&raw mut begin);
        }
        if !CompilationDependencies::depend_on_array_species_protector(Self::dependencies(this)) {
            return MapInference::no_change(inference);
        }
        if can_be_holey && !CompilationDependencies::depend_on_no_elements_protector(Self::dependencies(this)) {
            return MapInference::no_change(inference);
        }
        MapInference::rely_on_maps_prefer_stability(
            inference,
            Self::dependencies(this),
            Self::jsgraph(this),
            &raw mut effect,
            control,
            CallParameters::feedback(p),
        );
        // TODO(turbofan): We can do even better here, either adding a CloneArray
        // simplified operator, whose output type indicates that it's an Array,
        // saving subsequent checks, or yet better, by introducing new operators
        // CopySmiOrObjectElements / CopyDoubleElements and inlining the JSArray
        // allocation in here. That way we'd even get escape analysis and scalar
        // replacement to help in some cases.
        let callable = Builtins::CallableFor(Self::isolate(this), builtin::CloneFastJSArray);
        let call_descriptor = Linkage::get_stub_call_descriptor(
            TFGraph::zone(Self::graph(this)),
            &callable.descriptor(),
            callable.descriptor().get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            bitor(OperatorProperty::NoThrow, OperatorProperty::NoDeopt),
            StubCallMode::CallCodeObject,
        );
        // Calls to Builtin::kCloneFastJSArray produce COW arrays
        // if the original array is COW
        let clone = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_node_node_effect_2(
                Self::graph(this),
                CommonOperatorBuilder::call(Self::common(this), call_descriptor),
                JSGraph::heap_constant_no_hole(
                    Self::jsgraph(this),
                    Handle::<HeapObject>::from_handle::<Code>(callable.code()),
                ),
                receiver,
                context,
                effect,
                control,
            ),
        );
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            clone,
            effect.base.to_node_ptr(),
            control.base.to_node_ptr(),
        );
        AdvancedReducer::replace(clone)
    }

    /// ES6 section 22.1.2.2 Array.isArray ( arg )
    pub unsafe fn reduce_array_is_array(this: *mut Self, node: *mut Node) -> Reduction {
        // We certainly know that undefined is not an array.
        let n = JSCallNodeBaseVtable::<997>::new(node);
        if JSCallNodeBaseVtable::<997>::argument_count(&raw const n) < 1 {
            let value = JSGraph::false_constant(Self::jsgraph(this)).to_node_ptr();
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                value,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::replace(value);
        }
        let effect = n.base.base.effect();
        let control = n.base.base.control();
        let context = n.base.base.context().to_node_ptr();
        let frame_state = n.base.base.frame_state();
        let object = JSCallOrConstructNode::argument(&raw const n.base, 0).to_node_ptr();
        Node::replace_input(node, 0, object);
        Node::replace_input(node, 1, context);
        Node::replace_input(node, 2, frame_state.base.base.to_node_ptr());
        Node::replace_input(node, 3, effect.base.to_node_ptr());
        Node::replace_input(node, 4, control.base.to_node_ptr());
        Node::trim_input_count(node, 5);
        NodeProperties::change_op(node, JSOperatorBuilder::object_is_array(Self::javascript(this)));
        Reducer::changed(node)
    }

    pub unsafe fn reduce_array_iterator(
        this: *mut Self,
        node: *mut Node,
        array_kind: ArrayIteratorKind,
        iteration_kind: IterationKind,
    ) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let receiver = JSCallNodeBaseVtable::<997>::receiver(&raw const n).to_node_ptr();
        let context = n.base.base.context().to_node_ptr();
        let mut effect = n.base.base.effect();
        let mut control = n.base.base.control();
        // Check if we know that {receiver} is a valid JSReceiver.
        rt::object!(inference = MapInference::construct(Self::broker(this), receiver, effect));
        if !MapInference::have_maps(inference) || !MapInference::all_of_instance_types_are_js_receiver(inference) {
            return Reducer::no_change();
        }
        // TypedArray iteration is stricter: it throws if the receiver is not a typed
        // array. So don't bother optimizing in that case.
        if matches!(array_kind, ArrayIteratorKind::TypedArray)
            && !MapInference::all_of_instance_types_are(inference, instance_types::JS_TYPED_ARRAY_TYPE)
        {
            return Reducer::no_change();
        }
        if matches!(array_kind, ArrayIteratorKind::TypedArray) {
            // Make sure we deopt when the JSArrayBuffer is detached.
            if !CompilationDependencies::depend_on_array_buffer_detaching_protector(Self::dependencies(this)) {
                let p = call_parameters_of(Node::op(node));
                if !matches!(CallParameters::speculation_mode(p), SpeculationMode::AllowSpeculation) {
                    return Reducer::no_change();
                }
                rt::object!(elements_kinds = SetElementsKind::construct());
                let range = MapInference::get_maps(inference);
                let mut begin = ZoneCompactSet::<MapRef>::begin(range);
                let end = ZoneCompactSet::<MapRef>::end(range);
                while begin.ne(end) {
                    let map = begin.deref();
                    SetElementsKind::insert_move_move_2::<
                        __tree_node_2<ElementsKind>,
                        (),
                        (),
                        allocator<__tree_node_2<ElementsKind>>,
                    >(elements_kinds, &mut MapRef::elements_kind(&raw const map));
                    ZoneCompactSetConstIterator::inc(&raw mut begin);
                }
                // The following detach check is built with the given {elements_kinds} in
                // mind, so we have to install dependency on those.
                MapInference::rely_on_maps_prefer_stability(
                    inference,
                    Self::dependencies(this),
                    Self::jsgraph(this),
                    &raw mut effect,
                    control,
                    CallParameters::feedback(call_parameters_of(Node::op(node))),
                );
                rt::object!(
                    a = JSCallReducerAssembler::construct(
                        this,
                        node,
                        std::ptr::null_mut::<Node>(),
                        std::ptr::null_mut::<Node>()
                    )
                );
                {
                    rt::temp!(t, SetElementsKind);
                    JSGraphAssembler::check_if_typed_array_was_detached_or_out_of_bounds(
                        a as *mut JSGraphAssembler,
                        TNode::<JSTypedArray>::unchecked_cast(receiver),
                        {
                            SetElementsKind::construct_move(t.p(), elements_kinds);
                            t.live()
                        },
                        CallParameters::feedback(p),
                    );
                }
                let mut t = Self::release_effect_and_control_from_assembler(this, a);
                tuple_2::<*mut Effect, *mut Control>::assign_pair_node(
                    &mut tie::<*mut Effect, *mut Control>(&raw mut effect, &raw mut control),
                    &raw mut t,
                );
            }
        }
        // JSCreateArrayIterator doesn't have control output, so we bypass the old
        // js_call node on the control chain.
        AdvancedReducer::replace_with_value(this as *mut AdvancedReducer, node, node, node, control.base.to_node_ptr());
        // Morph the {node} into a JSCreateArrayIterator with the given {kind}.
        Node::replace_input(node, 0, receiver);
        Node::replace_input(node, 1, context);
        Node::replace_input(node, 2, effect.base.to_node_ptr());
        Node::replace_input(node, 3, control.base.to_node_ptr());
        Node::trim_input_count(node, 4);
        NodeProperties::change_op(
            node,
            JSOperatorBuilder::create_array_iterator(Self::javascript(this), iteration_kind),
        );
        Reducer::changed(node)
    }

    /// https://tc39.es/ecma262/#sec-generator.prototype.next
    pub unsafe fn reduce_generator_prototype_next(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
        let receiver = JSCallNodeBaseVtable::<997>::receiver(&raw const n).to_node_ptr();
        let value =
            JSCallOrConstructNode::argument_or_undefined(&raw const n.base, 0, Self::jsgraph(this)).to_node_ptr();
        let context = n.base.base.context().to_node_ptr();
        let mut effect = n.base.base.effect();
        let mut control = n.base.base.control();
        if !matches!(CallParameters::speculation_mode(p), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        // We build a LAZY_WITH_CATCH continuation frame state for the inlined call
        // so the deoptimizer treats the lazy-deopt continuation as a catch handler
        // when a throw arrives at the inlined call PC after the optimized code is
        // invalidated. That requires the surrounding function's SharedFunctionInfo,
        // which lives in the outer frame state.
        let outer_frame_state = n.base.base.frame_state();
        let mut outer_shared = Handle::<SharedFunctionInfo>::new();
        if !FrameStateInfo::shared_info(outer_frame_state.frame_state_info()).to_handle(&raw mut outer_shared) {
            return Reducer::no_change();
        }
        // Don't inline Generator.prototype.next across native contexts.
        let m = HeapObjectMatcherImpl::new(JSCallNodeBaseVtable::<997>::target(&raw const n).to_node_ptr());
        if ValueMatcherHeapObject::has_resolved_value(&raw const m.base)
            && ObjectRef::is_js_function(&HeapObjectMatcherImpl::ref_(&raw const m, Self::broker(this)).base)
        {
            let function =
                ObjectRef::as_js_function(&HeapObjectMatcherImpl::ref_(&raw const m, Self::broker(this)).base);
            if !ObjectRef::equals(
                &JSFunctionRef::native_context(&raw const function, Self::broker(this)).base.base.base,
                Self::native_context(this).base.base.base,
            ) {
                return Reducer::no_change();
            }
        }
        rt::object!(inference = MapInference::construct(Self::broker(this), receiver, effect));
        let mut can_use_static_maps = false;
        if MapInference::have_maps(inference)
            && MapInference::all_of_instance_types_are(inference, instance_types::JS_GENERATOR_OBJECT_TYPE)
        {
            can_use_static_maps = true;
            let range = MapInference::get_maps(inference);
            let mut begin = ZoneCompactSet::<MapRef>::begin(range);
            let end = ZoneCompactSet::<MapRef>::end(range);
            while begin.ne(end) {
                let map = begin.deref();
                let ctor = MapRef::get_constructor(&raw const map, Self::broker(this));
                if !ctor.has_value()
                    || !ObjectRef::is_js_function(ArrowOperatorHelper::<ObjectRef>::arrow(&mut ctor.arrow_object_ref()))
                    || !ObjectRef::equals(
                        &JSFunctionRef::native_context(
                            &ObjectRef::as_js_function(ArrowOperatorHelper::<ObjectRef>::arrow(
                                &mut ctor.arrow_object_ref(),
                            )),
                            Self::broker(this),
                        )
                        .base
                        .base
                        .base,
                        Self::native_context(this).base.base.base,
                    )
                {
                    return MapInference::no_change(inference);
                }
                ZoneCompactSetConstIterator::inc(&raw mut begin);
            }
        }
        if can_use_static_maps {
            MapInference::rely_on_maps_prefer_stability(
                inference,
                Self::dependencies(this),
                Self::jsgraph(this),
                &raw mut effect,
                control,
                CallParameters::feedback(p),
            );
        } else {
            // If we have no reliable map feedback (e.g. megamorphic next() calls),
            // we can still inline the generator resume by emitting a dynamic
            // instance type check, and deoptimizing if it's not a generator.

            // 1. Check if receiver is a Smi.
            let is_smi = TFGraph::new_node_operator_node(
                Self::graph(this),
                SimplifiedOperatorBuilder::object_is_smi(Self::simplified(this)),
                receiver,
            );
            let is_not_smi = TFGraph::new_node_operator_node(
                Self::graph(this),
                SimplifiedOperatorBuilder::boolean_not(Self::simplified(this)),
                is_smi,
            );
            Effect::assign(
                &raw mut effect,
                TFGraph::new_node_effect_node_control(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::check_if(
                        Self::simplified(this),
                        DeoptimizeReason::Smi,
                        CallParameters::feedback(p),
                    ),
                    is_not_smi,
                    effect,
                    control,
                ),
            );
            // 2. Check if receiver's InstanceType is JS_GENERATOR_OBJECT_TYPE.
            let receiver_map = Effect::assign(
                &raw mut effect,
                TFGraph::new_node_effect_node_control(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::load_field(
                        Self::simplified(this),
                        &AccessBuilder::for_map(
                            WriteBarrierKind::MapWriteBarrier,
                            StrongAlias::<SharedFlagTag, bool>::from_move(false),
                        ),
                    ),
                    receiver,
                    effect,
                    control,
                ),
            );
            let receiver_instance_type = Effect::assign(
                &raw mut effect,
                TFGraph::new_node_effect_node_control(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::load_field(
                        Self::simplified(this),
                        &AccessBuilder::for_map_instance_type(),
                    ),
                    receiver_map,
                    effect,
                    control,
                ),
            );
            let is_generator = TFGraph::new_node_node_operator_node(
                Self::graph(this),
                SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
                receiver_instance_type,
                JSGraph::constant_no_hole(Self::jsgraph(this), instance_types::JS_GENERATOR_OBJECT_TYPE as f64),
            );
            Effect::assign(
                &raw mut effect,
                TFGraph::new_node_effect_node_control(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::check_if(
                        Self::simplified(this),
                        DeoptimizeReason::WrongInstanceType,
                        CallParameters::feedback(p),
                    ),
                    is_generator,
                    effect,
                    control,
                ),
            );
            let receiver_context = Effect::assign(
                &raw mut effect,
                TFGraph::new_node_effect_node_control(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::load_field(
                        Self::simplified(this),
                        &AccessBuilder::for_js_generator_object_context(),
                    ),
                    receiver,
                    effect,
                    control,
                ),
            );
            let receiver_context_map = Effect::assign(
                &raw mut effect,
                TFGraph::new_node_effect_node_control(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::load_field(
                        Self::simplified(this),
                        &AccessBuilder::for_map(
                            WriteBarrierKind::MapWriteBarrier,
                            StrongAlias::<SharedFlagTag, bool>::from_move(false),
                        ),
                    ),
                    receiver_context,
                    effect,
                    control,
                ),
            );
            let receiver_native_context = Effect::assign(
                &raw mut effect,
                TFGraph::new_node_effect_node_control(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::load_field(
                        Self::simplified(this),
                        &AccessBuilder::for_map_native_context(),
                    ),
                    receiver_context_map,
                    effect,
                    control,
                ),
            );
            let target_native_context = JSGraph::constant_no_hole_object_ref(
                Self::jsgraph(this),
                Self::native_context(this).base.base.base,
                Self::broker(this),
            );
            let check_realm = TFGraph::new_node_node_operator_node(
                Self::graph(this),
                SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
                receiver_native_context,
                target_native_context,
            );
            Effect::assign(
                &raw mut effect,
                TFGraph::new_node_effect_node_control(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::check_if(
                        Self::simplified(this),
                        DeoptimizeReason::WrongValue,
                        CallParameters::feedback(p),
                    ),
                    check_realm,
                    effect,
                    control,
                ),
            );
        }
        // Check if the {receiver} is running or already closed.
        let receiver_continuation = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_effect_node_control(
                Self::graph(this),
                SimplifiedOperatorBuilder::load_field(
                    Self::simplified(this),
                    &AccessBuilder::for_js_generator_object_continuation(),
                ),
                receiver,
                effect,
                control,
            ),
        );
        let closed = JSGraph::constant_no_hole(Self::jsgraph(this), JSGeneratorObject::GENERATOR_CLOSED as f64);
        let check_closed = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
            receiver_continuation,
            closed,
        );
        let branch_closed = TFGraph::new_node_control_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::False, BranchSemantics::Unspecified),
            check_closed,
            control,
        );
        let if_receiverisclosed = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_true(Self::common(this)),
            branch_closed,
        );
        let mut if_receiverisrunning = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            branch_closed,
        );
        // If closed: return {value: undefined, done: true}
        let mut e_receiverisclosed = effect.base.to_node_ptr();
        e_receiverisclosed = TFGraph::new_node_true_node(
            Self::graph(this),
            JSOperatorBuilder::create_iter_result_object(Self::javascript(this)),
            JSGraph::undefined_constant(Self::jsgraph(this)),
            JSGraph::true_constant(Self::jsgraph(this)),
            context,
            e_receiverisclosed,
        );
        let v_receiverisclosed = e_receiverisclosed;
        // If not closed, check if executing.
        let executing = JSGraph::constant_no_hole(Self::jsgraph(this), JSGeneratorObject::GENERATOR_EXECUTING as f64);
        let check_executing = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
            receiver_continuation,
            executing,
        );
        // A throwing/deopting check is better here, since executing generators are
        // extremely rare. We can just deoptimize if it's executing.
        let mut e_receiverisrunning = TFGraph::new_node_effect_node_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::check_if(
                Self::simplified(this),
                DeoptimizeReason::WrongCallTarget,
                CallParameters::feedback(p),
            ),
            TFGraph::new_node_operator_node(
                Self::graph(this),
                SimplifiedOperatorBuilder::boolean_not(Self::simplified(this)),
                check_executing,
            ),
            effect,
            if_receiverisrunning,
        );
        // Set resume_mode to Next.
        e_receiverisrunning = TFGraph::new_node_node_node_node_16(
            Self::graph(this),
            SimplifiedOperatorBuilder::store_field(
                Self::simplified(this),
                &AccessBuilder::for_js_generator_object_resume_mode(),
                true,
            ),
            receiver,
            JSGraph::constant_no_hole(Self::jsgraph(this), ResumeMode::Next as u32 as f64),
            e_receiverisrunning,
            if_receiverisrunning,
        );
        // Emit Call to ResumeGeneratorTrampoline
        let callable = Builtins::CallableFor(Self::isolate(this), builtin::ResumeGeneratorTrampoline);
        let descriptor = Linkage::get_stub_call_descriptor(
            TFGraph::zone(Self::graph(this)),
            &callable.descriptor(),
            callable.descriptor().get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NeedsFrameState),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            StubCallMode::CallCodeObject,
        );
        // Use a GeneratorPrototypeNextLazyDeoptContinuation to wrap the yielded
        // value correctly in case of a lazy deopt. LAZY_WITH_CATCH so the
        // continuation also handles the deopt-on-throw case (close the generator
        // and rethrow); see frame_state setup above.
        let mut lazy_deopt_parameters: [*mut Node; 2] = [
            /* receiver of the JS continuation */ JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr(),
            /* generator argument */ receiver,
        ];
        let frame_state = create_java_script_builtin_continuation_frame_state(
            Self::jsgraph(this),
            make_ref_handle::<SharedFunctionInfo, SharedFunctionInfoRef>(Self::broker(this), outer_shared),
            builtin::GeneratorPrototypeNextLazyDeoptContinuation,
            JSCallNodeBaseVtable::<997>::target(&raw const n).to_node_ptr(),
            context,
            &raw mut lazy_deopt_parameters as *const *mut Node,
            arraysize_2!(lazy_deopt_parameters),
            n.base.base.frame_state().base.base.to_node_ptr(),
            ContinuationFrameStateMode::LAZY_WITH_CATCH,
        )
        .base
        .base
        .to_node_ptr();
        if_receiverisrunning = TFGraph::new_node_node_node_node_13(
            Self::graph(this),
            CommonOperatorBuilder::call(Self::common(this), descriptor),
            JSGraph::heap_constant_no_hole(
                Self::jsgraph(this),
                Handle::<HeapObject>::from_handle::<Code>(callable.code()),
            ),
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
        let if_exception = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_exception(Self::common(this)),
            e_receiverisrunning,
            if_receiverisrunning,
        );
        let mut e_exception = if_exception;
        if_receiverisrunning = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_success(Self::common(this)),
            if_receiverisrunning,
        );
        e_exception = TFGraph::new_node_node_node_node_16(
            Self::graph(this),
            SimplifiedOperatorBuilder::store_field(
                Self::simplified(this),
                &AccessBuilder::for_js_generator_object_continuation(),
                true,
            ),
            receiver,
            closed,
            e_exception,
            if_exception,
        );
        let mut on_exception: *mut Node = std::ptr::null_mut::<Node>();
        if NodeProperties::is_exceptional_call(node, &raw mut on_exception) {
            // Replace the original exception handler with our new exception path.
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                on_exception,
                if_exception,
                e_exception,
                if_exception,
            );
        } else {
            // We must physically rethrow the exception.
            e_exception = TFGraph::new_node_node_frame_state(
                Self::graph(this),
                JSOperatorBuilder::call_runtime_with_arity(
                    Self::javascript(this),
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
            let throw_node = TFGraph::new_node_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::throw(Self::common(this)),
                rethrow,
                rethrow,
            );
            AdvancedReducer::merge_control_to_end(
                this as *mut AdvancedReducer,
                Self::graph(this),
                Self::common(this),
                throw_node,
            );
        }
        // The generator could have returned or yielded. JSResumeGenerator returns the
        // yielded value. Check the generator's state again to see if it's executing
        // (meaning it naturally returned).
        e_receiverisrunning = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            SimplifiedOperatorBuilder::load_field(
                Self::simplified(this),
                &AccessBuilder::for_js_generator_object_continuation(),
            ),
            receiver,
            e_receiverisrunning,
            if_receiverisrunning,
        );
        let result_continuation = e_receiverisrunning;
        let check_returned = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
            result_continuation,
            executing,
        );
        let branch_returned = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::False, BranchSemantics::Unspecified),
            check_returned,
            if_receiverisrunning,
        );
        let if_final_return = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_true(Self::common(this)),
            branch_returned,
        );
        let if_yielded = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            branch_returned,
        );
        // If it returned, close it.
        let mut e_final_return = TFGraph::new_node_node_node_node_16(
            Self::graph(this),
            SimplifiedOperatorBuilder::store_field(
                Self::simplified(this),
                &AccessBuilder::for_js_generator_object_continuation(),
                true,
            ),
            receiver,
            closed,
            e_receiverisrunning,
            if_final_return,
        );
        // Wrap the returned value in an IterResult object: {value: result, done:
        // true}
        e_final_return = TFGraph::new_node_t_node_node_node::<True>(
            Self::graph(this),
            JSOperatorBuilder::create_iter_result_object(Self::javascript(this)),
            result,
            JSGraph::true_constant(Self::jsgraph(this)),
            context,
            e_final_return,
        );
        let v_final_return = e_final_return;
        // If it yielded, the value is already wrapped by the generator.
        let v_yielded = result;
        let e_yielded = e_receiverisrunning;
        // Merge the returned and yielded paths.
        let control_after_resume = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::merge(Self::common(this), 2),
            if_final_return,
            if_yielded,
        );
        let e_after_resume = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            CommonOperatorBuilder::effect_phi(Self::common(this), 2),
            e_final_return,
            e_yielded,
            control_after_resume,
        );
        let v_after_resume = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Tagged, 2),
            v_final_return,
            v_yielded,
            control_after_resume,
        );
        // Merge the originally closed path and the running path.
        Control::assign(
            &raw mut control,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::merge(Self::common(this), 2),
                if_receiverisclosed,
                control_after_resume,
            ),
        );
        Effect::assign(
            &raw mut effect,
            TFGraph::new_node_node_control_node(
                Self::graph(this),
                CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                e_receiverisclosed,
                e_after_resume,
                control,
            ),
        );
        let final_value = TFGraph::new_node_node_control_node(
            Self::graph(this),
            CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Tagged, 2),
            v_receiverisclosed,
            v_after_resume,
            control,
        );
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            final_value,
            effect.base.to_node_ptr(),
            control.base.to_node_ptr(),
        );
        AdvancedReducer::replace(final_value)
    }

    /// https://tc39.es/ecma262/#sec-%arrayiteratorprototype%.next
    pub unsafe fn reduce_array_iterator_prototype_next(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
        let iterator = JSCallNodeBaseVtable::<997>::receiver(&raw const n).to_node_ptr();
        let context = n.base.base.context().to_node_ptr();
        let mut effect = n.base.base.effect();
        let mut control = n.base.base.control();
        if !matches!(CallParameters::speculation_mode(p), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        if !matches!(Node::opcode(iterator), IrOpcodeValue::JSCreateArrayIterator) {
            return Reducer::no_change();
        }
        let iteration_kind = (*create_array_iterator_parameters_of(Node::op(iterator))).kind();
        let iterated_object = NodeProperties::get_value_input(iterator, 0);
        let iterator_effect = Effect::new(NodeProperties::get_effect_input(iterator, 0));
        rt::object!(inference = MapInference::construct(Self::broker(this), iterated_object, iterator_effect));
        if !MapInference::have_maps(inference) {
            return Reducer::no_change();
        }
        let iterated_object_maps = MapInference::get_maps(inference);
        // Check that various {iterated_object_maps} have compatible elements kinds.
        let mut elements_kind = MapRef::elements_kind(&(*iterated_object_maps).index(0));
        if is_typed_array_elements_kind(elements_kind) {
            // TurboFan doesn't support loading from BigInt typed arrays yet.
            if matches!(elements_kind, ElementsKind::BIGUINT64_ELEMENTS | ElementsKind::BIGINT64_ELEMENTS) {
                return MapInference::no_change(inference);
            }
            let mut begin = ZoneCompactSet::<MapRef>::begin(iterated_object_maps);
            let end = ZoneCompactSet::<MapRef>::end(iterated_object_maps);
            while begin.ne(end) {
                let iterated_object_map = begin.deref();
                if MapRef::instance_type(&raw const iterated_object_map) == instance_types::JS_DETACHED_TYPED_ARRAY_TYPE
                {
                    return MapInference::no_change(inference);
                }
                if MapRef::elements_kind(&raw const iterated_object_map) != elements_kind {
                    return MapInference::no_change(inference);
                }
                ZoneCompactSetConstIterator::inc(&raw mut begin);
            }
        } else if !can_inline_array_iterating_builtin(Self::broker(this), iterated_object_maps, &raw mut elements_kind)
        {
            return MapInference::no_change(inference);
        }
        if is_holey_elements_kind(elements_kind)
            && !CompilationDependencies::depend_on_no_elements_protector(Self::dependencies(this))
        {
            return MapInference::no_change(inference);
        }
        // Since the map inference was done relative to {iterator_effect} rather than
        // {effect}, we need to guard the use of the map(s) even when the inference
        // was reliable.
        MapInference::insert_map_checks(
            inference,
            Self::jsgraph(this),
            &raw mut effect,
            control,
            CallParameters::feedback(p),
        );
        if is_typed_array_elements_kind(elements_kind) {
            // See if we can skip the detaching check.
            if !CompilationDependencies::depend_on_array_buffer_detaching_protector(Self::dependencies(this)) {
                // Bail out if the {iterated_object}s JSArrayBuffer was detached.
                let buffer = Effect::assign(
                    &raw mut effect,
                    TFGraph::new_node_effect_node_control(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::load_field(
                            Self::simplified(this),
                            &AccessBuilder::for_js_array_buffer_view_buffer(),
                        ),
                        iterated_object,
                        effect,
                        control,
                    ),
                );
                let buffer_bit_field = Effect::assign(
                    &raw mut effect,
                    TFGraph::new_node_effect_node_control(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::load_field(
                            Self::simplified(this),
                            &AccessBuilder::for_js_array_buffer_bit_field(),
                        ),
                        buffer,
                        effect,
                        control,
                    ),
                );
                let check = TFGraph::new_node::<Union<Smi, HeapNumber>>(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
                    TFGraph::new_node_node_operator_node(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::number_bitwise_and(Self::simplified(this)),
                        buffer_bit_field,
                        JSGraph::constant_no_hole(Self::jsgraph(this), BitFieldBool2U32::MASK_BOOL as f64),
                    ),
                    JSGraph::zero_constant(Self::jsgraph(this)),
                );
                Effect::assign(
                    &raw mut effect,
                    TFGraph::new_node_effect_node_control(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::check_if(
                            Self::simplified(this),
                            DeoptimizeReason::ArrayBufferWasDetached,
                            CallParameters::feedback(p),
                        ),
                        check,
                        effect,
                        control,
                    ),
                );
            }
        }
        // Load the [[next_index]] from the {iterator} and leverage the fact
        // that we definitely know that it's in Unsigned32 range since the
        // {iterated_object} is either a JSArray or a JSTypedArray. For the
        // latter case we even know that it's a Smi in unsigned_small range.
        let mut index_access = AccessBuilder::for_js_array_iterator_next_index();
        if !is_typed_array_elements_kind(elements_kind) {
            index_access.type_ = (*TypeCache::get()).js_array_length_type;
        }
        let mut index = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_effect_node_control(
                Self::graph(this),
                SimplifiedOperatorBuilder::load_field(Self::simplified(this), &raw const index_access),
                iterator,
                effect,
                control,
            ),
        );
        // Load the elements of the {iterated_object}. While it feels
        // counter-intuitive to place the elements pointer load before
        // the condition below, as it might not be needed (if the {index}
        // is out of bounds for the {iterated_object}), it's better this
        // way as it allows the LoadElimination to eliminate redundant
        // reloads of the elements pointer.
        let elements = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_effect_node_control(
                Self::graph(this),
                SimplifiedOperatorBuilder::load_field(Self::simplified(this), &AccessBuilder::for_js_object_elements()),
                iterated_object,
                effect,
                control,
            ),
        );
        // Load the length of the {iterated_object}. Due to the map checks we
        // already know something about the length here, which we can leverage
        // to generate Word32 operations below without additional checking.
        let length: *mut Node = if is_typed_array_elements_kind(elements_kind) {
            let byte_length = Effect::assign(
                &raw mut effect,
                TFGraph::new_node_effect_node_control(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::load_field(
                        Self::simplified(this),
                        &AccessBuilder::for_js_typed_array_byte_length(),
                    ),
                    iterated_object,
                    effect,
                    control,
                ),
            );
            let byte_length_shifted = TFGraph::new_node_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::word_shr(MachineGraph::machine(Self::jsgraph(this) as *const MachineGraph)),
                byte_length,
                MachineGraph::uint_ptr_constant(
                    Self::jsgraph(this) as *mut MachineGraph,
                    elements_kind_to_shift_size(elements_kind) as usize,
                ),
            );
            TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::exit_machine_graph(
                    Self::common(this),
                    MachineType::PointerRepresentation(),
                    (*TypeCache::get()).js_typed_array_length_type,
                ),
                byte_length_shifted,
            )
        } else {
            Effect::assign(
                &raw mut effect,
                TFGraph::new_node_effect_node_control(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::load_field(
                        Self::simplified(this),
                        &AccessBuilder::for_js_array_length_with_elements_kind(elements_kind),
                    ),
                    iterated_object,
                    effect,
                    control,
                ),
            )
        };
        // Check whether {index} is within the valid range for the {iterated_object}.
        let check = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_less_than(Self::simplified(this)),
            index,
            length,
        );
        let branch = TFGraph::new_node_control_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        let mut etrue = effect.base.to_node_ptr();
        let if_true = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_true(Self::common(this)),
            branch,
        );
        // This extra check exists to refine the type of {index} but also to break
        // an exploitation technique that abuses typer mismatches.
        if FlagValues::TURBO_TYPER_HARDENING.to_bool() {
            etrue = TFGraph::new_node_node_node_node_16(
                Self::graph(this),
                SimplifiedOperatorBuilder::check_bounds(
                    Self::simplified(this),
                    CallParameters::feedback(p),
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
        let done_true = JSGraph::false_constant(Self::jsgraph(this)).to_node_ptr();
        let mut value_true: *mut Node;
        if matches!(iteration_kind, IterationKind::Keys) {
            // Just return the {index}.
            value_true = index;
        } else {
            if is_typed_array_elements_kind(elements_kind) {
                etrue = TFGraph::new_node_node_node_operator_3(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::load_field(
                        Self::simplified(this),
                        &AccessBuilder::for_js_typed_array_base_pointer(),
                    ),
                    iterated_object,
                    etrue,
                    if_true,
                );
                let base_ptr = etrue;
                etrue = TFGraph::new_node_node_node_operator_3(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::load_field(
                        Self::simplified(this),
                        &AccessBuilder::for_js_typed_array_external_pointer(),
                    ),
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
                etrue = TFGraph::new_node_node_node_operator_3(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::load_field(
                        Self::simplified(this),
                        &AccessBuilder::for_js_array_buffer_view_buffer(),
                    ),
                    iterated_object,
                    etrue,
                    if_true,
                );
                let buffer = etrue;
                etrue = TFGraph::new_node_node_node_node_14(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::load_typed_element(Self::simplified(this), &raw const array_type),
                    buffer,
                    base_ptr,
                    external_ptr,
                    index,
                    etrue,
                    if_true,
                );
                value_true = etrue;
            } else {
                etrue = TFGraph::new_node_node_node_node_16(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::load_element(
                        Self::simplified(this),
                        &AccessBuilder::for_fixed_array_element_with_kind(elements_kind),
                    ),
                    elements,
                    index,
                    etrue,
                    if_true,
                );
                value_true = etrue;
                // Convert hole to undefined if needed.
                if is_holey_elements_kind(elements_kind) {
                    value_true = Self::convert_hole_to_undefined(this, value_true, elements_kind);
                }
            }
            if matches!(iteration_kind, IterationKind::Entries) {
                // Allocate elements for key/value pair
                etrue = TFGraph::new_node_node_node_node_16(
                    Self::graph(this),
                    JSOperatorBuilder::create_key_value_array(Self::javascript(this)),
                    index,
                    value_true,
                    context,
                    etrue,
                );
                value_true = etrue;
            }
        }
        // Increment the [[next_index]] field in the {iterator}. The TypeGuards
        // above guarantee that the {next_index} is in the unsigned_small range.
        let next_index = TFGraph::new_node::<Union<Smi, HeapNumber>>(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_add(Self::simplified(this)),
            index,
            JSGraph::one_constant(Self::jsgraph(this)),
        );
        etrue = TFGraph::new_node_node_node_node_16(
            Self::graph(this),
            SimplifiedOperatorBuilder::store_field(Self::simplified(this), &raw const index_access, true),
            iterator,
            next_index,
            etrue,
            if_true,
        );
        let mut efalse = effect.base.to_node_ptr();
        let if_false = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            branch,
        );
        // iterator.[[next_index]] >= array.length, stop iterating.
        let done_false = JSGraph::true_constant(Self::jsgraph(this)).to_node_ptr();
        let value_false = JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr();
        // Mark the {iterator} as exhausted by setting the [[next_index]] to a
        // value that will never pass the length check again (aka the maximum
        // value possible for the specific iterated object). Note that this is
        // different from what the specification says, which is changing the
        // [[IteratedObject]] field to undefined, but that makes it difficult
        // to eliminate the map checks and "length" accesses in for..of loops.
        let end_index = JSGraph::constant_no_hole(Self::jsgraph(this), Type::max(&raw const index_access.type_));
        efalse = TFGraph::new_node_node_node_node_16(
            Self::graph(this),
            SimplifiedOperatorBuilder::store_field(Self::simplified(this), &raw const index_access, true),
            iterator,
            end_index,
            efalse,
            if_false,
        );
        Control::assign(
            &raw mut control,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::merge(Self::common(this), 2),
                if_true,
                if_false,
            ),
        );
        Effect::assign(
            &raw mut effect,
            TFGraph::new_node_node_control_node(
                Self::graph(this),
                CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                etrue,
                efalse,
                control,
            ),
        );
        let mut value = TFGraph::new_node_node_control_node(
            Self::graph(this),
            CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Tagged, 2),
            value_true,
            value_false,
            control,
        );
        let done = TFGraph::new_node_node_control_node(
            Self::graph(this),
            CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Tagged, 2),
            done_true,
            done_false,
            control,
        );
        // Create IteratorResult object.
        value = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_node_node_effect_4(
                Self::graph(this),
                JSOperatorBuilder::create_iter_result_object(Self::javascript(this)),
                value,
                done,
                context,
                effect,
            ),
        );
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            value,
            effect.base.to_node_ptr(),
            control.base.to_node_ptr(),
        );
        AdvancedReducer::replace(value)
    }

    /// ES6 section 21.1.3.2 String.prototype.charCodeAt ( pos )
    pub unsafe fn reduce_string_prototype_string_char_code_at(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
        if !matches!(CallParameters::speculation_mode(p), SpeculationMode::AllowSpeculation)
            && !matches!(CallParameters::speculation_mode(p), SpeculationMode::DisallowBoundsCheckSpeculation)
        {
            return Reducer::no_change();
        }
        rt::object!(
            a = JSCallReducerAssembler::construct(
                this,
                node,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>()
            )
        );
        let subgraph =
            JSCallReducerAssembler::reduce_string_prototype_char_code_at(a, CallParameters::speculation_mode(p))
                .to_node_ptr();
        Self::replace_with_subgraph(this, a, subgraph)
    }

    /// ES6 section 21.1.3.3 String.prototype.codePointAt ( pos )
    pub unsafe fn reduce_string_prototype_string_code_point_at(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
        if !matches!(CallParameters::speculation_mode(p), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        let mut receiver = JSCallNodeBaseVtable::<997>::receiver(&raw const n).to_node_ptr();
        let mut index = get_argument_or_zero_if_undefined(&raw const n, 0, Self::jsgraph(this));
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        // Ensure that the {receiver} is actually a String.
        receiver = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_effect_node_control(
                Self::graph(this),
                SimplifiedOperatorBuilder::check_string(Self::simplified(this), CallParameters::feedback(p)),
                receiver,
                effect,
                control,
            ),
        );
        // Determine the {receiver} length.
        let receiver_length = TFGraph::new_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::string_length(Self::simplified(this)),
            receiver,
        );
        // TODO(olivf): Support SpeculationMode::kOutOfBands.
        // Check that the {index} is within range.
        index = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_node_effect(
                Self::graph(this),
                SimplifiedOperatorBuilder::check_bounds(
                    Self::simplified(this),
                    CallParameters::feedback(p),
                    FlagsBytecodeGraphBuilderFlag::new_3(),
                ),
                index,
                receiver_length,
                effect,
                control,
            ),
        );
        // Return the character from the {receiver} as single character string.
        let value = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_node_effect(
                Self::graph(this),
                SimplifiedOperatorBuilder::string_code_point_at(Self::simplified(this)),
                receiver,
                index,
                effect,
                control,
            ),
        );
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            value,
            effect.base.to_node_ptr(),
            control.base.to_node_ptr(),
        );
        AdvancedReducer::replace(value)
    }

    /// ES section 21.1.3.20
    /// String.prototype.startsWith ( searchString [ , position ] )
    pub unsafe fn reduce_string_prototype_starts_with(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
        if !matches!(CallParameters::speculation_mode(p), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        let search_element = JSCallOrConstructNode::argument_or_undefined(&raw const n.base, 0, Self::jsgraph(this));
        // Here are three conditions:
        // First, If search_element is definitely not a string, we make no change.
        // Second, If search_element is definitely a string and its length is less
        // or equal than max inline matching sequence threshold, we could inline
        // the entire matching sequence.
        // Third, we try to inline, and have a runtime deopt if search_element is
        // not a string.
        let search_element_matcher = HeapObjectMatcherImpl::new(search_element.to_node_ptr());
        if ValueMatcherHeapObject::has_resolved_value(&raw const search_element_matcher.base) {
            let target_ref = HeapObjectMatcherImpl::ref_(&raw const search_element_matcher, Self::broker(this)).base;
            if !ObjectRef::is_string(&raw const target_ref) {
                return Reducer::no_change();
            }
            let search_element_string = ObjectRef::as_string(&raw const target_ref);
            if !StringRef::is_content_accessible(&raw const search_element_string) {
                return Reducer::no_change();
            }
            let length = StringRef::length(&raw const search_element_string) as i32;
            // If search_element's length is less or equal than
            // MAX_INLINE_MATCH_SEQUENCE, we inline the entire
            // matching sequence.
            if length <= Self::MAX_INLINE_MATCH_SEQUENCE {
                rt::object!(
                    a = JSCallReducerAssembler::construct(
                        this,
                        node,
                        std::ptr::null_mut::<Node>(),
                        std::ptr::null_mut::<Node>()
                    )
                );
                let subgraph = JSCallReducerAssembler::reduce_string_prototype_starts_with_with_search_element_string(
                    a,
                    search_element_string,
                )
                .to_node_ptr();
                return Self::replace_with_subgraph(this, a, subgraph);
            }
        }
        rt::object!(
            a = JSCallReducerAssembler::construct(
                this,
                node,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>()
            )
        );
        let subgraph = JSCallReducerAssembler::reduce_string_prototype_starts_with(a).to_node_ptr();
        Self::replace_with_subgraph(this, a, subgraph)
    }

    /// ES section 21.1.3.7
    /// String.prototype.endsWith(searchString [, endPosition])
    pub unsafe fn reduce_string_prototype_ends_with(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
        if !matches!(CallParameters::speculation_mode(p), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        let search_element = JSCallOrConstructNode::argument_or_undefined(&raw const n.base, 0, Self::jsgraph(this));
        // Here are three conditions:
        // First, If search_element is definitely not a string, we make no change.
        // Second, If search_element is definitely a string and its length is less
        // or equal than max inline matching sequence threshold, we could inline
        // the entire matching sequence.
        // Third, we try to inline, and have a runtime deopt if search_element is
        // not a string.
        let search_element_matcher = HeapObjectMatcherImpl::new(search_element.to_node_ptr());
        if ValueMatcherHeapObject::has_resolved_value(&raw const search_element_matcher.base) {
            let target_ref = HeapObjectMatcherImpl::ref_(&raw const search_element_matcher, Self::broker(this)).base;
            if !ObjectRef::is_string(&raw const target_ref) {
                return Reducer::no_change();
            }
            let search_element_string = ObjectRef::as_string(&raw const target_ref);
            if !StringRef::is_content_accessible(&raw const search_element_string) {
                return Reducer::no_change();
            }
            let length = StringRef::length(&raw const search_element_string) as i32;
            // If search_element's length is less or equal than
            // MAX_INLINE_MATCH_SEQUENCE, we inline the entire
            // matching sequence.
            if length <= Self::MAX_INLINE_MATCH_SEQUENCE {
                rt::object!(
                    a = JSCallReducerAssembler::construct(
                        this,
                        node,
                        std::ptr::null_mut::<Node>(),
                        std::ptr::null_mut::<Node>()
                    )
                );
                let subgraph = JSCallReducerAssembler::reduce_string_prototype_ends_with_with_search_element_string(
                    a,
                    search_element_string,
                )
                .to_node_ptr();
                return Self::replace_with_subgraph(this, a, subgraph);
            }
        }
        rt::object!(
            a = JSCallReducerAssembler::construct(
                this,
                node,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>()
            )
        );
        let subgraph = JSCallReducerAssembler::reduce_string_prototype_ends_with(a).to_node_ptr();
        Self::replace_with_subgraph(this, a, subgraph)
    }

    /// ES section 21.1.3.1 String.prototype.charAt ( pos )
    pub unsafe fn reduce_string_prototype_char_at(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
        if !matches!(CallParameters::speculation_mode(p), SpeculationMode::AllowSpeculation)
            && !matches!(CallParameters::speculation_mode(p), SpeculationMode::DisallowBoundsCheckSpeculation)
        {
            return Reducer::no_change();
        }
        let receiver = JSCallNodeBaseVtable::<997>::receiver(&raw const n).to_node_ptr();
        let index = JSCallOrConstructNode::argument_or(
            &raw const n.base,
            0,
            TNode::<Object>::from_t_node_number(JSGraph::zero_constant(Self::jsgraph(this))),
        )
        .to_node_ptr();
        // Attempt to constant fold the operation when we know
        // that receiver is a string and index is a number.
        let receiver_matcher = HeapObjectMatcherImpl::new(receiver);
        let index_matcher = FloatMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::new(index);
        if ValueMatcherHeapObject::has_resolved_value(&raw const receiver_matcher.base) {
            let receiver_ref = HeapObjectMatcherImpl::ref_(&raw const receiver_matcher, Self::broker(this));
            if !ObjectRef::is_string(&raw const receiver_ref.base) {
                return Reducer::no_change();
            }
            let receiver_string = ObjectRef::as_string(&raw const receiver_ref.base);
            let is_content_accessible = StringRef::is_content_accessible(&raw const receiver_string);
            let is_integer_in_max_range =
                FloatMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::is_integer(&raw const index_matcher)
                    && FloatMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::is_in_range(
                        &raw const index_matcher,
                        &0.0,
                        &(JSObject::MAX_ELEMENT_INDEX as f64),
                    );
            if is_content_accessible && is_integer_in_max_range {
                rt::object!(
                    a = JSCallReducerAssembler::construct(
                        this,
                        node,
                        std::ptr::null_mut::<Node>(),
                        std::ptr::null_mut::<Node>()
                    )
                );
                let subgraph = JSCallReducerAssembler::reduce_string_prototype_char_at_string_ref(
                    a,
                    receiver_string,
                    rt::f64_to_u32(*ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::resolved_value(
                        &raw const index_matcher.base,
                    )),
                )
                .to_node_ptr();
                return Self::replace_with_subgraph(this, a, subgraph);
            }
        }
        rt::object!(
            a = JSCallReducerAssembler::construct(
                this,
                node,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>()
            )
        );
        let subgraph = JSCallReducerAssembler::reduce_string_prototype_char_at(a, CallParameters::speculation_mode(p))
            .to_node_ptr();
        Self::replace_with_subgraph(this, a, subgraph)
    }

    pub unsafe fn reduce_string_prototype_to_lower_case_intl(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
        if !matches!(CallParameters::speculation_mode(p), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        let frame_state = n.base.base.frame_state();
        let receiver = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_effect_t_node_control::<Object>(
                Self::graph(this),
                SimplifiedOperatorBuilder::check_string(Self::simplified(this), CallParameters::feedback(p)),
                JSCallNodeBaseVtable::<997>::receiver(&raw const n),
                effect,
                control,
            ),
        );
        Node::replace_input(node, 0, receiver);
        Node::replace_input(node, 1, frame_state.base.base.to_node_ptr());
        Node::replace_input(node, 2, n.base.base.context().to_node_ptr());
        Node::replace_input(node, 3, effect.base.to_node_ptr());
        Node::replace_input(node, 4, control.base.to_node_ptr());
        Node::trim_input_count(node, 5);
        NodeProperties::change_op(node, SimplifiedOperatorBuilder::string_to_lower_case_intl(Self::simplified(this)));
        Reducer::changed(node)
    }

    pub unsafe fn reduce_string_prototype_to_upper_case_intl(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
        if !matches!(CallParameters::speculation_mode(p), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        let frame_state = n.base.base.frame_state();
        let receiver = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_effect_t_node_control::<Object>(
                Self::graph(this),
                SimplifiedOperatorBuilder::check_string(Self::simplified(this), CallParameters::feedback(p)),
                JSCallNodeBaseVtable::<997>::receiver(&raw const n),
                effect,
                control,
            ),
        );
        Node::replace_input(node, 0, receiver);
        Node::replace_input(node, 1, frame_state.base.base.to_node_ptr());
        Node::replace_input(node, 2, n.base.base.context().to_node_ptr());
        Node::replace_input(node, 3, effect.base.to_node_ptr());
        Node::replace_input(node, 4, control.base.to_node_ptr());
        Node::trim_input_count(node, 5);
        NodeProperties::change_op(node, SimplifiedOperatorBuilder::string_to_upper_case_intl(Self::simplified(this)));
        Reducer::changed(node)
    }

    /// https://tc39.es/ecma262/#sec-string.fromcharcode
    pub unsafe fn reduce_string_from_char_code(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
        if !matches!(CallParameters::speculation_mode(p), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        if JSCallNodeBaseVtable::<997>::argument_count(&raw const n) == 1 {
            let mut effect = n.base.base.effect();
            let control = n.base.base.control();
            let mut input = JSCallOrConstructNode::argument(&raw const n.base, 0).to_node_ptr();
            input = Effect::assign(
                &raw mut effect,
                TFGraph::new_node_effect_node_control(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::speculative_to_number(
                        Self::simplified(this),
                        NumberOperationHint::NumberOrOddball,
                        CallParameters::feedback(p),
                    ),
                    input,
                    effect,
                    control,
                ),
            );
            let value = TFGraph::new_node_operator_node(
                Self::graph(this),
                SimplifiedOperatorBuilder::string_from_single_char_code(Self::simplified(this)),
                input,
            );
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                value,
                effect.base.to_node_ptr(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::replace(value);
        }
        Reducer::no_change()
    }

    /// https://tc39.es/ecma262/#sec-string.fromcodepoint
    pub unsafe fn reduce_string_from_code_point(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
        if !matches!(CallParameters::speculation_mode(p), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        if JSCallNodeBaseVtable::<997>::argument_count(&raw const n) != 1 {
            return Reducer::no_change();
        }
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        let mut input = JSCallOrConstructNode::argument(&raw const n.base, 0).to_node_ptr();
        input = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_node_effect(
                Self::graph(this),
                SimplifiedOperatorBuilder::check_bounds(
                    Self::simplified(this),
                    CallParameters::feedback(p),
                    FlagsBytecodeGraphBuilderFlag::from_flag(check_bounds_flag::CONVERT_STRING_AND_MINUS_ZERO),
                ),
                input,
                JSGraph::constant_no_hole(Self::jsgraph(this), (0x10FFFFi32 + 1) as f64),
                effect,
                control,
            ),
        );
        let value = TFGraph::new_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::string_from_single_code_point(Self::simplified(this)),
            input,
        );
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            value,
            effect.base.to_node_ptr(),
            std::ptr::null_mut::<Node>(),
        );
        AdvancedReducer::replace(value)
    }

    pub unsafe fn reduce_string_prototype_iterator(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
        if !matches!(CallParameters::speculation_mode(p), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        effect = TFGraph::new_node_node_node_operator::<Object>(
            Self::graph(this),
            SimplifiedOperatorBuilder::check_string(Self::simplified(this), CallParameters::feedback(p)),
            JSCallNodeBaseVtable::<997>::receiver(&raw const n),
            effect,
            control,
        );
        let receiver = effect;
        effect = TFGraph::new_node_t_node_node_operator::<Union<Smi, HeapNumber>>(
            Self::graph(this),
            JSOperatorBuilder::create_string_iterator(Self::javascript(this)),
            receiver,
            JSGraph::no_context_constant(Self::jsgraph(this)),
            effect,
        );
        let iterator = effect;
        AdvancedReducer::replace_with_value(this as *mut AdvancedReducer, node, iterator, effect, control);
        AdvancedReducer::replace(iterator)
    }

    pub unsafe fn reduce_string_prototype_locale_compare_intl(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        // Signature: receiver.localeCompare(compareString, locales, options)
        if JSCallNodeBaseVtable::<997>::argument_count(&raw const n) < 1
            || JSCallNodeBaseVtable::<997>::argument_count(&raw const n) > 3
        {
            return Reducer::no_change();
        }
        let m = HeapObjectMatcherImpl::new(
            JSCallOrConstructNode::argument_or_undefined(&raw const n.base, 1, Self::jsgraph(this)).to_node_ptr(),
        );
        if !ValueMatcherHeapObject::has_resolved_value(&raw const m.base) {
            return Reducer::no_change();
        }
        let locales: DirectHandle<Object> = if HeapObjectMatcherImpl::is(
            &raw const m,
            &Handle::<HeapObject>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
                Self::factory(this) as *mut FactoryBase<Factory>,
            )),
        ) {
            DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                Self::factory(this) as *mut FactoryBase<Factory>
            ))
        } else {
            let ref_ = HeapObjectMatcherImpl::ref_(&raw const m, Self::broker(this)).base;
            if !ObjectRef::is_string(&raw const ref_) {
                return Reducer::no_change();
            }
            let mut sref = ObjectRef::as_string(&raw const ref_);
            let mut maybe_locales = StringRef::object_if_content_accessible(&raw mut sref, Self::broker(this));
            if maybe_locales.to_bool() {
                DirectHandle::<Object>::from_handle_string(*optional::<Handle<String>>::deref_mut(
                    &raw mut maybe_locales,
                ))
            } else {
                return Reducer::no_change();
            }
        };
        let options = JSCallOrConstructNode::argument_or_undefined(&raw const n.base, 2, Self::jsgraph(this));
        let m = HeapObjectMatcherImpl::new(options.to_node_ptr());
        if !HeapObjectMatcherImpl::is(
            &raw const m,
            &Handle::<HeapObject>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
                Self::factory(this) as *mut FactoryBase<Factory>,
            )),
        ) {
            return Reducer::no_change();
        }
        if !matches!(
            Intl::compare_strings_options_for::<LocalIsolate>(
                JSHeapBroker::local_isolate_or_isolate(Self::broker(this)),
                locales,
                DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(Self::factory(
                    this
                )
                    as *mut FactoryBase<Factory>))
            ),
            CompareStringsOptions::TryFastPath
        ) {
            return Reducer::no_change();
        }
        // Reshape the js_call's value inputs to match StringLocaleCompareIntl's
        // input layout (target, receiver, compareString, locales, context,
        // frame_state), then swap the operator in place. In-place rewrite
        // preserves any if_exception edge attached to the js_call.
        Node::remove_input(node, JSCallOrConstructNode::feedback_vector_index(&raw const n.base));
        if JSCallNodeBaseVtable::<997>::argument_count(&raw const n) == 3 {
            Node::remove_input(node, JSCallOrConstructNode::argument_index(2)); // drop options
        } else if JSCallNodeBaseVtable::<997>::argument_count(&raw const n) == 1 {
            Node::insert_input(
                node,
                TFGraph::zone(Self::graph(this)),
                JSCallOrConstructNode::last_argument_index(&raw const n.base).wrapping_add(1),
                JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr(),
            ); // pad locales
        }
        NodeProperties::change_op(node, SimplifiedOperatorBuilder::string_locale_compare_intl(Self::simplified(this)));
        Reducer::changed(node)
    }

    pub unsafe fn reduce_string_iterator_prototype_next(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let receiver = JSCallNodeBaseVtable::<997>::receiver(&raw const n).to_node_ptr();
        let mut effect = n.base.base.effect();
        let mut control = n.base.base.control();
        let context = n.base.base.context().to_node_ptr();
        rt::object!(inference = MapInference::construct(Self::broker(this), receiver, effect));
        if !MapInference::have_maps(inference)
            || !MapInference::all_of_instance_types_are(inference, instance_types::JS_STRING_ITERATOR_TYPE)
        {
            return Reducer::no_change();
        }
        let string = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_effect_node_control(
                Self::graph(this),
                SimplifiedOperatorBuilder::load_field(
                    Self::simplified(this),
                    &AccessBuilder::for_js_string_iterator_string(),
                ),
                receiver,
                effect,
                control,
            ),
        );
        let mut index = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_effect_node_control(
                Self::graph(this),
                SimplifiedOperatorBuilder::load_field(
                    Self::simplified(this),
                    &AccessBuilder::for_js_string_iterator_index(),
                ),
                receiver,
                effect,
                control,
            ),
        );
        let length = TFGraph::new_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::string_length(Self::simplified(this)),
            string,
        );
        // branch0: if (index < length)
        let check0 = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_less_than(Self::simplified(this)),
            index,
            length,
        );
        let branch0 = TFGraph::new_node_control_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::None, BranchSemantics::Unspecified),
            check0,
            control,
        );
        let mut etrue0 = effect.base.to_node_ptr();
        let if_true0 = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_true(Self::common(this)),
            branch0,
        );
        let done_true = JSGraph::false_constant(Self::jsgraph(this)).to_node_ptr();
        etrue0 = TFGraph::new_node_node_node_node_16(
            Self::graph(this),
            SimplifiedOperatorBuilder::string_from_code_point_at(Self::simplified(this)),
            string,
            index,
            etrue0,
            if_true0,
        );
        let vtrue0 = etrue0;
        // Update iterator.[[next_index]]
        let char_length = TFGraph::new_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::string_length(Self::simplified(this)),
            vtrue0,
        );
        index = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_add(Self::simplified(this)),
            index,
            char_length,
        );
        etrue0 = TFGraph::new_node_node_node_node_16(
            Self::graph(this),
            SimplifiedOperatorBuilder::store_field(
                Self::simplified(this),
                &AccessBuilder::for_js_string_iterator_index(),
                true,
            ),
            receiver,
            index,
            etrue0,
            if_true0,
        );
        let if_false0 = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            branch0,
        );
        let vfalse0 = JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr();
        let done_false = JSGraph::true_constant(Self::jsgraph(this)).to_node_ptr();
        Control::assign(
            &raw mut control,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::merge(Self::common(this), 2),
                if_true0,
                if_false0,
            ),
        );
        Effect::assign(
            &raw mut effect,
            TFGraph::new_node_effect_node_control(
                Self::graph(this),
                CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                etrue0,
                effect,
                control,
            ),
        );
        let mut value = TFGraph::new_node_node_control_node(
            Self::graph(this),
            CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Tagged, 2),
            vtrue0,
            vfalse0,
            control,
        );
        let done = TFGraph::new_node_node_control_node(
            Self::graph(this),
            CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Tagged, 2),
            done_true,
            done_false,
            control,
        );
        value = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_node_node_effect_4(
                Self::graph(this),
                JSOperatorBuilder::create_iter_result_object(Self::javascript(this)),
                value,
                done,
                context,
                effect,
            ),
        );
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            value,
            effect.base.to_node_ptr(),
            control.base.to_node_ptr(),
        );
        AdvancedReducer::replace(value)
    }

    /// https://tc39.es/ecma262/#sec-string.prototype.concat
    pub unsafe fn reduce_string_prototype_concat(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
        let parameter_count = JSCallNodeBaseVtable::<997>::argument_count(&raw const n);
        if parameter_count > 1 {
            return Reducer::no_change();
        }
        if !matches!(CallParameters::speculation_mode(p), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        let receiver = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_effect_t_node_control::<Object>(
                Self::graph(this),
                SimplifiedOperatorBuilder::check_string(Self::simplified(this), CallParameters::feedback(p)),
                JSCallNodeBaseVtable::<997>::receiver(&raw const n),
                effect,
                control,
            ),
        );
        if parameter_count == 0 {
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                receiver,
                effect.base.to_node_ptr(),
                control.base.to_node_ptr(),
            );
            return AdvancedReducer::replace(receiver);
        }
        let argument = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_effect_t_node_control::<Object>(
                Self::graph(this),
                SimplifiedOperatorBuilder::check_string(Self::simplified(this), CallParameters::feedback(p)),
                JSCallOrConstructNode::argument(&raw const n.base, 0),
                effect,
                control,
            ),
        );
        let receiver_length = TFGraph::new_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::string_length(Self::simplified(this)),
            receiver,
        );
        let argument_length = TFGraph::new_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::string_length(Self::simplified(this)),
            argument,
        );
        let mut length = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_add(Self::simplified(this)),
            receiver_length,
            argument_length,
        );
        length = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_node_effect(
                Self::graph(this),
                SimplifiedOperatorBuilder::check_bounds(
                    Self::simplified(this),
                    CallParameters::feedback(p),
                    FlagsBytecodeGraphBuilderFlag::new_3(),
                ),
                length,
                JSGraph::constant_no_hole(Self::jsgraph(this), (String::MAX_LENGTH + 1) as f64),
                effect,
                control,
            ),
        );
        let value = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            SimplifiedOperatorBuilder::string_concat(Self::simplified(this)),
            length,
            receiver,
            argument,
        );
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            value,
            effect.base.to_node_ptr(),
            control.base.to_node_ptr(),
        );
        AdvancedReducer::replace(value)
    }
}

pub unsafe fn create_string_create_lazy_deopt_continuation_frame_state(
    graph: *mut JSGraph,
    shared: SharedFunctionInfoRef,
    target: *mut Node,
    context: *mut Node,
    outer_frame_state: *mut Node,
) -> FrameState {
    let receiver = JSGraph::tdz_hole_constant(graph).to_node_ptr();
    let mut stack_parameters: [*mut Node; 1] = [receiver];
    let stack_parameter_count = arraysize_2!(stack_parameters);
    create_java_script_builtin_continuation_frame_state(
        graph,
        shared,
        builtin::StringCreateLazyDeoptContinuation,
        target,
        context,
        &raw mut stack_parameters as *const *mut Node,
        stack_parameter_count,
        outer_frame_state,
        ContinuationFrameStateMode::LAZY,
    )
}

impl JSCallReducer {
    pub unsafe fn reduce_string_constructor(this: *mut Self, node: *mut Node, constructor: JSFunctionRef) -> Reduction {
        let n = JSConstructNodeBaseVtable::<1004>::new(node);
        if JSConstructNodeBaseVtable::<1004>::target(&raw const n).to_node_ptr()
            != JSConstructNodeBaseVtable::<1004>::new_target(&raw const n).to_node_ptr()
        {
            return Reducer::no_change();
        }
        let context = n.base.base.context().to_node_ptr();
        let mut frame_state = n.base.base.frame_state();
        let mut effect = n.base.base.effect();
        let mut control = n.base.base.control();
        let primitive_value: *mut Node;
        if JSConstructNodeBaseVtable::<1004>::argument_count(&raw const n) == 0 {
            primitive_value = JSGraph::empty_string_constant(Self::jsgraph(this)).to_node_ptr();
        } else {
            // Insert a construct stub frame into the chain of frame states. This will
            // reconstruct the proper frame when deoptimizing within the constructor.
            frame_state = create_construct_invoke_stub_frame_state(
                node,
                frame_state.base.base.to_node_ptr(),
                JSFunctionRef::shared(&raw const constructor, (*this).broker),
                context,
                Self::common(this),
                Self::graph(this),
            );
            // This continuation takes the newly created primitive string, and wraps it
            // in a string wrapper, matching create_string_wrapper.
            let continuation_frame_state = create_string_create_lazy_deopt_continuation_frame_state(
                Self::jsgraph(this),
                JSFunctionRef::shared(&raw const constructor, (*this).broker),
                JSConstructNodeBaseVtable::<1004>::target(&raw const n).to_node_ptr(),
                context,
                frame_state.base.base.to_node_ptr(),
            )
            .base
            .base
            .to_node_ptr();
            primitive_value = Effect::assign(
                &raw mut effect,
                Control::assign(
                    &raw mut control,
                    TFGraph::new_node_node_node_effect(
                        Self::graph(this),
                        JSOperatorBuilder::to_string(Self::javascript(this)),
                        JSCallOrConstructNode::argument(&raw const n.base, 0),
                        context,
                        continuation_frame_state,
                        effect,
                        control,
                    ),
                ),
            );
            // Rewire potential exception edges.
            let mut on_exception: *mut Node = std::ptr::null_mut::<Node>();
            if NodeProperties::is_exceptional_call(node, &raw mut on_exception) {
                // Create appropriate {if_exception} and {if_success} nodes.
                let if_exception = TFGraph::new_node_control_effect(
                    Self::graph(this),
                    CommonOperatorBuilder::if_exception(Self::common(this)),
                    effect,
                    control,
                );
                Control::assign(
                    &raw mut control,
                    TFGraph::new_node_operator_control(
                        Self::graph(this),
                        CommonOperatorBuilder::if_success(Self::common(this)),
                        control,
                    ),
                );
                // Join the exception edges.
                let merge = TFGraph::new_node_node_operator_node(
                    Self::graph(this),
                    CommonOperatorBuilder::merge(Self::common(this), 2),
                    if_exception,
                    on_exception,
                );
                let ephi = TFGraph::new_node_node_node_operator_3(
                    Self::graph(this),
                    CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                    if_exception,
                    on_exception,
                    merge,
                );
                let phi = TFGraph::new_node_node_node_operator_3(
                    Self::graph(this),
                    CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Tagged, 2),
                    if_exception,
                    on_exception,
                    merge,
                );
                AdvancedReducer::replace_with_value(this as *mut AdvancedReducer, on_exception, phi, ephi, merge);
                Node::replace_input(merge, 1, on_exception);
                Node::replace_input(ephi, 1, on_exception);
                Node::replace_input(phi, 1, on_exception);
            }
        }
        AdvancedReducer::relax_controls(this as *mut AdvancedReducer, node, control.base.to_node_ptr());
        Node::replace_input(node, 0, primitive_value);
        Node::replace_input(node, 1, context);
        Node::replace_input(node, 2, effect.base.to_node_ptr());
        Node::trim_input_count(node, 3);
        NodeProperties::change_op(node, JSOperatorBuilder::create_string_wrapper(Self::javascript(this)));
        Reducer::changed(node)
    }

    pub unsafe fn reduce_promise_constructor(this: *mut Self, node: *mut Node) -> Reduction {
        rt::object!(a = PromiseBuiltinReducerAssembler::construct(this, node));
        // We only inline when we have the executor.
        if PromiseBuiltinReducerAssembler::construct_arity(a) < 1 {
            return Reducer::no_change();
        }
        // Only handle builtins Promises, not subclasses.
        if PromiseBuiltinReducerAssembler::target_input(a).to_node_ptr()
            != PromiseBuiltinReducerAssembler::new_target_input(a).to_node_ptr()
        {
            return Reducer::no_change();
        }
        if !CompilationDependencies::depend_on_promise_hook_protector(Self::dependencies(this)) {
            return Reducer::no_change();
        }
        let subgraph = PromiseBuiltinReducerAssembler::reduce_promise_constructor(a, Self::native_context(this));
        Self::replace_with_subgraph(this, a as *mut JSCallReducerAssembler, subgraph.to_node_ptr())
    }

    /// Helper to verify promise receiver maps are as expected.
    /// On bailout from a reduction, be sure to return inference.no_change().
    pub unsafe fn do_promise_checks(this: *mut Self, inference: *mut MapInference) -> bool {
        if !MapInference::have_maps(inference) {
            return false;
        }
        let receiver_maps = MapInference::get_maps(inference);
        // Check whether all {receiver_maps} are JSPromise maps and
        // have the initial Promise.prototype as their [[Prototype]].
        let mut begin = ZoneCompactSet::<MapRef>::begin(receiver_maps);
        let end = ZoneCompactSet::<MapRef>::end(receiver_maps);
        while begin.ne(end) {
            let receiver_map = begin.deref();
            if !MapRef::is_js_promise_map(&raw const receiver_map) {
                return false;
            }
            let prototype = MapRef::prototype(&raw const receiver_map, Self::broker(this));
            if !ObjectRef::equals(
                &raw const prototype.base,
                NativeContextRef::promise_prototype(&Self::native_context(this), Self::broker(this)).base.base.base,
            ) {
                return false;
            }
            ZoneCompactSetConstIterator::inc(&raw mut begin);
        }
        true
    }

    /// https://tc39.es/ecma262/#sec-promise.prototype.catch
    pub unsafe fn reduce_promise_prototype_catch(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
        if !matches!(CallParameters::speculation_mode(p), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        let mut arity = CallParameters::arity_without_implicit_args(p);
        let receiver = JSCallNodeBaseVtable::<997>::receiver(&raw const n).to_node_ptr();
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        rt::object!(inference = MapInference::construct(Self::broker(this), receiver, effect));
        if !Self::do_promise_checks(this, inference) {
            return MapInference::no_change(inference);
        }
        if !CompilationDependencies::depend_on_promise_then_protector(Self::dependencies(this)) {
            return MapInference::no_change(inference);
        }
        MapInference::rely_on_maps_prefer_stability(
            inference,
            Self::dependencies(this),
            Self::jsgraph(this),
            &raw mut effect,
            control,
            CallParameters::feedback(p),
        );
        // Massage the {node} to call "then" instead by first removing all inputs
        // following the onRejected parameter, and then filling up the parameters
        // to two inputs from the left with undefined.
        let target = JSGraph::constant_no_hole_object_ref(
            Self::jsgraph(this),
            NativeContextRef::promise_then(&Self::native_context(this), Self::broker(this)).base.base.base.base,
            Self::broker(this),
        );
        NodeProperties::replace_value_input(node, target, 0);
        NodeProperties::replace_effect_input(node, effect.base.to_node_ptr(), 0);
        while arity > 1 {
            Node::remove_input(node, 3);
            arity -= 1;
        }
        while arity < 2 {
            Node::insert_input(
                node,
                TFGraph::zone(Self::graph(this)),
                2,
                JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr(),
            );
            arity += 1;
        }
        NodeProperties::change_op(
            node,
            JSOperatorBuilder::call(
                Self::javascript(this),
                JSCallOrConstructNode::arity_for_argc(arity) as usize,
                CallParameters::frequency(p),
                CallParameters::feedback(p),
                ConvertReceiverMode::NotNullOrUndefined,
                CallParameters::speculation_mode(p),
                CallFeedbackRelation::Unrelated,
            ),
        );
        Reducer::changed(node).followed_by(Self::reduce_promise_prototype_then(this, node))
    }

    pub unsafe fn create_closure_from_builtin_shared_function_info(
        this: *mut Self,
        shared: SharedFunctionInfoRef,
        context: *mut Node,
        effect: *mut Node,
        control: *mut Node,
    ) -> *mut Node {
        let feedback_cell = FactoryBase::<Factory>::many_closures_cell::<Isolate>(
            Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
        );
        TFGraph::new_node_node_node_node_16(
            Self::graph(this),
            JSOperatorBuilder::create_closure(Self::javascript(this), shared),
            JSGraph::heap_constant_no_hole(
                Self::jsgraph(this),
                Handle::<HeapObject>::from_handle::<FeedbackCell>(feedback_cell),
            ),
            context,
            effect,
            control,
        )
    }

    /// https://tc39.es/ecma262/#sec-promise.prototype.finally
    pub unsafe fn reduce_promise_prototype_finally(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
        let mut arity = CallParameters::arity_without_implicit_args(p);
        let receiver = JSCallNodeBaseVtable::<997>::receiver(&raw const n).to_node_ptr();
        let on_finally =
            JSCallOrConstructNode::argument_or_undefined(&raw const n.base, 0, Self::jsgraph(this)).to_node_ptr();
        let mut effect = n.base.base.effect();
        let mut control = n.base.base.control();
        if !matches!(CallParameters::speculation_mode(p), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        rt::object!(inference = MapInference::construct(Self::broker(this), receiver, effect));
        if !Self::do_promise_checks(this, inference) {
            return MapInference::no_change(inference);
        }
        let receiver_maps = MapInference::get_maps(inference);
        if !CompilationDependencies::depend_on_promise_hook_protector(Self::dependencies(this)) {
            return MapInference::no_change(inference);
        }
        if !CompilationDependencies::depend_on_promise_then_protector(Self::dependencies(this)) {
            return MapInference::no_change(inference);
        }
        if !CompilationDependencies::depend_on_promise_species_protector(Self::dependencies(this)) {
            return MapInference::no_change(inference);
        }
        MapInference::rely_on_maps_prefer_stability(
            inference,
            Self::dependencies(this),
            Self::jsgraph(this),
            &raw mut effect,
            control,
            CallParameters::feedback(p),
        );
        // Check if {on_finally} is callable, and if so wrap it into appropriate
        // closures that perform the finalization.
        let check = TFGraph::new_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::object_is_callable(Self::simplified(this)),
            on_finally,
        );
        let branch = TFGraph::new_node_control_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::True, BranchSemantics::Unspecified),
            check,
            control,
        );
        let if_true = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_true(Self::common(this)),
            branch,
        );
        let mut etrue = effect.base.to_node_ptr();
        let mut context = JSGraph::constant_no_hole_object_ref(
            Self::jsgraph(this),
            Self::native_context(this).base.base.base,
            Self::broker(this),
        );
        let constructor = JSGraph::constant_no_hole_object_ref(
            Self::jsgraph(this),
            NativeContextRef::promise_function(&Self::native_context(this), Self::broker(this)).base.base.base.base,
            Self::broker(this),
        );
        // Allocate shared context for the closures below.
        etrue = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            JSOperatorBuilder::create_function_context(
                Self::javascript(this),
                ContextRef::scope_info(&Self::native_context(this).base, Self::broker(this)),
                PromiseBuiltins::PROMISE_FINALLY_CONTEXT_LENGTH as i32 - ContextField::MIN_CONTEXT_SLOTS as i32,
                ScopeType::FUNCTION_SCOPE,
            ),
            context,
            etrue,
            if_true,
        );
        context = etrue;
        etrue = TFGraph::new_node_node_node_node_16(
            Self::graph(this),
            SimplifiedOperatorBuilder::store_field(
                Self::simplified(this),
                &AccessBuilder::for_context_slot(PromiseBuiltins::ON_FINALLY_SLOT as usize),
                true,
            ),
            context,
            on_finally,
            etrue,
            if_true,
        );
        etrue = TFGraph::new_node_node_node_node_16(
            Self::graph(this),
            SimplifiedOperatorBuilder::store_field(
                Self::simplified(this),
                &AccessBuilder::for_context_slot(PromiseBuiltins::CONSTRUCTOR_SLOT as usize),
                true,
            ),
            context,
            constructor,
            etrue,
            if_true,
        );
        // Allocate the closure for the reject case.
        let promise_catch_finally = make_ref_handle::<SharedFunctionInfo, SharedFunctionInfoRef>(
            Self::broker(this),
            Factory::promise_catch_finally_shared_fun(Self::factory(this)),
        );
        etrue = Self::create_closure_from_builtin_shared_function_info(
            this,
            promise_catch_finally,
            context,
            etrue,
            if_true,
        );
        let catch_true = etrue;
        // Allocate the closure for the fulfill case.
        let promise_then_finally = make_ref_handle::<SharedFunctionInfo, SharedFunctionInfoRef>(
            Self::broker(this),
            Factory::promise_then_finally_shared_fun(Self::factory(this)),
        );
        etrue =
            Self::create_closure_from_builtin_shared_function_info(this, promise_then_finally, context, etrue, if_true);
        let then_true = etrue;
        let if_false = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            branch,
        );
        let efalse = effect.base.to_node_ptr();
        let catch_false = on_finally;
        let then_false = on_finally;
        Control::assign(
            &raw mut control,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::merge(Self::common(this), 2),
                if_true,
                if_false,
            ),
        );
        Effect::assign(
            &raw mut effect,
            TFGraph::new_node_node_control_node(
                Self::graph(this),
                CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                etrue,
                efalse,
                control,
            ),
        );
        let catch_finally = TFGraph::new_node_node_control_node(
            Self::graph(this),
            CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Tagged, 2),
            catch_true,
            catch_false,
            control,
        );
        let then_finally = TFGraph::new_node_node_control_node(
            Self::graph(this),
            CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Tagged, 2),
            then_true,
            then_false,
            control,
        );
        // At this point we definitely know that {receiver} has one of the
        // {receiver_maps}, so insert a map_guard as a hint for the lowering
        // of the call to "then" below.
        Effect::assign(
            &raw mut effect,
            TFGraph::new_node_effect_node_control(
                Self::graph(this),
                SimplifiedOperatorBuilder::map_guard(Self::simplified(this), *receiver_maps),
                receiver,
                effect,
                control,
            ),
        );
        // Massage the {node} to call "then" instead by first removing all inputs
        // following the onFinally parameter, and then replacing the only parameter
        // input with the {on_finally} value.
        let target = JSGraph::constant_no_hole_object_ref(
            Self::jsgraph(this),
            NativeContextRef::promise_then(&Self::native_context(this), Self::broker(this)).base.base.base.base,
            Self::broker(this),
        );
        NodeProperties::replace_value_input(node, target, JSCallNodeBaseVtable::<997>::target_index());
        NodeProperties::replace_effect_input(node, effect.base.to_node_ptr(), 0);
        NodeProperties::replace_control_input(node, control.base.to_node_ptr(), 0);
        while arity > 2 {
            Node::remove_input(node, 2);
            arity -= 1;
        }
        while arity < 2 {
            Node::insert_input(node, TFGraph::zone(Self::graph(this)), 2, then_finally);
            arity += 1;
        }
        Node::replace_input(node, 2, then_finally);
        Node::replace_input(node, 3, catch_finally);
        NodeProperties::change_op(
            node,
            JSOperatorBuilder::call(
                Self::javascript(this),
                JSCallOrConstructNode::arity_for_argc(arity) as usize,
                CallParameters::frequency(p),
                CallParameters::feedback(p),
                ConvertReceiverMode::NotNullOrUndefined,
                CallParameters::speculation_mode(p),
                CallFeedbackRelation::Unrelated,
            ),
        );
        Reducer::changed(node).followed_by(Self::reduce_promise_prototype_then(this, node))
    }

    pub unsafe fn reduce_promise_prototype_then(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
        if !matches!(CallParameters::speculation_mode(p), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        let receiver = JSCallNodeBaseVtable::<997>::receiver(&raw const n).to_node_ptr();
        let mut on_fulfilled =
            JSCallOrConstructNode::argument_or_undefined(&raw const n.base, 0, Self::jsgraph(this)).to_node_ptr();
        let mut on_rejected =
            JSCallOrConstructNode::argument_or_undefined(&raw const n.base, 1, Self::jsgraph(this)).to_node_ptr();
        let context = n.base.base.context().to_node_ptr();
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        let frame_state = n.base.base.frame_state();
        rt::object!(inference = MapInference::construct(Self::broker(this), receiver, effect));
        if !Self::do_promise_checks(this, inference) {
            return MapInference::no_change(inference);
        }
        if !CompilationDependencies::depend_on_promise_hook_protector(Self::dependencies(this)) {
            return MapInference::no_change(inference);
        }
        if !CompilationDependencies::depend_on_promise_species_protector(Self::dependencies(this)) {
            return MapInference::no_change(inference);
        }
        MapInference::rely_on_maps_prefer_stability(
            inference,
            Self::dependencies(this),
            Self::jsgraph(this),
            &raw mut effect,
            control,
            CallParameters::feedback(p),
        );
        // Check that {on_fulfilled} is callable.
        on_fulfilled = TFGraph::new_node_node_t_node_operator::<Undefined>(
            Self::graph(this),
            CommonOperatorBuilder::select(
                Self::common(this),
                MachineRepresentation::Tagged,
                BranchHint::True,
                BranchSemantics::Unspecified,
            ),
            TFGraph::new_node_operator_node(
                Self::graph(this),
                SimplifiedOperatorBuilder::object_is_callable(Self::simplified(this)),
                on_fulfilled,
            ),
            on_fulfilled,
            JSGraph::undefined_constant(Self::jsgraph(this)),
        );
        // Check that {on_rejected} is callable.
        on_rejected = TFGraph::new_node_node_t_node_operator::<Undefined>(
            Self::graph(this),
            CommonOperatorBuilder::select(
                Self::common(this),
                MachineRepresentation::Tagged,
                BranchHint::True,
                BranchSemantics::Unspecified,
            ),
            TFGraph::new_node_operator_node(
                Self::graph(this),
                SimplifiedOperatorBuilder::object_is_callable(Self::simplified(this)),
                on_rejected,
            ),
            on_rejected,
            JSGraph::undefined_constant(Self::jsgraph(this)),
        );
        // Create the resulting JSPromise.
        let mut promise = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_effect_node_operator(
                Self::graph(this),
                JSOperatorBuilder::create_promise(Self::javascript(this)),
                context,
                effect,
            ),
        );
        // Chain {result} onto {receiver}.
        promise = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_node_node_node_5(
                Self::graph(this),
                JSOperatorBuilder::perform_promise_then(Self::javascript(this)),
                receiver,
                on_fulfilled,
                on_rejected,
                promise,
                context,
                frame_state,
                effect,
                control,
            ),
        );
        // At this point we know that {promise} is going to have the
        // initial Promise map, since even if {perform_promise_then}
        // above called into the host rejection tracker, the {promise}
        // doesn't escape to user JavaScript. So bake this information
        // into the graph such that subsequent passes can use the
        // information for further optimizations.
        let promise_map = JSFunctionRef::initial_map(
            &NativeContextRef::promise_function(&Self::native_context(this), Self::broker(this)),
            Self::broker(this),
        );
        Effect::assign(
            &raw mut effect,
            TFGraph::new_node_effect_node_control(
                Self::graph(this),
                SimplifiedOperatorBuilder::map_guard(
                    Self::simplified(this),
                    ZoneCompactSet::<MapRef>::with_handle(promise_map),
                ),
                promise,
                effect,
                control,
            ),
        );
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            promise,
            effect.base.to_node_ptr(),
            control.base.to_node_ptr(),
        );
        AdvancedReducer::replace(promise)
    }

    /// https://tc39.es/ecma262/#sec-promise.resolve
    pub unsafe fn reduce_promise_resolve_trampoline(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let receiver = JSCallNodeBaseVtable::<997>::receiver(&raw const n).to_node_ptr();
        let value =
            JSCallOrConstructNode::argument_or_undefined(&raw const n.base, 0, Self::jsgraph(this)).to_node_ptr();
        let context = n.base.base.context().to_node_ptr();
        let effect = n.base.base.effect();
        let control = n.base.base.control();
        let frame_state = n.base.base.frame_state();
        // Only reduce when the receiver is guaranteed to be a JSReceiver.
        rt::object!(inference = MapInference::construct(Self::broker(this), receiver, effect));
        if !MapInference::have_maps(inference) || !MapInference::all_of_instance_types_are_js_receiver(inference) {
            return Reducer::no_change();
        }
        // Morph the {node} into a JSPromiseResolve operation.
        Node::replace_input(node, 0, receiver);
        Node::replace_input(node, 1, value);
        Node::replace_input(node, 2, context);
        Node::replace_input(node, 3, frame_state.base.base.to_node_ptr());
        Node::replace_input(node, 4, effect.base.to_node_ptr());
        Node::replace_input(node, 5, control.base.to_node_ptr());
        Node::trim_input_count(node, 6);
        NodeProperties::change_op(node, JSOperatorBuilder::promise_resolve(Self::javascript(this)));
        Reducer::changed(node)
    }

    /// https://tc39.es/ecma262/#sec-typedarray-constructors
    pub unsafe fn reduce_typed_array_constructor(
        this: *mut Self,
        node: *mut Node,
        shared: SharedFunctionInfoRef,
    ) -> Reduction {
        let n = JSConstructNodeBaseVtable::<1004>::new(node);
        let target = JSConstructNodeBaseVtable::<1004>::target(&raw const n).to_node_ptr();
        let arg0 =
            JSCallOrConstructNode::argument_or_undefined(&raw const n.base, 0, Self::jsgraph(this)).to_node_ptr();
        let arg1 =
            JSCallOrConstructNode::argument_or_undefined(&raw const n.base, 1, Self::jsgraph(this)).to_node_ptr();
        let arg2 =
            JSCallOrConstructNode::argument_or_undefined(&raw const n.base, 2, Self::jsgraph(this)).to_node_ptr();
        let new_target = JSConstructNodeBaseVtable::<1004>::new_target(&raw const n).to_node_ptr();
        let context = n.base.base.context().to_node_ptr();
        let mut frame_state = n.base.base.frame_state();
        let effect = n.base.base.effect();
        let control = n.base.base.control();
        // Insert a construct stub frame into the chain of frame states. This will
        // reconstruct the proper frame when deoptimizing within the constructor.
        frame_state = create_construct_invoke_stub_frame_state(
            node,
            frame_state.base.base.to_node_ptr(),
            shared,
            context,
            Self::common(this),
            Self::graph(this),
        );
        // This continuation just returns the newly created JSTypedArray. We
        // pass tdz_hole as the receiver, just like the builtin construct stub
        // does in this case.
        let receiver = JSGraph::tdz_hole_constant(Self::jsgraph(this)).to_node_ptr();
        let continuation_frame_state = create_generic_lazy_deopt_continuation_frame_state(
            Self::jsgraph(this),
            shared,
            target,
            context,
            receiver,
            frame_state.base.base.to_node_ptr(),
        )
        .base
        .base
        .to_node_ptr();
        let result = TFGraph::new_node_node_node_node_8(
            Self::graph(this),
            JSOperatorBuilder::create_typed_array(Self::javascript(this)),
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
    pub unsafe fn reduce_typed_array_prototype_to_string_tag(this: *mut Self, node: *mut Node) -> Reduction {
        let receiver = NodeProperties::get_value_input(node, 1);
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let mut control = NodeProperties::get_control_input(node, 0);
        let mut values = ZoneVector::<*mut Node>::new(TFGraph::zone(Self::graph(this)));
        let mut effects = ZoneVector::<*mut Node>::new(TFGraph::zone(Self::graph(this)));
        let mut controls = ZoneVector::<*mut Node>::new(TFGraph::zone(Self::graph(this)));
        let smi_check = TFGraph::new_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::object_is_smi(Self::simplified(this)),
            receiver,
        );
        control = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::False, BranchSemantics::Unspecified),
            smi_check,
            control,
        );
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut values,
            &mut JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr(),
        );
        ZoneVector::<*mut Node>::push_back(&raw mut effects, &raw const effect);
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut controls,
            &mut TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_true(Self::common(this)),
                control,
            ),
        );
        control = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            control,
        );
        effect = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            SimplifiedOperatorBuilder::load_field(
                Self::simplified(this),
                &AccessBuilder::for_map(
                    WriteBarrierKind::MapWriteBarrier,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                ),
            ),
            receiver,
            effect,
            control,
        );
        let receiver_map = effect;
        effect = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            SimplifiedOperatorBuilder::load_field(Self::simplified(this), &AccessBuilder::for_map_bit_field2()),
            receiver_map,
            effect,
            control,
        );
        let receiver_bit_field2 = effect;
        let mut receiver_elements_kind = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_shift_right_logical(Self::simplified(this)),
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                SimplifiedOperatorBuilder::number_bitwise_and(Self::simplified(this)),
                receiver_bit_field2,
                JSGraph::constant_no_hole(Self::jsgraph(this), BitFieldElementsKind2::MASK_ELEMENTS_KIND as f64),
            ),
            JSGraph::constant_no_hole(Self::jsgraph(this), BIT_FIELD_SHIFT_2 as f64),
        );
        // Offset the elements kind by FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND,
        // so that the branch cascade below is turned into a simple table
        // switch by the ControlFlowOptimizer later.
        receiver_elements_kind = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_subtract(Self::simplified(this)),
            receiver_elements_kind,
            JSGraph::constant_no_hole(
                Self::jsgraph(this),
                ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as u8 as f64,
            ),
        );
        // To be converted into a switch by the ControlFlowOptimizer, the below
        // code requires that TYPED_ARRAYS and RAB_GSAB_TYPED_ARRAYS are consecutive.
        const {
            assert!(
                ElementsKind::LAST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32 + 1
                    == ElementsKind::FIRST_RAB_GSAB_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
            )
        };
        let check = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
            receiver_elements_kind,
            JSGraph::constant_no_hole(
                Self::jsgraph(this),
                (ElementsKind::UINT8_ELEMENTS as i32 - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32)
                    as f64,
            ),
        );
        control = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut values,
            &mut JSGraph::constant_no_hole_object_ref(
                Self::jsgraph(this),
                JSHeapBroker::get_typed_array_string_tag(Self::broker(this), ElementsKind::UINT8_ELEMENTS)
                    .base
                    .base
                    .base,
                Self::broker(this),
            ),
        );
        ZoneVector::<*mut Node>::push_back(&raw mut effects, &raw const effect);
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut controls,
            &mut TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_true(Self::common(this)),
                control,
            ),
        );
        control = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            control,
        );
        let check = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
            receiver_elements_kind,
            JSGraph::constant_no_hole(
                Self::jsgraph(this),
                (ElementsKind::INT8_ELEMENTS as i32 - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32)
                    as f64,
            ),
        );
        control = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut values,
            &mut JSGraph::constant_no_hole_object_ref(
                Self::jsgraph(this),
                JSHeapBroker::get_typed_array_string_tag(Self::broker(this), ElementsKind::INT8_ELEMENTS)
                    .base
                    .base
                    .base,
                Self::broker(this),
            ),
        );
        ZoneVector::<*mut Node>::push_back(&raw mut effects, &raw const effect);
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut controls,
            &mut TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_true(Self::common(this)),
                control,
            ),
        );
        control = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            control,
        );
        let check = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
            receiver_elements_kind,
            JSGraph::constant_no_hole(
                Self::jsgraph(this),
                (ElementsKind::UINT16_ELEMENTS as i32 - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32)
                    as f64,
            ),
        );
        control = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut values,
            &mut JSGraph::constant_no_hole_object_ref(
                Self::jsgraph(this),
                JSHeapBroker::get_typed_array_string_tag(Self::broker(this), ElementsKind::UINT16_ELEMENTS)
                    .base
                    .base
                    .base,
                Self::broker(this),
            ),
        );
        ZoneVector::<*mut Node>::push_back(&raw mut effects, &raw const effect);
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut controls,
            &mut TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_true(Self::common(this)),
                control,
            ),
        );
        control = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            control,
        );
        let check = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
            receiver_elements_kind,
            JSGraph::constant_no_hole(
                Self::jsgraph(this),
                (ElementsKind::INT16_ELEMENTS as i32 - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32)
                    as f64,
            ),
        );
        control = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut values,
            &mut JSGraph::constant_no_hole_object_ref(
                Self::jsgraph(this),
                JSHeapBroker::get_typed_array_string_tag(Self::broker(this), ElementsKind::INT16_ELEMENTS)
                    .base
                    .base
                    .base,
                Self::broker(this),
            ),
        );
        ZoneVector::<*mut Node>::push_back(&raw mut effects, &raw const effect);
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut controls,
            &mut TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_true(Self::common(this)),
                control,
            ),
        );
        control = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            control,
        );
        let check = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
            receiver_elements_kind,
            JSGraph::constant_no_hole(
                Self::jsgraph(this),
                (ElementsKind::UINT32_ELEMENTS as i32 - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32)
                    as f64,
            ),
        );
        control = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut values,
            &mut JSGraph::constant_no_hole_object_ref(
                Self::jsgraph(this),
                JSHeapBroker::get_typed_array_string_tag(Self::broker(this), ElementsKind::UINT32_ELEMENTS)
                    .base
                    .base
                    .base,
                Self::broker(this),
            ),
        );
        ZoneVector::<*mut Node>::push_back(&raw mut effects, &raw const effect);
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut controls,
            &mut TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_true(Self::common(this)),
                control,
            ),
        );
        control = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            control,
        );
        let check = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
            receiver_elements_kind,
            JSGraph::constant_no_hole(
                Self::jsgraph(this),
                (ElementsKind::INT32_ELEMENTS as i32 - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32)
                    as f64,
            ),
        );
        control = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut values,
            &mut JSGraph::constant_no_hole_object_ref(
                Self::jsgraph(this),
                JSHeapBroker::get_typed_array_string_tag(Self::broker(this), ElementsKind::INT32_ELEMENTS)
                    .base
                    .base
                    .base,
                Self::broker(this),
            ),
        );
        ZoneVector::<*mut Node>::push_back(&raw mut effects, &raw const effect);
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut controls,
            &mut TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_true(Self::common(this)),
                control,
            ),
        );
        control = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            control,
        );
        let check = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
            receiver_elements_kind,
            JSGraph::constant_no_hole(
                Self::jsgraph(this),
                (ElementsKind::BIGUINT64_ELEMENTS as i32 - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32)
                    as f64,
            ),
        );
        control = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut values,
            &mut JSGraph::constant_no_hole_object_ref(
                Self::jsgraph(this),
                JSHeapBroker::get_typed_array_string_tag(Self::broker(this), ElementsKind::BIGUINT64_ELEMENTS)
                    .base
                    .base
                    .base,
                Self::broker(this),
            ),
        );
        ZoneVector::<*mut Node>::push_back(&raw mut effects, &raw const effect);
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut controls,
            &mut TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_true(Self::common(this)),
                control,
            ),
        );
        control = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            control,
        );
        let check = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
            receiver_elements_kind,
            JSGraph::constant_no_hole(
                Self::jsgraph(this),
                (ElementsKind::BIGINT64_ELEMENTS as i32 - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32)
                    as f64,
            ),
        );
        control = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut values,
            &mut JSGraph::constant_no_hole_object_ref(
                Self::jsgraph(this),
                JSHeapBroker::get_typed_array_string_tag(Self::broker(this), ElementsKind::BIGINT64_ELEMENTS)
                    .base
                    .base
                    .base,
                Self::broker(this),
            ),
        );
        ZoneVector::<*mut Node>::push_back(&raw mut effects, &raw const effect);
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut controls,
            &mut TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_true(Self::common(this)),
                control,
            ),
        );
        control = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            control,
        );
        let check = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
            receiver_elements_kind,
            JSGraph::constant_no_hole(
                Self::jsgraph(this),
                (ElementsKind::UINT8_CLAMPED_ELEMENTS as i32
                    - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) as f64,
            ),
        );
        control = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut values,
            &mut JSGraph::constant_no_hole_object_ref(
                Self::jsgraph(this),
                JSHeapBroker::get_typed_array_string_tag(Self::broker(this), ElementsKind::UINT8_CLAMPED_ELEMENTS)
                    .base
                    .base
                    .base,
                Self::broker(this),
            ),
        );
        ZoneVector::<*mut Node>::push_back(&raw mut effects, &raw const effect);
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut controls,
            &mut TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_true(Self::common(this)),
                control,
            ),
        );
        control = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            control,
        );
        let check = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
            receiver_elements_kind,
            JSGraph::constant_no_hole(
                Self::jsgraph(this),
                (ElementsKind::FLOAT32_ELEMENTS as i32 - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32)
                    as f64,
            ),
        );
        control = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut values,
            &mut JSGraph::constant_no_hole_object_ref(
                Self::jsgraph(this),
                JSHeapBroker::get_typed_array_string_tag(Self::broker(this), ElementsKind::FLOAT32_ELEMENTS)
                    .base
                    .base
                    .base,
                Self::broker(this),
            ),
        );
        ZoneVector::<*mut Node>::push_back(&raw mut effects, &raw const effect);
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut controls,
            &mut TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_true(Self::common(this)),
                control,
            ),
        );
        control = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            control,
        );
        let check = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
            receiver_elements_kind,
            JSGraph::constant_no_hole(
                Self::jsgraph(this),
                (ElementsKind::FLOAT64_ELEMENTS as i32 - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32)
                    as f64,
            ),
        );
        control = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut values,
            &mut JSGraph::constant_no_hole_object_ref(
                Self::jsgraph(this),
                JSHeapBroker::get_typed_array_string_tag(Self::broker(this), ElementsKind::FLOAT64_ELEMENTS)
                    .base
                    .base
                    .base,
                Self::broker(this),
            ),
        );
        ZoneVector::<*mut Node>::push_back(&raw mut effects, &raw const effect);
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut controls,
            &mut TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_true(Self::common(this)),
                control,
            ),
        );
        control = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            control,
        );
        let check = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
            receiver_elements_kind,
            JSGraph::constant_no_hole(
                Self::jsgraph(this),
                (ElementsKind::FLOAT16_ELEMENTS as i32 - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32)
                    as f64,
            ),
        );
        control = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut values,
            &mut JSGraph::constant_no_hole_object_ref(
                Self::jsgraph(this),
                JSHeapBroker::get_typed_array_string_tag(Self::broker(this), ElementsKind::FLOAT16_ELEMENTS)
                    .base
                    .base
                    .base,
                Self::broker(this),
            ),
        );
        ZoneVector::<*mut Node>::push_back(&raw mut effects, &raw const effect);
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut controls,
            &mut TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_true(Self::common(this)),
                control,
            ),
        );
        control = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            control,
        );
        let check = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
            receiver_elements_kind,
            JSGraph::constant_no_hole(
                Self::jsgraph(this),
                (ElementsKind::RAB_GSAB_UINT8_ELEMENTS as i32
                    - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) as f64,
            ),
        );
        control = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut values,
            &mut JSGraph::constant_no_hole_object_ref(
                Self::jsgraph(this),
                JSHeapBroker::get_typed_array_string_tag(Self::broker(this), ElementsKind::RAB_GSAB_UINT8_ELEMENTS)
                    .base
                    .base
                    .base,
                Self::broker(this),
            ),
        );
        ZoneVector::<*mut Node>::push_back(&raw mut effects, &raw const effect);
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut controls,
            &mut TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_true(Self::common(this)),
                control,
            ),
        );
        control = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            control,
        );
        let check = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
            receiver_elements_kind,
            JSGraph::constant_no_hole(
                Self::jsgraph(this),
                (ElementsKind::RAB_GSAB_INT8_ELEMENTS as i32
                    - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) as f64,
            ),
        );
        control = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut values,
            &mut JSGraph::constant_no_hole_object_ref(
                Self::jsgraph(this),
                JSHeapBroker::get_typed_array_string_tag(Self::broker(this), ElementsKind::RAB_GSAB_INT8_ELEMENTS)
                    .base
                    .base
                    .base,
                Self::broker(this),
            ),
        );
        ZoneVector::<*mut Node>::push_back(&raw mut effects, &raw const effect);
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut controls,
            &mut TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_true(Self::common(this)),
                control,
            ),
        );
        control = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            control,
        );
        let check = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
            receiver_elements_kind,
            JSGraph::constant_no_hole(
                Self::jsgraph(this),
                (ElementsKind::RAB_GSAB_UINT16_ELEMENTS as i32
                    - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) as f64,
            ),
        );
        control = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut values,
            &mut JSGraph::constant_no_hole_object_ref(
                Self::jsgraph(this),
                JSHeapBroker::get_typed_array_string_tag(Self::broker(this), ElementsKind::RAB_GSAB_UINT16_ELEMENTS)
                    .base
                    .base
                    .base,
                Self::broker(this),
            ),
        );
        ZoneVector::<*mut Node>::push_back(&raw mut effects, &raw const effect);
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut controls,
            &mut TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_true(Self::common(this)),
                control,
            ),
        );
        control = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            control,
        );
        let check = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
            receiver_elements_kind,
            JSGraph::constant_no_hole(
                Self::jsgraph(this),
                (ElementsKind::RAB_GSAB_INT16_ELEMENTS as i32
                    - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) as f64,
            ),
        );
        control = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut values,
            &mut JSGraph::constant_no_hole_object_ref(
                Self::jsgraph(this),
                JSHeapBroker::get_typed_array_string_tag(Self::broker(this), ElementsKind::RAB_GSAB_INT16_ELEMENTS)
                    .base
                    .base
                    .base,
                Self::broker(this),
            ),
        );
        ZoneVector::<*mut Node>::push_back(&raw mut effects, &raw const effect);
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut controls,
            &mut TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_true(Self::common(this)),
                control,
            ),
        );
        control = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            control,
        );
        let check = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
            receiver_elements_kind,
            JSGraph::constant_no_hole(
                Self::jsgraph(this),
                (ElementsKind::RAB_GSAB_UINT32_ELEMENTS as i32
                    - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) as f64,
            ),
        );
        control = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut values,
            &mut JSGraph::constant_no_hole_object_ref(
                Self::jsgraph(this),
                JSHeapBroker::get_typed_array_string_tag(Self::broker(this), ElementsKind::RAB_GSAB_UINT32_ELEMENTS)
                    .base
                    .base
                    .base,
                Self::broker(this),
            ),
        );
        ZoneVector::<*mut Node>::push_back(&raw mut effects, &raw const effect);
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut controls,
            &mut TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_true(Self::common(this)),
                control,
            ),
        );
        control = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            control,
        );
        let check = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
            receiver_elements_kind,
            JSGraph::constant_no_hole(
                Self::jsgraph(this),
                (ElementsKind::RAB_GSAB_INT32_ELEMENTS as i32
                    - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) as f64,
            ),
        );
        control = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut values,
            &mut JSGraph::constant_no_hole_object_ref(
                Self::jsgraph(this),
                JSHeapBroker::get_typed_array_string_tag(Self::broker(this), ElementsKind::RAB_GSAB_INT32_ELEMENTS)
                    .base
                    .base
                    .base,
                Self::broker(this),
            ),
        );
        ZoneVector::<*mut Node>::push_back(&raw mut effects, &raw const effect);
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut controls,
            &mut TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_true(Self::common(this)),
                control,
            ),
        );
        control = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            control,
        );
        let check = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
            receiver_elements_kind,
            JSGraph::constant_no_hole(
                Self::jsgraph(this),
                (ElementsKind::RAB_GSAB_BIGUINT64_ELEMENTS as i32
                    - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) as f64,
            ),
        );
        control = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut values,
            &mut JSGraph::constant_no_hole_object_ref(
                Self::jsgraph(this),
                JSHeapBroker::get_typed_array_string_tag(Self::broker(this), ElementsKind::RAB_GSAB_BIGUINT64_ELEMENTS)
                    .base
                    .base
                    .base,
                Self::broker(this),
            ),
        );
        ZoneVector::<*mut Node>::push_back(&raw mut effects, &raw const effect);
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut controls,
            &mut TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_true(Self::common(this)),
                control,
            ),
        );
        control = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            control,
        );
        let check = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
            receiver_elements_kind,
            JSGraph::constant_no_hole(
                Self::jsgraph(this),
                (ElementsKind::RAB_GSAB_BIGINT64_ELEMENTS as i32
                    - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) as f64,
            ),
        );
        control = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut values,
            &mut JSGraph::constant_no_hole_object_ref(
                Self::jsgraph(this),
                JSHeapBroker::get_typed_array_string_tag(Self::broker(this), ElementsKind::RAB_GSAB_BIGINT64_ELEMENTS)
                    .base
                    .base
                    .base,
                Self::broker(this),
            ),
        );
        ZoneVector::<*mut Node>::push_back(&raw mut effects, &raw const effect);
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut controls,
            &mut TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_true(Self::common(this)),
                control,
            ),
        );
        control = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            control,
        );
        let check = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
            receiver_elements_kind,
            JSGraph::constant_no_hole(
                Self::jsgraph(this),
                (ElementsKind::RAB_GSAB_UINT8_CLAMPED_ELEMENTS as i32
                    - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) as f64,
            ),
        );
        control = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut values,
            &mut JSGraph::constant_no_hole_object_ref(
                Self::jsgraph(this),
                JSHeapBroker::get_typed_array_string_tag(
                    Self::broker(this),
                    ElementsKind::RAB_GSAB_UINT8_CLAMPED_ELEMENTS,
                )
                .base
                .base
                .base,
                Self::broker(this),
            ),
        );
        ZoneVector::<*mut Node>::push_back(&raw mut effects, &raw const effect);
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut controls,
            &mut TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_true(Self::common(this)),
                control,
            ),
        );
        control = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            control,
        );
        let check = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
            receiver_elements_kind,
            JSGraph::constant_no_hole(
                Self::jsgraph(this),
                (ElementsKind::RAB_GSAB_FLOAT32_ELEMENTS as i32
                    - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) as f64,
            ),
        );
        control = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut values,
            &mut JSGraph::constant_no_hole_object_ref(
                Self::jsgraph(this),
                JSHeapBroker::get_typed_array_string_tag(Self::broker(this), ElementsKind::RAB_GSAB_FLOAT32_ELEMENTS)
                    .base
                    .base
                    .base,
                Self::broker(this),
            ),
        );
        ZoneVector::<*mut Node>::push_back(&raw mut effects, &raw const effect);
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut controls,
            &mut TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_true(Self::common(this)),
                control,
            ),
        );
        control = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            control,
        );
        let check = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
            receiver_elements_kind,
            JSGraph::constant_no_hole(
                Self::jsgraph(this),
                (ElementsKind::RAB_GSAB_FLOAT64_ELEMENTS as i32
                    - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) as f64,
            ),
        );
        control = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut values,
            &mut JSGraph::constant_no_hole_object_ref(
                Self::jsgraph(this),
                JSHeapBroker::get_typed_array_string_tag(Self::broker(this), ElementsKind::RAB_GSAB_FLOAT64_ELEMENTS)
                    .base
                    .base
                    .base,
                Self::broker(this),
            ),
        );
        ZoneVector::<*mut Node>::push_back(&raw mut effects, &raw const effect);
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut controls,
            &mut TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_true(Self::common(this)),
                control,
            ),
        );
        control = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            control,
        );
        let check = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
            receiver_elements_kind,
            JSGraph::constant_no_hole(
                Self::jsgraph(this),
                (ElementsKind::RAB_GSAB_FLOAT16_ELEMENTS as i32
                    - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) as f64,
            ),
        );
        control = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut values,
            &mut JSGraph::constant_no_hole_object_ref(
                Self::jsgraph(this),
                JSHeapBroker::get_typed_array_string_tag(Self::broker(this), ElementsKind::RAB_GSAB_FLOAT16_ELEMENTS)
                    .base
                    .base
                    .base,
                Self::broker(this),
            ),
        );
        ZoneVector::<*mut Node>::push_back(&raw mut effects, &raw const effect);
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut controls,
            &mut TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_true(Self::common(this)),
                control,
            ),
        );
        control = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            control,
        );
        ZoneVector::<*mut Node>::push_back_move(
            &raw mut values,
            &mut JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr(),
        );
        ZoneVector::<*mut Node>::push_back(&raw mut effects, &raw const effect);
        ZoneVector::<*mut Node>::push_back(&raw mut controls, &raw const control);
        let count = ZoneVector::<*mut Node>::size(&raw const controls) as i32;
        control = TFGraph::new_node_with_input_count(
            Self::graph(this),
            CommonOperatorBuilder::merge(Self::common(this), count),
            count,
            ZoneVector::<*mut Node>::front(&raw mut controls),
            false,
        );
        ZoneVector::<*mut Node>::push_back(&raw mut effects, &raw const control);
        effect = TFGraph::new_node_with_input_count(
            Self::graph(this),
            CommonOperatorBuilder::effect_phi(Self::common(this), count),
            count.wrapping_add(1),
            ZoneVector::<*mut Node>::front(&raw mut effects),
            false,
        );
        ZoneVector::<*mut Node>::push_back(&raw mut values, &raw const control);
        let value = TFGraph::new_node_with_input_count(
            Self::graph(this),
            CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Tagged, count),
            count.wrapping_add(1),
            ZoneVector::<*mut Node>::front(&raw mut values),
            false,
        );
        AdvancedReducer::replace_with_value(this as *mut AdvancedReducer, node, value, effect, control);
        AdvancedReducer::replace(value)
    }

    pub unsafe fn reduce_array_buffer_view_byte_length_accessor(
        this: *mut Self,
        node: *mut Node,
        instance_type: InstanceType,
        builtin: Builtin,
    ) -> Reduction {
        // TODO(v8:11111): Optimize for JS_RAB_GSAB_DATA_VIEW_TYPE too.
        let receiver = NodeProperties::get_value_input(node, 1);
        let mut effect = Effect::new(NodeProperties::get_effect_input(node, 0));
        let control = Control::new(NodeProperties::get_control_input(node, 0));
        rt::object!(inference = MapInference::construct(Self::broker(this), receiver, effect));
        if !MapInference::have_maps(inference) || !MapInference::all_of_instance_types_are(inference, instance_type) {
            return MapInference::no_change(inference);
        }
        rt::object!(elements_kinds = SetElementsKind::construct());
        let mut maybe_rab_gsab = false;
        if instance_type == instance_types::JS_TYPED_ARRAY_TYPE {
            let range = MapInference::get_maps(inference);
            let mut begin = ZoneCompactSet::<MapRef>::begin(range);
            let end = ZoneCompactSet::<MapRef>::end(range);
            while begin.ne(end) {
                let map = begin.deref();
                let kind = MapRef::elements_kind(&raw const map);
                SetElementsKind::insert_5(elements_kinds, &raw const kind);
                if is_rab_gsab_typed_array_elements_kind(kind) {
                    maybe_rab_gsab = true;
                }
                ZoneCompactSetConstIterator::inc(&raw mut begin);
            }
        }
        if !maybe_rab_gsab {
            // We do not perform any change depending on this inference.
            MapInference::no_change(inference);
            // Call default implementation for non-rab/gsab TAs.
            return Self::reduce_array_buffer_view_accessor(
                this,
                node,
                instance_type,
                &AccessBuilder::for_js_array_buffer_view_byte_length(),
                builtin,
            );
        }
        let p = call_parameters_of(Node::op(node));
        if !matches!(CallParameters::speculation_mode(p), SpeculationMode::AllowSpeculation) {
            return MapInference::no_change(inference);
        }
        MapInference::rely_on_maps_prefer_stability(
            inference,
            Self::dependencies(this),
            Self::jsgraph(this),
            &raw mut effect,
            control,
            CallParameters::feedback(p),
        );
        let depended_on_detaching_protector =
            CompilationDependencies::depend_on_array_buffer_detaching_protector(Self::dependencies(this));
        if !depended_on_detaching_protector && instance_type == instance_types::JS_DATA_VIEW_TYPE {
            // DataView prototype accessors throw on detached ArrayBuffers instead of
            // return 0, so skip the optimization.
            //
            // TODO(turbofan): Ideally we would bail out if the buffer is actually
            // detached.
            return MapInference::no_change(inference);
        }
        rt::object!(
            a = JSCallReducerAssembler::construct(
                this,
                node,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>()
            )
        );
        let typed_array = TNode::<JSTypedArray>::unchecked_cast(receiver);
        let mut length: TNodeNumber = {
            rt::temp!(t, SetElementsKind);
            JSGraphAssembler::array_buffer_view_byte_length(
                a as *mut JSGraphAssembler,
                TNode::<JSArrayBufferView>::from_t_node_js_typed_array(typed_array),
                instance_type,
                {
                    SetElementsKind::construct_move(t.p(), elements_kinds);
                    t.live()
                },
                JSCallReducerAssembler::context_input(a),
            )
        };
        if !depended_on_detaching_protector {
            {
                rt::temp!(t, JSGraphAssemblerIfBuilder1Word32T);
                rt::temp!(t_2, function_2<TNodeNumber>);
                rt::temp!(t_3, function_2<TNodeNumber>);
                JSGraphAssembler::machine_select_if::<Union<Smi, HeapNumber>>(
                    t.p(),
                    a as *mut JSGraphAssembler,
                    JSGraphAssembler::array_buffer_view_detached_bit(
                        a as *mut JSGraphAssembler,
                        TNode::<JSArrayBufferView>::from_t_node_js_typed_array(typed_array),
                    ),
                );
                length = JSGraphAssemblerIfBuilder1Word32T::value::<{ PHI_MACHINE_REPRESENTATION_OF_NUMBER as u8 }>(
                    JSGraphAssemblerIfBuilder1Word32T::expect_false(JSGraphAssemblerIfBuilder1Word32T::else_(
                        JSGraphAssemblerIfBuilder1Word32T::then(t.live(), {
                            function_2::<TNodeNumber>::construct::<
                                JSCallReducerReduceArrayBufferViewByteLengthAccessorClosure,
                            >(
                                t_2.p(), JSCallReducerReduceArrayBufferViewByteLengthAccessorClosure { a }
                            );
                            t_2.live()
                        }),
                        {
                            function_2::<TNodeNumber>::construct::<
                                JSCallReducerReduceArrayBufferViewByteLengthAccessorClosure_2,
                            >(
                                t_3.p(),
                                JSCallReducerReduceArrayBufferViewByteLengthAccessorClosure_2 {
                                    length: &raw mut length,
                                },
                            );
                            t_3.live()
                        },
                    )),
                );
            }
        }
        Self::replace_with_subgraph(this, a, length.to_node_ptr())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerReduceArrayBufferViewByteLengthAccessorClosure {
    pub a: *mut JSCallReducerAssembler,
}

impl JSCallReducerReduceArrayBufferViewByteLengthAccessorClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNodeNumber {
        JSGraphAssembler::number_constant((*this).a as *mut JSGraphAssembler, 0.0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerReduceArrayBufferViewByteLengthAccessorClosure_2 {
    pub length: *mut TNodeNumber,
}

impl JSCallReducerReduceArrayBufferViewByteLengthAccessorClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNodeNumber { *(*this).length }
}

impl selftest_selection::Call<TNodeNumber, 0> for JSCallReducerReduceArrayBufferViewByteLengthAccessorClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNodeNumber {
        JSCallReducerReduceArrayBufferViewByteLengthAccessorClosure::call(this)
    }
}

impl selftest_selection::Call<TNodeNumber, 0> for JSCallReducerReduceArrayBufferViewByteLengthAccessorClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNodeNumber {
        JSCallReducerReduceArrayBufferViewByteLengthAccessorClosure_2::call(this)
    }
}

impl JSCallReducer {
    pub unsafe fn reduce_array_buffer_view_byte_offset_accessor(
        this: *mut Self,
        node: *mut Node,
        instance_type: InstanceType,
        builtin: Builtin,
    ) -> Reduction {
        // TODO(v8:11111): Optimize for JS_RAB_GSAB_DATA_VIEW_TYPE too.
        let receiver = NodeProperties::get_value_input(node, 1);
        let effect = Effect::new(NodeProperties::get_effect_input(node, 0));
        Control::new(NodeProperties::get_control_input(node, 0));
        rt::object!(inference = MapInference::construct(Self::broker(this), receiver, effect));
        if !MapInference::have_maps(inference) || !MapInference::all_of_instance_types_are(inference, instance_type) {
            return MapInference::no_change(inference);
        }
        rt::object!(elements_kinds = SetElementsKind::construct());
        let mut maybe_rab_gsab = false;
        if instance_type == instance_types::JS_TYPED_ARRAY_TYPE {
            let range = MapInference::get_maps(inference);
            let mut begin = ZoneCompactSet::<MapRef>::begin(range);
            let end = ZoneCompactSet::<MapRef>::end(range);
            while begin.ne(end) {
                let map = begin.deref();
                let kind = MapRef::elements_kind(&raw const map);
                SetElementsKind::insert_5(elements_kinds, &raw const kind);
                if is_rab_gsab_typed_array_elements_kind(kind) {
                    maybe_rab_gsab = true;
                }
                ZoneCompactSetConstIterator::inc(&raw mut begin);
            }
        }
        if !maybe_rab_gsab {
            // We do not perform any change depending on this inference.
            MapInference::no_change(inference);
            // Call default implementation for non-rab/gsab TAs.
            return Self::reduce_array_buffer_view_accessor(
                this,
                node,
                instance_type,
                &AccessBuilder::for_js_array_buffer_view_byte_offset(),
                builtin,
            );
        }
        // TODO(v8:11111): Optimize for RAG/GSAB TypedArray/DataView.
        MapInference::no_change(inference)
    }

    pub unsafe fn reduce_typed_array_prototype_length(this: *mut Self, node: *mut Node) -> Reduction {
        let receiver = NodeProperties::get_value_input(node, 1);
        let effect = Effect::new(NodeProperties::get_effect_input(node, 0));
        Control::new(NodeProperties::get_control_input(node, 0));
        rt::object!(inference = MapInference::construct(Self::broker(this), receiver, effect));
        if !MapInference::have_maps(inference)
            || !MapInference::all_of_instance_types_are(inference, instance_types::JS_TYPED_ARRAY_TYPE)
        {
            return MapInference::no_change(inference);
        }
        rt::object!(elements_kinds = SetElementsKind::construct());
        let mut maybe_rab_gsab = false;
        let range = MapInference::get_maps(inference);
        let mut begin = ZoneCompactSet::<MapRef>::begin(range);
        let end = ZoneCompactSet::<MapRef>::end(range);
        while begin.ne(end) {
            let map = begin.deref();
            let kind = MapRef::elements_kind(&raw const map);
            SetElementsKind::insert_5(elements_kinds, &raw const kind);
            if is_rab_gsab_typed_array_elements_kind(kind) {
                maybe_rab_gsab = true;
            }
            ZoneCompactSetConstIterator::inc(&raw mut begin);
        }
        if !maybe_rab_gsab {
            // We do not perform any change depending on this inference.
            MapInference::no_change(inference);
            // Call default implementation for non-rab/gsab TAs.
            return Self::reduce_array_buffer_view_accessor(
                this,
                node,
                instance_types::JS_TYPED_ARRAY_TYPE,
                &AccessBuilder::for_js_typed_array_byte_length(),
                builtin::TypedArrayPrototypeLength,
            );
        }
        if !MapInference::rely_on_maps_via_stability(inference, Self::dependencies(this)) {
            return MapInference::no_change(inference);
        }
        rt::object!(
            a = JSCallReducerAssembler::construct(
                this,
                node,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>()
            )
        );
        let typed_array = TNode::<JSTypedArray>::unchecked_cast(receiver);
        let mut length: TNodeNumber = {
            rt::temp!(t, SetElementsKind);
            SetElementsKind::construct_move(t.p(), elements_kinds);
            JSGraphAssembler::typed_array_length(
                a as *mut JSGraphAssembler,
                typed_array,
                t.live(),
                JSCallReducerAssembler::context_input(a),
            )
        };
        if !CompilationDependencies::depend_on_array_buffer_detaching_protector(Self::dependencies(this)) {
            {
                rt::temp!(t, JSGraphAssemblerIfBuilder1Word32T);
                rt::temp!(t_2, function_2<TNodeNumber>);
                rt::temp!(t_3, function_2<TNodeNumber>);
                JSGraphAssembler::machine_select_if::<Union<Smi, HeapNumber>>(
                    t.p(),
                    a as *mut JSGraphAssembler,
                    JSGraphAssembler::array_buffer_view_detached_bit(
                        a as *mut JSGraphAssembler,
                        TNode::<JSArrayBufferView>::from_t_node_js_typed_array(typed_array),
                    ),
                );
                length = JSGraphAssemblerIfBuilder1Word32T::value::<{ PHI_MACHINE_REPRESENTATION_OF_NUMBER as u8 }>(
                    JSGraphAssemblerIfBuilder1Word32T::expect_false(JSGraphAssemblerIfBuilder1Word32T::else_(
                        JSGraphAssemblerIfBuilder1Word32T::then(t.live(), {
                            function_2::<TNodeNumber>::construct::<JSCallReducerReduceTypedArrayPrototypeLengthClosure>(
                                t_2.p(),
                                JSCallReducerReduceTypedArrayPrototypeLengthClosure { a },
                            );
                            t_2.live()
                        }),
                        {
                            function_2::<TNodeNumber>::construct::<JSCallReducerReduceTypedArrayPrototypeLengthClosure_2>(
                                t_3.p(),
                                JSCallReducerReduceTypedArrayPrototypeLengthClosure_2 { length: &raw mut length },
                            );
                            t_3.live()
                        },
                    )),
                );
            }
        }
        Self::replace_with_subgraph(this, a, length.to_node_ptr())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerReduceTypedArrayPrototypeLengthClosure {
    pub a: *mut JSCallReducerAssembler,
}

impl JSCallReducerReduceTypedArrayPrototypeLengthClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNodeNumber {
        JSGraphAssembler::number_constant((*this).a as *mut JSGraphAssembler, 0.0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallReducerReduceTypedArrayPrototypeLengthClosure_2 {
    pub length: *mut TNodeNumber,
}

impl JSCallReducerReduceTypedArrayPrototypeLengthClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNodeNumber { *(*this).length }
}

impl selftest_selection::Call<TNodeNumber, 0> for JSCallReducerReduceTypedArrayPrototypeLengthClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNodeNumber { JSCallReducerReduceTypedArrayPrototypeLengthClosure::call(this) }
}

impl selftest_selection::Call<TNodeNumber, 0> for JSCallReducerReduceTypedArrayPrototypeLengthClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNodeNumber {
        JSCallReducerReduceTypedArrayPrototypeLengthClosure_2::call(this)
    }
}

impl JSCallReducer {
    /// https://tc39.es/ecma262/#sec-number.isfinite
    pub unsafe fn reduce_number_is_finite(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        if JSCallNodeBaseVtable::<997>::argument_count(&raw const n) < 1 {
            let value = JSGraph::false_constant(Self::jsgraph(this)).to_node_ptr();
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                value,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::replace(value);
        }
        let input = JSCallOrConstructNode::argument(&raw const n.base, 0).to_node_ptr();
        let value = TFGraph::new_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::object_is_finite_number(Self::simplified(this)),
            input,
        );
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            value,
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<Node>(),
        );
        AdvancedReducer::replace(value)
    }

    /// https://tc39.es/ecma262/#sec-number.isfinite
    pub unsafe fn reduce_number_is_integer(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        if JSCallNodeBaseVtable::<997>::argument_count(&raw const n) < 1 {
            let value = JSGraph::false_constant(Self::jsgraph(this)).to_node_ptr();
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                value,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::replace(value);
        }
        let input = JSCallOrConstructNode::argument(&raw const n.base, 0).to_node_ptr();
        let value = TFGraph::new_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::object_is_integer(Self::simplified(this)),
            input,
        );
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            value,
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<Node>(),
        );
        AdvancedReducer::replace(value)
    }

    /// https://tc39.es/ecma262/#sec-number.issafeinteger
    pub unsafe fn reduce_number_is_safe_integer(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        if JSCallNodeBaseVtable::<997>::argument_count(&raw const n) < 1 {
            let value = JSGraph::false_constant(Self::jsgraph(this)).to_node_ptr();
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                value,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::replace(value);
        }
        let input = JSCallOrConstructNode::argument(&raw const n.base, 0).to_node_ptr();
        let value = TFGraph::new_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::object_is_safe_integer(Self::simplified(this)),
            input,
        );
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            value,
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<Node>(),
        );
        AdvancedReducer::replace(value)
    }

    /// https://tc39.es/ecma262/#sec-number.isnan
    pub unsafe fn reduce_number_is_nan(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        if JSCallNodeBaseVtable::<997>::argument_count(&raw const n) < 1 {
            let value = JSGraph::false_constant(Self::jsgraph(this)).to_node_ptr();
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                value,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::replace(value);
        }
        let input = JSCallOrConstructNode::argument(&raw const n.base, 0).to_node_ptr();
        let value = TFGraph::new_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::object_is_nan(Self::simplified(this)),
            input,
        );
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            value,
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<Node>(),
        );
        AdvancedReducer::replace(value)
    }

    pub unsafe fn reduce_weak_map_prototype_get(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        if JSCallNodeBaseVtable::<997>::argument_count(&raw const n) != 1 {
            return Reducer::no_change();
        }
        let receiver = NodeProperties::get_value_input(node, 1);
        let mut effect = Effect::new(NodeProperties::get_effect_input(node, 0));
        let control = Control::new(NodeProperties::get_control_input(node, 0));
        let key = NodeProperties::get_value_input(node, 2);
        rt::object!(inference = MapInference::construct(Self::broker(this), receiver, effect));
        if !MapInference::have_maps(inference)
            || !MapInference::all_of_instance_types_are(inference, instance_types::JS_WEAK_MAP_TYPE)
        {
            return Reducer::no_change();
        }
        let value = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_node_effect(
                Self::graph(this),
                SimplifiedOperatorBuilder::weak_collection_get(Self::simplified(this)),
                receiver,
                key,
                effect,
                control,
            ),
        );
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            value,
            effect.base.to_node_ptr(),
            control.base.to_node_ptr(),
        );
        AdvancedReducer::replace(value)
    }

    pub unsafe fn reduce_map_prototype_get(this: *mut Self, node: *mut Node) -> Reduction {
        // We only optimize if we have target, receiver and key parameters.
        let n = JSCallNodeBaseVtable::<997>::new(node);
        if JSCallNodeBaseVtable::<997>::argument_count(&raw const n) != 1 {
            return Reducer::no_change();
        }
        let receiver = NodeProperties::get_value_input(node, 1);
        let mut effect = Effect::new(NodeProperties::get_effect_input(node, 0));
        let mut control = Control::new(NodeProperties::get_control_input(node, 0));
        let key = NodeProperties::get_value_input(node, 2);
        rt::object!(inference = MapInference::construct(Self::broker(this), receiver, effect));
        if !MapInference::have_maps(inference)
            || !MapInference::all_of_instance_types_are(inference, instance_types::JS_MAP_TYPE)
        {
            return Reducer::no_change();
        }
        let table = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_effect_node_control(
                Self::graph(this),
                SimplifiedOperatorBuilder::load_field(
                    Self::simplified(this),
                    &AccessBuilder::for_js_collection_table(),
                ),
                receiver,
                effect,
                control,
            ),
        );
        let entry = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_node_effect(
                Self::graph(this),
                SimplifiedOperatorBuilder::find_ordered_collection_entry(Self::simplified(this), CollectionKind::Map),
                table,
                key,
                effect,
                control,
            ),
        );
        let check = TFGraph::new_node::<Union<Smi, HeapNumber>>(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
            entry,
            JSGraph::minus_one_constant(Self::jsgraph(this)),
        );
        let branch = TFGraph::new_node_control_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::None, BranchSemantics::Unspecified),
            check,
            control,
        );
        // Key not found.
        let if_true = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_true(Self::common(this)),
            branch,
        );
        let etrue = effect.base.to_node_ptr();
        let vtrue = JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr();
        // Key found.
        let if_false = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            branch,
        );
        let mut efalse = effect.base.to_node_ptr();
        efalse = TFGraph::new_node_node_node_node_16(
            Self::graph(this),
            SimplifiedOperatorBuilder::load_element(
                Self::simplified(this),
                &AccessBuilder::for_ordered_hash_map_entry_value(),
            ),
            table,
            entry,
            efalse,
            if_false,
        );
        let vfalse = efalse;
        Control::assign(
            &raw mut control,
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::merge(Self::common(this), 2),
                if_true,
                if_false,
            ),
        );
        let value = TFGraph::new_node_node_control_node(
            Self::graph(this),
            CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Tagged, 2),
            vtrue,
            vfalse,
            control,
        );
        Effect::assign(
            &raw mut effect,
            TFGraph::new_node_node_control_node(
                Self::graph(this),
                CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                etrue,
                efalse,
                control,
            ),
        );
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            value,
            effect.base.to_node_ptr(),
            control.base.to_node_ptr(),
        );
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
        this: *mut Self,
        node: *mut Node,
        collection_kind: CollectionKind,
    ) -> Reduction {
        // We only optimize if we have target, receiver and key parameters.
        let n = JSCallNodeBaseVtable::<997>::new(node);
        if JSCallNodeBaseVtable::<997>::argument_count(&raw const n) != 1 {
            return Reducer::no_change();
        }
        let receiver = NodeProperties::get_value_input(node, 1);
        let mut effect = Effect::new(NodeProperties::get_effect_input(node, 0));
        let control = Control::new(NodeProperties::get_control_input(node, 0));
        let key = NodeProperties::get_value_input(node, 2);
        let instance_type = instance_type_for_collection_kind(collection_kind);
        rt::object!(inference = MapInference::construct(Self::broker(this), receiver, effect));
        if !MapInference::have_maps(inference) || !MapInference::all_of_instance_types_are(inference, instance_type) {
            return Reducer::no_change();
        }
        let table = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_effect_node_control(
                Self::graph(this),
                SimplifiedOperatorBuilder::load_field(
                    Self::simplified(this),
                    &AccessBuilder::for_js_collection_table(),
                ),
                receiver,
                effect,
                control,
            ),
        );
        let index = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_node_effect(
                Self::graph(this),
                SimplifiedOperatorBuilder::find_ordered_collection_entry(Self::simplified(this), collection_kind),
                table,
                key,
                effect,
                control,
            ),
        );
        let mut value = TFGraph::new_node::<Union<Smi, HeapNumber>>(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
            index,
            JSGraph::minus_one_constant(Self::jsgraph(this)),
        );
        value = TFGraph::new_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::boolean_not(Self::simplified(this)),
            value,
        );
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            value,
            effect.base.to_node_ptr(),
            control.base.to_node_ptr(),
        );
        AdvancedReducer::replace(value)
    }

    pub unsafe fn reduce_map_prototype_has(this: *mut Self, node: *mut Node) -> Reduction {
        Self::reduce_collection_prototype_has(this, node, CollectionKind::Map)
    }

    pub unsafe fn reduce_set_prototype_has(this: *mut Self, node: *mut Node) -> Reduction {
        Self::reduce_collection_prototype_has(this, node, CollectionKind::Set)
    }

    pub unsafe fn reduce_collection_iteration(
        this: *mut Self,
        node: *mut Node,
        collection_kind: CollectionKind,
        iteration_kind: IterationKind,
    ) -> Reduction {
        let receiver = NodeProperties::get_value_input(node, 1);
        let context = NodeProperties::get_context_input(node);
        let mut effect = Effect::new(NodeProperties::get_effect_input(node, 0));
        let control = Control::new(NodeProperties::get_control_input(node, 0));
        let type_ = instance_type_for_collection_kind(collection_kind);
        rt::object!(inference = MapInference::construct(Self::broker(this), receiver, effect));
        if !MapInference::have_maps(inference) || !MapInference::all_of_instance_types_are(inference, type_) {
            return Reducer::no_change();
        }
        let js_create_iterator = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_node_effect(
                Self::graph(this),
                JSOperatorBuilder::create_collection_iterator(Self::javascript(this), collection_kind, iteration_kind),
                receiver,
                context,
                effect,
                control,
            ),
        );
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            js_create_iterator,
            effect.base.to_node_ptr(),
            std::ptr::null_mut::<Node>(),
        );
        AdvancedReducer::replace(js_create_iterator)
    }

    pub unsafe fn reduce_collection_prototype_size(
        this: *mut Self,
        node: *mut Node,
        collection_kind: CollectionKind,
    ) -> Reduction {
        let receiver = NodeProperties::get_value_input(node, 1);
        let mut effect = Effect::new(NodeProperties::get_effect_input(node, 0));
        let control = Control::new(NodeProperties::get_control_input(node, 0));
        let type_ = instance_type_for_collection_kind(collection_kind);
        rt::object!(inference = MapInference::construct(Self::broker(this), receiver, effect));
        if !MapInference::have_maps(inference) || !MapInference::all_of_instance_types_are(inference, type_) {
            return Reducer::no_change();
        }
        let table = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_effect_node_control(
                Self::graph(this),
                SimplifiedOperatorBuilder::load_field(
                    Self::simplified(this),
                    &AccessBuilder::for_js_collection_table(),
                ),
                receiver,
                effect,
                control,
            ),
        );
        let value = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_effect_node_control(
                Self::graph(this),
                SimplifiedOperatorBuilder::load_field(
                    Self::simplified(this),
                    &AccessBuilder::for_ordered_hash_map_or_set_number_of_elements(),
                ),
                table,
                effect,
                control,
            ),
        );
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            value,
            effect.base.to_node_ptr(),
            control.base.to_node_ptr(),
        );
        AdvancedReducer::replace(value)
    }

    pub unsafe fn reduce_collection_iterator_prototype_next(
        this: *mut Self,
        node: *mut Node,
        entry_size: i32,
        empty_collection: Handle<HeapObject>,
        collection_iterator_instance_type_first: InstanceType,
        collection_iterator_instance_type_last: InstanceType,
    ) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
        if !matches!(CallParameters::speculation_mode(p), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        let receiver = JSCallNodeBaseVtable::<997>::receiver(&raw const n).to_node_ptr();
        let context = n.base.base.context().to_node_ptr();
        let mut effect = n.base.base.effect();
        let mut control = n.base.base.control();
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

        let receiver_instance_type: InstanceType;
        {
            rt::object!(inference = MapInference::construct(Self::broker(this), receiver, effect));
            if !MapInference::have_maps(inference) {
                return Reducer::no_change();
            }
            let receiver_maps = MapInference::get_maps(inference);
            receiver_instance_type = MapRef::instance_type(&(*receiver_maps).index(0));
            let mut i: usize = 1;
            while i < (*receiver_maps).size() {
                if MapRef::instance_type(&(*receiver_maps).index(i)) != receiver_instance_type {
                    return MapInference::no_change(inference);
                }
                i += 1;
            }
            if receiver_instance_type < collection_iterator_instance_type_first
                || receiver_instance_type > collection_iterator_instance_type_last
            {
                return MapInference::no_change(inference);
            }
            MapInference::rely_on_maps_prefer_stability(
                inference,
                Self::dependencies(this),
                Self::jsgraph(this),
                &raw mut effect,
                control,
                CallParameters::feedback(p),
            );
        }
        // Transition the JSCollectionIterator {receiver} if necessary
        // (i.e. there were certain mutations while we're iterating).
        let loop_ = Control::assign(
            &raw mut control,
            TFGraph::new_node_control_control(
                Self::graph(this),
                CommonOperatorBuilder::loop_(Self::common(this), 2, &FeedbackSource::new()),
                control,
                control,
            ),
        );
        let eloop = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_effect_effect(
                Self::graph(this),
                CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                effect,
                effect,
                loop_,
            ),
        );
        let terminate = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::terminate(Self::common(this)),
            eloop,
            loop_,
        );
        AdvancedReducer::merge_control_to_end(
            this as *mut AdvancedReducer,
            Self::graph(this),
            Self::common(this),
            terminate,
        );
        // Check if reached the final table of the {receiver}.
        let table = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_effect_node_control(
                Self::graph(this),
                SimplifiedOperatorBuilder::load_field(
                    Self::simplified(this),
                    &AccessBuilder::for_js_collection_iterator_table(),
                ),
                receiver,
                effect,
                control,
            ),
        );
        let next_table = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_effect_node_control(
                Self::graph(this),
                SimplifiedOperatorBuilder::load_field(
                    Self::simplified(this),
                    &AccessBuilder::for_ordered_hash_map_or_set_next_table(),
                ),
                table,
                effect,
                control,
            ),
        );
        let check = TFGraph::new_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::object_is_smi(Self::simplified(this)),
            next_table,
        );
        Control::assign(
            &raw mut control,
            TFGraph::new_node_control_node(
                Self::graph(this),
                CommonOperatorBuilder::branch(Self::common(this), BranchHint::True, BranchSemantics::Unspecified),
                check,
                control,
            ),
        );
        // Abort the {loop} when we reach the final table.
        let done_loop = TFGraph::new_node_operator_control(
            Self::graph(this),
            CommonOperatorBuilder::if_true(Self::common(this)),
            control,
        );
        let done_eloop = effect.base.to_node_ptr();
        // Migrate to the {next_table} otherwise.
        Control::assign(
            &raw mut control,
            TFGraph::new_node_operator_control(
                Self::graph(this),
                CommonOperatorBuilder::if_false(Self::common(this)),
                control,
            ),
        );
        // Self-heal the {receiver}s index.
        let mut index = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_effect_node_control(
                Self::graph(this),
                SimplifiedOperatorBuilder::load_field(
                    Self::simplified(this),
                    &AccessBuilder::for_js_collection_iterator_index(),
                ),
                receiver,
                effect,
                control,
            ),
        );
        let callable = Builtins::CallableFor(Self::isolate(this), builtin::OrderedHashTableHealIndex);
        let call_descriptor = Linkage::get_stub_call_descriptor(
            TFGraph::zone(Self::graph(this)),
            &callable.descriptor(),
            callable.descriptor().get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Eliminatable),
            StubCallMode::CallCodeObject,
        );
        index = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_node_node_number(
                Self::graph(this),
                CommonOperatorBuilder::call(Self::common(this), call_descriptor),
                JSGraph::heap_constant_no_hole(
                    Self::jsgraph(this),
                    Handle::<HeapObject>::from_handle::<Code>(callable.code()),
                ),
                table,
                index,
                JSGraph::no_context_constant(Self::jsgraph(this)),
                effect,
            ),
        );
        index = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_effect_node_control(
                Self::graph(this),
                CommonOperatorBuilder::type_guard(Self::common(this), (*TypeCache::get()).fixed_array_length_type),
                index,
                effect,
                control,
            ),
        );
        // Update the {index} and {table} on the {receiver}.
        Effect::assign(
            &raw mut effect,
            TFGraph::new_node_node_effect(
                Self::graph(this),
                SimplifiedOperatorBuilder::store_field(
                    Self::simplified(this),
                    &AccessBuilder::for_js_collection_iterator_index(),
                    true,
                ),
                receiver,
                index,
                effect,
                control,
            ),
        );
        Effect::assign(
            &raw mut effect,
            TFGraph::new_node_node_effect(
                Self::graph(this),
                SimplifiedOperatorBuilder::store_field(
                    Self::simplified(this),
                    &AccessBuilder::for_js_collection_iterator_table(),
                    true,
                ),
                receiver,
                next_table,
                effect,
                control,
            ),
        );
        // Tie the knot.
        Node::replace_input(loop_, 1, control.base.to_node_ptr());
        Node::replace_input(eloop, 1, effect.base.to_node_ptr());
        Control::assign(&raw mut control, done_loop);
        Effect::assign(&raw mut effect, done_eloop);
        // Get current index and table from the JSCollectionIterator {receiver}.
        let mut index = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_effect_node_control(
                Self::graph(this),
                SimplifiedOperatorBuilder::load_field(
                    Self::simplified(this),
                    &AccessBuilder::for_js_collection_iterator_index(),
                ),
                receiver,
                effect,
                control,
            ),
        );
        let table = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_effect_node_control(
                Self::graph(this),
                SimplifiedOperatorBuilder::load_field(
                    Self::simplified(this),
                    &AccessBuilder::for_js_collection_iterator_table(),
                ),
                receiver,
                effect,
                control,
            ),
        );
        // Create the {JSIteratorResult} first to ensure that we always have
        // a dominating Allocate node for the allocation folding phase.
        let iterator_result = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_true_effect(
                Self::graph(this),
                JSOperatorBuilder::create_iter_result_object(Self::javascript(this)),
                JSGraph::undefined_constant(Self::jsgraph(this)),
                JSGraph::true_constant(Self::jsgraph(this)),
                context,
                effect,
            ),
        );
        // Look for the next non-holey key, starting from {index} in the {table}.
        let mut controls = rt::room!([*mut Node; 2]);
        let mut effects = rt::room!([*mut Node; 3]);
        // Compute the currently used capacity.
        let number_of_buckets = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_effect_node_control(
                Self::graph(this),
                SimplifiedOperatorBuilder::load_field(
                    Self::simplified(this),
                    &AccessBuilder::for_ordered_hash_map_or_set_number_of_buckets(),
                ),
                table,
                effect,
                control,
            ),
        );
        let number_of_elements = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_effect_node_control(
                Self::graph(this),
                SimplifiedOperatorBuilder::load_field(
                    Self::simplified(this),
                    &AccessBuilder::for_ordered_hash_map_or_set_number_of_elements(),
                ),
                table,
                effect,
                control,
            ),
        );
        let number_of_deleted_elements = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_effect_node_control(
                Self::graph(this),
                SimplifiedOperatorBuilder::load_field(
                    Self::simplified(this),
                    &AccessBuilder::for_ordered_hash_map_or_set_number_of_deleted_elements(),
                ),
                table,
                effect,
                control,
            ),
        );
        let used_capacity = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_add(Self::simplified(this)),
            number_of_elements,
            number_of_deleted_elements,
        );
        // Skip holes and update the {index}.
        let loop_ = TFGraph::new_node_control_control(
            Self::graph(this),
            CommonOperatorBuilder::loop_(Self::common(this), 2, &FeedbackSource::new()),
            control,
            control,
        );
        let eloop = TFGraph::new_node_effect_effect(
            Self::graph(this),
            CommonOperatorBuilder::effect_phi(Self::common(this), 2),
            effect,
            effect,
            loop_,
        );
        let terminate = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::terminate(Self::common(this)),
            eloop,
            loop_,
        );
        AdvancedReducer::merge_control_to_end(
            this as *mut AdvancedReducer,
            Self::graph(this),
            Self::common(this),
            terminate,
        );
        let iloop = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Tagged, 2),
            index,
            index,
            loop_,
        );
        index = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_node_control_node(
                Self::graph(this),
                CommonOperatorBuilder::type_guard(Self::common(this), (*TypeCache::get()).fixed_array_length_type),
                iloop,
                eloop,
                control,
            ),
        );
        let check0 = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_less_than(Self::simplified(this)),
            index,
            used_capacity,
        );
        let branch0 = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::True, BranchSemantics::Unspecified),
            check0,
            loop_,
        );
        let if_false0 = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            branch0,
        );
        let mut efalse0 = effect.base.to_node_ptr();
        // Mark the {receiver} as exhausted.
        efalse0 = TFGraph::new_node_node_node_node_16(
            Self::graph(this),
            SimplifiedOperatorBuilder::store_field(
                Self::simplified(this),
                &AccessBuilder::for_js_collection_iterator_table(),
                true,
            ),
            receiver,
            JSGraph::heap_constant_no_hole(Self::jsgraph(this), empty_collection),
            efalse0,
            if_false0,
        );
        controls[0] = if_false0;
        effects[0] = efalse0;
        let if_true0 = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_true(Self::common(this)),
            branch0,
        );
        let mut etrue0 = effect.base.to_node_ptr();
        // Load the key of the entry.
        let entry_start_position = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_add(Self::simplified(this)),
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                SimplifiedOperatorBuilder::number_add(Self::simplified(this)),
                TFGraph::new_node_node_operator_node(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::number_multiply(Self::simplified(this)),
                    index,
                    JSGraph::constant_no_hole(Self::jsgraph(this), entry_size as f64),
                ),
                number_of_buckets,
            ),
            JSGraph::constant_no_hole(
                Self::jsgraph(this),
                OrderedHashTable::<OrderedHashMap, 2>::hash_table_start_index() as f64,
            ),
        );
        etrue0 = TFGraph::new_node_node_node_node_16(
            Self::graph(this),
            SimplifiedOperatorBuilder::load_element(Self::simplified(this), &AccessBuilder::for_fixed_array_element()),
            table,
            entry_start_position,
            etrue0,
            if_true0,
        );
        let entry_key = etrue0;
        // Advance the index.
        index = TFGraph::new_node::<Union<Smi, HeapNumber>>(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_add(Self::simplified(this)),
            index,
            JSGraph::one_constant(Self::jsgraph(this)),
        );
        let check1 = TFGraph::new_node::<Hole>(
            Self::graph(this),
            SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
            entry_key,
            JSGraph::hash_table_hole_constant(Self::jsgraph(this)),
        );
        let branch1 = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::False, BranchSemantics::Unspecified),
            check1,
            if_true0,
        );
        // Abort loop with resulting value.
        Control::assign(
            &raw mut control,
            TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_false(Self::common(this)),
                branch1,
            ),
        );
        Effect::assign(&raw mut effect, etrue0);
        let mut value = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_effect_node_control(
                Self::graph(this),
                CommonOperatorBuilder::type_guard(Self::common(this), Type::non_internal()),
                entry_key,
                effect,
                control,
            ),
        );
        let done = JSGraph::false_constant(Self::jsgraph(this)).to_node_ptr();
        // Advance the index on the {receiver}.
        Effect::assign(
            &raw mut effect,
            TFGraph::new_node_node_effect(
                Self::graph(this),
                SimplifiedOperatorBuilder::store_field(
                    Self::simplified(this),
                    &AccessBuilder::for_js_collection_iterator_index(),
                    true,
                ),
                receiver,
                index,
                effect,
                control,
            ),
        );
        // The actual {value} depends on the {receiver} iteration type.
        match receiver_instance_type {
            instance_types::JS_MAP_KEY_ITERATOR_TYPE | instance_types::JS_SET_VALUE_ITERATOR_TYPE => {}
            instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE => {
                value = Effect::assign(
                    &raw mut effect,
                    TFGraph::new_node_node_node_effect_4(
                        Self::graph(this),
                        JSOperatorBuilder::create_key_value_array(Self::javascript(this)),
                        value,
                        value,
                        context,
                        effect,
                    ),
                );
            }
            instance_types::JS_MAP_VALUE_ITERATOR_TYPE => {
                value = Effect::assign(
                    &raw mut effect,
                    TFGraph::new_node_node_effect(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::load_element(
                            Self::simplified(this),
                            &AccessBuilder::for_fixed_array_element(),
                        ),
                        table,
                        TFGraph::new_node_node_operator_node(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::number_add(Self::simplified(this)),
                            entry_start_position,
                            JSGraph::constant_no_hole(Self::jsgraph(this), OrderedHashMap::VALUE_OFFSET as f64),
                        ),
                        effect,
                        control,
                    ),
                );
            }
            instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE => {
                value = Effect::assign(
                    &raw mut effect,
                    TFGraph::new_node_node_effect(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::load_element(
                            Self::simplified(this),
                            &AccessBuilder::for_fixed_array_element(),
                        ),
                        table,
                        TFGraph::new_node_node_operator_node(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::number_add(Self::simplified(this)),
                            entry_start_position,
                            JSGraph::constant_no_hole(Self::jsgraph(this), OrderedHashMap::VALUE_OFFSET as f64),
                        ),
                        effect,
                        control,
                    ),
                );
                value = Effect::assign(
                    &raw mut effect,
                    TFGraph::new_node_node_node_effect_4(
                        Self::graph(this),
                        JSOperatorBuilder::create_key_value_array(Self::javascript(this)),
                        entry_key,
                        value,
                        context,
                        effect,
                    ),
                );
            }
            _ => {
                unreachable!();
            }
        }
        // Store final {value} and {done} into the {iterator_result}.
        Effect::assign(
            &raw mut effect,
            TFGraph::new_node_node_effect(
                Self::graph(this),
                SimplifiedOperatorBuilder::store_field(
                    Self::simplified(this),
                    &AccessBuilder::for_js_iterator_result_value(),
                    true,
                ),
                iterator_result,
                value,
                effect,
                control,
            ),
        );
        Effect::assign(
            &raw mut effect,
            TFGraph::new_node_node_effect(
                Self::graph(this),
                SimplifiedOperatorBuilder::store_field(
                    Self::simplified(this),
                    &AccessBuilder::for_js_iterator_result_done(),
                    true,
                ),
                iterator_result,
                done,
                effect,
                control,
            ),
        );
        controls[1] = control.base.to_node_ptr();
        effects[1] = effect.base.to_node_ptr();
        // Continue with next loop index.
        Node::replace_input(
            loop_,
            1,
            TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_true(Self::common(this)),
                branch1,
            ),
        );
        Node::replace_input(eloop, 1, etrue0);
        Node::replace_input(iloop, 1, index);
        let p_2 = &raw mut effects[2];
        *p_2 = TFGraph::new_node_with_input_count(
            Self::graph(this),
            CommonOperatorBuilder::merge(Self::common(this), 2),
            2,
            &raw mut controls as *const *mut Node,
            false,
        );
        Control::assign(&raw mut control, *p_2);
        Effect::assign(
            &raw mut effect,
            TFGraph::new_node_with_input_count(
                Self::graph(this),
                CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                3,
                &raw mut effects as *const *mut Node,
                false,
            ),
        );
        // Yield the final {iterator_result}.
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            iterator_result,
            effect.base.to_node_ptr(),
            control.base.to_node_ptr(),
        );
        AdvancedReducer::replace(iterator_result)
    }

    pub unsafe fn reduce_array_buffer_is_view(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let value =
            JSCallOrConstructNode::argument_or_undefined(&raw const n.base, 0, Self::jsgraph(this)).to_node_ptr();
        AdvancedReducer::relax_effects_and_controls(this as *mut AdvancedReducer, node);
        Node::replace_input(node, 0, value);
        Node::trim_input_count(node, 1);
        NodeProperties::change_op(node, SimplifiedOperatorBuilder::object_is_array_buffer_view(Self::simplified(this)));
        Reducer::changed(node)
    }

    pub unsafe fn reduce_array_buffer_view_accessor(
        this: *mut Self,
        node: *mut Node,
        instance_type: InstanceType,
        access: *const FieldAccess,
        builtin: Builtin,
    ) -> Reduction {
        // TODO(v8:11111): Optimize for JS_RAB_GSAB_DATA_VIEW_TYPE too.
        let receiver = TNode::<JSArrayBufferView>::unchecked_cast(NodeProperties::get_value_input(node, 1));
        let effect = Effect::new(NodeProperties::get_effect_input(node, 0));
        rt::object!(inference = MapInference::construct(Self::broker(this), receiver.to_node_ptr(), effect));
        if !MapInference::have_maps(inference) || !MapInference::all_of_instance_types_are(inference, instance_type) {
            return MapInference::no_change(inference);
        }
        if !MapInference::rely_on_maps_via_stability(inference, Self::dependencies(this)) {
            return MapInference::no_change(inference);
        }
        let depended_on_detaching_protector =
            CompilationDependencies::depend_on_array_buffer_detaching_protector(Self::dependencies(this));
        if !depended_on_detaching_protector && instance_type == instance_types::JS_DATA_VIEW_TYPE {
            // DataView prototype accessors throw on detached ArrayBuffers instead of
            // return 0, so skip the optimization.
            //
            // TODO(turbofan): Ideally we would bail out if the buffer is actually
            // detached.
            return MapInference::no_change(inference);
        }
        rt::object!(
            a = JSCallReducerAssembler::construct(this, node, effect.base.to_node_ptr(), std::ptr::null_mut::<Node>())
        );
        // Load the {receiver}s field.
        let mut value = JSCallReducerAssembler::enter_machine_graph(
            a,
            JSGraphAssembler::load_field::<UintPtrT>(
                a as *mut JSGraphAssembler,
                access,
                TNode::<HeapObject>::from_t_node_js_array_buffer_view(receiver),
            ),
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
            value = JSGraphAssembler::machine_select(
                a as *mut JSGraphAssembler,
                JSGraphAssembler::array_buffer_view_detached_bit(a as *mut JSGraphAssembler, receiver),
                GraphAssembler::uint_ptr_constant(a as *mut GraphAssembler, 0),
                value,
                BranchHint::False,
            );
        }
        if builtin == builtin::TypedArrayPrototypeLength {
            let byte_length = value;
            // Divide the byte length by element size.
            let map = JSGraphAssembler::load_map(
                a as *mut JSGraphAssembler,
                TNode::<HeapObject>::unchecked_cast(receiver.to_node_ptr()),
            );
            let elements_kind = JSGraphAssembler::load_elements_kind(a as *mut JSGraphAssembler, map);
            let shift =
                JSGraphAssembler::lookup_byte_shift_for_elements_kind(a as *mut JSGraphAssembler, elements_kind);
            value = TNode::<UintPtrT>::unchecked_cast(GraphAssembler::word_shr(
                a as *mut GraphAssembler,
                byte_length.to_node_ptr(),
                GraphAssembler::change_uint32_to_uint_ptr(
                    a as *mut GraphAssembler,
                    SloppyTNode::<Uint32T>::from_t_node(shift),
                )
                .to_node_ptr(),
            ));
        }
        let result = JSCallReducerAssembler::exit_machine_graph(
            a,
            value,
            MachineType::PointerRepresentation(),
            (*TypeCache::get()).js_typed_array_length_type,
        );
        Self::replace_with_subgraph(this, a, result.to_node_ptr())
    }

    pub unsafe fn reduce_data_view_access(
        this: *mut Self,
        node: *mut Node,
        access: DataViewAccess,
        element_type: ExternalArrayType,
    ) -> Reduction {
        // TODO(v8:11111): Optimize for JS_RAB_GSAB_DATA_VIEW_TYPE too.
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
        let element_size = external_array_element_size(element_type) as usize;
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        let receiver = JSCallNodeBaseVtable::<997>::receiver(&raw const n).to_node_ptr();
        let mut offset = JSCallOrConstructNode::argument_or(
            &raw const n.base,
            0,
            TNode::<Object>::from_t_node_number(JSGraph::zero_constant(Self::jsgraph(this))),
        )
        .to_node_ptr();
        let mut value: *mut Node = std::ptr::null_mut::<Node>();
        if !is64() && (element_type == EXTERNAL_BIGINT64_ARRAY || element_type == EXTERNAL_BIG_UINT64_ARRAY) {
            return Reducer::no_change();
        }
        if matches!(access, DataViewAccess::Set) {
            value =
                JSCallOrConstructNode::argument_or_undefined(&raw const n.base, 1, Self::jsgraph(this)).to_node_ptr();
        }
        let endian_index: i32 = if matches!(access, DataViewAccess::Get) { 1 } else { 2 };
        let mut is_little_endian = JSCallOrConstructNode::argument_or(
            &raw const n.base,
            endian_index,
            TNode::<Object>::from_t_node_false(JSGraph::false_constant(Self::jsgraph(this))),
        )
        .to_node_ptr();
        if !matches!(CallParameters::speculation_mode(p), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        // Only do stuff if the {receiver} is really a DataView.
        rt::object!(inference = MapInference::construct(Self::broker(this), receiver, effect));
        if !MapInference::have_maps(inference)
            || !MapInference::all_of_instance_types_are(inference, instance_types::JS_DATA_VIEW_TYPE)
        {
            return Reducer::no_change();
        }
        // Check that the {offset} is within range for the {receiver}.
        let m = HeapObjectMatcherImpl::new(receiver);
        if ValueMatcherHeapObject::has_resolved_value(&raw const m.base)
            && ObjectRef::is_js_data_view(&HeapObjectMatcherImpl::ref_(&raw const m, Self::broker(this)).base)
        {
            // We only deal with DataViews here whose [[byte_length]] is at least
            // {element_size}, as for all other DataViews it'll be out-of-bounds.
            let dataview =
                ObjectRef::as_js_data_view(&HeapObjectMatcherImpl::ref_(&raw const m, Self::broker(this)).base);
            let length = JSDataViewRef::byte_length(&raw const dataview);
            if length < element_size {
                return Reducer::no_change();
            }
            // Check that the {offset} is within range of the {length}.
            let mut byte_length = JSGraph::constant_no_hole(
                Self::jsgraph(this),
                length.wrapping_sub(element_size.wrapping_sub(1)) as f64,
            );
            offset = Effect::assign(
                &raw mut effect,
                TFGraph::new_node_node_effect(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::check_bounds(
                        Self::simplified(this),
                        CallParameters::feedback(p),
                        FlagsBytecodeGraphBuilderFlag::from_flag(check_bounds_flag::ALLOW64_BIT_BOUNDS),
                    ),
                    offset,
                    byte_length,
                    effect,
                    control,
                ),
            );
        } else {
            // We only deal with DataViews here that have Smi [[byte_length]]s.
            let mut byte_length = Effect::assign(
                &raw mut effect,
                TFGraph::new_node_effect_node_control(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::load_field(
                        Self::simplified(this),
                        &AccessBuilder::for_js_array_buffer_view_byte_length(),
                    ),
                    receiver,
                    effect,
                    control,
                ),
            );
            if element_size > 1 {
                // For non-byte accesses we also need to check that the {offset}
                // plus the {element_size}-1 fits within the given {byte_length}.
                // So to keep this as a single check on the {offset}, we subtract
                // the {element_size}-1 from the {byte_length} here (clamped to
                // positive safe integer range), and perform a check against that
                // with the {offset} below.
                byte_length = TFGraph::new_node_node_operator_t_node::<Union<Smi, HeapNumber>>(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::number_max(Self::simplified(this)),
                    JSGraph::zero_constant(Self::jsgraph(this)),
                    TFGraph::new_node_node_operator_node(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::number_subtract(Self::simplified(this)),
                        byte_length,
                        JSGraph::constant_no_hole(Self::jsgraph(this), (element_size - 1) as f64),
                    ),
                );
            }
            // Check that the {offset} is within range of the {byte_length}.
            offset = Effect::assign(
                &raw mut effect,
                TFGraph::new_node_node_effect(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::check_bounds(
                        Self::simplified(this),
                        CallParameters::feedback(p),
                        FlagsBytecodeGraphBuilderFlag::from_flag(check_bounds_flag::ALLOW64_BIT_BOUNDS),
                    ),
                    offset,
                    byte_length,
                    effect,
                    control,
                ),
            );
        }
        // Coerce {is_little_endian} to boolean.
        is_little_endian = TFGraph::new_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::to_boolean(Self::simplified(this)),
            is_little_endian,
        );
        // Coerce {value} to Number.
        if matches!(access, DataViewAccess::Set) {
            if element_type == EXTERNAL_BIGINT64_ARRAY || element_type == EXTERNAL_BIG_UINT64_ARRAY {
                value = Effect::assign(
                    &raw mut effect,
                    TFGraph::new_node_effect_node_control(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::speculative_to_bigint(
                            Self::simplified(this),
                            BigIntOperationHint::BigInt,
                            CallParameters::feedback(p),
                        ),
                        value,
                        effect,
                        control,
                    ),
                );
            } else {
                value = Effect::assign(
                    &raw mut effect,
                    TFGraph::new_node_effect_node_control(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::speculative_to_number(
                            Self::simplified(this),
                            NumberOperationHint::NumberOrOddball,
                            CallParameters::feedback(p),
                        ),
                        value,
                        effect,
                        control,
                    ),
                );
            }
        }
        // We need to retain either the {receiver} itself or its backing
        // JSArrayBuffer to make sure that the GC doesn't collect the raw
        // memory. We default to {receiver} here, and only use the buffer
        // if we anyways have to load it (to reduce register pressure).
        let mut buffer_or_receiver = receiver;
        let depend_on_detaching =
            CompilationDependencies::depend_on_array_buffer_detaching_protector(Self::dependencies(this));
        let depend_on_mutable: bool = if matches!(access, DataViewAccess::Set) {
            CompilationDependencies::depend_on_array_buffer_mutable_protector(Self::dependencies(this))
        } else {
            true
        };
        if !depend_on_detaching || !depend_on_mutable {
            // Get the underlying buffer and check that it has not been detached.
            let buffer = Effect::assign(
                &raw mut effect,
                TFGraph::new_node_effect_node_control(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::load_field(
                        Self::simplified(this),
                        &AccessBuilder::for_js_array_buffer_view_buffer(),
                    ),
                    receiver,
                    effect,
                    control,
                ),
            );
            // Bail out if the {buffer} was detached.
            let buffer_bit_field = Effect::assign(
                &raw mut effect,
                TFGraph::new_node_effect_node_control(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::load_field(
                        Self::simplified(this),
                        &AccessBuilder::for_js_array_buffer_bit_field(),
                    ),
                    buffer,
                    effect,
                    control,
                ),
            );
            let check = TFGraph::new_node::<Union<Smi, HeapNumber>>(
                Self::graph(this),
                SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
                TFGraph::new_node_node_operator_node(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::number_bitwise_and(Self::simplified(this)),
                    buffer_bit_field,
                    JSGraph::constant_no_hole(
                        Self::jsgraph(this),
                        JSArrayBuffer::not_valid_mask(if matches!(access, DataViewAccess::Set) {
                            TypedArrayAccessMode::Write
                        } else {
                            TypedArrayAccessMode::Read
                        }) as f64,
                    ),
                ),
                JSGraph::zero_constant(Self::jsgraph(this)),
            );
            Effect::assign(
                &raw mut effect,
                TFGraph::new_node_effect_node_control(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::check_if(
                        Self::simplified(this),
                        DeoptimizeReason::ArrayBufferWasDetached,
                        CallParameters::feedback(p),
                    ),
                    check,
                    effect,
                    control,
                ),
            );
            // We can reduce register pressure by holding on to the {buffer}
            // now to retain the backing store memory.
            buffer_or_receiver = buffer;
        }
        // Load the {receiver}s data pointer.
        let data_pointer = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_effect_node_control(
                Self::graph(this),
                SimplifiedOperatorBuilder::load_field(
                    Self::simplified(this),
                    &AccessBuilder::for_js_data_view_data_pointer(),
                ),
                receiver,
                effect,
                control,
            ),
        );
        match access {
            DataViewAccess::Get => {
                // Perform the load.
                value = Effect::assign(
                    &raw mut effect,
                    TFGraph::new_node_node_node_node(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::load_data_view_element(
                            Self::simplified(this),
                            &raw const element_type,
                        ),
                        buffer_or_receiver,
                        data_pointer,
                        offset,
                        is_little_endian,
                        effect,
                        control,
                    ),
                );
            }
            DataViewAccess::Set => {
                // Perform the store.
                Effect::assign(
                    &raw mut effect,
                    TFGraph::new_node_node_node_node_4(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::store_data_view_element(
                            Self::simplified(this),
                            &raw const element_type,
                        ),
                        buffer_or_receiver,
                        data_pointer,
                        offset,
                        value,
                        is_little_endian,
                        effect,
                        control,
                    ),
                );
                value = JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr();
            }
        }
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            value,
            effect.base.to_node_ptr(),
            control.base.to_node_ptr(),
        );
        Reducer::changed(value)
    }

    /// ES6 section 18.2.2 isFinite ( number )
    pub unsafe fn reduce_global_is_finite(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
        if !matches!(CallParameters::speculation_mode(p), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        if JSCallNodeBaseVtable::<997>::argument_count(&raw const n) < 1 {
            let value = JSGraph::false_constant(Self::jsgraph(this)).to_node_ptr();
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                value,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::replace(value);
        }
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        let mut input = JSCallOrConstructNode::argument(&raw const n.base, 0).to_node_ptr();
        input = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_effect_node_control(
                Self::graph(this),
                SimplifiedOperatorBuilder::speculative_to_number(
                    Self::simplified(this),
                    NumberOperationHint::NumberOrOddball,
                    CallParameters::feedback(p),
                ),
                input,
                effect,
                control,
            ),
        );
        let value = TFGraph::new_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_is_finite(Self::simplified(this)),
            input,
        );
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            value,
            effect.base.to_node_ptr(),
            std::ptr::null_mut::<Node>(),
        );
        AdvancedReducer::replace(value)
    }

    /// ES6 section 18.2.3 isNaN ( number )
    pub unsafe fn reduce_global_is_nan(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
        if !matches!(CallParameters::speculation_mode(p), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        if JSCallNodeBaseVtable::<997>::argument_count(&raw const n) < 1 {
            let value = JSGraph::true_constant(Self::jsgraph(this)).to_node_ptr();
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                value,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::replace(value);
        }
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        let mut input = JSCallOrConstructNode::argument(&raw const n.base, 0).to_node_ptr();
        input = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_effect_node_control(
                Self::graph(this),
                SimplifiedOperatorBuilder::speculative_to_number(
                    Self::simplified(this),
                    NumberOperationHint::NumberOrOddball,
                    CallParameters::feedback(p),
                ),
                input,
                effect,
                control,
            ),
        );
        let value = TFGraph::new_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_is_nan(Self::simplified(this)),
            input,
        );
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            value,
            effect.base.to_node_ptr(),
            std::ptr::null_mut::<Node>(),
        );
        AdvancedReducer::replace(value)
    }

    /// ES6 section 20.3.4.10 Date.prototype.getTime ( )
    pub unsafe fn reduce_date_prototype_get_time(this: *mut Self, node: *mut Node) -> Reduction {
        let receiver = NodeProperties::get_value_input(node, 1);
        let mut effect = Effect::new(NodeProperties::get_effect_input(node, 0));
        let control = Control::new(NodeProperties::get_control_input(node, 0));
        rt::object!(inference = MapInference::construct(Self::broker(this), receiver, effect));
        if !MapInference::have_maps(inference)
            || !MapInference::all_of_instance_types_are(inference, instance_types::JS_DATE_TYPE)
        {
            return Reducer::no_change();
        }
        let value = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_effect_node_control(
                Self::graph(this),
                SimplifiedOperatorBuilder::load_field(Self::simplified(this), &AccessBuilder::for_js_date_value()),
                receiver,
                effect,
                control,
            ),
        );
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            value,
            effect.base.to_node_ptr(),
            control.base.to_node_ptr(),
        );
        AdvancedReducer::replace(value)
    }

    /// https://tc39.es/ecma262/#sec-date.prototype.getdate
    /// https://tc39.es/ecma262/#sec-date.prototype.getday
    /// https://tc39.es/ecma262/#sec-date.prototype.getfullyear
    /// https://tc39.es/ecma262/#sec-date.prototype.gethours
    /// https://tc39.es/ecma262/#sec-date.prototype.getminutes
    /// https://tc39.es/ecma262/#sec-date.prototype.getmonth
    /// https://tc39.es/ecma262/#sec-date.prototype.getseconds
    pub unsafe fn reduce_date_prototype_get_field(
        this: *mut Self,
        node: *mut Node,
        field: JSDateFieldIndex,
    ) -> Reduction {
        if !(*V8_FLAGS.p()).turbofan_inline_date_accessors.to_bool() {
            return Reducer::no_change();
        }
        let receiver = NodeProperties::get_value_input(node, 1);
        let effect = Effect::new(NodeProperties::get_effect_input(node, 0));
        let control = Control::new(NodeProperties::get_control_input(node, 0));
        rt::object!(inference = MapInference::construct(Self::broker(this), receiver, effect));
        if !MapInference::have_maps(inference)
            || !MapInference::all_of_instance_types_are(inference, instance_types::JS_DATE_TYPE)
        {
            return Reducer::no_change();
        }
        if !CompilationDependencies::depend_on_no_date_time_configuration_change_protector(Self::dependencies(this)) {
            return Reducer::no_change();
        }
        rt::object!(
            gasm = JSGraphAssembler::construct(
                Self::broker(this),
                Self::jsgraph(this),
                MachineGraph::zone(Self::jsgraph(this) as *const MachineGraph),
                BranchSemantics::JS,
                &mut rt::scoped(OptionalFn_20::from_nullopt_t(NULLOPT)).0,
                false
            )
        );
        GraphAssembler::initialize_effect_control(
            gasm as *mut GraphAssembler,
            effect.base.to_node_ptr(),
            control.base.to_node_ptr(),
        );
        let value = JSGraphAssembler::load_field::<Object>(
            gasm,
            &AccessBuilder::for_js_date_field(field),
            TNode::<HeapObject>::unchecked_cast(receiver),
        )
        .to_node_ptr();
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            value,
            GraphAssembler::effect(gasm as *const GraphAssembler).base.to_node_ptr(),
            GraphAssembler::control(gasm as *const GraphAssembler).base.to_node_ptr(),
        );
        AdvancedReducer::replace(value)
    }

    /// ES6 section 20.3.3.1 Date.now ( )
    pub unsafe fn reduce_date_now(this: *mut Self, node: *mut Node) -> Reduction {
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        effect = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::date_now(Self::simplified(this)),
            effect,
            control,
        );
        let value = effect;
        AdvancedReducer::replace_with_value(this as *mut AdvancedReducer, node, value, effect, control);
        AdvancedReducer::replace(value)
    }

    /// ES6 section 20.1.2.13 Number.parseInt ( string, radix )
    pub unsafe fn reduce_number_parse_int(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        if JSCallNodeBaseVtable::<997>::argument_count(&raw const n) < 1 {
            let value = JSGraph::nan_constant(Self::jsgraph(this)).to_node_ptr();
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                value,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::replace(value);
        }
        let effect = n.base.base.effect();
        let control = n.base.base.control();
        let context = n.base.base.context().to_node_ptr();
        let frame_state = n.base.base.frame_state();
        let object = JSCallOrConstructNode::argument(&raw const n.base, 0).to_node_ptr();
        let radix =
            JSCallOrConstructNode::argument_or_undefined(&raw const n.base, 1, Self::jsgraph(this)).to_node_ptr();
        // Try constant-folding when input is a string constant.
        let object_matcher = HeapObjectMatcherImpl::new(object);
        let radix_object_matcher = HeapObjectMatcherImpl::new(radix);
        let radix_number_matcher = FloatMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::new(radix);
        if ValueMatcherHeapObject::has_resolved_value(&raw const object_matcher.base)
            && ObjectRef::is_string(&HeapObjectMatcherImpl::ref_(&raw const object_matcher, Self::broker(this)).base)
            && (HeapObjectMatcherImpl::is(
                &raw const radix_object_matcher,
                &Handle::<HeapObject>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                )),
            ) || ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::has_resolved_value(
                &raw const radix_number_matcher.base,
            ))
        {
            let mut input_value =
                ObjectRef::as_string(&HeapObjectMatcherImpl::ref_(&raw const object_matcher, Self::broker(this)).base);
            // {undefined} is treated same as 0.
            let radix_value: i32 = if HeapObjectMatcherImpl::is(
                &raw const radix_object_matcher,
                &Handle::<HeapObject>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                )),
            ) {
                0
            } else {
                double_to_int32(*ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::resolved_value(
                    &raw const radix_number_matcher.base,
                ))
            };
            if radix_value != 0 && (radix_value < 2 || radix_value > 36) {
                let value = JSGraph::nan_constant(Self::jsgraph(this)).to_node_ptr();
                AdvancedReducer::replace_with_value(
                    this as *mut AdvancedReducer,
                    node,
                    value,
                    std::ptr::null_mut::<Node>(),
                    std::ptr::null_mut::<Node>(),
                );
                return AdvancedReducer::replace(value);
            }
            let mut number = StringRef::to_int(&raw mut input_value, Self::broker(this), radix_value);
            if number.base.base.base.base.base.has_value() {
                let result = TFGraph::new_node_2(
                    Self::graph(this),
                    CommonOperatorBuilder::number_constant(
                        Self::common(this),
                        *optional::<f64>::value_mut(&raw mut number),
                    ),
                );
                AdvancedReducer::replace_with_value(
                    this as *mut AdvancedReducer,
                    node,
                    result,
                    std::ptr::null_mut::<Node>(),
                    std::ptr::null_mut::<Node>(),
                );
                return AdvancedReducer::replace(result);
            }
        }
        Node::replace_input(node, 0, object);
        Node::replace_input(node, 1, radix);
        Node::replace_input(node, 2, context);
        Node::replace_input(node, 3, frame_state.base.base.to_node_ptr());
        Node::replace_input(node, 4, effect.base.to_node_ptr());
        Node::replace_input(node, 5, control.base.to_node_ptr());
        Node::trim_input_count(node, 6);
        NodeProperties::change_op(node, JSOperatorBuilder::parse_int(Self::javascript(this)));
        Reducer::changed(node)
    }

    pub unsafe fn reduce_regexp_prototype_test(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
        if (*V8_FLAGS.p()).force_slow_path.to_bool() {
            return Reducer::no_change();
        }
        if JSCallNodeBaseVtable::<997>::argument_count(&raw const n) < 1 {
            return Reducer::no_change();
        }
        if !matches!(CallParameters::speculation_mode(p), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        let regexp = JSCallNodeBaseVtable::<997>::receiver(&raw const n).to_node_ptr();
        // Only the initial JSRegExp map is valid here, since the following lastIndex
        // check as well as the lowered builtin call rely on a known location of the
        // lastIndex field.
        let regexp_initial_map = JSFunctionRef::initial_map(
            &NativeContextRef::regexp_function(&Self::native_context(this), Self::broker(this)),
            Self::broker(this),
        );
        rt::object!(inference = MapInference::construct(Self::broker(this), regexp, effect));
        if !MapInference::is(inference, regexp_initial_map) {
            return MapInference::no_change(inference);
        }
        let regexp_maps = MapInference::get_maps(inference);
        let mut access_infos = ZoneVector::<PropertyAccessInfo>::new(TFGraph::zone(Self::graph(this)));
        rt::local!(
            access_info_factory = AccessInfoFactory::construct(Self::broker(this), TFGraph::zone(Self::graph(this)))
        );
        let mut begin = ZoneCompactSet::<MapRef>::begin(regexp_maps);
        let end = ZoneCompactSet::<MapRef>::end(regexp_maps);
        while begin.ne(end) {
            let map = begin.deref();
            {
                rt::local!(
                    PropertyAccessInfo,
                    t = JSHeapBroker::get_property_access_info(
                        Self::broker(this),
                        map,
                        JSHeapBroker::exec_string(Self::broker(this)).base.base,
                        AccessMode::Load,
                        OptionalRef::<ObjectRef>::new()
                    )
                );
                ZoneVector::<PropertyAccessInfo>::push_back_move_4(&raw mut access_infos, t);
            }
            ZoneCompactSetConstIterator::inc(&raw mut begin);
        }
        rt::local!(ai_exec, PropertyAccessInfo);
        {
            rt::local!(t = ZoneVector::<PropertyAccessInfo>::construct_copy(&raw const access_infos));
            AccessInfoFactory::finalize_property_access_infos_as_one(ai_exec, access_info_factory, t, AccessMode::Load);
        }
        if PropertyAccessInfo::is_invalid(ai_exec) {
            return MapInference::no_change(inference);
        }
        if !PropertyAccessInfo::is_fast_data_constant(ai_exec) {
            return MapInference::no_change(inference);
        }
        // Do not reduce if the exec method is not on the prototype chain.
        let holder = PropertyAccessInfo::holder(ai_exec);
        if !holder.has_value() {
            return MapInference::no_change(inference);
        }
        // Bail out if the exec method is not the original one.
        if PropertyAccessInfo::field_representation(ai_exec).is_double() {
            return MapInference::no_change(inference);
        }
        let constant = JSObjectRef::get_own_fast_constant_data_property(
            ArrowOperatorHelper::<JSObjectRef>::arrow(&mut holder.arrow()),
            Self::broker(this),
            PropertyAccessInfo::field_representation(ai_exec),
            PropertyAccessInfo::field_index(ai_exec),
            Self::dependencies(this),
        );
        if !constant.has_value()
            || !ObjectRef::equals(
                ArrowOperatorHelper::<ObjectRef>::arrow(&mut constant.arrow_object_ref()),
                NativeContextRef::regexp_exec_function(&Self::native_context(this), Self::broker(this))
                    .base
                    .base
                    .base
                    .base,
            )
        {
            return MapInference::no_change(inference);
        }
        // Add proper dependencies on the {regexp}s [[Prototype]]s.
        CompilationDependencies::depend_on_stable_prototype_chains(
            Self::dependencies(this),
            PropertyAccessInfo::lookup_start_object_maps(ai_exec),
            WhereToStart::StartAtPrototype,
            OptionalRef::<JSObjectRef>::from_ref_js_object_ref(holder.value()),
        );
        MapInference::rely_on_maps_prefer_stability(
            inference,
            Self::dependencies(this),
            Self::jsgraph(this),
            &raw mut effect,
            control,
            CallParameters::feedback(p),
        );
        let context = n.base.base.context().to_node_ptr();
        let frame_state = n.base.base.frame_state();
        let search = JSCallOrConstructNode::argument(&raw const n.base, 0).to_node_ptr();
        let search_string = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_effect_node_control(
                Self::graph(this),
                SimplifiedOperatorBuilder::check_string(Self::simplified(this), CallParameters::feedback(p)),
                search,
                effect,
                control,
            ),
        );
        let last_index = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_effect_node_control(
                Self::graph(this),
                SimplifiedOperatorBuilder::load_field(
                    Self::simplified(this),
                    &AccessBuilder::for_js_regexp_last_index(),
                ),
                regexp,
                effect,
                control,
            ),
        );
        let last_index_smi = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_effect_node_control(
                Self::graph(this),
                SimplifiedOperatorBuilder::check_smi(Self::simplified(this), CallParameters::feedback(p)),
                last_index,
                effect,
                control,
            ),
        );
        let is_positive = TFGraph::new_node_node_operator_t_node::<Union<Smi, HeapNumber>>(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_less_than_or_equal(Self::simplified(this)),
            JSGraph::zero_constant(Self::jsgraph(this)),
            last_index_smi,
        );
        Effect::assign(
            &raw mut effect,
            TFGraph::new_node_effect_node_control(
                Self::graph(this),
                SimplifiedOperatorBuilder::check_if(
                    Self::simplified(this),
                    DeoptimizeReason::NotASmi,
                    CallParameters::feedback(p),
                ),
                is_positive,
                effect,
                control,
            ),
        );
        Node::replace_input(node, 0, regexp);
        Node::replace_input(node, 1, search_string);
        Node::replace_input(node, 2, context);
        Node::replace_input(node, 3, frame_state.base.base.to_node_ptr());
        Node::replace_input(node, 4, effect.base.to_node_ptr());
        Node::replace_input(node, 5, control.base.to_node_ptr());
        Node::trim_input_count(node, 6);
        NodeProperties::change_op(node, JSOperatorBuilder::regexp_test(Self::javascript(this)));
        Reducer::changed(node)
    }

    /// https://tc39.es/ecma262/#sec-number-constructor
    pub unsafe fn reduce_number_constructor(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let target = JSCallNodeBaseVtable::<997>::target(&raw const n).to_node_ptr();
        let receiver = JSCallNodeBaseVtable::<997>::receiver(&raw const n).to_node_ptr();
        let value = JSCallOrConstructNode::argument_or(
            &raw const n.base,
            0,
            TNode::<Object>::from_t_node_number(JSGraph::zero_constant(Self::jsgraph(this))),
        )
        .to_node_ptr();
        let context = n.base.base.context().to_node_ptr();
        let frame_state = n.base.base.frame_state();
        // Create the artificial frame state in the middle of the Number constructor.
        let shared_info = JSFunctionRef::shared(
            &NativeContextRef::number_function(&Self::native_context(this), Self::broker(this)),
            Self::broker(this),
        );
        let continuation_frame_state = create_generic_lazy_deopt_continuation_frame_state(
            Self::jsgraph(this),
            shared_info,
            target,
            context,
            receiver,
            frame_state.base.base.to_node_ptr(),
        )
        .base
        .base
        .to_node_ptr();
        // Convert the {value} to a Number.
        NodeProperties::replace_value_inputs(node, value);
        NodeProperties::change_op(node, JSOperatorBuilder::to_number_convert_bigint(Self::javascript(this)));
        NodeProperties::replace_frame_state_input(node, continuation_frame_state);
        Reducer::changed(node)
    }

    /// https://tc39.es/ecma262/#sec-bigint-constructor
    pub unsafe fn reduce_bigint_constructor(this: *mut Self, node: *mut Node) -> Reduction {
        if !MachineOperatorBuilder::is64(MachineGraph::machine(Self::jsgraph(this) as *const MachineGraph)) {
            return Reducer::no_change();
        }
        let n = JSCallNodeBaseVtable::<997>::new(node);
        if JSCallNodeBaseVtable::<997>::argument_count(&raw const n) < 1 {
            return Reducer::no_change();
        }
        let target = JSCallNodeBaseVtable::<997>::target(&raw const n).to_node_ptr();
        let receiver = JSCallNodeBaseVtable::<997>::receiver(&raw const n).to_node_ptr();
        let value = JSCallOrConstructNode::argument(&raw const n.base, 0).to_node_ptr();
        let context = n.base.base.context().to_node_ptr();
        let frame_state = n.base.base.frame_state();
        // Create the artificial frame state in the middle of the BigInt constructor.
        let shared_info = JSFunctionRef::shared(
            &NativeContextRef::bigint_function(&Self::native_context(this), Self::broker(this)),
            Self::broker(this),
        );
        let continuation_frame_state = create_generic_lazy_deopt_continuation_frame_state(
            Self::jsgraph(this),
            shared_info,
            target,
            context,
            receiver,
            frame_state.base.base.to_node_ptr(),
        )
        .base
        .base
        .to_node_ptr();
        // Convert the {value} to a BigInt.
        NodeProperties::replace_value_inputs(node, value);
        NodeProperties::change_op(node, JSOperatorBuilder::to_bigint_convert_number(Self::javascript(this)));
        NodeProperties::replace_frame_state_input(node, continuation_frame_state);
        Reducer::changed(node)
    }

    pub unsafe fn reduce_bigint_as_n(this: *mut Self, node: *mut Node, builtin: Builtin) -> Reduction {
        if !MachineOperatorBuilder::is64(MachineGraph::machine(Self::jsgraph(this) as *const MachineGraph)) {
            return Reducer::no_change();
        }
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let p = JSCallNodeBaseVtable::<997>::parameters(&raw const n);
        if !matches!(CallParameters::speculation_mode(p), SpeculationMode::AllowSpeculation) {
            return Reducer::no_change();
        }
        if JSCallNodeBaseVtable::<997>::argument_count(&raw const n) < 2 {
            return Reducer::no_change();
        }
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        let bits = JSCallOrConstructNode::argument(&raw const n.base, 0).to_node_ptr();
        let mut value = JSCallOrConstructNode::argument(&raw const n.base, 1).to_node_ptr();
        let matcher = FloatMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::new(bits);
        if FloatMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::is_integer(&raw const matcher)
            && FloatMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::is_in_range(
                &raw const matcher,
                &0.0,
                &64.0,
            )
        {
            let bits_value: i32 = rt::f64_to_i32(
                *ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::resolved_value(&raw const matcher.base),
            );
            value = Effect::assign(
                &raw mut effect,
                TFGraph::new_node_effect_node_control(
                    Self::graph(this),
                    if builtin == builtin::BigIntAsIntN {
                        SimplifiedOperatorBuilder::speculative_bigint_as_int_n(
                            Self::simplified(this),
                            bits_value,
                            CallParameters::feedback(p),
                        )
                    } else {
                        SimplifiedOperatorBuilder::speculative_bigint_as_uint_n(
                            Self::simplified(this),
                            bits_value,
                            CallParameters::feedback(p),
                        )
                    },
                    value,
                    effect,
                    control,
                ),
            );
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                value,
                effect.base.to_node_ptr(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::replace(value);
        }
        Reducer::no_change()
    }

    pub unsafe fn try_reduce_js_call_math_min_max_with_array_like(
        this: *mut Self,
        node: *mut Node,
    ) -> optional<Reduction> {
        if !(*V8_FLAGS.p()).turbo_optimize_math_minmax.to_bool() {
            return optional::from_nullopt_t(NULLOPT);
        }
        let n = JSCallNodeBaseVtable::<999>::new(node);
        let p = JSCallNodeBaseVtable::<999>::parameters(&raw const n);
        let target = JSCallNodeBaseVtable::<999>::target(&raw const n).to_node_ptr();
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        if !matches!(CallParameters::speculation_mode(p), SpeculationMode::AllowSpeculation) {
            return optional::from_nullopt_t(NULLOPT);
        }
        if JSCallNodeBaseVtable::<999>::argument_count(&raw const n) != 1 {
            return optional::from_nullopt_t(NULLOPT);
        }
        if !CompilationDependencies::depend_on_no_elements_protector(Self::dependencies(this)) {
            return optional::from_nullopt_t(NULLOPT);
        }
        // These ops are handled by reduce_call_or_construct_with_array_like_or_spread.
        // IrOpcode::JSCreateEmptyLiteralArray is not included, since arguments_list
        // for Math.min/min is not likely to keep empty.
        let arguments_list = JSCallOrConstructNode::argument(&raw const n.base, 0).to_node_ptr();
        if matches!(Node::opcode(arguments_list), IrOpcodeValue::JSCreateLiteralArray)
            || matches!(Node::opcode(arguments_list), IrOpcodeValue::JSCreateArguments)
        {
            return optional::from_nullopt_t(NULLOPT);
        }
        let m = HeapObjectMatcherImpl::new(target);
        if ValueMatcherHeapObject::has_resolved_value(&raw const m.base) {
            let target_ref = HeapObjectMatcherImpl::ref_(&raw const m, Self::broker(this)).base;
            if ObjectRef::is_js_function(&raw const target_ref) {
                let function = ObjectRef::as_js_function(&raw const target_ref);
                // Don't inline cross native context.
                if !ObjectRef::equals(
                    &JSFunctionRef::native_context(&raw const function, Self::broker(this)).base.base.base,
                    Self::native_context(this).base.base.base,
                ) {
                    return optional::from_nullopt_t(NULLOPT);
                }
                let shared = JSFunctionRef::shared(&raw const function, Self::broker(this));
                let builtin: Builtin = if SharedFunctionInfoRef::has_builtin_id(&raw const shared) {
                    SharedFunctionInfoRef::builtin_id(&raw const shared)
                } else {
                    builtin::NoBuiltinId
                };
                if builtin == builtin::MathMax || builtin == builtin::MathMin {
                    return optional::from_v(Self::reduce_js_call_math_min_max_with_array_like(this, node, builtin));
                } else {
                    return optional::from_nullopt_t(NULLOPT);
                }
            }
        }
        // Try specialize the JSCallWithArrayLike node with feedback target.
        if should_use_call_ic_feedback(target)
            && matches!(CallParameters::feedback_relation(p), CallFeedbackRelation::Target)
            && (*CallParameters::feedback(p)).is_valid()
        {
            let feedback = JSHeapBroker::get_feedback_for_call(Self::broker(this), CallParameters::feedback(p));
            if (*feedback).is_insufficient() {
                return optional::from_nullopt_t(NULLOPT);
            }
            let feedback_target = CallFeedback::target(ProcessedFeedback::as_call(feedback));
            if feedback_target.has_value()
                && MapRef::is_callable(&HeapObjectRef::map(
                    ArrowOperatorHelper::<HeapObjectRef>::arrow(&mut feedback_target.arrow()),
                    Self::broker(this),
                ))
            {
                let target_function = JSGraph::constant_no_hole_object_ref(
                    Self::jsgraph(this),
                    feedback_target.deref().base,
                    Self::broker(this),
                );
                let target_ref = feedback_target.value().base;
                if !ObjectRef::is_js_function(&raw const target_ref) {
                    return optional::from_nullopt_t(NULLOPT);
                }
                let function = ObjectRef::as_js_function(&raw const target_ref);
                let shared = JSFunctionRef::shared(&raw const function, Self::broker(this));
                let builtin: Builtin = if SharedFunctionInfoRef::has_builtin_id(&raw const shared) {
                    SharedFunctionInfoRef::builtin_id(&raw const shared)
                } else {
                    builtin::NoBuiltinId
                };
                if builtin == builtin::MathMax || builtin == builtin::MathMin {
                    // Check that the {target} is still the {target_function}.
                    let check = TFGraph::new_node_node_operator_node(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
                        target,
                        target_function,
                    );
                    Effect::assign(
                        &raw mut effect,
                        TFGraph::new_node_effect_node_control(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::check_if(
                                Self::simplified(this),
                                DeoptimizeReason::WrongCallTarget,
                                &FeedbackSource::new(),
                            ),
                            check,
                            effect,
                            control,
                        ),
                    );
                    // Specialize the JSCallWithArrayLike node to the {target_function}.
                    NodeProperties::replace_value_input(
                        node,
                        target_function,
                        JSCallNodeBaseVtable::<999>::target_index(),
                    );
                    NodeProperties::replace_effect_input(node, effect.base.to_node_ptr(), 0);
                    // Try to further reduce the Call MathMin/Max with double array.
                    return optional::from_v(
                        Reducer::changed(node)
                            .followed_by(Self::reduce_js_call_math_min_max_with_array_like(this, node, builtin)),
                    );
                }
            }
        }
        optional::from_nullopt_t(NULLOPT)
    }

    pub unsafe fn reduce_js_call_math_min_max_with_array_like(
        this: *mut Self,
        node: *mut Node,
        builtin: Builtin,
    ) -> Reduction {
        rt::object!(
            a = JSCallReducerAssembler::construct(
                this,
                node,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>()
            )
        );
        let subgraph = JSCallReducerAssembler::reduce_js_call_math_min_max_with_array_like(a, builtin).to_node_ptr();
        Self::replace_with_subgraph(this, a, subgraph)
    }

    pub unsafe fn reduce_get_continuation_preserved_embedder_data(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        let value = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_operator_effect(
                Self::graph(this),
                SimplifiedOperatorBuilder::get_continuation_preserved_embedder_data(Self::simplified(this)),
                effect,
            ),
        );
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            value,
            effect.base.to_node_ptr(),
            control.base.to_node_ptr(),
        );
        AdvancedReducer::replace(node)
    }

    pub unsafe fn reduce_set_continuation_preserved_embedder_data(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCallNodeBaseVtable::<997>::new(node);
        let mut effect = n.base.base.effect();
        let control = n.base.base.control();
        if JSCallNodeBaseVtable::<997>::argument_count(&raw const n) == 0 {
            return Reducer::no_change();
        }
        Effect::assign(
            &raw mut effect,
            TFGraph::new_node_effect_t_node_operator::<Object>(
                Self::graph(this),
                SimplifiedOperatorBuilder::set_continuation_preserved_embedder_data(Self::simplified(this)),
                JSCallOrConstructNode::argument(&raw const n.base, 0),
                effect,
            ),
        );
        let value = JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr();
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            value,
            effect.base.to_node_ptr(),
            control.base.to_node_ptr(),
        );
        AdvancedReducer::replace(node)
    }

    pub unsafe fn dependencies(this: *const Self) -> *mut CompilationDependencies {
        JSHeapBroker::dependencies(Self::broker(this))
    }

    pub unsafe fn graph(this: *const Self) -> *mut TFGraph {
        MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph)
    }

    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { JSGraph::isolate(Self::jsgraph(this)) }

    pub unsafe fn factory(this: *const Self) -> *mut Factory { Isolate::factory(Self::isolate(this)) }

    pub unsafe fn native_context(this: *const Self) -> NativeContextRef {
        JSHeapBroker::target_native_context(Self::broker(this))
    }

    pub unsafe fn common(this: *const Self) -> *mut CommonOperatorBuilder {
        MachineGraph::common(Self::jsgraph(this) as *const MachineGraph)
    }

    pub unsafe fn javascript(this: *const Self) -> *mut JSOperatorBuilder { JSGraph::javascript(Self::jsgraph(this)) }

    pub unsafe fn simplified(this: *const Self) -> *mut SimplifiedOperatorBuilder {
        JSGraph::simplified(Self::jsgraph(this))
    }
}
