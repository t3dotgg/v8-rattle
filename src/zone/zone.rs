// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/zone.cc, src/zone/zone.h

use crate::include::v8_internal::{CppHeapPointerTagRange, KB};
use crate::lib::atomic::{__atomic_base, atomic};
use crate::lib::functional::{equal_to, function};
use crate::lib::memory::{
    New, allocator, uninitialized_copy, uninitialized_fill_n, uninitialized_value_construct_n, unique_ptr,
};
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::ast::ast::{
    ArrayLiteral, Assignment, AstNodeNodeType, AutoAccessorInfo, BinaryOperation, Call, CallNew, CaseClause,
    ClassLiteral, ClassLiteralProperty, ClassLiteralPropertyKind, CompoundAssignment, EagerCompileHint, Expression,
    FunctionLiteral, ObjectLiteral, ObjectLiteralProperty, ObjectLiteralPropertyKind, ParameterFlag, Statement,
    TaggedTemplateTag, VariableProxy,
};
use crate::src::ast::ast_source_ranges::SourceRangeMap;
use crate::src::ast::ast_value_factory::{AstConsString, AstRawString, AstValueFactory};
use crate::src::ast::modules::SourceTextModuleDescriptor;
use crate::src::ast::scopes::{ClassScope, ClassScopeRareData, DeclarationScope, ModuleScope, Scope};
use crate::src::ast::variables::Variable;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::flags::{BytecodeGraphBuilderFlags, Flags};
use crate::src::base::hashing::hash;
use crate::src::base::logging::{check, check_lt, check_not_null, unreachable};
use crate::src::base::macros::round_up_usize;
use crate::src::base::vector::Vector;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::label::Label;
use crate::src::codegen::linkage_location::LinkageLocation;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::register_configuration::RegisterConfiguration;
use crate::src::codegen::reglist_base::RegListBase;
use crate::src::codegen::signature::LocationSignature;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::codegen::x64::assembler_x64::Operand;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::common::globals::{
    CallFeedbackContent, ExternalArrayType, MaybeAssignedFlag, REPLMode, ScopeType, SpeculationMode, StubCallMode,
    TypeOfFeedbackResult,
};
use crate::src::compiler::backend::code_generator::CodeGenerator;
use crate::src::compiler::backend::instruction::{
    FrameStateDescriptor, Instruction, InstructionBlock, InstructionOperand, InstructionSequence,
    JSToWasmFrameStateDescriptor, PhiInstruction, RpoNumber,
};
use crate::src::compiler::backend::instruction_codes::RecordWriteMode;
use crate::src::compiler::backend::instruction_scheduler::{ArchInstResource, InstructionScheduler, ScheduleGraphNode};
use crate::src::compiler::backend::instruction_selector_impl::CompareChainNode;
use crate::src::compiler::backend::register_allocator::{
    LifetimePosition, LiveRange, PhiMapValue, RegisterAllocationData, SpillRange, TopLevelLiveRange, UsePosition,
    UsePositionHintType,
};
use crate::src::compiler::backend::register_allocator_verifier::{
    BlockAssessments, DelayedAssessments, PendingAssessment, RegisterAllocatorVerifier,
};
use crate::src::compiler::backend::x64::code_generator_x64::{
    OutOfLineFloat64Mod, OutOfLineLoadFloat32NaN, OutOfLineLoadFloat64NaN, OutOfLineRecordWrite, OutOfLineRestoreInput,
    OutOfLineTruncateDoubleToI, OutOfLineVerifySkippedTrustedWriteBarrier, OutOfLineVerifySkippedWriteBarrier,
    WasmOutOfLineTrap,
};
use crate::src::compiler::backend::x64::unwinding_info_writer_x64::UnwindingInfoWriter;
use crate::src::compiler::bytecode_analysis::LoopInfo;
use crate::src::compiler::bytecode_graph_builder::BytecodeGraphBuilderEnvironment;
use crate::src::compiler::bytecode_liveness_map::BytecodeLivenessState;
use crate::src::compiler::common_operator::{
    CallOperator, CommonOperatorBuilder, LoadTrustedPointerOperator, TailCallOperator, TrapId,
};
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::control_equivalence::NodeData;
use crate::src::compiler::csa_load_elimination::{CsaLoadEliminationAbstractState, CsaLoadEliminationHalfState};
use crate::src::compiler::escape_analysis::{EffectGraphReducer, EscapeAnalysisTracker, VariableTracker, VirtualObject};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::frame::Frame;
use crate::src::compiler::frame_states::{FrameStateType, OutputFrameStateCombine};
use crate::src::compiler::heap_refs::{
    AllocationSiteRef, BigIntData, ContextRef, FeedbackCellRef, FixedArrayBaseData, FixedArrayData,
    FunctionTemplateInfoRef, HeapObjectData, HeapObjectRef, JSArrayData, JSArrayRef, JSBoundFunctionData,
    JSDataViewData, JSFunctionData, JSFunctionWithPrototypeData, JSFunctionWithoutPrototypeData, JSGlobalObjectData,
    JSGlobalProxyData, JSObjectData, JSPrimitiveWrapperData, JSProxyData, JSReceiverData, JSTypedArrayData, MapData,
    MapRef, NameRef, ObjectData, ObjectDataKind, ObjectRef, OptionalBytecodeArrayRef, OptionalHeapObjectRef,
    OptionalJSFunctionRef, OptionalJSObjectRef, OptionalObjectRef, PropertyCellData, PropertyCellRef,
    RegExpBoilerplateDescriptionRef, ScriptContextTableData, SharedFunctionInfoRef, WeakHomomorphicFixedArrayRef,
};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::js_operator::{JSOperatorBuilder, JSWasmCallParameters};
use crate::src::compiler::linkage::{CallDescriptor, CallDescriptorFlag, CallDescriptorKind};
use crate::src::compiler::load_elimination::{
    AbstractElements, AbstractField, AbstractMaps, LoadEliminationAbstractState, LoadEliminationFieldInfo,
};
use crate::src::compiler::loop_analysis::LoopTree;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::machine_operator::{
    AlignmentRequirements, CommentOperator, LoadStackPointerOperator, MachineOperatorBuilder,
    MachineOperatorBuilderFlag, SetStackPointerOperator, StackSlotOperator,
};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::{NodeObservation, NodeObserver, ObserveNodeManager};
use crate::src::compiler::node_origin_table::NodeOriginTable;
use crate::src::compiler::operator::{Operator, Operator1, OperatorProperty};
use crate::src::compiler::processed_feedback::{
    BinaryOperationFeedback, CallFeedback, CompareOperationFeedback, ElementAccessFeedback, ForInFeedback,
    GlobalAccessFeedback, HomomorphicPropertyAccessFeedback, InstanceOfFeedback, InsufficientFeedback,
    JumpLoopFeedback, KeyedAccessMode, LiteralFeedback, MegaDOMPropertyAccessFeedback, NamedAccessFeedback,
    ProxyFeedback, RegExpLiteralFeedback, TemplateObjectFeedback, TypeOfOpFeedback,
};
use crate::src::compiler::refs_map::{AddressMatcher, RefsMap};
use crate::src::compiler::schedule::{BasicBlock, BasicBlockId, Schedule};
use crate::src::compiler::scheduler::{CFGBuilder, Scheduler, SpecialRPONumberer};
use crate::src::compiler::simplified_lowering_verifier::SimplifiedLoweringVerifier;
use crate::src::compiler::simplified_operator::{
    AssertNotNullOperator, CheckBoundsOperator, CheckedUint32BoundsOperator, CheckedUint64BoundsOperator,
    IsNotNullOperator, IsNullOperator, NullOperator, SimplifiedOperatorBuilder,
};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::HeapConstantType;
use crate::src::compiler::turboshaft::graph::{Block, Graph, GraphOrigin};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::{
    ElidedStringPart, StringEscapeAnalysisReducerDeduplicator,
};
use crate::src::compiler::turboshaft::use_map::Simd128UseMap;
use crate::src::compiler::turboshaft::wasm_revec_reducer::{BundlePackNode, NodeGroup, ShufflePackNode, SpecificInfoKind};
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::WasmShuffleAnalyzer;
use crate::src::compiler::wasm_load_elimination::{WasmLoadEliminationAbstractState, WasmLoadEliminationHalfState};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::init::v8::{NO_OOM_DETAILS, V8};
use crate::src::interpreter::bytecode_register;
use crate::src::interpreter::bytecode_generator::FeedbackSlotCache;
use crate::src::interpreter::bytecode_label::BytecodeLabels;
use crate::src::interpreter::bytecode_operands::OperandSize;
use crate::src::interpreter::bytecode_register_allocator::BytecodeRegisterAllocator;
use crate::src::interpreter::bytecode_register_optimizer::{
    BytecodeRegisterOptimizer, BytecodeRegisterOptimizerBytecodeWriter, RegisterInfo,
};
use crate::src::interpreter::constant_array_builder::ConstantArraySlice;
use crate::src::interpreter::prototype_assignment_sequence_builder::ProtoAssignmentSeqBuilder;
use crate::src::maglev::{maglev_basic_block, maglev_graph, maglev_ir};
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_compilation_unit::{ContextScopeInfo, MaglevCompilationUnit};
use crate::src::maglev::maglev_graph::InliningTreeDebugInfo;
use crate::src::maglev::maglev_graph_builder::{CatchBlockDetails, MaglevCallSiteInfo, MaglevCallerDetails};
use crate::src::maglev::maglev_interpreter_frame_state::{
    BasicBlockType, CompactInterpreterFrameState, LoopEffects, LoopMergePointInterpreterFrameState,
    MergePointInterpreterFrameState, MergePointRegisterState,
};
use crate::src::maglev::maglev_ir::{
    BuiltinContinuationDeoptFrame, CallKnownJSFunction, ConstructInvokeStubDeoptFrame, DeoptFrame,
    InlinedArgumentsDeoptFrame, InterpretedDeoptFrame, ValueNode,
};
use crate::src::maglev::maglev_known_node_aspects::{KnownNodeAspects, KnownNodeAspectsDeleter};
use crate::src::maglev::maglev_range_analysis::NodeRangesBlockState;
use crate::src::maglev::maglev_regalloc_node_info::RegallocValueNodeInfo;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::contexts::ScriptContextTable;
use crate::src::objects::feedback_vector::FeedbackSlotKind;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::function_kind::FunctionKind;
use crate::src::objects::function_syntax_kind::FunctionSyntaxKind;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::{JSDataView, JSTypedArray};
use crate::src::objects::js_function::{JSBoundFunction, JSFunction};
use crate::src::objects::js_objects::{JSGlobalObject, JSGlobalProxy, JSObject, JSPrimitiveWrapper, JSReceiver};
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::source_text_module::UnorderedStringSet;
use crate::src::objects::tagged::TaggedSmi;
use crate::src::objects::type_hints::{BinaryOperationHint, CompareOperationHint, ForInHint};
use crate::src::parsing::import_attributes::ImportAttributes;
use crate::src::parsing::preparse_data::{PreparseDataBuilder, ProducedPreparseData};
use crate::src::parsing::preparse_data_impl::ZonePreparseData;
use crate::src::parsing::token::TokenValue;
use crate::src::regexp::regexp_nodes;
use crate::src::regexp::regexp_ast::{
    Alternative, CharacterRange, ClassRanges, ClassSetExpression, ClassSetOperand, Disjunction, LookaroundType,
    OperationType, Tree,
};
use crate::src::regexp::regexp_compiler::{BoyerMooreLookahead, Compiler};
use crate::src::regexp::regexp_nodes::{
    ActionNode, ActionType, EndNode, EndNodeAction, GuardedAlternative, NegativeLookaroundChoiceNode, TextNode,
};
use crate::src::regexp::regexp_parser::{ParserState, SubexpressionType};
use crate::src::sandbox::code_entrypoint_tag::CodeEntrypointTag;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::utils::bit_vector::BitVector;
use crate::src::utils::scoped_list::ScopedList;
use crate::src::utils::utils::BytecodeOffset;
use crate::src::wasm::baseline::liftoff_compiler::{ElseState, FastPathEndState, TryInfo};
use crate::src::wasm::canonical_types::CanonicalTypeVectorSegment;
use crate::src::wasm::compilation_environment::WireBytesStorage;
use crate::src::wasm::inlining_tree::{InliningTree, InliningTreeData};
use crate::src::wasm::value_type::{CanonicalSig, CanonicalTypeIndex, CanonicalValueType, ValueType};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::wasm::wasm_module_builder::{WasmFunctionBuilder, WasmModuleBuilder};
use crate::src::wasm::wasm_objects::WasmInternalFunction;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::src::zone::zone_containers::{
    CharacterClassStrings, InstructionBlocks, ZoneMap, ZoneMapLess, ZoneUnorderedMapNodeValueNode, ZoneUnorderedSet,
    ZoneVector,
};
use crate::src::zone::zone_list::ZoneList;
use crate::src::zone::zone_segment::Segment;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "tests")]
use crate::test_::common::node_observer_tester::CreationObserver;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional::{__policy_func, __policy_storage};
#[cfg(feature = "dchecks")]
use crate::{src::base::macros::is_aligned, src::base::macros::round_down_usize};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Zone {
    /// The number of bytes allocated in this zone so far.
    pub allocation_size: atomic<usize, __atomic_base<usize>>,
    /// The number of bytes allocated in segments.  Note that this number
    /// includes memory allocated from the OS but not yet allocated from
    /// the zone.
    pub segment_bytes_allocated: atomic<usize, __atomic_base<usize>>,
    /// The free region in the current (front) segment is represented as
    /// the half-open interval [position, limit). The 'position' variable
    /// is guaranteed to be aligned as dictated by kAlignment.
    pub position: usize,
    pub limit: usize,
    pub allocator: Ptr<AccountingAllocator>,
    pub segment_head: Ptr<Segment>,
    pub name: Ptr<i8>,
    pub sealed: bool,
}

impl Zone {
    /// Allocate 'size' bytes of uninitialized memory in the Zone; expands the Zone
    /// by allocating new segments of memory on demand using AccountingAllocator
    /// (see AccountingAllocator::allocate_segment()).
    ///
    /// When V8_ENABLE_PRECISE_ZONE_STATS is defined, the allocated bytes are
    /// associated with the provided type_tag type.
    #[inline]
    pub unsafe fn allocate(&self, mut size: usize) -> Ptr<rt::c_void> {
        size = round_up_usize(size, Self::ALIGNMENT_IN_BYTES as isize);
        if size > self.limit.wrapping_sub(self.position) {
            return self.expand_and_allocate(size);
        }
        self.allocate_unchecked(size)
    }

    /// Allocates memory for T instance and constructs object by calling respective
    /// Args... constructor.
    ///
    /// When V8_ENABLE_PRECISE_ZONE_STATS is defined, the allocated bytes are
    /// associated with the T type.
    #[inline]
    pub unsafe fn make<T: Copy>(&self, value: T) -> Ptr<T> {
        let memory = self.allocate(size_of::<T>());
        rt::new_at(memory.cast::<T>(), value)
    }

    #[inline]
    pub unsafe fn make_class_scope_ptr<T: Copy>(
        &self,
        isolate: Ptr<T>,
        zone: Ptr<Self>,
        ast_value_factory: Ptr<AstValueFactory>,
        scope_info: Handle_2<ScopeInfo>,
    ) -> Ptr<ClassScope>
    where
        ClassScope: Construct<T>,
    {
        let memory = self.allocate(size_of::<ClassScope>());
        let p = memory.cast::<ClassScope>();
        <ClassScope as Construct<T>>::construct(&p, isolate, zone, ast_value_factory, scope_info);
        p
    }

    #[inline]
    pub unsafe fn make_i32<T: Copy>(&self, zone: Ptr<Self>) -> Ptr<ZoneMapLess<i32, T>> {
        let memory = self.allocate(size_of::<ZoneMapLess<i32, T>>());
        let p = memory.cast::<ZoneMapLess<i32, T>>();
        p.construct(zone);
        p
    }

    #[inline]
    pub unsafe fn make_zone_map<T: Copy, U: Copy, V: Copy>(&self, zone: Ptr<Self>) -> Ptr<ZoneMap<T, U, V>> {
        let memory = self.allocate(size_of::<ZoneMap<T, U, V>>());
        let p = memory.cast::<ZoneMap<T, U, V>>();
        p.construct(zone);
        p
    }

    #[inline]
    pub unsafe fn make_ptr<T: Copy>(
        &self,
        zone: Ptr<Self>,
        bucket_count: usize,
    ) -> Ptr<ZoneUnorderedSet<Ptr<T>, hash<Ptr<T>>, equal_to<Ptr<T>>>> {
        let memory = self.allocate(size_of::<ZoneUnorderedSet<Ptr<T>, hash<Ptr<T>>, equal_to<Ptr<T>>>>());
        let p = memory.cast::<ZoneUnorderedSet<Ptr<T>, hash<Ptr<T>>, equal_to<Ptr<T>>>>();
        p.construct(zone, bucket_count);
        p
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn make_with_args_creation_observer<Args0: Copy>(&self, args: Ptr<Args0>) -> Ptr<CreationObserver>
    where
        __policy_func<unsafe fn(*const __policy_storage, *const Node)>: functional::Construct<Args0>,
    {
        let memory = self.allocate(size_of::<CreationObserver>());
        rt::object!(
            function<*const __policy_storage, *const Node>,
            t = function::<*const __policy_storage, *const Node>::construct::<Args0>(*args)
        );
        rt::new_at(memory.cast::<CreationObserver>(), CreationObserver::new(t))
    }

    #[inline]
    pub unsafe fn make_with_args<T: Copy>(&self, args: Ptr<T>) -> Ptr<T> {
        let memory = self.allocate(size_of::<T>());
        rt::new_at(memory.cast::<T>(), *args)
    }

    #[inline]
    pub unsafe fn make_operator1<T: Copy, U: Copy, V: Copy>(
        &self,
        opcode: u16,
        properties: Flags<OperatorProperty, u8>,
        mnemonic: Ptr<i8>,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: T,
    ) -> Ptr<Operator1<T, U, V>>
    where
        Operator1<T, U, V>: ConstructWithOpcode<T>,
    {
        let memory = self.allocate(size_of::<Operator1<T, U, V>>());
        let p = memory.cast::<Operator1<T, U, V>>();
        <Operator1<T, U, V> as ConstructWithOpcode<T>>::construct(
            &p,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
            parameter,
        );
        p
    }

    #[inline]
    pub unsafe fn make_with_args_maglev_call_site_info(
        &self,
        args: Ptr<MaglevCallerDetails>,
        args_2: Ptr<Ptr<CallKnownJSFunction>>,
        args_3: Ptr<FeedbackCellRef>,
        args_4: Ptr<f32>,
        args_5: Ptr<i32>,
    ) -> Ptr<MaglevCallSiteInfo> {
        let memory = self.allocate(size_of::<MaglevCallSiteInfo>());
        let p = memory.cast::<MaglevCallSiteInfo>();
        p.caller_details.construct_move(args);
        p.m().generic_call_node = *args_2;
        p.m().feedback_cell = *args_3;
        p.m().score = *args_4;
        p.m().bytecode_length = *args_5;
        p
    }

    #[inline]
    pub unsafe fn make_parser_state<const N: i32, T: Copy>(
        &self,
        previous_state: Ptr<ParserState<N, T>>,
        group_type: SubexpressionType,
        lookaround_type: LookaroundType,
        disjunction_capture_index: i32,
        capture_name: Ptr<ZoneVector<u16>>,
        flags: Flags<i32, i32, i32>,
        zone: Ptr<Self>,
    ) -> Ptr<ParserState<N, T>>
    where
        ParserState<N, T>: ConstructWithPreviousState,
    {
        let memory = self.allocate(size_of::<ParserState<N, T>>());
        let p = memory.cast::<ParserState<N, T>>();
        <ParserState<N, T> as ConstructWithPreviousState>::construct(
            &p,
            previous_state,
            group_type,
            lookaround_type,
            disjunction_capture_index,
            capture_name,
            flags,
            zone,
        );
        p
    }

    /// Allocates uninitialized memory for 'length' number of T instances.
    ///
    /// When V8_ENABLE_PRECISE_ZONE_STATS is defined, the allocated bytes are
    /// associated with the provided type_tag type. It might be useful to tag
    /// buffer allocations with meaningful names to make buffer allocation sites
    /// distinguishable between each other.
    #[inline]
    pub unsafe fn allocate_array<T: Copy>(&self, length: usize) -> Ptr<T> {
        // Defense-in-depth: ensure that the multiplication does not overflow as
        // that would result in a too-small allocation and (likely) memory
        // corruption afterwards.
        check_lt!(length, usize::MAX / size_of::<T>(), c"length < std::numeric_limits<size_t>::max() / sizeof(T)");
        self.allocate(length.wrapping_mul(size_of::<T>())).cast()
    }

    /// Allocates a Vector with 'length' uninitialized entries.
    #[inline]
    pub unsafe fn allocate_vector<T: Copy>(&self, length: usize) -> Vector<T> {
        let new_array = self.allocate_array::<T>(length);
        Vector::with_data(new_array, length)
    }

    /// Allocates a Vector with 'length' elements and value-constructs them.
    #[inline]
    pub unsafe fn new_vector<T: Copy>(&self, length: usize) -> Vector<T>
    where
        T: New,
    {
        let new_array = self.allocate_array::<T>(length);
        uninitialized_value_construct_n(new_array, length);
        Vector::with_data(new_array, length)
    }

    #[inline]
    pub unsafe fn clone_vector<T: Copy>(&self, v: Vector<T>) -> Vector<T> {
        let new_array = self.allocate_array::<T>(v.size());
        uninitialized_copy(v.begin(), v.end(), new_array);
        Vector::with_data(new_array, v.size())
    }

    #[inline]
    pub unsafe fn make_call_operator(&self, call_descriptor: Ptr<CallDescriptor>) -> Ptr<CallOperator> {
        let memory = self.allocate(size_of::<CallOperator>());
        let p = memory.cast::<CallOperator>();
        p.construct(call_descriptor);
        p
    }

    #[inline]
    pub unsafe fn make_load_stack_pointer_operator(&self) -> Ptr<LoadStackPointerOperator> {
        let memory = self.allocate(size_of::<LoadStackPointerOperator>());
        let p = memory.cast::<LoadStackPointerOperator>();
        p.construct();
        p
    }

    #[inline]
    pub unsafe fn make_set_stack_pointer_operator(&self) -> Ptr<SetStackPointerOperator> {
        let memory = self.allocate(size_of::<SetStackPointerOperator>());
        let p = memory.cast::<SetStackPointerOperator>();
        p.construct();
        p
    }

    #[inline]
    pub unsafe fn make_tail_call_operator(&self, call_descriptor: Ptr<CallDescriptor>) -> Ptr<TailCallOperator> {
        let memory = self.allocate(size_of::<TailCallOperator>());
        let p = memory.cast::<TailCallOperator>();
        p.construct(call_descriptor);
        p
    }

    #[inline]
    pub unsafe fn make_array_literal(
        &self,
        zone: Ptr<Self>,
        values: Ptr<ScopedList<Ptr<Expression>>>,
        first_spread_index: i32,
        pos: i32,
    ) -> Ptr<ArrayLiteral> {
        let memory = self.allocate(size_of::<ArrayLiteral>());
        let p = memory.cast::<ArrayLiteral>();
        p.construct(zone, values, first_spread_index, pos);
        p
    }

    #[inline]
    pub unsafe fn make_assignment(
        &self,
        type_: AstNodeNodeType,
        op: TokenValue,
        target: Ptr<Expression>,
        value: Ptr<Expression>,
        pos: i32,
    ) -> Ptr<Assignment> {
        let memory = self.allocate(size_of::<Assignment>());
        let p = memory.cast::<Assignment>();
        p.construct(type_, op, target, value, pos);
        p
    }

    #[inline]
    pub unsafe fn make_bit_vector(&self, length: i32, zone: Ptr<Self>) -> Ptr<BitVector> {
        let memory = self.allocate(size_of::<BitVector>());
        let p = memory.cast::<BitVector>();
        p.construct_with_length(length, zone);
        p
    }

    #[inline]
    pub unsafe fn make_call_bool(
        &self,
        zone: Ptr<Self>,
        expression: Ptr<Expression>,
        arguments: Ptr<ScopedList<Ptr<Expression>>>,
        pos: i32,
        has_spread: bool,
        eval_scope_info_index: i32,
        optional_chain: bool,
    ) -> Ptr<Call> {
        let memory = self.allocate(size_of::<Call>());
        let p = memory.cast::<Call>();
        p.construct_with_has_spread(
            zone,
            expression,
            arguments,
            pos,
            has_spread,
            eval_scope_info_index,
            optional_chain,
        );
        p
    }

    #[inline]
    pub unsafe fn make_call_tagged_template_tag(
        &self,
        zone: Ptr<Self>,
        expression: Ptr<Expression>,
        arguments: Ptr<ScopedList<Ptr<Expression>>>,
        pos: i32,
        tag: TaggedTemplateTag,
    ) -> Ptr<Call> {
        let memory = self.allocate(size_of::<Call>());
        let p = memory.cast::<Call>();
        p.construct(zone, expression, arguments, pos, tag);
        p
    }

    #[inline]
    pub unsafe fn make_call_new(
        &self,
        zone: Ptr<Self>,
        expression: Ptr<Expression>,
        arguments: Ptr<ScopedList<Ptr<Expression>>>,
        pos: i32,
        has_spread: bool,
    ) -> Ptr<CallNew> {
        let memory = self.allocate(size_of::<CallNew>());
        let p = memory.cast::<CallNew>();
        p.construct(zone, expression, arguments, pos, has_spread);
        p
    }

    #[inline]
    pub unsafe fn make_case_clause(
        &self,
        zone: Ptr<Self>,
        label: Ptr<Expression>,
        statements: Ptr<ScopedList<Ptr<Statement>>>,
    ) -> Ptr<CaseClause> {
        let memory = self.allocate(size_of::<CaseClause>());
        let p = memory.cast::<CaseClause>();
        p.construct(zone, label, statements);
        p
    }

    #[inline]
    pub unsafe fn make_class_literal(
        &self,
        scope: Ptr<ClassScope>,
        extends: Ptr<Expression>,
        constructor: Ptr<FunctionLiteral>,
        public_members: Ptr<ZoneList<Ptr<ClassLiteralProperty>>>,
        private_members: Ptr<ZoneList<Ptr<ClassLiteralProperty>>>,
        static_initializer: Ptr<FunctionLiteral>,
        instance_members_initializer_function: Ptr<FunctionLiteral>,
        start_position: i32,
        end_position: i32,
        has_static_computed_names: bool,
        is_anonymous: bool,
        home_object: Ptr<Variable>,
        static_home_object: Ptr<Variable>,
    ) -> Ptr<ClassLiteral> {
        let memory = self.allocate(size_of::<ClassLiteral>());
        let p = memory.cast::<ClassLiteral>();
        p.construct(
            scope,
            extends,
            constructor,
            public_members,
            private_members,
            static_initializer,
            instance_members_initializer_function,
            start_position,
            end_position,
            has_static_computed_names,
            is_anonymous,
            home_object,
            static_home_object,
        );
        p
    }

    #[inline]
    pub unsafe fn make_class_literal_property_auto_accessor_info(
        &self,
        key: Ptr<Expression>,
        value: Ptr<Expression>,
        auto_accessor_info: Ptr<AutoAccessorInfo>,
        is_static: bool,
        is_computed_name: bool,
        is_private: bool,
    ) -> Ptr<ClassLiteralProperty> {
        let memory = self.allocate(size_of::<ClassLiteralProperty>());
        let p = memory.cast::<ClassLiteralProperty>();
        p.construct_with_info(key, value, auto_accessor_info, is_static, is_computed_name, is_private);
        p
    }

    #[inline]
    pub unsafe fn make_class_literal_property_class_literal_property_kind(
        &self,
        key: Ptr<Expression>,
        value: Ptr<Expression>,
        kind: ClassLiteralPropertyKind,
        is_static: bool,
        is_computed_name: bool,
        is_private: bool,
    ) -> Ptr<ClassLiteralProperty> {
        let memory = self.allocate(size_of::<ClassLiteralProperty>());
        let p = memory.cast::<ClassLiteralProperty>();
        p.construct(key, value, kind, is_static, is_computed_name, is_private);
        p
    }

    #[inline]
    pub unsafe fn make_class_scope_zone(
        &self,
        zone: Ptr<Self>,
        outer_scope: Ptr<Scope>,
        is_anonymous: bool,
    ) -> Ptr<ClassScope> {
        let memory = self.allocate(size_of::<ClassScope>());
        let p = memory.cast::<ClassScope>();
        p.construct(zone, outer_scope, is_anonymous);
        p
    }

    #[inline]
    pub unsafe fn make_rare_data(&self, zone: Ptr<Self>) -> Ptr<ClassScopeRareData> {
        let memory = self.allocate(size_of::<ClassScopeRareData>());
        let p = memory.cast::<ClassScopeRareData>();
        p.construct(zone);
        p
    }

    #[inline]
    pub unsafe fn make_compound_assignment(
        &self,
        op: TokenValue,
        target: Ptr<Expression>,
        value: Ptr<Expression>,
        pos: i32,
        binary_operation: Ptr<BinaryOperation>,
    ) -> Ptr<CompoundAssignment> {
        let memory = self.allocate(size_of::<CompoundAssignment>());
        let p = memory.cast::<CompoundAssignment>();
        p.construct(op, target, value, pos, binary_operation);
        p
    }

    #[inline]
    pub unsafe fn make_declaration_scope_ast_value_factory(
        &self,
        zone: Ptr<Self>,
        ast_value_factory: Ptr<AstValueFactory>,
        repl_mode: REPLMode,
    ) -> Ptr<DeclarationScope> {
        let memory = self.allocate(size_of::<DeclarationScope>());
        let p = memory.cast::<DeclarationScope>();
        p.construct(zone, ast_value_factory, repl_mode);
        p
    }

    #[inline]
    pub unsafe fn make_declaration_scope_scope(
        &self,
        zone: Ptr<Self>,
        outer_scope: Ptr<Scope>,
        scope_type: ScopeType,
        function_kind: FunctionKind,
    ) -> Ptr<DeclarationScope> {
        let memory = self.allocate(size_of::<DeclarationScope>());
        let p = memory.cast::<DeclarationScope>();
        p.construct_with_outer_scope(zone, outer_scope, scope_type, function_kind);
        p
    }

    #[inline]
    pub unsafe fn make_declaration_scope_scope_type(
        &self,
        zone: Ptr<Self>,
        scope_type: ScopeType,
        ast_value_factory: Ptr<AstValueFactory>,
        scope_info: Handle_2<ScopeInfo>,
    ) -> Ptr<DeclarationScope> {
        let memory = self.allocate(size_of::<DeclarationScope>());
        let p = memory.cast::<DeclarationScope>();
        p.construct_with_scope_type(zone, scope_type, ast_value_factory, scope_info);
        p
    }

    #[inline]
    pub unsafe fn make_function_literal(
        &self,
        zone: Ptr<Self>,
        name: Ptr<AstConsString>,
        ast_value_factory: Ptr<AstValueFactory>,
        scope: Ptr<DeclarationScope>,
        body: Ptr<ScopedList<Ptr<Statement>>>,
        expected_property_count: i32,
        parameter_count: i32,
        function_length: i32,
        function_syntax_kind: FunctionSyntaxKind,
        has_duplicate_parameters: ParameterFlag,
        eager_compile_hint: EagerCompileHint,
        position: i32,
        has_braces: bool,
        function_literal_id: i32,
        produced_preparse_data: Ptr<ProducedPreparseData>,
    ) -> Ptr<FunctionLiteral> {
        let memory = self.allocate(size_of::<FunctionLiteral>());
        let p = memory.cast::<FunctionLiteral>();
        p.construct(
            zone,
            name,
            ast_value_factory,
            scope,
            body,
            expected_property_count,
            parameter_count,
            function_length,
            function_syntax_kind,
            has_duplicate_parameters,
            eager_compile_hint,
            position,
            has_braces,
            function_literal_id,
            produced_preparse_data,
        );
        p
    }

    #[inline]
    pub unsafe fn make_import_attributes(&self, zone: Ptr<Self>) -> Ptr<ImportAttributes> {
        let memory = self.allocate(size_of::<ImportAttributes>());
        let p = memory.cast::<ImportAttributes>();
        p.construct(zone);
        p
    }

    #[inline]
    pub unsafe fn make_module_scope_scope_info(
        &self,
        scope_info: Handle_2<ScopeInfo>,
        avfactory: Ptr<AstValueFactory>,
    ) -> Ptr<ModuleScope> {
        let memory = self.allocate(size_of::<ModuleScope>());
        let p = memory.cast::<ModuleScope>();
        p.construct_with_scope_info(scope_info, avfactory);
        p
    }

    #[inline]
    pub unsafe fn make_module_scope_declaration_scope(
        &self,
        script_scope: Ptr<DeclarationScope>,
        avfactory: Ptr<AstValueFactory>,
    ) -> Ptr<ModuleScope> {
        let memory = self.allocate(size_of::<ModuleScope>());
        let p = memory.cast::<ModuleScope>();
        p.construct(script_scope, avfactory);
        p
    }

    #[inline]
    pub unsafe fn make_object_literal(
        &self,
        zone: Ptr<Self>,
        properties: Ptr<ScopedList<Ptr<ObjectLiteralProperty>>>,
        boilerplate_properties: u32,
        pos: i32,
        has_rest_property: bool,
        home_object: Ptr<Variable>,
    ) -> Ptr<ObjectLiteral> {
        let memory = self.allocate(size_of::<ObjectLiteral>());
        let p = memory.cast::<ObjectLiteral>();
        p.construct(zone, properties, boilerplate_properties, pos, has_rest_property, home_object);
        p
    }

    #[inline]
    pub unsafe fn make_object_literal_property_ast_value_factory(
        &self,
        ast_value_factory: Ptr<AstValueFactory>,
        key: Ptr<Expression>,
        value: Ptr<Expression>,
        is_computed_name: bool,
    ) -> Ptr<ObjectLiteralProperty> {
        let memory = self.allocate(size_of::<ObjectLiteralProperty>());
        let p = memory.cast::<ObjectLiteralProperty>();
        p.construct_with_ast_value_factory(ast_value_factory, key, value, is_computed_name);
        p
    }

    #[inline]
    pub unsafe fn make_object_literal_property_expression(
        &self,
        key: Ptr<Expression>,
        value: Ptr<Expression>,
        kind: ObjectLiteralPropertyKind,
        is_computed_name: bool,
    ) -> Ptr<ObjectLiteralProperty> {
        let memory = self.allocate(size_of::<ObjectLiteralProperty>());
        let p = memory.cast::<ObjectLiteralProperty>();
        p.construct(key, value, kind, is_computed_name);
        p
    }

    #[inline]
    pub unsafe fn make_preparse_data_builder(
        &self,
        zone: Ptr<Self>,
        parent_builder: Ptr<PreparseDataBuilder>,
        children_buffer: Ptr<vector<Ptr<rt::c_void>, allocator<Ptr<rt::c_void>>>>,
    ) -> Ptr<PreparseDataBuilder> {
        let memory = self.allocate(size_of::<PreparseDataBuilder>());
        let p = memory.cast::<PreparseDataBuilder>();
        p.construct(zone, parent_builder, children_buffer);
        p
    }

    #[inline]
    pub unsafe fn make_proto_assignment_seq_builder(
        &self,
        properties: Ptr<ZoneVector<pair<Ptr<AstRawString>, Ptr<Expression>>>>,
    ) -> Ptr<ProtoAssignmentSeqBuilder> {
        let memory = self.allocate(size_of::<ProtoAssignmentSeqBuilder>());
        let p = memory.cast::<ProtoAssignmentSeqBuilder>();
        p.construct(properties);
        p
    }

    #[inline]
    pub unsafe fn make_scope_ast_raw_string(
        &self,
        zone: Ptr<Self>,
        catch_variable_name: Ptr<AstRawString>,
        maybe_assigned: MaybeAssignedFlag,
        scope_info: Handle_2<ScopeInfo>,
    ) -> Ptr<Scope> {
        let memory = self.allocate(size_of::<Scope>());
        let p = memory.cast::<Scope>();
        p.construct_with_catch_variable_name(zone, catch_variable_name, maybe_assigned, scope_info);
        p
    }

    #[inline]
    pub unsafe fn make_scope_scope(
        &self,
        zone: Ptr<Self>,
        outer_scope: Ptr<Scope>,
        scope_type: ScopeType,
    ) -> Ptr<Scope> {
        let memory = self.allocate(size_of::<Scope>());
        let p = memory.cast::<Scope>();
        p.construct_with_outer_scope(zone, outer_scope, scope_type);
        p
    }

    #[inline]
    pub unsafe fn make_scope_scope_type(
        &self,
        zone: Ptr<Self>,
        scope_type: ScopeType,
        ast_value_factory: Ptr<AstValueFactory>,
        scope_info: Handle_2<ScopeInfo>,
    ) -> Ptr<Scope> {
        let memory = self.allocate(size_of::<Scope>());
        let p = memory.cast::<Scope>();
        p.construct_with_ast_value_factory(zone, scope_type, ast_value_factory, scope_info);
        p
    }

    #[inline]
    pub unsafe fn make_source_range_map(&self, zone: Ptr<Self>) -> Ptr<SourceRangeMap> {
        let memory = self.allocate(size_of::<SourceRangeMap>());
        let p = memory.cast::<SourceRangeMap>();
        p.construct(zone);
        p
    }

    #[inline]
    pub unsafe fn make_source_text_module_descriptor(&self, zone: Ptr<Self>) -> Ptr<SourceTextModuleDescriptor> {
        let memory = self.allocate(size_of::<SourceTextModuleDescriptor>());
        let p = memory.cast::<SourceTextModuleDescriptor>();
        p.construct(zone);
        p
    }

    #[inline]
    pub unsafe fn make_unordered_string_set(&self, zone: Ptr<Self>) -> Ptr<UnorderedStringSet> {
        let memory = self.allocate(size_of::<UnorderedStringSet>());
        let p = memory.cast::<UnorderedStringSet>();
        p.construct(zone);
        p
    }

    #[inline]
    pub unsafe fn make_variable(&self, other: Ptr<Variable>) -> Ptr<Variable> {
        let memory = self.allocate(size_of::<Variable>());
        let p = memory.cast::<Variable>();
        p.construct(other);
        p
    }

    #[inline]
    pub unsafe fn make_variable_proxy_variable_proxy(&self, copy_from: Ptr<VariableProxy>) -> Ptr<VariableProxy> {
        let memory = self.allocate(size_of::<VariableProxy>());
        let p = memory.cast::<VariableProxy>();
        p.construct(copy_from);
        p
    }

    #[inline]
    pub unsafe fn make_variable_proxy_variable(&self, var: Ptr<Variable>, start_position: i32) -> Ptr<VariableProxy> {
        let memory = self.allocate(size_of::<VariableProxy>());
        let p = memory.cast::<VariableProxy>();
        p.construct_with_var(var, start_position);
        p
    }

    #[inline]
    pub unsafe fn make_zone_preparse_data(
        &self,
        zone: Ptr<Self>,
        byte_data: Ptr<Vector<u8>>,
        children_length: i32,
    ) -> Ptr<ZonePreparseData> {
        let memory = self.allocate(size_of::<ZonePreparseData>());
        let p = memory.cast::<ZonePreparseData>();
        p.construct(zone, byte_data, children_length);
        p
    }

    #[inline]
    pub unsafe fn make_out_of_line_float64_mod(
        &self,
        gen_: Ptr<CodeGenerator>,
        result: XMMRegister,
        lhs: XMMRegister,
        rhs: XMMRegister,
        unwinding_info_writer: Ptr<UnwindingInfoWriter>,
    ) -> Ptr<OutOfLineFloat64Mod> {
        let memory = self.allocate(size_of::<OutOfLineFloat64Mod>());
        let p = memory.cast::<OutOfLineFloat64Mod>();
        p.construct(gen_, result, lhs, rhs, unwinding_info_writer);
        p
    }

    #[inline]
    pub unsafe fn make_out_of_line_load_float32_nan(
        &self,
        gen_: Ptr<CodeGenerator>,
        result: XMMRegister,
    ) -> Ptr<OutOfLineLoadFloat32NaN> {
        let memory = self.allocate(size_of::<OutOfLineLoadFloat32NaN>());
        let p = memory.cast::<OutOfLineLoadFloat32NaN>();
        p.construct(gen_, result);
        p
    }

    #[inline]
    pub unsafe fn make_out_of_line_load_float64_nan(
        &self,
        gen_: Ptr<CodeGenerator>,
        result: XMMRegister,
    ) -> Ptr<OutOfLineLoadFloat64NaN> {
        let memory = self.allocate(size_of::<OutOfLineLoadFloat64NaN>());
        let p = memory.cast::<OutOfLineLoadFloat64NaN>();
        p.construct(gen_, result);
        p
    }

    #[inline]
    pub unsafe fn make_out_of_line_record_write(
        &self,
        gen_: Ptr<CodeGenerator>,
        object: Register,
        operand: Operand,
        value: Register,
        scratch0: Register,
        scratch1: Register,
        mode: RecordWriteMode,
        stub_mode: StubCallMode,
        trusted_pointer_tag: TrustedPointerTag,
    ) -> Ptr<OutOfLineRecordWrite> {
        let memory = self.allocate(size_of::<OutOfLineRecordWrite>());
        let p = memory.cast::<OutOfLineRecordWrite>();
        p.construct(gen_, object, operand, value, scratch0, scratch1, mode, stub_mode, trusted_pointer_tag);
        p
    }

    #[inline]
    pub unsafe fn make_out_of_line_restore_input(
        &self,
        gen_: Ptr<CodeGenerator>,
        instr: Ptr<Instruction>,
        deopt_exit: Ptr<Label>,
    ) -> Ptr<OutOfLineRestoreInput> {
        let memory = self.allocate(size_of::<OutOfLineRestoreInput>());
        let p = memory.cast::<OutOfLineRestoreInput>();
        p.construct(gen_, instr, deopt_exit);
        p
    }

    #[inline]
    pub unsafe fn make_out_of_line_truncate_double_to_i(
        &self,
        gen_: Ptr<CodeGenerator>,
        result: Register,
        input: XMMRegister,
        stub_mode: StubCallMode,
        unwinding_info_writer: Ptr<UnwindingInfoWriter>,
    ) -> Ptr<OutOfLineTruncateDoubleToI> {
        let memory = self.allocate(size_of::<OutOfLineTruncateDoubleToI>());
        let p = memory.cast::<OutOfLineTruncateDoubleToI>();
        p.construct(gen_, result, input, stub_mode, unwinding_info_writer);
        p
    }

    #[inline]
    pub unsafe fn make_out_of_line_verify_skipped_trusted_write_barrier(
        &self,
        gen_: Ptr<CodeGenerator>,
        object: Register,
        value: Register,
    ) -> Ptr<OutOfLineVerifySkippedTrustedWriteBarrier> {
        let memory = self.allocate(size_of::<OutOfLineVerifySkippedTrustedWriteBarrier>());
        let p = memory.cast::<OutOfLineVerifySkippedTrustedWriteBarrier>();
        p.construct(gen_, object, value);
        p
    }

    #[inline]
    pub unsafe fn make_out_of_line_verify_skipped_write_barrier(
        &self,
        gen_: Ptr<CodeGenerator>,
        object: Register,
        value: Register,
        scratch: Register,
    ) -> Ptr<OutOfLineVerifySkippedWriteBarrier> {
        let memory = self.allocate(size_of::<OutOfLineVerifySkippedWriteBarrier>());
        let p = memory.cast::<OutOfLineVerifySkippedWriteBarrier>();
        p.construct(gen_, object, value, scratch);
        p
    }

    #[inline]
    pub unsafe fn make_wasm_out_of_line_trap(
        &self,
        gen_: Ptr<CodeGenerator>,
        instr: Ptr<Instruction>,
    ) -> Ptr<WasmOutOfLineTrap> {
        let memory = self.allocate(size_of::<WasmOutOfLineTrap>());
        let p = memory.cast::<WasmOutOfLineTrap>();
        p.construct(gen_, instr);
        p
    }

    #[inline]
    pub unsafe fn make_assert_not_null_operator(
        &self,
        type_: ValueType,
        trap_id: TrapId,
    ) -> Ptr<AssertNotNullOperator> {
        let memory = self.allocate(size_of::<AssertNotNullOperator>());
        let p = memory.cast::<AssertNotNullOperator>();
        p.construct(type_, trap_id);
        p
    }

    #[inline]
    pub unsafe fn make_basic_block(&self, zone: Ptr<Self>, id: BasicBlockId) -> Ptr<BasicBlock> {
        let memory = self.allocate(size_of::<BasicBlock>());
        let p = memory.cast::<BasicBlock>();
        p.construct(zone, id);
        p
    }

    #[inline]
    pub unsafe fn make_bigint_data(
        &self,
        broker: Ptr<JSHeapBroker>,
        storage: Ptr<Ptr<ObjectData>>,
        instance_type: InstanceType,
        object: Handle_2<BigInt>,
        kind: ObjectDataKind,
    ) -> Ptr<BigIntData> {
        let memory = self.allocate(size_of::<BigIntData>());
        let p = memory.cast::<BigIntData>();
        p.construct(broker, storage, instance_type, object, kind);
        p
    }

    #[inline]
    pub unsafe fn make_binary_operation_feedback(
        &self,
        p1: BinaryOperationHint,
        p2: FeedbackSlotKind,
    ) -> Ptr<BinaryOperationFeedback> {
        let memory = self.allocate(size_of::<BinaryOperationFeedback>());
        let p = memory.cast::<BinaryOperationFeedback>();
        p.construct(p1, p2);
        p
    }

    #[inline]
    pub unsafe fn make_block_assessments(
        &self,
        zone: Ptr<Self>,
        spill_slot_delta: i32,
        sequence: Ptr<InstructionSequence>,
    ) -> Ptr<BlockAssessments> {
        let memory = self.allocate(size_of::<BlockAssessments>());
        let p = memory.cast::<BlockAssessments>();
        p.construct(zone, spill_slot_delta, sequence);
        p
    }

    #[inline]
    pub unsafe fn make_bytecode_graph_builder_environment(
        &self,
        other: Ptr<BytecodeGraphBuilderEnvironment>,
    ) -> Ptr<BytecodeGraphBuilderEnvironment> {
        let memory = self.allocate(size_of::<BytecodeGraphBuilderEnvironment>());
        let p = memory.cast::<BytecodeGraphBuilderEnvironment>();
        p.construct(other);
        p
    }

    #[inline]
    pub unsafe fn make_bytecode_liveness_state_bytecode_liveness_state(
        &self,
        other: Ptr<BytecodeLivenessState>,
        zone: Ptr<Self>,
    ) -> Ptr<BytecodeLivenessState> {
        let memory = self.allocate(size_of::<BytecodeLivenessState>());
        let p = memory.cast::<BytecodeLivenessState>();
        p.construct_with_other(other, zone);
        p
    }

    #[inline]
    pub unsafe fn make_bytecode_liveness_state_i32(
        &self,
        register_count: i32,
        zone: Ptr<Self>,
    ) -> Ptr<BytecodeLivenessState> {
        let memory = self.allocate(size_of::<BytecodeLivenessState>());
        let p = memory.cast::<BytecodeLivenessState>();
        p.construct(register_count, zone);
        p
    }

    #[inline]
    pub unsafe fn make_cfg_builder(&self, zone: Ptr<Self>, scheduler: Ptr<Scheduler>) -> Ptr<CFGBuilder> {
        let memory = self.allocate(size_of::<CFGBuilder>());
        let p = memory.cast::<CFGBuilder>();
        p.construct(zone, scheduler);
        p
    }

    #[inline]
    pub unsafe fn make_call_descriptor(
        &self,
        kind: CallDescriptorKind,
        tag: CodeEntrypointTag,
        target_type: MachineType,
        target_loc: LinkageLocation,
        location_sig: Ptr<LocationSignature>,
        param_slot_count: usize,
        properties: Flags<OperatorProperty, u8>,
        callee_saved_registers: RegListBase<Register>,
        callee_saved_fp_registers: RegListBase<XMMRegister>,
        flags: Flags<CallDescriptorFlag, u32>,
        debug_name: Ptr<i8>,
        allocatable_registers: RegListBase<Register>,
        return_slot_count: usize,
        signature_hash: usize,
        expected_parameter_count: u16,
    ) -> Ptr<CallDescriptor> {
        let memory = self.allocate(size_of::<CallDescriptor>());
        let p = memory.cast::<CallDescriptor>();
        p.construct(
            kind,
            tag,
            target_type,
            target_loc,
            location_sig,
            param_slot_count,
            properties,
            callee_saved_registers,
            callee_saved_fp_registers,
            flags,
            debug_name,
            allocatable_registers,
            return_slot_count,
            signature_hash,
            expected_parameter_count,
        );
        p
    }

    #[inline]
    pub unsafe fn make_call_feedback(
        &self,
        target: OptionalHeapObjectRef,
        frequency: f32,
        mode: SpeculationMode,
        call_feedback_content: CallFeedbackContent,
        slot_kind: FeedbackSlotKind,
    ) -> Ptr<CallFeedback> {
        let memory = self.allocate(size_of::<CallFeedback>());
        let p = memory.cast::<CallFeedback>();
        p.construct(target, frequency, mode, call_feedback_content, slot_kind);
        p
    }

    #[inline]
    pub unsafe fn make_comment_operator(&self, msg: Ptr<i8>) -> Ptr<CommentOperator> {
        let memory = self.allocate(size_of::<CommentOperator>());
        let p = memory.cast::<CommentOperator>();
        p.construct(msg);
        p
    }

    #[inline]
    pub unsafe fn make_common_operator_builder(&self, zone: Ptr<Self>) -> Ptr<CommonOperatorBuilder> {
        let memory = self.allocate(size_of::<CommonOperatorBuilder>());
        let p = memory.cast::<CommonOperatorBuilder>();
        p.construct(zone);
        p
    }

    #[inline]
    pub unsafe fn make_compare_operation_feedback(
        &self,
        p1: CompareOperationHint,
        p2: FeedbackSlotKind,
    ) -> Ptr<CompareOperationFeedback> {
        let memory = self.allocate(size_of::<CompareOperationFeedback>());
        let p = memory.cast::<CompareOperationFeedback>();
        p.construct(p1, p2);
        p
    }

    #[inline]
    pub unsafe fn make_compilation_dependencies(
        &self,
        broker: Ptr<JSHeapBroker>,
        zone: Ptr<Self>,
    ) -> Ptr<CompilationDependencies> {
        let memory = self.allocate(size_of::<CompilationDependencies>());
        let p = memory.cast::<CompilationDependencies>();
        p.construct(broker, zone);
        p
    }

    #[inline]
    pub unsafe fn make_node_data(&self, zone: Ptr<Self>) -> Ptr<NodeData> {
        let memory = self.allocate(size_of::<NodeData>());
        let p = memory.cast::<NodeData>();
        p.construct(zone);
        p
    }

    #[inline]
    pub unsafe fn make_abstract_state_half_state(
        &self,
        mutable_state: CsaLoadEliminationHalfState,
        immutable_state: CsaLoadEliminationHalfState,
    ) -> Ptr<CsaLoadEliminationAbstractState> {
        let memory = self.allocate(size_of::<CsaLoadEliminationAbstractState>());
        let p = memory.cast::<CsaLoadEliminationAbstractState>();
        p.construct_with_mutable_state(mutable_state, immutable_state);
        p
    }

    #[inline]
    pub unsafe fn make_half_state(&self, zone: Ptr<Self>) -> Ptr<CsaLoadEliminationHalfState> {
        let memory = self.allocate(size_of::<CsaLoadEliminationHalfState>());
        let p = memory.cast::<CsaLoadEliminationHalfState>();
        p.construct(zone);
        p
    }

    #[inline]
    pub unsafe fn make_element_access_feedback(
        &self,
        zone: Ptr<Self>,
        keyed_mode: Ptr<KeyedAccessMode>,
        slot_kind: FeedbackSlotKind,
    ) -> Ptr<ElementAccessFeedback> {
        let memory = self.allocate(size_of::<ElementAccessFeedback>());
        let p = memory.cast::<ElementAccessFeedback>();
        p.construct(zone, keyed_mode, slot_kind);
        p
    }

    #[inline]
    pub unsafe fn make_escape_analysis_tracker(
        &self,
        jsgraph: Ptr<JSGraph>,
        reducer: Ptr<EffectGraphReducer>,
        zone: Ptr<Self>,
    ) -> Ptr<EscapeAnalysisTracker> {
        let memory = self.allocate(size_of::<EscapeAnalysisTracker>());
        let p = memory.cast::<EscapeAnalysisTracker>();
        p.construct(jsgraph, reducer, zone);
        p
    }

    #[inline]
    pub unsafe fn make_fixed_array_base_data(
        &self,
        broker: Ptr<JSHeapBroker>,
        storage: Ptr<Ptr<ObjectData>>,
        instance_type: InstanceType,
        object: Handle_2<FixedArrayBase>,
        kind: ObjectDataKind,
    ) -> Ptr<FixedArrayBaseData> {
        let memory = self.allocate(size_of::<FixedArrayBaseData>());
        let p = memory.cast::<FixedArrayBaseData>();
        p.construct(broker, storage, instance_type, object, kind);
        p
    }

    #[inline]
    pub unsafe fn make_fixed_array_data(
        &self,
        broker: Ptr<JSHeapBroker>,
        storage: Ptr<Ptr<ObjectData>>,
        instance_type: InstanceType,
        object: Handle_2<FixedArray>,
        kind: ObjectDataKind,
    ) -> Ptr<FixedArrayData> {
        let memory = self.allocate(size_of::<FixedArrayData>());
        let p = memory.cast::<FixedArrayData>();
        p.construct(broker, storage, instance_type, object, kind);
        p
    }

    #[inline]
    pub unsafe fn make_for_in_feedback(&self, p1: ForInHint, p2: FeedbackSlotKind) -> Ptr<ForInFeedback> {
        let memory = self.allocate(size_of::<ForInFeedback>());
        let p = memory.cast::<ForInFeedback>();
        p.construct(p1, p2);
        p
    }

    #[inline]
    pub unsafe fn make_frame(&self, fixed_frame_size_in_slots: i32, zone: Ptr<Self>) -> Ptr<Frame> {
        let memory = self.allocate(size_of::<Frame>());
        let p = memory.cast::<Frame>();
        p.construct(fixed_frame_size_in_slots, zone);
        p
    }

    #[inline]
    pub unsafe fn make_frame_state_descriptor(
        &self,
        zone: Ptr<Self>,
        type_: FrameStateType,
        bailout_id: BytecodeOffset,
        state_combine: OutputFrameStateCombine,
        parameters_count: u16,
        max_arguments: u16,
        locals_count: usize,
        stack_count: usize,
        shared_info: MaybeHandle<SharedFunctionInfo>,
        bytecode_array: MaybeHandle<BytecodeArray>,
        outer_state: Ptr<FrameStateDescriptor>,
        wasm_liftoff_frame_size: u32,
        wasm_function_index: u32,
    ) -> Ptr<FrameStateDescriptor> {
        let memory = self.allocate(size_of::<FrameStateDescriptor>());
        let p = memory.cast::<FrameStateDescriptor>();
        p.construct(
            zone,
            type_,
            bailout_id,
            state_combine,
            parameters_count,
            max_arguments,
            locals_count,
            stack_count,
            shared_info,
            bytecode_array,
            outer_state,
            wasm_liftoff_frame_size,
            wasm_function_index,
        );
        p
    }

    #[inline]
    pub unsafe fn make_global_access_feedback_property_cell_ref(
        &self,
        cell: PropertyCellRef,
        slot_kind: FeedbackSlotKind,
    ) -> Ptr<GlobalAccessFeedback> {
        let memory = self.allocate(size_of::<GlobalAccessFeedback>());
        let p = memory.cast::<GlobalAccessFeedback>();
        p.construct_with_cell(cell, slot_kind);
        p
    }

    #[inline]
    pub unsafe fn make_global_access_feedback_context_ref(
        &self,
        script_context: ContextRef,
        slot_index: i32,
        immutable: bool,
        slot_kind: FeedbackSlotKind,
    ) -> Ptr<GlobalAccessFeedback> {
        let memory = self.allocate(size_of::<GlobalAccessFeedback>());
        let p = memory.cast::<GlobalAccessFeedback>();
        p.construct_with_script_context(script_context, slot_index, immutable, slot_kind);
        p
    }

    #[inline]
    pub unsafe fn make_global_access_feedback_feedback_slot_kind(
        &self,
        slot_kind: FeedbackSlotKind,
    ) -> Ptr<GlobalAccessFeedback> {
        let memory = self.allocate(size_of::<GlobalAccessFeedback>());
        let p = memory.cast::<GlobalAccessFeedback>();
        p.construct(slot_kind);
        p
    }

    #[inline]
    pub unsafe fn make_heap_constant_type(&self, bitset: usize, heap_ref: HeapObjectRef) -> Ptr<HeapConstantType> {
        let memory = self.allocate(size_of::<HeapConstantType>());
        let p = memory.cast::<HeapConstantType>();
        p.construct(bitset, heap_ref);
        p
    }

    #[inline]
    pub unsafe fn make_heap_object_data(
        &self,
        broker: Ptr<JSHeapBroker>,
        storage: Ptr<Ptr<ObjectData>>,
        instance_type: InstanceType,
        object: Handle_2<HeapObject>,
        kind: ObjectDataKind,
    ) -> Ptr<HeapObjectData> {
        let memory = self.allocate(size_of::<HeapObjectData>());
        let p = memory.cast::<HeapObjectData>();
        p.construct(broker, storage, instance_type, object, kind);
        p
    }

    #[inline]
    pub unsafe fn make_homomorphic_property_access_feedback(
        &self,
        name: NameRef,
        homomorphic_array: WeakHomomorphicFixedArrayRef,
        handler: TaggedSmi,
        slot_kind: FeedbackSlotKind,
    ) -> Ptr<HomomorphicPropertyAccessFeedback> {
        let memory = self.allocate(size_of::<HomomorphicPropertyAccessFeedback>());
        let p = memory.cast::<HomomorphicPropertyAccessFeedback>();
        p.construct(name, homomorphic_array, handler, slot_kind);
        p
    }

    #[inline]
    pub unsafe fn make_instance_of_feedback(
        &self,
        p1: OptionalJSObjectRef,
        p2: FeedbackSlotKind,
    ) -> Ptr<InstanceOfFeedback> {
        let memory = self.allocate(size_of::<InstanceOfFeedback>());
        let p = memory.cast::<InstanceOfFeedback>();
        p.construct(p1, p2);
        p
    }

    #[inline]
    pub unsafe fn make_instruction_block(
        &self,
        zone: Ptr<Self>,
        rpo_number: RpoNumber,
        loop_header: RpoNumber,
        loop_end: RpoNumber,
        dominator: RpoNumber,
        deferred: bool,
        handler: bool,
    ) -> Ptr<InstructionBlock> {
        let memory = self.allocate(size_of::<InstructionBlock>());
        let p = memory.cast::<InstructionBlock>();
        p.construct(zone, rpo_number, loop_header, loop_end, dominator, deferred, handler);
        p
    }

    #[inline]
    pub unsafe fn make_instruction_scheduler(
        &self,
        zone: Ptr<Self>,
        sequence: Ptr<InstructionSequence>,
    ) -> Ptr<InstructionScheduler> {
        let memory = self.allocate(size_of::<InstructionScheduler>());
        let p = memory.cast::<InstructionScheduler>();
        p.construct(zone, sequence);
        p
    }

    #[inline]
    pub unsafe fn make_schedule_graph_node(
        &self,
        zone: Ptr<Self>,
        instr: Ptr<Instruction>,
        resource: ArchInstResource,
    ) -> Ptr<ScheduleGraphNode> {
        let memory = self.allocate(size_of::<ScheduleGraphNode>());
        let p = memory.cast::<ScheduleGraphNode>();
        p.construct(zone, instr, resource);
        p
    }

    #[inline]
    pub unsafe fn make_instruction_sequence(
        &self,
        isolate: Ptr<Isolate>,
        zone: Ptr<Self>,
        instruction_blocks: Ptr<InstructionBlocks>,
    ) -> Ptr<InstructionSequence> {
        let memory = self.allocate(size_of::<InstructionSequence>());
        let p = memory.cast::<InstructionSequence>();
        p.construct(isolate, zone, instruction_blocks);
        p
    }

    #[inline]
    pub unsafe fn make_insufficient_feedback(&self, slot_kind: FeedbackSlotKind) -> Ptr<InsufficientFeedback> {
        let memory = self.allocate(size_of::<InsufficientFeedback>());
        let p = memory.cast::<InsufficientFeedback>();
        p.construct(slot_kind);
        p
    }

    #[inline]
    pub unsafe fn make_is_not_null_operator(&self, type_: ValueType) -> Ptr<IsNotNullOperator> {
        let memory = self.allocate(size_of::<IsNotNullOperator>());
        let p = memory.cast::<IsNotNullOperator>();
        p.construct(type_);
        p
    }

    #[inline]
    pub unsafe fn make_is_null_operator(&self, type_: ValueType) -> Ptr<IsNullOperator> {
        let memory = self.allocate(size_of::<IsNullOperator>());
        let p = memory.cast::<IsNullOperator>();
        p.construct(type_);
        p
    }

    #[inline]
    pub unsafe fn make_js_array_data(
        &self,
        broker: Ptr<JSHeapBroker>,
        storage: Ptr<Ptr<ObjectData>>,
        instance_type: InstanceType,
        object: Handle_2<JSArray>,
        kind: ObjectDataKind,
    ) -> Ptr<JSArrayData> {
        let memory = self.allocate(size_of::<JSArrayData>());
        let p = memory.cast::<JSArrayData>();
        p.construct(broker, storage, instance_type, object, kind);
        p
    }

    #[inline]
    pub unsafe fn make_js_bound_function_data(
        &self,
        broker: Ptr<JSHeapBroker>,
        storage: Ptr<Ptr<ObjectData>>,
        instance_type: InstanceType,
        object: Handle_2<JSBoundFunction>,
        kind: ObjectDataKind,
    ) -> Ptr<JSBoundFunctionData> {
        let memory = self.allocate(size_of::<JSBoundFunctionData>());
        let p = memory.cast::<JSBoundFunctionData>();
        p.construct(broker, storage, instance_type, object, kind);
        p
    }

    #[inline]
    pub unsafe fn make_js_data_view_data(
        &self,
        broker: Ptr<JSHeapBroker>,
        storage: Ptr<Ptr<ObjectData>>,
        instance_type: InstanceType,
        object: Handle_2<JSDataView>,
        kind: ObjectDataKind,
    ) -> Ptr<JSDataViewData> {
        let memory = self.allocate(size_of::<JSDataViewData>());
        let p = memory.cast::<JSDataViewData>();
        p.construct(broker, storage, instance_type, object, kind);
        p
    }

    #[inline]
    pub unsafe fn make_js_function_data(
        &self,
        broker: Ptr<JSHeapBroker>,
        storage: Ptr<Ptr<ObjectData>>,
        instance_type: InstanceType,
        object: Handle_2<JSFunction>,
        kind: ObjectDataKind,
    ) -> Ptr<JSFunctionData> {
        let memory = self.allocate(size_of::<JSFunctionData>());
        let p = memory.cast::<JSFunctionData>();
        p.construct(broker, storage, instance_type, object, kind);
        p
    }

    #[inline]
    pub unsafe fn make_js_function_with_prototype_data(
        &self,
        broker: Ptr<JSHeapBroker>,
        storage: Ptr<Ptr<ObjectData>>,
        instance_type: InstanceType,
        object: Handle_2<JSFunction>,
        kind: ObjectDataKind,
    ) -> Ptr<JSFunctionWithPrototypeData> {
        let memory = self.allocate(size_of::<JSFunctionWithPrototypeData>());
        let p = memory.cast::<JSFunctionWithPrototypeData>();
        p.construct(broker, storage, instance_type, object, kind);
        p
    }

    #[inline]
    pub unsafe fn make_js_function_without_prototype_data(
        &self,
        broker: Ptr<JSHeapBroker>,
        storage: Ptr<Ptr<ObjectData>>,
        instance_type: InstanceType,
        object: Handle_2<JSFunction>,
        kind: ObjectDataKind,
    ) -> Ptr<JSFunctionWithoutPrototypeData> {
        let memory = self.allocate(size_of::<JSFunctionWithoutPrototypeData>());
        let p = memory.cast::<JSFunctionWithoutPrototypeData>();
        p.construct(broker, storage, instance_type, object, kind);
        p
    }

    #[inline]
    pub unsafe fn make_js_global_object_data(
        &self,
        broker: Ptr<JSHeapBroker>,
        storage: Ptr<Ptr<ObjectData>>,
        instance_type: InstanceType,
        object: Handle_2<JSGlobalObject>,
        kind: ObjectDataKind,
    ) -> Ptr<JSGlobalObjectData> {
        let memory = self.allocate(size_of::<JSGlobalObjectData>());
        let p = memory.cast::<JSGlobalObjectData>();
        p.construct(broker, storage, instance_type, object, kind);
        p
    }

    #[inline]
    pub unsafe fn make_js_global_proxy_data(
        &self,
        broker: Ptr<JSHeapBroker>,
        storage: Ptr<Ptr<ObjectData>>,
        instance_type: InstanceType,
        object: Handle_2<JSGlobalProxy>,
        kind: ObjectDataKind,
    ) -> Ptr<JSGlobalProxyData> {
        let memory = self.allocate(size_of::<JSGlobalProxyData>());
        let p = memory.cast::<JSGlobalProxyData>();
        p.construct(broker, storage, instance_type, object, kind);
        p
    }

    #[inline]
    pub unsafe fn make_js_graph(
        &self,
        isolate: Ptr<Isolate>,
        graph: Ptr<TFGraph>,
        common: Ptr<CommonOperatorBuilder>,
        javascript: Ptr<JSOperatorBuilder>,
        simplified: Ptr<SimplifiedOperatorBuilder>,
        machine: Ptr<MachineOperatorBuilder>,
    ) -> Ptr<JSGraph> {
        let memory = self.allocate(size_of::<JSGraph>());
        let p = memory.cast::<JSGraph>();
        p.construct(isolate, graph, common, javascript, simplified, machine);
        p
    }

    #[inline]
    pub unsafe fn make_js_object_data(
        &self,
        broker: Ptr<JSHeapBroker>,
        storage: Ptr<Ptr<ObjectData>>,
        instance_type: InstanceType,
        object: Handle_2<JSObject>,
        kind: ObjectDataKind,
    ) -> Ptr<JSObjectData> {
        let memory = self.allocate(size_of::<JSObjectData>());
        let p = memory.cast::<JSObjectData>();
        p.construct(broker, storage, instance_type, object, kind);
        p
    }

    #[inline]
    pub unsafe fn make_js_operator_builder(&self, zone: Ptr<Self>) -> Ptr<JSOperatorBuilder> {
        let memory = self.allocate(size_of::<JSOperatorBuilder>());
        let p = memory.cast::<JSOperatorBuilder>();
        p.construct(zone);
        p
    }

    #[inline]
    pub unsafe fn make_js_primitive_wrapper_data(
        &self,
        broker: Ptr<JSHeapBroker>,
        storage: Ptr<Ptr<ObjectData>>,
        instance_type: InstanceType,
        object: Handle_2<JSPrimitiveWrapper>,
        kind: ObjectDataKind,
    ) -> Ptr<JSPrimitiveWrapperData> {
        let memory = self.allocate(size_of::<JSPrimitiveWrapperData>());
        let p = memory.cast::<JSPrimitiveWrapperData>();
        p.construct(broker, storage, instance_type, object, kind);
        p
    }

    #[inline]
    pub unsafe fn make_js_proxy_data(
        &self,
        broker: Ptr<JSHeapBroker>,
        storage: Ptr<Ptr<ObjectData>>,
        instance_type: InstanceType,
        object: Handle_2<JSProxy>,
        kind: ObjectDataKind,
    ) -> Ptr<JSProxyData> {
        let memory = self.allocate(size_of::<JSProxyData>());
        let p = memory.cast::<JSProxyData>();
        p.construct(broker, storage, instance_type, object, kind);
        p
    }

    #[inline]
    pub unsafe fn make_js_receiver_data(
        &self,
        broker: Ptr<JSHeapBroker>,
        storage: Ptr<Ptr<ObjectData>>,
        instance_type: InstanceType,
        object: Handle_2<JSReceiver>,
        kind: ObjectDataKind,
    ) -> Ptr<JSReceiverData> {
        let memory = self.allocate(size_of::<JSReceiverData>());
        let p = memory.cast::<JSReceiverData>();
        p.construct(broker, storage, instance_type, object, kind);
        p
    }

    #[inline]
    pub unsafe fn make_js_to_wasm_frame_state_descriptor(
        &self,
        zone: Ptr<Self>,
        type_: FrameStateType,
        bailout_id: BytecodeOffset,
        state_combine: OutputFrameStateCombine,
        parameters_count: u16,
        locals_count: usize,
        stack_count: usize,
        shared_info: MaybeHandle<SharedFunctionInfo>,
        outer_state: Ptr<FrameStateDescriptor>,
        wasm_signature: Ptr<CanonicalSig>,
    ) -> Ptr<JSToWasmFrameStateDescriptor> {
        let memory = self.allocate(size_of::<JSToWasmFrameStateDescriptor>());
        let p = memory.cast::<JSToWasmFrameStateDescriptor>();
        p.construct(
            zone,
            type_,
            bailout_id,
            state_combine,
            parameters_count,
            locals_count,
            stack_count,
            shared_info,
            outer_state,
            wasm_signature,
        );
        p
    }

    #[inline]
    pub unsafe fn make_js_typed_array_data(
        &self,
        broker: Ptr<JSHeapBroker>,
        storage: Ptr<Ptr<ObjectData>>,
        instance_type: InstanceType,
        object: Handle_2<JSTypedArray>,
        kind: ObjectDataKind,
    ) -> Ptr<JSTypedArrayData> {
        let memory = self.allocate(size_of::<JSTypedArrayData>());
        let p = memory.cast::<JSTypedArrayData>();
        p.construct(broker, storage, instance_type, object, kind);
        p
    }

    #[inline]
    pub unsafe fn make_js_wasm_call_parameters(
        &self,
        native_module: Ptr<NativeModule>,
        function_index: i32,
        shared_fct_info: SharedFunctionInfoRef,
        feedback: Ptr<FeedbackSource>,
        internal_function: Handle_2<WasmInternalFunction>,
    ) -> Ptr<JSWasmCallParameters> {
        let memory = self.allocate(size_of::<JSWasmCallParameters>());
        let p = memory.cast::<JSWasmCallParameters>();
        p.construct(native_module, function_index, shared_fct_info, feedback, internal_function);
        p
    }

    #[inline]
    pub unsafe fn make_jump_loop_feedback(&self, p1: SpeculationMode, p2: FeedbackSlotKind) -> Ptr<JumpLoopFeedback> {
        let memory = self.allocate(size_of::<JumpLoopFeedback>());
        let p = memory.cast::<JumpLoopFeedback>();
        p.construct(p1, p2);
        p
    }

    #[inline]
    pub unsafe fn make_literal_feedback(&self, p1: AllocationSiteRef, p2: FeedbackSlotKind) -> Ptr<LiteralFeedback> {
        let memory = self.allocate(size_of::<LiteralFeedback>());
        let p = memory.cast::<LiteralFeedback>();
        p.construct(p1, p2);
        p
    }

    #[inline]
    pub unsafe fn make_live_range(
        &self,
        relative_id: i32,
        rep: MachineRepresentation,
        top_level: Ptr<TopLevelLiveRange>,
    ) -> Ptr<LiveRange> {
        let memory = self.allocate(size_of::<LiveRange>());
        let p = memory.cast::<LiveRange>();
        p.construct(relative_id, rep, top_level);
        p
    }

    #[inline]
    pub unsafe fn make_abstract_elements_node(
        &self,
        object: Ptr<Node>,
        index: Ptr<Node>,
        value: Ptr<Node>,
        representation: MachineRepresentation,
        zone: Ptr<Self>,
    ) -> Ptr<AbstractElements> {
        let memory = self.allocate(size_of::<AbstractElements>());
        let p = memory.cast::<AbstractElements>();
        p.construct_with_object(object, index, value, representation, zone);
        p
    }

    #[inline]
    pub unsafe fn make_abstract_elements_zone(&self, zone: Ptr<Self>) -> Ptr<AbstractElements> {
        let memory = self.allocate(size_of::<AbstractElements>());
        let p = memory.cast::<AbstractElements>();
        p.construct(zone);
        p
    }

    #[inline]
    pub unsafe fn make_abstract_field_node(
        &self,
        object: Ptr<Node>,
        info: LoadEliminationFieldInfo,
        zone: Ptr<Self>,
    ) -> Ptr<AbstractField> {
        let memory = self.allocate(size_of::<AbstractField>());
        let p = memory.cast::<AbstractField>();
        p.construct_with_object(object, info, zone);
        p
    }

    #[inline]
    pub unsafe fn make_abstract_field_abstract_field(&self, p1: Ptr<AbstractField>) -> Ptr<AbstractField> {
        let memory = self.allocate(size_of::<AbstractField>());
        let p = memory.cast::<AbstractField>();
        p.construct_copy(p1);
        p
    }

    #[inline]
    pub unsafe fn make_abstract_field_zone(&self, zone: Ptr<Self>) -> Ptr<AbstractField> {
        let memory = self.allocate(size_of::<AbstractField>());
        let p = memory.cast::<AbstractField>();
        p.construct(zone);
        p
    }

    #[inline]
    pub unsafe fn make_abstract_maps_node(
        &self,
        object: Ptr<Node>,
        maps: ZoneCompactSet<MapRef>,
        zone: Ptr<Self>,
    ) -> Ptr<AbstractMaps> {
        let memory = self.allocate(size_of::<AbstractMaps>());
        let p = memory.cast::<AbstractMaps>();
        p.construct_with_object(object, maps, zone);
        p
    }

    #[inline]
    pub unsafe fn make_abstract_maps_abstract_maps(&self, p1: Ptr<AbstractMaps>) -> Ptr<AbstractMaps> {
        let memory = self.allocate(size_of::<AbstractMaps>());
        let p = memory.cast::<AbstractMaps>();
        p.construct_copy(p1);
        p
    }

    #[inline]
    pub unsafe fn make_abstract_maps_zone(&self, zone: Ptr<Self>) -> Ptr<AbstractMaps> {
        let memory = self.allocate(size_of::<AbstractMaps>());
        let p = memory.cast::<AbstractMaps>();
        p.construct(zone);
        p
    }

    #[inline]
    pub unsafe fn make_abstract_state(&self) -> Ptr<LoadEliminationAbstractState> {
        let memory = self.allocate(size_of::<LoadEliminationAbstractState>());
        let p = memory.cast::<LoadEliminationAbstractState>();
        p.construct();
        p
    }

    #[inline]
    pub unsafe fn make_load_trusted_pointer_operator(
        &self,
        offset: i32,
        tag: CppHeapPointerTagRange,
    ) -> Ptr<LoadTrustedPointerOperator> {
        let memory = self.allocate(size_of::<LoadTrustedPointerOperator>());
        let p = memory.cast::<LoadTrustedPointerOperator>();
        p.construct(offset, tag);
        p
    }

    #[inline]
    pub unsafe fn make_loop_info(
        &self,
        parent_offset: i32,
        loop_start: i32,
        loop_end: i32,
        parameter_count: i32,
        register_count: i32,
        zone: Ptr<Self>,
    ) -> Ptr<LoopInfo> {
        let memory = self.allocate(size_of::<LoopInfo>());
        let p = memory.cast::<LoopInfo>();
        p.construct(parent_offset, loop_start, loop_end, parameter_count, register_count, zone);
        p
    }

    #[inline]
    pub unsafe fn make_loop_tree(&self, num_nodes: usize, zone: Ptr<Self>) -> Ptr<LoopTree> {
        let memory = self.allocate(size_of::<LoopTree>());
        let p = memory.cast::<LoopTree>();
        p.construct(num_nodes, zone);
        p
    }

    #[inline]
    pub unsafe fn make_machine_graph(
        &self,
        graph: Ptr<TFGraph>,
        common: Ptr<CommonOperatorBuilder>,
        machine: Ptr<MachineOperatorBuilder>,
    ) -> Ptr<MachineGraph> {
        let memory = self.allocate(size_of::<MachineGraph>());
        let p = memory.cast::<MachineGraph>();
        p.construct(graph, common, machine);
        p
    }

    #[inline]
    pub unsafe fn make_machine_operator_builder(
        &self,
        zone: Ptr<Self>,
        word: MachineRepresentation,
        supported_operators: EnumSet<MachineOperatorBuilderFlag, usize>,
        alignment_requirements: AlignmentRequirements,
    ) -> Ptr<MachineOperatorBuilder> {
        let memory = self.allocate(size_of::<MachineOperatorBuilder>());
        let p = memory.cast::<MachineOperatorBuilder>();
        p.construct(zone, word, supported_operators, alignment_requirements);
        p
    }

    #[inline]
    pub unsafe fn make_map_data(
        &self,
        broker: Ptr<JSHeapBroker>,
        storage: Ptr<Ptr<ObjectData>>,
        instance_type: InstanceType,
        object: Handle_2<Map>,
        kind: ObjectDataKind,
    ) -> Ptr<MapData> {
        let memory = self.allocate(size_of::<MapData>());
        let p = memory.cast::<MapData>();
        p.construct(broker, storage, instance_type, object, kind);
        p
    }

    #[inline]
    pub unsafe fn make_mega_dom_property_access_feedback(
        &self,
        info_ref: FunctionTemplateInfoRef,
        slot_kind: FeedbackSlotKind,
    ) -> Ptr<MegaDOMPropertyAccessFeedback> {
        let memory = self.allocate(size_of::<MegaDOMPropertyAccessFeedback>());
        let p = memory.cast::<MegaDOMPropertyAccessFeedback>();
        p.construct(info_ref, slot_kind);
        p
    }

    #[inline]
    pub unsafe fn make_named_access_feedback_optional_object_ref(
        &self,
        broker: Ptr<JSHeapBroker>,
        name: NameRef,
        maps: Ptr<ZoneVector<MapRef>>,
        handlers: Ptr<ZoneVector<OptionalObjectRef>>,
        slot_kind: FeedbackSlotKind,
        has_deprecated_map_without_migration_target: bool,
    ) -> Ptr<NamedAccessFeedback> {
        let memory = self.allocate(size_of::<NamedAccessFeedback>());
        let p = memory.cast::<NamedAccessFeedback>();
        p.construct_with_handlers(broker, name, maps, handlers, slot_kind, has_deprecated_map_without_migration_target);
        p
    }

    #[inline]
    pub unsafe fn make_named_access_feedback_feedback_slot_kind(
        &self,
        broker: Ptr<JSHeapBroker>,
        name: NameRef,
        maps: Ptr<ZoneVector<MapRef>>,
        slot_kind: FeedbackSlotKind,
        has_deprecated_map_without_migration_target: bool,
    ) -> Ptr<NamedAccessFeedback> {
        let memory = self.allocate(size_of::<NamedAccessFeedback>());
        let p = memory.cast::<NamedAccessFeedback>();
        p.construct(broker, name, maps, slot_kind, has_deprecated_map_without_migration_target);
        p
    }

    #[inline]
    pub unsafe fn make_node_observation(
        &self,
        node_observer: Ptr<NodeObserver>,
        node: Ptr<Node>,
        zone: Ptr<Self>,
    ) -> Ptr<NodeObservation> {
        let memory = self.allocate(size_of::<NodeObservation>());
        let p = memory.cast::<NodeObservation>();
        p.construct(node_observer, node, zone);
        p
    }

    #[inline]
    pub unsafe fn make_node_origin_table_tf_graph(&self, graph: Ptr<TFGraph>) -> Ptr<NodeOriginTable> {
        let memory = self.allocate(size_of::<NodeOriginTable>());
        let p = memory.cast::<NodeOriginTable>();
        p.construct(graph);
        p
    }

    #[inline]
    pub unsafe fn make_node_origin_table_zone(&self, zone: Ptr<Self>) -> Ptr<NodeOriginTable> {
        let memory = self.allocate(size_of::<NodeOriginTable>());
        let p = memory.cast::<NodeOriginTable>();
        p.construct_from_zone(zone);
        p
    }

    #[inline]
    pub unsafe fn make_null_operator(&self, type_: ValueType) -> Ptr<NullOperator> {
        let memory = self.allocate(size_of::<NullOperator>());
        let p = memory.cast::<NullOperator>();
        p.construct(type_);
        p
    }

    #[inline]
    pub unsafe fn make_object_data_object(
        &self,
        broker: Ptr<JSHeapBroker>,
        storage: Ptr<Ptr<ObjectData>>,
        object: Handle<Object>,
        kind: ObjectDataKind,
    ) -> Ptr<ObjectData> {
        let memory = self.allocate(size_of::<ObjectData>());
        let p = memory.cast::<ObjectData>();
        p.construct(broker, storage, object, kind);
        p
    }

    #[inline]
    pub unsafe fn make_object_data_instance_type(
        &self,
        broker: Ptr<JSHeapBroker>,
        storage: Ptr<Ptr<ObjectData>>,
        p3: InstanceType,
        object: Handle<Object>,
        kind: ObjectDataKind,
    ) -> Ptr<ObjectData> {
        let memory = self.allocate(size_of::<ObjectData>());
        let p = memory.cast::<ObjectData>();
        p.construct_instance_type(broker, storage, p3, object, kind);
        p
    }

    #[inline]
    pub unsafe fn make_observe_node_manager(&self, zone: Ptr<Self>) -> Ptr<ObserveNodeManager> {
        let memory = self.allocate(size_of::<ObserveNodeManager>());
        let p = memory.cast::<ObserveNodeManager>();
        p.construct(zone);
        p
    }

    #[inline]
    pub unsafe fn make_operator(
        &self,
        opcode: u16,
        properties: Flags<OperatorProperty, u8>,
        mnemonic: Ptr<i8>,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
    ) -> Ptr<Operator> {
        let memory = self.allocate(size_of::<Operator>());
        let p = memory.cast::<Operator>();
        p.construct(opcode, properties, mnemonic, value_in, effect_in, control_in, value_out, effect_out, control_out);
        p
    }

    #[inline]
    pub unsafe fn make_external_array_type(
        &self,
        opcode: u16,
        properties: Flags<OperatorProperty, u8>,
        mnemonic: Ptr<i8>,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ExternalArrayType,
    ) -> Ptr<Operator1<u32>> {
        let memory = self.allocate(size_of::<Operator1<u32>>());
        let p = memory.cast::<Operator1<u32>>();
        p.construct_external_array_type(
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
            parameter,
        );
        p
    }

    #[inline]
    pub unsafe fn make_trap_id(
        &self,
        opcode: u16,
        properties: Flags<OperatorProperty, u8>,
        mnemonic: Ptr<i8>,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: TrapId,
    ) -> Ptr<Operator1<i32>> {
        let memory = self.allocate(size_of::<Operator1<i32>>());
        let p = memory.cast::<Operator1<i32>>();
        p.construct_trap_id(
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
            parameter,
        );
        p
    }

    #[inline]
    pub unsafe fn make_pending_assessment(
        &self,
        zone: Ptr<Self>,
        origin: Ptr<InstructionBlock>,
        operand: InstructionOperand,
    ) -> Ptr<PendingAssessment> {
        let memory = self.allocate(size_of::<PendingAssessment>());
        let p = memory.cast::<PendingAssessment>();
        p.construct(zone, origin, operand);
        p
    }

    #[inline]
    pub unsafe fn make_phi_instruction(
        &self,
        zone: Ptr<Self>,
        virtual_register: i32,
        input_count: usize,
    ) -> Ptr<PhiInstruction> {
        let memory = self.allocate(size_of::<PhiInstruction>());
        let p = memory.cast::<PhiInstruction>();
        p.construct(zone, virtual_register, input_count);
        p
    }

    #[inline]
    pub unsafe fn make_property_cell_data(
        &self,
        broker: Ptr<JSHeapBroker>,
        storage: Ptr<Ptr<ObjectData>>,
        instance_type: InstanceType,
        object: Handle_2<PropertyCell>,
        kind: ObjectDataKind,
    ) -> Ptr<PropertyCellData> {
        let memory = self.allocate(size_of::<PropertyCellData>());
        let p = memory.cast::<PropertyCellData>();
        p.construct(broker, storage, instance_type, object, kind);
        p
    }

    #[inline]
    pub unsafe fn make_proxy_feedback(
        &self,
        name: NameRef,
        receiver_map: MapRef,
        target_map: MapRef,
        handler_map: MapRef,
        trap_method: ObjectRef,
        handler_smi: i32,
        frequency: f32,
        slot_kind: FeedbackSlotKind,
    ) -> Ptr<ProxyFeedback> {
        let memory = self.allocate(size_of::<ProxyFeedback>());
        let p = memory.cast::<ProxyFeedback>();
        p.construct(name, receiver_map, target_map, handler_map, trap_method, handler_smi, frequency, slot_kind);
        p
    }

    #[inline]
    pub unsafe fn make_refs_map(&self, capacity: u32, match_: AddressMatcher, zone: Ptr<Self>) -> Ptr<RefsMap> {
        let memory = self.allocate(size_of::<RefsMap>());
        let p = memory.cast::<RefsMap>();
        p.construct_with_capacity(capacity, match_, zone);
        p
    }

    #[inline]
    pub unsafe fn make_regexp_literal_feedback(
        &self,
        p1: RegExpBoilerplateDescriptionRef,
        p2: FeedbackSlotKind,
    ) -> Ptr<RegExpLiteralFeedback> {
        let memory = self.allocate(size_of::<RegExpLiteralFeedback>());
        let p = memory.cast::<RegExpLiteralFeedback>();
        p.construct(p1, p2);
        p
    }

    #[inline]
    pub unsafe fn make_register_allocation_data(
        &self,
        config: Ptr<RegisterConfiguration>,
        allocation_zone: Ptr<Self>,
        frame: Ptr<Frame>,
        code: Ptr<InstructionSequence>,
        tick_counter: Ptr<TickCounter>,
        debug_name: Ptr<i8>,
    ) -> Ptr<RegisterAllocationData> {
        let memory = self.allocate(size_of::<RegisterAllocationData>());
        let p = memory.cast::<RegisterAllocationData>();
        p.construct(config, allocation_zone, frame, code, tick_counter, debug_name);
        p
    }

    #[inline]
    pub unsafe fn make_phi_map_value(
        &self,
        phi: Ptr<PhiInstruction>,
        block: Ptr<InstructionBlock>,
        zone: Ptr<Self>,
    ) -> Ptr<PhiMapValue> {
        let memory = self.allocate(size_of::<PhiMapValue>());
        let p = memory.cast::<PhiMapValue>();
        p.construct(phi, block, zone);
        p
    }

    #[inline]
    pub unsafe fn make_register_allocator_verifier(
        &self,
        zone: Ptr<Self>,
        sequence: Ptr<InstructionSequence>,
        frame: Ptr<Frame>,
    ) -> Ptr<RegisterAllocatorVerifier> {
        let memory = self.allocate(size_of::<RegisterAllocatorVerifier>());
        let p = memory.cast::<RegisterAllocatorVerifier>();
        p.construct(zone, sequence, frame);
        p
    }

    #[inline]
    pub unsafe fn make_delayed_assessments(&self, zone: Ptr<Self>) -> Ptr<DelayedAssessments> {
        let memory = self.allocate(size_of::<DelayedAssessments>());
        let p = memory.cast::<DelayedAssessments>();
        p.construct(zone);
        p
    }

    #[inline]
    pub unsafe fn make_schedule(&self, zone: Ptr<Self>, node_count_hint: usize) -> Ptr<Schedule> {
        let memory = self.allocate(size_of::<Schedule>());
        let p = memory.cast::<Schedule>();
        p.construct(zone, node_count_hint);
        p
    }

    #[inline]
    pub unsafe fn make_script_context_table_data(
        &self,
        broker: Ptr<JSHeapBroker>,
        storage: Ptr<Ptr<ObjectData>>,
        instance_type: InstanceType,
        object: Handle_2<ScriptContextTable>,
        kind: ObjectDataKind,
    ) -> Ptr<ScriptContextTableData> {
        let memory = self.allocate(size_of::<ScriptContextTableData>());
        let p = memory.cast::<ScriptContextTableData>();
        p.construct(broker, storage, instance_type, object, kind);
        p
    }

    #[inline]
    pub unsafe fn make_simplified_lowering_verifier(
        &self,
        zone: Ptr<Self>,
        graph: Ptr<TFGraph>,
    ) -> Ptr<SimplifiedLoweringVerifier> {
        let memory = self.allocate(size_of::<SimplifiedLoweringVerifier>());
        let p = memory.cast::<SimplifiedLoweringVerifier>();
        p.construct(zone, graph);
        p
    }

    #[inline]
    pub unsafe fn make_simplified_operator_builder(&self, zone: Ptr<Self>) -> Ptr<SimplifiedOperatorBuilder> {
        let memory = self.allocate(size_of::<SimplifiedOperatorBuilder>());
        let p = memory.cast::<SimplifiedOperatorBuilder>();
        p.construct(zone);
        p
    }

    #[inline]
    pub unsafe fn make_check_bounds_operator(
        &self,
        feedback: FeedbackSource,
        flags: BytecodeGraphBuilderFlags,
    ) -> Ptr<CheckBoundsOperator> {
        let memory = self.allocate(size_of::<CheckBoundsOperator>());
        let p = memory.cast::<CheckBoundsOperator>();
        p.construct(feedback, flags);
        p
    }

    #[inline]
    pub unsafe fn make_checked_uint32_bounds_operator(
        &self,
        feedback: FeedbackSource,
        flags: BytecodeGraphBuilderFlags,
    ) -> Ptr<CheckedUint32BoundsOperator> {
        let memory = self.allocate(size_of::<CheckedUint32BoundsOperator>());
        let p = memory.cast::<CheckedUint32BoundsOperator>();
        p.construct(feedback, flags);
        p
    }

    #[inline]
    pub unsafe fn make_checked_uint64_bounds_operator(
        &self,
        feedback: FeedbackSource,
        flags: BytecodeGraphBuilderFlags,
    ) -> Ptr<CheckedUint64BoundsOperator> {
        let memory = self.allocate(size_of::<CheckedUint64BoundsOperator>());
        let p = memory.cast::<CheckedUint64BoundsOperator>();
        p.construct(feedback, flags);
        p
    }

    #[inline]
    pub unsafe fn make_source_position_table(&self, graph: Ptr<TFGraph>) -> Ptr<SourcePositionTable> {
        let memory = self.allocate(size_of::<SourcePositionTable>());
        let p = memory.cast::<SourcePositionTable>();
        p.construct(graph);
        p
    }

    #[inline]
    pub unsafe fn make_special_rpo_numberer(
        &self,
        zone: Ptr<Self>,
        schedule: Ptr<Schedule>,
    ) -> Ptr<SpecialRPONumberer> {
        let memory = self.allocate(size_of::<SpecialRPONumberer>());
        let p = memory.cast::<SpecialRPONumberer>();
        p.construct(zone, schedule);
        p
    }

    #[inline]
    pub unsafe fn make_spill_range(&self, parent: Ptr<TopLevelLiveRange>, zone: Ptr<Self>) -> Ptr<SpillRange> {
        let memory = self.allocate(size_of::<SpillRange>());
        let p = memory.cast::<SpillRange>();
        p.construct(parent, zone);
        p
    }

    #[inline]
    pub unsafe fn make_stack_slot_operator(
        &self,
        size: i32,
        alignment: i32,
        is_tagged: bool,
    ) -> Ptr<StackSlotOperator> {
        let memory = self.allocate(size_of::<StackSlotOperator>());
        let p = memory.cast::<StackSlotOperator>();
        p.construct(size, alignment, is_tagged);
        p
    }

    #[inline]
    pub unsafe fn make_tf_graph(&self, zone: Ptr<Self>) -> Ptr<TFGraph> {
        let memory = self.allocate(size_of::<TFGraph>());
        let p = memory.cast::<TFGraph>();
        p.construct(zone);
        p
    }

    #[inline]
    pub unsafe fn make_template_object_feedback(
        &self,
        p1: JSArrayRef,
        p2: FeedbackSlotKind,
    ) -> Ptr<TemplateObjectFeedback> {
        let memory = self.allocate(size_of::<TemplateObjectFeedback>());
        let p = memory.cast::<TemplateObjectFeedback>();
        p.construct(p1, p2);
        p
    }

    #[inline]
    pub unsafe fn make_top_level_live_range(
        &self,
        vreg: i32,
        rep: MachineRepresentation,
        zone: Ptr<Self>,
    ) -> Ptr<TopLevelLiveRange> {
        let memory = self.allocate(size_of::<TopLevelLiveRange>());
        let p = memory.cast::<TopLevelLiveRange>();
        p.construct(vreg, rep, zone);
        p
    }

    #[inline]
    pub unsafe fn make_type_of_op_feedback(
        &self,
        p1: TypeOfFeedbackResult,
        p2: FeedbackSlotKind,
    ) -> Ptr<TypeOfOpFeedback> {
        let memory = self.allocate(size_of::<TypeOfOpFeedback>());
        let p = memory.cast::<TypeOfOpFeedback>();
        p.construct(p1, p2);
        p
    }

    #[inline]
    pub unsafe fn make_use_position(
        &self,
        pos: LifetimePosition,
        operand: Ptr<InstructionOperand>,
        hint: Ptr<rt::c_void>,
        hint_type: UsePositionHintType,
    ) -> Ptr<UsePosition> {
        let memory = self.allocate(size_of::<UsePosition>());
        let p = memory.cast::<UsePosition>();
        p.construct(pos, operand, hint, hint_type);
        p
    }

    #[inline]
    pub unsafe fn make_virtual_object(
        &self,
        var_states: Ptr<VariableTracker>,
        id: u32,
        size: i32,
    ) -> Ptr<VirtualObject> {
        let memory = self.allocate(size_of::<VirtualObject>());
        let p = memory.cast::<VirtualObject>();
        p.construct(var_states, id, size);
        p
    }

    #[inline]
    pub unsafe fn make_abstract_state_half_state_2(
        &self,
        mutable_state: WasmLoadEliminationHalfState,
        immutable_state: WasmLoadEliminationHalfState,
    ) -> Ptr<WasmLoadEliminationAbstractState> {
        let memory = self.allocate(size_of::<WasmLoadEliminationAbstractState>());
        let p = memory.cast::<WasmLoadEliminationAbstractState>();
        p.construct_with_mutable_state(mutable_state, immutable_state);
        p
    }

    #[inline]
    pub unsafe fn make_compare_chain_node(
        &self,
        n: OpIndex,
        l: Ptr<CompareChainNode>,
        r: Ptr<CompareChainNode>,
    ) -> Ptr<CompareChainNode> {
        let memory = self.allocate(size_of::<CompareChainNode>());
        let p = memory.cast::<CompareChainNode>();
        p.construct(n, l, r);
        p
    }

    #[inline]
    pub unsafe fn make_bundle_pack_node(
        &self,
        zone: Ptr<Self>,
        node_group: NodeGroup,
        base: OpIndex,
        offset: i8,
        lane_size: u8,
        is_sign_extract: bool,
        is_sign_convert: bool,
    ) -> Ptr<BundlePackNode> {
        let memory = self.allocate(size_of::<BundlePackNode>());
        let p = memory.cast::<BundlePackNode>();
        p.construct(zone, node_group, base, offset, lane_size, is_sign_extract, is_sign_convert);
        p
    }

    #[inline]
    pub unsafe fn make_graph_zone(
        &self,
        graph_zone: Ptr<Self>,
        origin: GraphOrigin,
        initial_capacity: usize,
    ) -> Ptr<Graph> {
        let memory = self.allocate(size_of::<Graph>());
        let p = memory.cast::<Graph>();
        p.construct(graph_zone, origin, initial_capacity);
        p
    }

    #[inline]
    pub unsafe fn make_shuffle_pack_node(
        &self,
        zone: Ptr<Self>,
        node_group: NodeGroup,
        kind: SpecificInfoKind,
    ) -> Ptr<ShufflePackNode> {
        let memory = self.allocate(size_of::<ShufflePackNode>());
        let p = memory.cast::<ShufflePackNode>();
        p.construct(zone, node_group, kind);
        p
    }

    #[inline]
    pub unsafe fn make_simd128_use_map(&self, graph: Ptr<Graph>, zone: Ptr<Self>) -> Ptr<Simd128UseMap> {
        let memory = self.allocate(size_of::<Simd128UseMap>());
        let p = memory.cast::<Simd128UseMap>();
        p.construct(graph, zone);
        p
    }

    #[inline]
    pub unsafe fn make_string_escape_analysis_reducer_deduplicator(
        &self,
        string_ids: Ptr<ZoneVector<ElidedStringPart>>,
    ) -> Ptr<StringEscapeAnalysisReducerDeduplicator> {
        let memory = self.allocate(size_of::<StringEscapeAnalysisReducerDeduplicator>());
        let p = memory.cast::<StringEscapeAnalysisReducerDeduplicator>();
        p.construct(string_ids);
        p
    }

    #[inline]
    pub unsafe fn make_wasm_shuffle_analyzer(
        &self,
        phase_zone: Ptr<Self>,
        input_graph: Ptr<Graph>,
    ) -> Ptr<WasmShuffleAnalyzer> {
        let memory = self.allocate(size_of::<WasmShuffleAnalyzer>());
        let p = memory.cast::<WasmShuffleAnalyzer>();
        p.construct(phase_zone, input_graph);
        p
    }

    #[inline]
    pub unsafe fn make_feedback_slot_cache(&self, zone: Ptr<Self>) -> Ptr<FeedbackSlotCache> {
        let memory = self.allocate(size_of::<FeedbackSlotCache>());
        let p = memory.cast::<FeedbackSlotCache>();
        p.construct(zone);
        p
    }

    #[inline]
    pub unsafe fn make_bytecode_labels(&self, zone: Ptr<Self>) -> Ptr<BytecodeLabels> {
        let memory = self.allocate(size_of::<BytecodeLabels>());
        let p = memory.cast::<BytecodeLabels>();
        p.construct(zone);
        p
    }

    #[inline]
    pub unsafe fn make_bytecode_register_optimizer(
        &self,
        zone: Ptr<Self>,
        register_allocator: Ptr<BytecodeRegisterAllocator>,
        fixed_registers_count: i32,
        parameter_count: i32,
        bytecode_writer: Ptr<BytecodeRegisterOptimizerBytecodeWriter>,
    ) -> Ptr<BytecodeRegisterOptimizer> {
        let memory = self.allocate(size_of::<BytecodeRegisterOptimizer>());
        let p = memory.cast::<BytecodeRegisterOptimizer>();
        p.construct(zone, register_allocator, fixed_registers_count, parameter_count, bytecode_writer);
        p
    }

    #[inline]
    pub unsafe fn make_register_info(
        &self,
        reg: bytecode_register::Register,
        equivalence_id: u32,
        materialized: bool,
        allocated: bool,
    ) -> Ptr<RegisterInfo> {
        let memory = self.allocate(size_of::<RegisterInfo>());
        let p = memory.cast::<RegisterInfo>();
        p.construct(reg, equivalence_id, materialized, allocated);
        p
    }

    #[inline]
    pub unsafe fn make_constant_array_slice(
        &self,
        zone: Ptr<Self>,
        start_index: usize,
        capacity: usize,
        operand_size: OperandSize,
    ) -> Ptr<ConstantArraySlice> {
        let memory = self.allocate(size_of::<ConstantArraySlice>());
        let p = memory.cast::<ConstantArraySlice>();
        p.construct(zone, start_index, capacity, operand_size);
        p
    }

    #[inline]
    pub unsafe fn make_builtin_continuation_deopt_frame(
        &self,
        builtin_id: Builtin,
        parameters: Vector<Ptr<ValueNode>>,
        context: Ptr<ValueNode>,
        maybe_js_target: OptionalJSFunctionRef,
        parent: Ptr<DeoptFrame>,
    ) -> Ptr<BuiltinContinuationDeoptFrame> {
        let memory = self.allocate(size_of::<BuiltinContinuationDeoptFrame>());
        let p = memory.cast::<BuiltinContinuationDeoptFrame>();
        p.construct(builtin_id, parameters, context, maybe_js_target, parent);
        p
    }

    #[inline]
    pub unsafe fn make_construct_invoke_stub_deopt_frame(
        &self,
        unit: Ptr<MaglevCompilationUnit>,
        source_position: SourcePosition,
        receiver: Ptr<ValueNode>,
        context: Ptr<ValueNode>,
        parent: Ptr<DeoptFrame>,
    ) -> Ptr<ConstructInvokeStubDeoptFrame> {
        let memory = self.allocate(size_of::<ConstructInvokeStubDeoptFrame>());
        let p = memory.cast::<ConstructInvokeStubDeoptFrame>();
        p.construct(unit, source_position, receiver, context, parent);
        p
    }

    #[inline]
    pub unsafe fn make_graph_maglev_compilation_info(
        &self,
        info: Ptr<MaglevCompilationInfo>,
    ) -> Ptr<maglev_graph::Graph> {
        let memory = self.allocate(size_of::<maglev_graph::Graph>());
        let p = memory.cast::<maglev_graph::Graph>();
        p.construct(info);
        p
    }

    #[inline]
    pub unsafe fn make_inlined_arguments_deopt_frame(
        &self,
        unit: Ptr<MaglevCompilationUnit>,
        bytecode_position: BytecodeOffset,
        closure: Ptr<ValueNode>,
        arguments: Vector<Ptr<ValueNode>>,
        parent: Ptr<DeoptFrame>,
    ) -> Ptr<InlinedArgumentsDeoptFrame> {
        let memory = self.allocate(size_of::<InlinedArgumentsDeoptFrame>());
        let p = memory.cast::<InlinedArgumentsDeoptFrame>();
        p.construct(unit, bytecode_position, closure, arguments, parent);
        p
    }

    #[inline]
    pub unsafe fn make_interpreted_deopt_frame(
        &self,
        unit: Ptr<MaglevCompilationUnit>,
        frame_state: Ptr<CompactInterpreterFrameState>,
        closure: Ptr<ValueNode>,
        last_vo: Ptr<maglev_ir::VirtualObject>,
        bytecode_position: BytecodeOffset,
        source_position: SourcePosition,
        parent: Ptr<DeoptFrame>,
    ) -> Ptr<InterpretedDeoptFrame> {
        let memory = self.allocate(size_of::<InterpretedDeoptFrame>());
        let p = memory.cast::<InterpretedDeoptFrame>();
        p.construct(unit, frame_state, closure, last_vo, bytecode_position, source_position, parent);
        p
    }

    #[inline]
    pub unsafe fn make_loop_effects(&self, loop_header: i32, zone: Ptr<Self>) -> Ptr<LoopEffects> {
        let memory = self.allocate(size_of::<LoopEffects>());
        let p = memory.cast::<LoopEffects>();
        p.construct(loop_header, zone);
        p
    }

    #[inline]
    pub unsafe fn make_loop_merge_point_interpreter_frame_state(
        &self,
        info: Ptr<MaglevCompilationUnit>,
        merge_offset: i32,
        predecessor_count: i32,
        predecessors_so_far: i32,
        predecessors: Ptr<Ptr<maglev_basic_block::BasicBlock>>,
        liveness: Ptr<BytecodeLivenessState>,
    ) -> Ptr<LoopMergePointInterpreterFrameState> {
        let memory = self.allocate(size_of::<LoopMergePointInterpreterFrameState>());
        let p = memory.cast::<LoopMergePointInterpreterFrameState>();
        p.construct(info, merge_offset, predecessor_count, predecessors_so_far, predecessors, liveness);
        p
    }

    #[inline]
    pub unsafe fn make_with_args_maglev_caller_details(
        &self,
        args: Ptr<Vector<Ptr<ValueNode>>>,
        args_2: Ptr<Ptr<DeoptFrame>>,
        args_3: Ptr<unique_ptr<KnownNodeAspects, KnownNodeAspectsDeleter>>,
        args_4: Ptr<Ptr<LoopEffects>>,
        args_5: Ptr<ZoneUnorderedMapNodeValueNode>,
        args_6: Ptr<CatchBlockDetails>,
        args_7: Ptr<i32>,
        args_8: Ptr<i32>,
        args_9: Ptr<bool>,
        args_10: Ptr<bool>,
        args_11: Ptr<f32>,
        args_12: Ptr<Ptr<InliningTreeDebugInfo>>,
    ) -> Ptr<MaglevCallerDetails> {
        let memory = self.allocate(size_of::<MaglevCallerDetails>());
        let p = memory.cast::<MaglevCallerDetails>();
        p.m().arguments = *args;
        p.m().deopt_frame = *args_2;
        p.m().known_node_aspects = unique_ptr::new_move(args_3);
        p.m().loop_effects = *args_4;
        p.unobserved_context_slot_stores.construct_copy(args_5);
        p.m().catch_block = *args_6;
        p.m().loop_depth = *args_7;
        p.m().peeled_iteration_count = *args_8;
        p.m().is_eager_inline = *args_9;
        p.m().is_small_function = *args_10;
        p.m().call_frequency = *args_11;
        p.m().parent_inlining_tree_debug_info = *args_12;
        p
    }

    #[inline]
    pub unsafe fn make_maglev_compilation_unit_i32(
        &self,
        info: Ptr<MaglevCompilationInfo>,
        caller: Ptr<MaglevCompilationUnit>,
        register_count: i32,
        parameter_count: u16,
        max_arguments: u16,
    ) -> Ptr<MaglevCompilationUnit> {
        let memory = self.allocate(size_of::<MaglevCompilationUnit>());
        let p = memory.cast::<MaglevCompilationUnit>();
        p.construct_with_caller(info, caller, register_count, parameter_count, max_arguments);
        p
    }

    #[inline]
    pub unsafe fn make_maglev_compilation_unit_shared_function_info_ref(
        &self,
        info: Ptr<MaglevCompilationInfo>,
        caller: Ptr<MaglevCompilationUnit>,
        shared_function_info: SharedFunctionInfoRef,
        feedback_cell: FeedbackCellRef,
        context: Ptr<ValueNode>,
        function: Ptr<ValueNode>,
        bytecode: OptionalBytecodeArrayRef,
    ) -> Ptr<MaglevCompilationUnit> {
        let memory = self.allocate(size_of::<MaglevCompilationUnit>());
        let p = memory.cast::<MaglevCompilationUnit>();
        p.construct_with_caller_and_shared_function_info(
            info,
            caller,
            shared_function_info,
            feedback_cell,
            context,
            function,
            bytecode,
        );
        p
    }

    #[inline]
    pub unsafe fn make_maglev_compilation_unit_shared_function_info(
        &self,
        info: Ptr<MaglevCompilationInfo>,
        function: DirectHandle<JSFunction>,
        shared_function_info: Handle_2<SharedFunctionInfo>,
        bytecode: Handle_2<BytecodeArray>,
    ) -> Ptr<MaglevCompilationUnit> {
        let memory = self.allocate(size_of::<MaglevCompilationUnit>());
        let p = memory.cast::<MaglevCompilationUnit>();
        p.construct(info, function, shared_function_info, bytecode);
        p
    }

    #[inline]
    pub unsafe fn make_merge_point_interpreter_frame_state(
        &self,
        info: Ptr<MaglevCompilationUnit>,
        merge_offset: i32,
        predecessor_count: i32,
        predecessors_so_far: i32,
        predecessors: Ptr<Ptr<maglev_basic_block::BasicBlock>>,
        type_: BasicBlockType,
        liveness: Ptr<BytecodeLivenessState>,
        context_scope_info: ContextScopeInfo,
    ) -> Ptr<MergePointInterpreterFrameState> {
        let memory = self.allocate(size_of::<MergePointInterpreterFrameState>());
        let p = memory.cast::<MergePointInterpreterFrameState>();
        p.construct(
            info,
            merge_offset,
            predecessor_count,
            predecessors_so_far,
            predecessors,
            type_,
            liveness,
            context_scope_info,
        );
        p
    }

    #[inline]
    pub unsafe fn make_merge_point_register_state(&self) -> Ptr<MergePointRegisterState> {
        let memory = self.allocate(size_of::<MergePointRegisterState>());
        let p = memory.cast::<MergePointRegisterState>();
        p.construct();
        p
    }

    #[inline]
    pub unsafe fn make_regalloc_value_node_info(
        &self,
        zone: Ptr<Self>,
        input_count: i32,
        representation: MachineRepresentation,
    ) -> Ptr<RegallocValueNodeInfo> {
        let memory = self.allocate(size_of::<RegallocValueNodeInfo>());
        let p = memory.cast::<RegallocValueNodeInfo>();
        p.construct(zone, input_count, representation);
        p
    }

    #[inline]
    pub unsafe fn make_action_node(
        &self,
        action_type: ActionType,
        on_success: Ptr<regexp_nodes::Node>,
        flags: Flags<i32, i32, i32>,
        from: i32,
        to: i32,
        value: i32,
    ) -> Ptr<ActionNode> {
        let memory = self.allocate(size_of::<ActionNode>());
        let p = memory.cast::<ActionNode>();
        p.construct(action_type, on_success, flags, from, to, value);
        p
    }

    #[inline]
    pub unsafe fn make_alternative(&self, nodes: Ptr<ZoneList<Ptr<Tree>>>) -> Ptr<Alternative> {
        let memory = self.allocate(size_of::<Alternative>());
        let p = memory.cast::<Alternative>();
        p.construct(nodes);
        p
    }

    #[inline]
    pub unsafe fn make_boyer_moore_lookahead(
        &self,
        length: i32,
        compiler: Ptr<Compiler>,
        zone: Ptr<Self>,
    ) -> Ptr<BoyerMooreLookahead> {
        let memory = self.allocate(size_of::<BoyerMooreLookahead>());
        let p = memory.cast::<BoyerMooreLookahead>();
        p.construct(length, compiler, zone);
        p
    }

    #[inline]
    pub unsafe fn make_class_ranges(
        &self,
        zone: Ptr<Self>,
        ranges: Ptr<ZoneList<CharacterRange>>,
        class_ranges_flags: Flags<u32, u32, u32>,
    ) -> Ptr<ClassRanges> {
        let memory = self.allocate(size_of::<ClassRanges>());
        let p = memory.cast::<ClassRanges>();
        p.construct(zone, ranges, class_ranges_flags);
        p
    }

    #[inline]
    pub unsafe fn make_class_set_expression(
        &self,
        op: OperationType,
        is_negated: bool,
        may_contain_strings: bool,
        operands: Ptr<ZoneList<Ptr<Tree>>>,
    ) -> Ptr<ClassSetExpression> {
        let memory = self.allocate(size_of::<ClassSetExpression>());
        let p = memory.cast::<ClassSetExpression>();
        p.construct(op, is_negated, may_contain_strings, operands);
        p
    }

    #[inline]
    pub unsafe fn make_class_set_operand(
        &self,
        ranges: Ptr<ZoneList<CharacterRange>>,
        strings: Ptr<CharacterClassStrings>,
    ) -> Ptr<ClassSetOperand> {
        let memory = self.allocate(size_of::<ClassSetOperand>());
        let p = memory.cast::<ClassSetOperand>();
        p.construct(ranges, strings);
        p
    }

    #[inline]
    pub unsafe fn make_disjunction(&self, alternatives: Ptr<ZoneList<Ptr<Tree>>>) -> Ptr<Disjunction> {
        let memory = self.allocate(size_of::<Disjunction>());
        let p = memory.cast::<Disjunction>();
        p.construct(alternatives);
        p
    }

    #[inline]
    pub unsafe fn make_end_node(
        &self,
        action: EndNodeAction,
        flags: Flags<i32, i32, i32>,
        zone: Ptr<Self>,
    ) -> Ptr<EndNode> {
        let memory = self.allocate(size_of::<EndNode>());
        let p = memory.cast::<EndNode>();
        p.construct(action, flags, zone);
        p
    }

    #[inline]
    pub unsafe fn make_negative_lookaround_choice_node(
        &self,
        this_must_fail: GuardedAlternative,
        then_do_this: GuardedAlternative,
        flags: Flags<i32, i32, i32>,
        zone: Ptr<Self>,
    ) -> Ptr<NegativeLookaroundChoiceNode> {
        let memory = self.allocate(size_of::<NegativeLookaroundChoiceNode>());
        let p = memory.cast::<NegativeLookaroundChoiceNode>();
        p.construct(this_must_fail, then_do_this, flags, zone);
        p
    }

    #[inline]
    pub unsafe fn make_text_node(
        &self,
        that: Ptr<ClassRanges>,
        read_backward: bool,
        on_success: Ptr<regexp_nodes::Node>,
        flags: Flags<i32, i32, i32>,
    ) -> Ptr<TextNode> {
        let memory = self.allocate(size_of::<TextNode>());
        let p = memory.cast::<TextNode>();
        p.construct(that, read_backward, on_success, flags);
        p
    }

    #[inline]
    pub unsafe fn make_else_state(&self, zone: Ptr<Self>) -> Ptr<ElseState> {
        let memory = self.allocate(size_of::<ElseState>());
        let p = memory.cast::<ElseState>();
        p.construct(zone);
        p
    }

    #[inline]
    pub unsafe fn make_fast_path_end_state(&self, zone: Ptr<Self>) -> Ptr<FastPathEndState> {
        let memory = self.allocate(size_of::<FastPathEndState>());
        let p = memory.cast::<FastPathEndState>();
        p.construct(zone);
        p
    }

    #[inline]
    pub unsafe fn make_try_info(&self, zone: Ptr<Self>) -> Ptr<TryInfo> {
        let memory = self.allocate(size_of::<TryInfo>());
        let p = memory.cast::<TryInfo>();
        p.construct(zone);
        p
    }

    #[inline]
    pub unsafe fn make_canonical_sig(
        &self,
        return_count: usize,
        parameter_count: usize,
        reps: Ptr<CanonicalValueType>,
        index: CanonicalTypeIndex,
    ) -> Ptr<CanonicalSig> {
        let memory = self.allocate(size_of::<CanonicalSig>());
        let p = memory.cast::<CanonicalSig>();
        p.construct(return_count, parameter_count, reps, index);
        p
    }

    #[inline]
    pub unsafe fn make_inlining_tree(
        &self,
        shared: Ptr<InliningTreeData>,
        function_index: u32,
        relative_call_count: f64,
        wire_byte_size: i32,
        caller_index: u32,
        feedback_slot: i32,
        the_case: i32,
        depth: u32,
    ) -> Ptr<InliningTree> {
        let memory = self.allocate(size_of::<InliningTree>());
        let p = memory.cast::<InliningTree>();
        p.construct(
            shared,
            function_index,
            relative_call_count,
            wire_byte_size,
            caller_index,
            feedback_slot,
            the_case,
            depth,
        );
        p
    }

    #[inline]
    pub unsafe fn make_inlining_tree_data(
        &self,
        zone: Ptr<Self>,
        module: Ptr<WasmModule>,
        wire_bytes: Ptr<WireBytesStorage>,
        topmost_caller_index: u32,
    ) -> Ptr<InliningTreeData> {
        let memory = self.allocate(size_of::<InliningTreeData>());
        let p = memory.cast::<InliningTreeData>();
        p.construct(zone, module, wire_bytes, topmost_caller_index);
        p
    }

    #[inline]
    pub unsafe fn make_canonical_type_vector_segment(&self) -> Ptr<CanonicalTypeVectorSegment> {
        let memory = self.allocate(size_of::<CanonicalTypeVectorSegment>());
        let p = memory.cast::<CanonicalTypeVectorSegment>();
        p.construct();
        p
    }

    #[inline]
    pub unsafe fn make_wasm_function_builder(&self, builder: Ptr<WasmModuleBuilder>) -> Ptr<WasmFunctionBuilder> {
        let memory = self.allocate(size_of::<WasmFunctionBuilder>());
        let p = memory.cast::<WasmFunctionBuilder>();
        p.construct(builder);
        p
    }

    /// Allocates a Vector with 'length' elements and initializes them with
    /// 'value'.
    #[inline]
    pub unsafe fn new_vector_with_value(
        &self,
        length: usize,
        value: NodeRangesBlockState,
    ) -> Vector<NodeRangesBlockState> {
        let new_array = self.allocate_array::<NodeRangesBlockState>(length);
        uninitialized_fill_n(new_array, length, value.p());
        Vector::with_data(new_array, length)
    }

    /// Return array of 'length' elements back to Zone. These bytes can be reused
    /// for following allocations.
    ///
    /// When V8_ENABLE_PRECISE_ZONE_STATS is defined, the deallocated bytes are
    /// associated with the provided type_tag type.
    #[inline]
    pub unsafe fn delete_array(&self, pointer: Ptr<Ptr<Block>>, length: usize) {}

    #[inline]
    pub unsafe fn segment_bytes_allocated(&self) -> usize { self.segment_bytes_allocated.to_value() }

    #[inline]
    pub unsafe fn name(&self) -> Ptr<i8> { self.name }

    /// Returns precise value of used zone memory, allowed to be called only
    /// from thread owning the zone.
    #[inline]
    pub unsafe fn allocation_size(&self) -> usize {
        let extra: usize =
            if !self.segment_head.is_null() { self.position.wrapping_sub(self.segment_head.start()) } else { 0 };
        self.allocation_size.to_value().wrapping_add(extra)
    }

    /// When V8_ENABLE_PRECISE_ZONE_STATS is not defined, returns used zone memory
    /// not including the head segment.
    /// Can be called from threads not owning the zone.
    #[inline]
    pub unsafe fn allocation_size_for_tracing(&self) -> usize { self.allocation_size.to_value() }

    /// Returns number of bytes freed in this zone via Delete<T>()/DeleteArray<T>()
    /// calls. Returns non-zero values only when V8_ENABLE_PRECISE_ZONE_STATS is
    /// defined.
    #[inline]
    pub unsafe fn freed_size_for_tracing(&self) -> usize { 0 }

    #[inline]
    pub unsafe fn allocator(&self) -> Ptr<AccountingAllocator> { self.allocator }

    /// All pointers returned from New() are 8-byte aligned.
    /// ASan requires 8-byte alignment. MIPS also requires 8-byte alignment.
    pub const ALIGNMENT_IN_BYTES: usize = 8;

    /// Never allocate segments smaller than this size in bytes.
    pub const MINIMUM_SEGMENT_SIZE: usize = (8 * KB) as usize;

    /// Never ask for segments larger than this size in bytes.
    pub const MAXIMUM_SEGMENT_SIZE: usize = AccountingAllocator::MIN_MANAGED_SEGMENT_SIZE;

    #[inline(always)]
    pub unsafe fn allocate_unchecked(&self, size: usize) -> Ptr<rt::c_void> {
        rt::dcheck!(self.position <= self.limit);
        rt::dcheck!(size <= self.limit.wrapping_sub(self.position));
        rt::dcheck!(0 == self.position % Self::ALIGNMENT_IN_BYTES);
        let result = Ptr::new(self.position as *mut rt::c_void);
        self.m().position = self.position.wrapping_add(size);
        result
    }
}

impl rt::Destroy for Zone {
    #[inline(always)]
    unsafe fn destroy(this: *mut Zone) { Zone::destroy(&*this) }
}

pub trait Construct<IsolateT>: Sized {
    unsafe fn construct(
        &self,
        isolate: Ptr<IsolateT>,
        zone: Ptr<Zone>,
        ast_value_factory: Ptr<AstValueFactory>,
        scope_info: Handle_2<ScopeInfo>,
    );
}

pub trait ConstructWithOpcode<T>: Sized {
    unsafe fn construct(
        &self,
        opcode: u16,
        properties: Flags<OperatorProperty, u8>,
        mnemonic: Ptr<i8>,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: T,
    );
}

pub trait ConstructWithPreviousState: Sized {
    unsafe fn construct(
        &self,
        previous_state: Ptr<Self>,
        group_type: SubexpressionType,
        lookaround_type: LookaroundType,
        disjunction_capture_index: i32,
        capture_name: Ptr<ZoneVector<u16>>,
        flags: Flags<i32, i32, i32>,
        zone: Ptr<Zone>,
    );
}

/// A `ZoneSnapshot` stores the allocation state of a zone. The zone can later be
/// reset to that state, effectively deleting all memory which was allocated in
/// the zone after taking the snapshot.
/// See `ZoneScope` for an example usage of `ZoneSnapshot`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneSnapshot {
    pub allocation_size: usize,
    pub segment_bytes_allocated: usize,
    pub position: usize,
    pub limit: usize,
    pub segment_head: Ptr<Segment>,
}

/// Similar to the HandleScope, the ZoneScope defines a region of validity for
/// zone memory. All memory allocated in the given Zone during the scope's
/// lifetime is freed when the scope is destructed, i.e. the Zone is reset to
/// the state it was in when the scope was created.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneScope {
    pub zone: Ptr<Zone>,
    pub snapshot: ZoneSnapshot,
}

impl ZoneScope {
    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>) -> Self { Self { zone, snapshot: zone.snapshot() } }

    #[inline]
    pub unsafe fn destroy(&self) { self.snapshot.restore(self.zone); }
}

impl rt::Destroy for ZoneScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneScope) { ZoneScope::destroy(&*this) }
}

/// ZoneObject is an abstraction that helps define classes of objects
/// allocated in the Zone. Use it as a base class; see ast.h.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneObject {
    pub _empty: u8,
}

impl ZoneObject {
    // Ideally, the delete operator should be private instead of
    // public, but unfortunately the compiler sometimes synthesizes
    // (unused) destructors for classes derived from ZoneObject, which
    // require the operator to be visible. MSVC requires the delete
    // operator to be public.

    /// ZoneObjects should never be deleted individually; use
    /// Zone::delete_all() to delete all zone objects in one go.
    /// Note, that descructors will not be called.
    #[inline]
    pub unsafe fn operator_delete(p1: Ptr<rt::c_void>, p2: usize) { unreachable!() }
}

/// The ZoneAllocationPolicy is used to specialize generic data
/// structures to allocate themselves and their elements in the Zone.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocationPolicy {
    pub zone: Ptr<Zone>,
}

impl ZoneAllocationPolicy {
    /// Creates unusable allocation policy.
    #[inline]
    pub unsafe fn new() -> Self { Self { zone: Ptr::null() } }

    #[inline]
    pub unsafe fn with_zone(zone: Ptr<Zone>) -> Self { Self { zone } }

    #[inline(always)]
    pub unsafe fn allocate_array<T: Copy>(&self, length: usize) -> Ptr<T> { self.zone().allocate_array::<T>(length) }

    #[inline]
    pub unsafe fn zone(self) -> Ptr<Zone> { self.zone }
}

pub const A_SAN_REDZONE_BYTES: usize = 0;

impl Zone {
    pub unsafe fn construct(&self, allocator: Ptr<AccountingAllocator>, name: Ptr<i8>) {
        self.m().allocation_size = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().segment_bytes_allocated = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().position = 0;
        self.m().limit = 0;
        self.m().allocator = allocator;
        self.m().segment_head = Ptr::null();
        self.m().name = name;
        self.m().sealed = false;
        self.allocator.trace_zone_creation(self.p());
    }

    pub unsafe fn destroy(&self) {
        self.delete_all();
        // DCHECK_EQ(segment_bytes_allocated.load(), 0);
    }

    pub unsafe fn asan_new(&self, mut size: usize) -> Ptr<rt::c_void> {
        check!(!self.sealed, c"!sealed_");
        // Round up the requested size to fit the alignment.
        size = round_up_usize(size, Self::ALIGNMENT_IN_BYTES as isize);
        // Check if the requested size is available without expanding.
        let size_with_redzone = size + A_SAN_REDZONE_BYTES;
        rt::dcheck!(self.position <= self.limit);
        if size_with_redzone > self.limit.wrapping_sub(self.position) {
            self.expand(size_with_redzone);
        }
        rt::dcheck!(size_with_redzone <= self.limit.wrapping_sub(self.position));
        let result = self.position;
        self.m().position = self.position.wrapping_add(size_with_redzone);
        // DCHECK_EQ(redzone_position + A_SAN_REDZONE_BYTES, position);
        // Check that the result has the proper alignment and return it.
        rt::dcheck!(is_aligned(result, Self::ALIGNMENT_IN_BYTES));
        Ptr::new(result as *mut rt::c_void)
    }

    /// Allows the zone to be safely reused. Releases the memory except for the
    /// last page, and fires zone destruction and creation events for the
    /// accounting allocator.
    pub unsafe fn reset(&self) {
        if self.segment_head.is_null() {
            return;
        }
        let keep = self.segment_head;
        self.m().segment_head = self.segment_head.next();
        if !self.segment_head.is_null() {
            // Reset the position to the end of the new head, and uncommit its
            // allocation size (which will be re-committed in delete_all).
            self.m().position = self.segment_head.end();
            self.allocation_size.sub_assign(self.segment_head.end().wrapping_sub(self.segment_head.start()));
        }
        keep.set_next(Ptr::null());
        self.delete_all();
        self.allocator.trace_zone_creation(self.p());
        // Un-poison the kept segment content so we can zap and reuse it.
        keep.zap_contents();
        self.m().segment_head = keep;
        self.m().position = round_up_usize(keep.start(), Self::ALIGNMENT_IN_BYTES as isize);
        self.m().limit = keep.end();
        rt::dcheck!(self.allocation_size() < Self::ALIGNMENT_IN_BYTES);
        // DCHECK_EQ(segment_bytes_allocated, keep->total_size());
    }

    pub unsafe fn snapshot(&self) -> ZoneSnapshot {
        rt::local!(v = ZoneSnapshot::construct(self.p()));
        *v
    }

    /// Deletes all objects and free all memory allocated in the Zone.
    pub unsafe fn delete_all(&self) {
        let mut current = self.segment_head;
        if !current.is_null() {
            // Commit the allocation_size of segment_head and disconnect the segments
            // list from the zone in order to ensure that tracing accounting allocator
            // will observe value including memory from the head segment.
            self.allocation_size.assign(self.allocation_size());
            self.m().segment_head = Ptr::null();
        }
        self.allocator.trace_zone_destruction(self.p());
        // Traverse the chained list of segments and return them all to the allocator.
        while !current.is_null() {
            let next = current.next();
            self.segment_bytes_allocated.sub_assign(current.total_size());
            self.release_segment(current);
            current = next;
        }
        self.m().limit = 0;
        self.m().position = 0;
        self.allocation_size.assign(0);
    }

    /// Releases the current segment without performing any local bookkeeping
    /// (e.g. tracking allocated bytes, maintaining linked lists, etc).
    pub unsafe fn release_segment(&self, segment: Ptr<Segment>) {
        // Un-poison the segment content so we can reuse or zap it later.
        self.allocator.return_segment(segment);
    }

    /// Expand the Zone to hold at least 'size' more bytes.
    /// Should only be called if there is not enough room in the Zone already.
    #[inline(never)]
    pub unsafe fn expand(&self, size: usize) {
        // Make sure the requested size is already properly aligned and that
        // there isn't enough room in the Zone to satisfy the request.
        rt::dcheck!(size == round_down_usize(size, Self::ALIGNMENT_IN_BYTES as isize));
        rt::dcheck!(self.limit.wrapping_sub(self.position) < size);
        // Compute the new segment size. We use a 'high water mark'
        // strategy, where we increase the segment size every time we expand
        // except that we employ a maximum segment size when we delete. This
        // is to avoid excessive malloc() and free() overhead.
        //
        // TODO(409953791): This can be simplified when using the page pool for
        // managing zone memory as it works with equal-sized segments.
        let head = self.segment_head;
        let old_size: usize = if !head.is_null() { head.total_size() } else { 0 };
        let new_size_no_overhead = size.wrapping_add(old_size << 1);
        let mut new_size = SEGMENT_OVERHEAD.wrapping_add(new_size_no_overhead);
        let min_new_size = SEGMENT_OVERHEAD.wrapping_add(size);
        // Guard against integer overflow.
        if new_size_no_overhead < size || new_size < SEGMENT_OVERHEAD {
            V8::fatal_process_out_of_memory(Ptr::null(), c"Zone".p(), NO_OOM_DETAILS.p());
        }
        if new_size < Self::MINIMUM_SEGMENT_SIZE {
            new_size = Self::MINIMUM_SEGMENT_SIZE;
        } else if new_size >= Self::MAXIMUM_SEGMENT_SIZE {
            // Limit the size of new segments to avoid growing the segment size
            // exponentially, thus putting pressure on contiguous virtual address space.
            // All the while making sure to allocate a segment large enough to hold the
            // requested size.
            new_size = min_new_size.max(Self::MAXIMUM_SEGMENT_SIZE);
        }
        if new_size > 2147483647 {
            V8::fatal_process_out_of_memory(Ptr::null(), c"Zone".p(), NO_OOM_DETAILS.p());
        }
        let segment = self.allocator.allocate_segment(new_size);
        if segment.is_null() {
            V8::fatal_process_out_of_memory(Ptr::null(), c"Zone".p(), NO_OOM_DETAILS.p());
        }
        rt::dcheck!(segment.total_size() >= new_size);
        self.segment_bytes_allocated.add_assign(segment.total_size());
        segment.set_zone(self.p());
        segment.set_next(self.segment_head);
        // Commit the allocation_size of segment_head if any, in order to ensure
        // that tracing accounting allocator will observe value including memory
        // from the previous head segment.
        self.allocation_size.assign(self.allocation_size());
        self.m().segment_head = segment;
        self.allocator.trace_allocate_segment(segment);
        // Recompute 'top' and 'limit' based on the new segment.
        self.m().position = round_up_usize(segment.start(), Self::ALIGNMENT_IN_BYTES as isize);
        self.m().limit = segment.end();
        rt::dcheck!(self.position <= self.limit);
        rt::dcheck!(size <= self.limit.wrapping_sub(self.position));
    }
}

pub const SEGMENT_OVERHEAD: usize = size_of::<Segment>() + Zone::ALIGNMENT_IN_BYTES;

impl Zone {
    #[inline(never)]
    pub unsafe fn expand_and_allocate(&self, size: usize) -> Ptr<rt::c_void> {
        self.expand(size);
        self.allocate_unchecked(size)
    }
}

impl ZoneSnapshot {
    pub unsafe fn construct(&self, zone: Ptr<Zone>) {
        self.m().allocation_size = zone.allocation_size.to_value();
        self.m().segment_bytes_allocated = zone.segment_bytes_allocated.to_value();
        self.m().position = zone.position;
        self.m().limit = zone.limit;
        self.m().segment_head = zone.segment_head;
    }

    /// Reset the `Zone` from which this snapshot was taken to the state stored in
    /// this snapshot.
    pub unsafe fn restore(&self, zone: Ptr<Zone>) {
        // Release segments up to the stored segment_head.
        let mut current = zone.segment_head;
        while current != self.segment_head {
            // If this check failed, then either you passed a wrong zone, or the zone
            // was reset to an earlier snapshot already. We cannot move forward again.
            check_not_null!(current, c"(current) != nullptr");
            let next = current.next();
            zone.release_segment(current);
            current = next;
        }
        // Un-poison the trailing segment content so we can reuse or zap it later.
        if !self.segment_head.is_null() {
            let start = Ptr::new(self.position as *mut rt::c_void);
            rt::dcheck!(start >= Ptr::new(current.start() as *mut rt::c_void));
            rt::dcheck!(start <= Ptr::new(current.end() as *mut rt::c_void));
            current.end().wrapping_sub(start.raw() as usize);
        }
        // Reset the Zone to the stored state.
        zone.allocation_size.assign(self.allocation_size);
        zone.segment_bytes_allocated.assign(self.segment_bytes_allocated);
        zone.m().position = self.position;
        zone.m().limit = self.limit;
        zone.m().segment_head = self.segment_head;
    }
}
