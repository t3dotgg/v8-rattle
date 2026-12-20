// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/zone.cc, src/zone/zone.h

use crate::include::v8_internal::{CppHeapPointerTagRange, KB};
use crate::include::v8_maybe::Destroy;
use crate::lib::atomic::{AtomicBaseTrue, __atomic_base, __cxx_atomic_base_impl, atomic};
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
use crate::src::ast::ast_value_factory::{AstConsString, AstRawString, AstValueFactory};
use crate::src::ast::scopes::{ClassScope, DeclarationScope, ModuleScope, Scope};
use crate::src::ast::variables::Variable;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::flags::{BytecodeGraphBuilderFlags, Flags};
use crate::src::base::hashing::hash;
use crate::src::base::hashmap::AllocateArray;
use crate::src::base::logging::{check, check_lt_3, check_not_null, unreachable};
use crate::src::base::macros::round_up_usize;
use crate::src::base::threaded_list::{ThreadedListBase, ThreadedListTraits};
use crate::src::base::vector::{ConstVector, Vector};
use crate::src::builtins::builtins::Builtin;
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
    BlockAssessments, PendingAssessment, RegisterAllocatorVerifier,
};
use crate::src::compiler::backend::x64::code_generator_x64::{
    OutOfLineRecordWrite, OutOfLineTruncateDoubleToI, OutOfLineVerifySkippedTrustedWriteBarrier,
    OutOfLineVerifySkippedWriteBarrier, WasmOutOfLineTrap,
};
use crate::src::compiler::backend::x64::unwinding_info_writer_x64::UnwindingInfoWriter;
use crate::src::compiler::bytecode_analysis::LoopInfo;
use crate::src::compiler::bytecode_liveness_map::BytecodeLivenessState;
use crate::src::compiler::common_operator::{CommonOperatorBuilder, LoadTrustedPointerOperator, TrapId};
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::escape_analysis::{EffectGraphReducer, EscapeAnalysisTracker, VariableTracker, VirtualObject};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::frame::Frame;
use crate::src::compiler::frame_states::{FrameStateType, OutputFrameStateCombine};
use crate::src::compiler::heap_refs::{
    ContextRef, FeedbackCellRef, FunctionTemplateInfoRef, HeapObjectRef, MapRef, NameRef, ObjectData, ObjectDataKind,
    ObjectRef, OptionalBytecodeArrayRef, OptionalHeapObjectRef, OptionalJSFunctionRef, OptionalObjectRef,
    PropertyCellRef, SharedFunctionInfoRef, WeakHomomorphicFixedArrayRef,
};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::js_operator::{JSOperatorBuilder, JSWasmCallParameters};
use crate::src::compiler::linkage::{CallDescriptor, CallDescriptorFlag, CallDescriptorKind};
use crate::src::compiler::load_elimination::{AbstractElements, AbstractField, AbstractMaps, LoadEliminationFieldInfo};
use crate::src::compiler::loop_analysis::LoopTree;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::machine_operator::{
    AlignmentRequirements, CommentOperator, MachineOperatorBuilder, MachineOperatorBuilderFlag, StackSlotOperator,
};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::{NodeObservation, NodeObserver};
use crate::src::compiler::operator::{Operator, Operator1, OperatorProperty};
use crate::src::compiler::processed_feedback::{
    CallFeedback, ElementAccessFeedback, GlobalAccessFeedback, HomomorphicPropertyAccessFeedback, KeyedAccessMode,
    MegaDOMPropertyAccessFeedback, NamedAccessFeedback, ProxyFeedback,
};
use crate::src::compiler::refs_map::{AddressMatcher, RefsMap};
use crate::src::compiler::schedule::{BasicBlock, BasicBlockId, Schedule};
use crate::src::compiler::scheduler::{CFGBuilder, Scheduler, SpecialRPONumberer};
use crate::src::compiler::simplified_lowering_verifier::SimplifiedLoweringVerifier;
use crate::src::compiler::simplified_operator::{AssertNotNullOperator, SimplifiedOperatorBuilder};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::HeapConstantType;
use crate::src::compiler::turboshaft::deopt_data::FrameStateDataInstr;
use crate::src::compiler::turboshaft::graph::{Block, Graph, GraphOrigin};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::{
    ElidedStringPart, StringEscapeAnalysisReducerDeduplicator,
};
use crate::src::compiler::turboshaft::use_map::Simd128UseMap;
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::WasmShuffleAnalyzer;
use crate::src::copies::lib::memory;
use crate::src::copies::lib::tuple::TupleValueNode;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::init::v8::{NO_OOM_DETAILS, V8};
use crate::src::interpreter::bytecode_register;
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
    MergePointInterpreterFrameState,
};
use crate::src::maglev::maglev_ir::{
    BuiltinContinuationDeoptFrame, CallKnownJSFunction, ConstructInvokeStubDeoptFrame, DeoptFrame,
    InlinedArgumentsDeoptFrame, InterpretedDeoptFrame, ValueNode,
};
use crate::src::maglev::maglev_known_node_aspects::{KnownNodeAspects, KnownNodeAspectsDeleter};
use crate::src::maglev::maglev_range_analysis::{LessEqualConstraint, NodeRangesBlockState};
use crate::src::maglev::maglev_regalloc_node_info::RegallocValueNodeInfo;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::feedback_vector::FeedbackSlotKind;
use crate::src::objects::function_kind::FunctionKind;
use crate::src::objects::function_syntax_kind::FunctionSyntaxKind;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::objects::Object;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::TaggedSmi;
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
use crate::src::wasm::inlining_tree::{InliningTree, InliningTreeData};
use crate::src::wasm::value_type::{CanonicalSig, CanonicalTypeIndex, CanonicalValueType, ValueType};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_module_builder::{WasmFunctionBuilder, WasmModuleBuilder};
use crate::src::wasm::wasm_objects::WasmInternalFunction;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::src::zone::zone_containers::{
    CharacterClassStrings, InstructionBlocks, ZoneUnorderedMap, ZoneUnorderedSet, ZoneVector,
};
use crate::src::zone::zone_list::ZoneList;
use crate::src::zone::zone_segment::Segment;
#[cfg(feature = "tests")]
use crate::test_::common::node_observer_tester::CreationObserver;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional::{ConstructGenJitOptimizeClosure, __policy_func, __policy_storage};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Zone {
    /// The number of bytes allocated in this zone so far.
    pub allocation_size: atomic<usize, AtomicBaseTrue<usize>>,
    /// The number of bytes allocated in segments.  Note that this number
    /// includes memory allocated from the OS but not yet allocated from
    /// the zone.
    pub segment_bytes_allocated: atomic<usize, AtomicBaseTrue<usize>>,
    /// The free region in the current (front) segment is represented as
    /// the half-open interval [position, limit). The 'position' variable
    /// is guaranteed to be aligned as dictated by kAlignment.
    pub position: usize,
    pub limit: usize,
    pub allocator: *mut AccountingAllocator,
    pub segment_head: *mut Segment,
    pub name: *const i8,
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
    pub unsafe fn allocate(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        size = round_up_usize(size, Self::ALIGNMENT_IN_BYTES as isize);
        if size > (*this).limit.wrapping_sub((*this).position) {
            return Self::expand_and_allocate(this, size);
        }
        Self::allocate_unchecked(this, size)
    }

    /// Allocates memory for T instance and constructs object by calling respective
    /// Args... constructor.
    ///
    /// When V8_ENABLE_PRECISE_ZONE_STATS is defined, the allocated bytes are
    /// associated with the T type.
    #[inline]
    pub unsafe fn make_call_descriptor<T: Copy>(this: *mut Self, call_descriptor: *const CallDescriptor) -> *mut T
    where
        T: ConstructWithCallDescriptor,
    {
        let memory = Self::allocate(this, size_of::<T>());
        let p = memory as *mut T;
        <T as ConstructWithCallDescriptor>::construct(p, call_descriptor);
        p
    }

    #[inline]
    pub unsafe fn make_2<T: Copy>(this: *mut Self) -> *mut T
    where
        T: Construct,
    {
        let memory = Self::allocate(this, size_of::<T>());
        let p = memory as *mut T;
        <T as Construct>::construct(p);
        p
    }

    #[inline]
    pub unsafe fn make<T: Copy>(this: *mut Self, value: T) -> *mut T {
        let memory = Self::allocate(this, size_of::<T>());
        rt::new_at(memory as *mut T, value)
    }

    #[inline]
    pub unsafe fn make_class_scope_ptr<T: Copy>(
        this: *mut Self,
        isolate: *mut T,
        zone: *mut Self,
        ast_value_factory: *mut AstValueFactory,
        scope_info: Handle<ScopeInfo>,
    ) -> *mut ClassScope
    where
        ClassScope: ConstructWithIsolate<T>,
    {
        let memory = Self::allocate(this, size_of::<ClassScope>());
        let p = memory as *mut ClassScope;
        <ClassScope as ConstructWithIsolate<T>>::construct(p, isolate, zone, ast_value_factory, scope_info);
        p
    }

    #[inline]
    pub unsafe fn make_zone<T: Copy>(this: *mut Self, zone: *mut Self) -> *mut T
    where
        T: ConstructWithZone,
    {
        let memory = Self::allocate(this, size_of::<T>());
        let p = memory as *mut T;
        <T as ConstructWithZone>::construct(p, zone);
        p
    }

    #[inline]
    pub unsafe fn make_zone_scope_type<T: Copy>(
        this: *mut Self,
        zone: *mut Self,
        scope_type: ScopeType,
        ast_value_factory: *mut AstValueFactory,
        scope_info: Handle<ScopeInfo>,
    ) -> *mut T
    where
        T: ConstructWithZoneAndScopeType,
    {
        let memory = Self::allocate(this, size_of::<T>());
        let p = memory as *mut T;
        <T as ConstructWithZoneAndScopeType>::construct(p, zone, scope_type, ast_value_factory, scope_info);
        p
    }

    #[inline]
    pub unsafe fn make_ptr<T: Copy, T_2: Copy>(this: *mut Self, other: T) -> *mut T_2
    where
        T_2: ConstructWithOther<T>,
    {
        let memory = Self::allocate(this, size_of::<T_2>());
        let p = memory as *mut T_2;
        <T_2 as ConstructWithOther<T>>::construct(p, other);
        p
    }

    #[inline]
    pub unsafe fn make_ptr_2<T: Copy>(
        this: *mut Self,
        zone: *mut Self,
        bucket_count: usize,
    ) -> *mut ZoneUnorderedSet<*mut T, hash<*mut T>, equal_to<*mut T>> {
        let memory = Self::allocate(this, size_of::<ZoneUnorderedSet<*mut T, hash<*mut T>, equal_to<*mut T>>>());
        let p = memory as *mut ZoneUnorderedSet<*mut T, hash<*mut T>, equal_to<*mut T>>;
        ZoneUnorderedSet::<*mut T, hash<*mut T>, equal_to<*mut T>>::construct(p, zone, bucket_count);
        p
    }

    #[inline]
    pub unsafe fn make_code_generator<T: Copy>(this: *mut Self, gen_: *mut CodeGenerator, result: XMMRegister) -> *mut T
    where
        T: ConstructWithGen,
    {
        let memory = Self::allocate(this, size_of::<T>());
        let p = memory as *mut T;
        <T as ConstructWithGen>::construct(p, gen_, result);
        p
    }

    #[inline]
    pub unsafe fn make_js_heap_broker<T: Copy, T_2: Copy>(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<T>,
        kind: ObjectDataKind,
    ) -> *mut T_2
    where
        T_2: ConstructWithBroker<T>,
    {
        let memory = Self::allocate(this, size_of::<T_2>());
        let p = memory as *mut T_2;
        <T_2 as ConstructWithBroker<T>>::construct(p, broker, storage, instance_type, object, kind);
        p
    }

    #[inline]
    pub unsafe fn make_feedback_slot_kind_2<T: Copy, T_2: Copy>(
        this: *mut Self,
        p1: T,
        p2: FeedbackSlotKind,
    ) -> *mut T_2
    where
        T_2: ConstructWithOptionalJsObjectRef<T>,
    {
        let memory = Self::allocate(this, size_of::<T_2>());
        let p = memory as *mut T_2;
        <T_2 as ConstructWithOptionalJsObjectRef<T>>::construct(p, p1, p2);
        p
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn make_with_args_creation_observer<Args0: Copy>(
        this: *mut Self,
        args: *mut Args0,
    ) -> *mut CreationObserver
    where
        __policy_func<unsafe fn(*const __policy_storage, *const Node)>: ConstructGenJitOptimizeClosure<Args0>,
    {
        let memory = Self::allocate(this, size_of::<CreationObserver>());
        {
            rt::temp!(t, function<*const __policy_storage, *const Node>);
            function::<*const __policy_storage, *const Node>::construct::<Args0>(t.p(), *args);
            rt::new_at(memory as *mut CreationObserver, CreationObserver::new(t.live()))
        }
    }

    #[inline]
    pub unsafe fn make_abstract_state<T: Copy, T_2: Copy>(
        this: *mut Self,
        mutable_state: T,
        immutable_state: T,
    ) -> *mut T_2
    where
        T_2: ConstructWithMutableState<T>,
    {
        let memory = Self::allocate(this, size_of::<T_2>());
        let p = memory as *mut T_2;
        <T_2 as ConstructWithMutableState<T>>::construct(p, mutable_state, immutable_state);
        p
    }

    #[inline]
    pub unsafe fn make_with_args<T: Copy>(this: *mut Self, args: *const T) -> *mut T {
        let memory = Self::allocate(this, size_of::<T>());
        rt::new_at(memory as *mut T, *args)
    }

    #[inline]
    pub unsafe fn make_feedback_slot_kind<T: Copy>(this: *mut Self, slot_kind: FeedbackSlotKind) -> *mut T
    where
        T: ConstructWithSlotKind,
    {
        let memory = Self::allocate(this, size_of::<T>());
        let p = memory as *mut T;
        <T as ConstructWithSlotKind>::construct(p, slot_kind);
        p
    }

    #[inline]
    pub unsafe fn make_value_type<T: Copy>(this: *mut Self, type_: ValueType) -> *mut T
    where
        T: ConstructWithType,
    {
        let memory = Self::allocate(this, size_of::<T>());
        let p = memory as *mut T;
        <T as ConstructWithType>::construct(p, type_);
        p
    }

    #[inline]
    pub unsafe fn make_3<T: Copy>(this: *mut Self, p1: *const T) -> *mut T
    where
        T: ConstructCopy,
    {
        let memory = Self::allocate(this, size_of::<T>());
        let p = memory as *mut T;
        <T as ConstructCopy>::construct_copy(p, p1);
        p
    }

    #[inline]
    pub unsafe fn make_tf_graph<T: Copy>(this: *mut Self, graph: *mut TFGraph) -> *mut T
    where
        T: ConstructWithGraph,
    {
        let memory = Self::allocate(this, size_of::<T>());
        let p = memory as *mut T;
        <T as ConstructWithGraph>::construct(p, graph);
        p
    }

    #[inline]
    pub unsafe fn make_operator1<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        opcode: u16,
        properties: Flags<OperatorProperty, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: T,
    ) -> *mut Operator1<T, U, V>
    where
        Operator1<T, U, V>: ConstructWithOpcode<T>,
    {
        let memory = Self::allocate(this, size_of::<Operator1<T, U, V>>());
        let p = memory as *mut Operator1<T, U, V>;
        <Operator1<T, U, V> as ConstructWithOpcode<T>>::construct(
            p,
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
    pub unsafe fn make_feedback_source<T: Copy>(
        this: *mut Self,
        feedback: FeedbackSource,
        flags: BytecodeGraphBuilderFlags,
    ) -> *mut T
    where
        T: ConstructWithFeedback,
    {
        let memory = Self::allocate(this, size_of::<T>());
        let p = memory as *mut T;
        <T as ConstructWithFeedback>::construct(p, feedback, flags);
        p
    }

    #[inline]
    pub unsafe fn make_with_args_maglev_call_site_info(
        this: *mut Self,
        args: *mut MaglevCallerDetails,
        args_2: *mut *mut CallKnownJSFunction,
        args_3: *mut FeedbackCellRef,
        args_4: *mut f32,
        args_5: *mut i32,
    ) -> *mut MaglevCallSiteInfo {
        let memory = Self::allocate(this, size_of::<MaglevCallSiteInfo>());
        let p = memory as *mut MaglevCallSiteInfo;
        MaglevCallerDetails::construct_move(&raw mut (*p).caller_details, args);
        (*p).generic_call_node = *args_2;
        (*p).feedback_cell = *args_3;
        (*p).score = *args_4;
        (*p).bytecode_length = *args_5;
        p
    }

    #[inline]
    pub unsafe fn make_parser_state<const N: i32, T: Copy>(
        this: *mut Self,
        previous_state: *mut ParserState<N, T>,
        group_type: SubexpressionType,
        lookaround_type: LookaroundType,
        disjunction_capture_index: i32,
        capture_name: *const ZoneVector<u16>,
        flags: Flags<i32, i32, i32>,
        zone: *mut Self,
    ) -> *mut ParserState<N, T>
    where
        ParserState<N, T>: ConstructWithPreviousState,
    {
        let memory = Self::allocate(this, size_of::<ParserState<N, T>>());
        let p = memory as *mut ParserState<N, T>;
        <ParserState<N, T> as ConstructWithPreviousState>::construct(
            p,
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
    pub unsafe fn allocate_array<T: Copy>(this: *mut Self, length: usize) -> *mut T {
        // Defense-in-depth: ensure that the multiplication does not overflow as
        // that would result in a too-small allocation and (likely) memory
        // corruption afterwards.
        check_lt_3!(length, usize::MAX / size_of::<T>(), c"length < std::numeric_limits<size_t>::max() / sizeof(T)");
        Self::allocate(this, length.wrapping_mul(size_of::<T>())) as *mut T
    }

    #[inline]
    pub unsafe fn allocate_array_2<T: Copy>(this: *mut Self, length: usize) -> *mut T {
        // Defense-in-depth: ensure that the multiplication does not overflow as
        // that would result in a too-small allocation and (likely) memory
        // corruption afterwards.
        check_lt_3!(length, usize::MAX / size_of::<T>(), c"length < std::numeric_limits<size_t>::max() / sizeof(T)");
        Self::allocate(this, length * size_of::<T>()) as *mut T
    }

    /// Allocates a Vector with 'length' uninitialized entries.
    #[inline]
    pub unsafe fn allocate_vector_2<T: Copy>(this: *mut Self, length: usize) -> Vector<T> {
        let new_array = Self::allocate_array_2::<T>(this, length);
        Vector::with_data(new_array, length)
    }

    #[inline]
    pub unsafe fn allocate_vector<T: Copy>(this: *mut Self, length: usize) -> Vector<T> {
        let new_array = Self::allocate_array::<T>(this, length);
        Vector::with_data(new_array, length)
    }

    /// Allocates a Vector with 'length' elements and value-constructs them.
    #[inline]
    pub unsafe fn new_vector<T: Copy>(this: *mut Self, length: usize) -> Vector<T>
    where
        T: New,
    {
        let new_array = Self::allocate_array::<T>(this, length);
        uninitialized_value_construct_n::<T>(new_array, length);
        Vector::with_data(new_array, length)
    }

    #[inline]
    pub unsafe fn clone_vector_const<T: Copy>(this: *mut Self, v: ConstVector<T>) -> Vector<T> {
        let new_array = Self::allocate_array::<T>(this, v.size());
        uninitialized_copy::<*const T, T>(v.begin(), v.end(), new_array);
        Vector::with_data(new_array, v.size())
    }

    #[inline]
    pub unsafe fn clone_vector<T: Copy>(this: *mut Self, v: Vector<T>) -> Vector<T> {
        let new_array = Self::allocate_array::<T>(this, v.size());
        uninitialized_copy::<*mut T, T>(v.begin(), v.end(), new_array);
        Vector::with_data(new_array, v.size())
    }

    #[inline]
    pub unsafe fn make_array_literal(
        this: *mut Self,
        zone: *mut Self,
        values: *const ScopedList<*mut Expression>,
        first_spread_index: i32,
        pos: i32,
    ) -> *mut ArrayLiteral {
        let memory = Self::allocate(this, size_of::<ArrayLiteral>());
        let p = memory as *mut ArrayLiteral;
        ArrayLiteral::construct(p, zone, values, first_spread_index, pos);
        p
    }

    #[inline]
    pub unsafe fn make_assignment(
        this: *mut Self,
        type_: AstNodeNodeType,
        op: TokenValue,
        target: *mut Expression,
        value: *mut Expression,
        pos: i32,
    ) -> *mut Assignment {
        let memory = Self::allocate(this, size_of::<Assignment>());
        let p = memory as *mut Assignment;
        Assignment::construct(p, type_, op, target, value, pos);
        p
    }

    #[inline]
    pub unsafe fn make_bit_vector(this: *mut Self, length: i32, zone: *mut Self) -> *mut BitVector {
        let memory = Self::allocate(this, size_of::<BitVector>());
        let p = memory as *mut BitVector;
        BitVector::construct_with_length(p, length, zone);
        p
    }

    #[inline]
    pub unsafe fn make_call_bool(
        this: *mut Self,
        zone: *mut Self,
        expression: *mut Expression,
        arguments: *const ScopedList<*mut Expression>,
        pos: i32,
        has_spread: bool,
        eval_scope_info_index: i32,
        optional_chain: bool,
    ) -> *mut Call {
        let memory = Self::allocate(this, size_of::<Call>());
        let p = memory as *mut Call;
        Call::construct_with_has_spread(
            p,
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
        this: *mut Self,
        zone: *mut Self,
        expression: *mut Expression,
        arguments: *const ScopedList<*mut Expression>,
        pos: i32,
        tag: TaggedTemplateTag,
    ) -> *mut Call {
        let memory = Self::allocate(this, size_of::<Call>());
        let p = memory as *mut Call;
        Call::construct(p, zone, expression, arguments, pos, tag);
        p
    }

    #[inline]
    pub unsafe fn make_call_new(
        this: *mut Self,
        zone: *mut Self,
        expression: *mut Expression,
        arguments: *const ScopedList<*mut Expression>,
        pos: i32,
        has_spread: bool,
    ) -> *mut CallNew {
        let memory = Self::allocate(this, size_of::<CallNew>());
        let p = memory as *mut CallNew;
        CallNew::construct(p, zone, expression, arguments, pos, has_spread);
        p
    }

    #[inline]
    pub unsafe fn make_case_clause(
        this: *mut Self,
        zone: *mut Self,
        label: *mut Expression,
        statements: *const ScopedList<*mut Statement>,
    ) -> *mut CaseClause {
        let memory = Self::allocate(this, size_of::<CaseClause>());
        let p = memory as *mut CaseClause;
        CaseClause::construct(p, zone, label, statements);
        p
    }

    #[inline]
    pub unsafe fn make_class_literal(
        this: *mut Self,
        scope: *mut ClassScope,
        extends: *mut Expression,
        constructor: *mut FunctionLiteral,
        public_members: *mut ZoneList<*mut ClassLiteralProperty>,
        private_members: *mut ZoneList<*mut ClassLiteralProperty>,
        static_initializer: *mut FunctionLiteral,
        instance_members_initializer_function: *mut FunctionLiteral,
        start_position: i32,
        end_position: i32,
        has_static_computed_names: bool,
        is_anonymous: bool,
        home_object: *mut Variable,
        static_home_object: *mut Variable,
    ) -> *mut ClassLiteral {
        let memory = Self::allocate(this, size_of::<ClassLiteral>());
        let p = memory as *mut ClassLiteral;
        ClassLiteral::construct(
            p,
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
        this: *mut Self,
        key: *mut Expression,
        value: *mut Expression,
        auto_accessor_info: *mut AutoAccessorInfo,
        is_static: bool,
        is_computed_name: bool,
        is_private: bool,
    ) -> *mut ClassLiteralProperty {
        let memory = Self::allocate(this, size_of::<ClassLiteralProperty>());
        let p = memory as *mut ClassLiteralProperty;
        ClassLiteralProperty::construct_with_info(
            p,
            key,
            value,
            auto_accessor_info,
            is_static,
            is_computed_name,
            is_private,
        );
        p
    }

    #[inline]
    pub unsafe fn make_class_literal_property_class_literal_property_kind(
        this: *mut Self,
        key: *mut Expression,
        value: *mut Expression,
        kind: ClassLiteralPropertyKind,
        is_static: bool,
        is_computed_name: bool,
        is_private: bool,
    ) -> *mut ClassLiteralProperty {
        let memory = Self::allocate(this, size_of::<ClassLiteralProperty>());
        let p = memory as *mut ClassLiteralProperty;
        ClassLiteralProperty::construct(p, key, value, kind, is_static, is_computed_name, is_private);
        p
    }

    #[inline]
    pub unsafe fn make_class_scope_zone(
        this: *mut Self,
        zone: *mut Self,
        outer_scope: *mut Scope,
        is_anonymous: bool,
    ) -> *mut ClassScope {
        let memory = Self::allocate(this, size_of::<ClassScope>());
        let p = memory as *mut ClassScope;
        ClassScope::construct(p, zone, outer_scope, is_anonymous);
        p
    }

    #[inline]
    pub unsafe fn make_compound_assignment(
        this: *mut Self,
        op: TokenValue,
        target: *mut Expression,
        value: *mut Expression,
        pos: i32,
        binary_operation: *mut BinaryOperation,
    ) -> *mut CompoundAssignment {
        let memory = Self::allocate(this, size_of::<CompoundAssignment>());
        let p = memory as *mut CompoundAssignment;
        CompoundAssignment::construct(p, op, target, value, pos, binary_operation);
        p
    }

    #[inline]
    pub unsafe fn make_declaration_scope_ast_value_factory(
        this: *mut Self,
        zone: *mut Self,
        ast_value_factory: *mut AstValueFactory,
        repl_mode: REPLMode,
    ) -> *mut DeclarationScope {
        let memory = Self::allocate(this, size_of::<DeclarationScope>());
        let p = memory as *mut DeclarationScope;
        DeclarationScope::construct(p, zone, ast_value_factory, repl_mode);
        p
    }

    #[inline]
    pub unsafe fn make_declaration_scope_scope(
        this: *mut Self,
        zone: *mut Self,
        outer_scope: *mut Scope,
        scope_type: ScopeType,
        function_kind: FunctionKind,
    ) -> *mut DeclarationScope {
        let memory = Self::allocate(this, size_of::<DeclarationScope>());
        let p = memory as *mut DeclarationScope;
        DeclarationScope::construct_with_outer_scope(p, zone, outer_scope, scope_type, function_kind);
        p
    }

    #[inline]
    pub unsafe fn make_function_literal(
        this: *mut Self,
        zone: *mut Self,
        name: *const AstConsString,
        ast_value_factory: *mut AstValueFactory,
        scope: *mut DeclarationScope,
        body: *const ScopedList<*mut Statement>,
        expected_property_count: i32,
        parameter_count: i32,
        function_length: i32,
        function_syntax_kind: FunctionSyntaxKind,
        has_duplicate_parameters: ParameterFlag,
        eager_compile_hint: EagerCompileHint,
        position: i32,
        has_braces: bool,
        function_literal_id: i32,
        produced_preparse_data: *mut ProducedPreparseData,
    ) -> *mut FunctionLiteral {
        let memory = Self::allocate(this, size_of::<FunctionLiteral>());
        let p = memory as *mut FunctionLiteral;
        FunctionLiteral::construct(
            p,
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
    pub unsafe fn make_module_scope_scope_info(
        this: *mut Self,
        scope_info: Handle<ScopeInfo>,
        avfactory: *mut AstValueFactory,
    ) -> *mut ModuleScope {
        let memory = Self::allocate(this, size_of::<ModuleScope>());
        let p = memory as *mut ModuleScope;
        ModuleScope::construct_with_scope_info(p, scope_info, avfactory);
        p
    }

    #[inline]
    pub unsafe fn make_module_scope_declaration_scope(
        this: *mut Self,
        script_scope: *mut DeclarationScope,
        avfactory: *mut AstValueFactory,
    ) -> *mut ModuleScope {
        let memory = Self::allocate(this, size_of::<ModuleScope>());
        let p = memory as *mut ModuleScope;
        ModuleScope::construct(p, script_scope, avfactory);
        p
    }

    #[inline]
    pub unsafe fn make_object_literal(
        this: *mut Self,
        zone: *mut Self,
        properties: *const ScopedList<*mut ObjectLiteralProperty>,
        boilerplate_properties: u32,
        pos: i32,
        has_rest_property: bool,
        home_object: *mut Variable,
    ) -> *mut ObjectLiteral {
        let memory = Self::allocate(this, size_of::<ObjectLiteral>());
        let p = memory as *mut ObjectLiteral;
        ObjectLiteral::construct(p, zone, properties, boilerplate_properties, pos, has_rest_property, home_object);
        p
    }

    #[inline]
    pub unsafe fn make_object_literal_property_ast_value_factory(
        this: *mut Self,
        ast_value_factory: *mut AstValueFactory,
        key: *mut Expression,
        value: *mut Expression,
        is_computed_name: bool,
    ) -> *mut ObjectLiteralProperty {
        let memory = Self::allocate(this, size_of::<ObjectLiteralProperty>());
        let p = memory as *mut ObjectLiteralProperty;
        ObjectLiteralProperty::construct_with_ast_value_factory(p, ast_value_factory, key, value, is_computed_name);
        p
    }

    #[inline]
    pub unsafe fn make_object_literal_property_expression(
        this: *mut Self,
        key: *mut Expression,
        value: *mut Expression,
        kind: ObjectLiteralPropertyKind,
        is_computed_name: bool,
    ) -> *mut ObjectLiteralProperty {
        let memory = Self::allocate(this, size_of::<ObjectLiteralProperty>());
        let p = memory as *mut ObjectLiteralProperty;
        ObjectLiteralProperty::construct(p, key, value, kind, is_computed_name);
        p
    }

    #[inline]
    pub unsafe fn make_preparse_data_builder(
        this: *mut Self,
        zone: *mut Self,
        parent_builder: *mut PreparseDataBuilder,
        children_buffer: *mut vector<*mut rt::c_void, allocator<*mut rt::c_void>>,
    ) -> *mut PreparseDataBuilder {
        let memory = Self::allocate(this, size_of::<PreparseDataBuilder>());
        let p = memory as *mut PreparseDataBuilder;
        PreparseDataBuilder::construct(p, zone, parent_builder, children_buffer);
        p
    }

    #[inline]
    pub unsafe fn make_proto_assignment_seq_builder(
        this: *mut Self,
        properties: *mut ZoneVector<pair<*const AstRawString, *mut Expression>>,
    ) -> *mut ProtoAssignmentSeqBuilder {
        let memory = Self::allocate(this, size_of::<ProtoAssignmentSeqBuilder>());
        let p = memory as *mut ProtoAssignmentSeqBuilder;
        ProtoAssignmentSeqBuilder::construct(p, properties);
        p
    }

    #[inline]
    pub unsafe fn make_scope_ast_raw_string(
        this: *mut Self,
        zone: *mut Self,
        catch_variable_name: *const AstRawString,
        maybe_assigned: MaybeAssignedFlag,
        scope_info: Handle<ScopeInfo>,
    ) -> *mut Scope {
        let memory = Self::allocate(this, size_of::<Scope>());
        let p = memory as *mut Scope;
        Scope::construct_with_catch_variable_name(p, zone, catch_variable_name, maybe_assigned, scope_info);
        p
    }

    #[inline]
    pub unsafe fn make_scope_scope(
        this: *mut Self,
        zone: *mut Self,
        outer_scope: *mut Scope,
        scope_type: ScopeType,
    ) -> *mut Scope {
        let memory = Self::allocate(this, size_of::<Scope>());
        let p = memory as *mut Scope;
        Scope::construct_with_outer_scope(p, zone, outer_scope, scope_type);
        p
    }

    #[inline]
    pub unsafe fn make_variable_proxy_variable_proxy(
        this: *mut Self,
        copy_from: *const VariableProxy,
    ) -> *mut VariableProxy {
        let memory = Self::allocate(this, size_of::<VariableProxy>());
        let p = memory as *mut VariableProxy;
        VariableProxy::construct(p, copy_from);
        p
    }

    #[inline]
    pub unsafe fn make_variable_proxy_variable(
        this: *mut Self,
        var: *mut Variable,
        start_position: i32,
    ) -> *mut VariableProxy {
        let memory = Self::allocate(this, size_of::<VariableProxy>());
        let p = memory as *mut VariableProxy;
        VariableProxy::construct_with_var(p, var, start_position);
        p
    }

    #[inline]
    pub unsafe fn make_zone_preparse_data(
        this: *mut Self,
        zone: *mut Self,
        byte_data: *mut Vector<u8>,
        children_length: i32,
    ) -> *mut ZonePreparseData {
        let memory = Self::allocate(this, size_of::<ZonePreparseData>());
        let p = memory as *mut ZonePreparseData;
        ZonePreparseData::construct(p, zone, byte_data, children_length);
        p
    }

    #[inline]
    pub unsafe fn make_out_of_line_record_write(
        this: *mut Self,
        gen_: *mut CodeGenerator,
        object: Register,
        operand: Operand,
        value: Register,
        scratch0: Register,
        scratch1: Register,
        mode: RecordWriteMode,
        stub_mode: StubCallMode,
        trusted_pointer_tag: TrustedPointerTag,
    ) -> *mut OutOfLineRecordWrite {
        let memory = Self::allocate(this, size_of::<OutOfLineRecordWrite>());
        let p = memory as *mut OutOfLineRecordWrite;
        OutOfLineRecordWrite::construct(
            p,
            gen_,
            object,
            operand,
            value,
            scratch0,
            scratch1,
            mode,
            stub_mode,
            trusted_pointer_tag,
        );
        p
    }

    #[inline]
    pub unsafe fn make_out_of_line_truncate_double_to_i(
        this: *mut Self,
        gen_: *mut CodeGenerator,
        result: Register,
        input: XMMRegister,
        stub_mode: StubCallMode,
        unwinding_info_writer: *mut UnwindingInfoWriter,
    ) -> *mut OutOfLineTruncateDoubleToI {
        let memory = Self::allocate(this, size_of::<OutOfLineTruncateDoubleToI>());
        let p = memory as *mut OutOfLineTruncateDoubleToI;
        OutOfLineTruncateDoubleToI::construct(p, gen_, result, input, stub_mode, unwinding_info_writer);
        p
    }

    #[inline]
    pub unsafe fn make_out_of_line_verify_skipped_trusted_write_barrier(
        this: *mut Self,
        gen_: *mut CodeGenerator,
        object: Register,
        value: Register,
    ) -> *mut OutOfLineVerifySkippedTrustedWriteBarrier {
        let memory = Self::allocate(this, size_of::<OutOfLineVerifySkippedTrustedWriteBarrier>());
        let p = memory as *mut OutOfLineVerifySkippedTrustedWriteBarrier;
        OutOfLineVerifySkippedTrustedWriteBarrier::construct(p, gen_, object, value);
        p
    }

    #[inline]
    pub unsafe fn make_out_of_line_verify_skipped_write_barrier(
        this: *mut Self,
        gen_: *mut CodeGenerator,
        object: Register,
        value: Register,
        scratch: Register,
    ) -> *mut OutOfLineVerifySkippedWriteBarrier {
        let memory = Self::allocate(this, size_of::<OutOfLineVerifySkippedWriteBarrier>());
        let p = memory as *mut OutOfLineVerifySkippedWriteBarrier;
        OutOfLineVerifySkippedWriteBarrier::construct(p, gen_, object, value, scratch);
        p
    }

    #[inline]
    pub unsafe fn make_wasm_out_of_line_trap(
        this: *mut Self,
        gen_: *mut CodeGenerator,
        instr: *mut Instruction,
    ) -> *mut WasmOutOfLineTrap {
        let memory = Self::allocate(this, size_of::<WasmOutOfLineTrap>());
        let p = memory as *mut WasmOutOfLineTrap;
        WasmOutOfLineTrap::construct(p, gen_, instr);
        p
    }

    #[inline]
    pub unsafe fn make_assert_not_null_operator(
        this: *mut Self,
        type_: ValueType,
        trap_id: TrapId,
    ) -> *mut AssertNotNullOperator {
        let memory = Self::allocate(this, size_of::<AssertNotNullOperator>());
        let p = memory as *mut AssertNotNullOperator;
        AssertNotNullOperator::construct(p, type_, trap_id);
        p
    }

    #[inline]
    pub unsafe fn make_basic_block(this: *mut Self, zone: *mut Self, id: BasicBlockId) -> *mut BasicBlock {
        let memory = Self::allocate(this, size_of::<BasicBlock>());
        let p = memory as *mut BasicBlock;
        BasicBlock::construct(p, zone, id);
        p
    }

    #[inline]
    pub unsafe fn make_block_assessments(
        this: *mut Self,
        zone: *mut Self,
        spill_slot_delta: i32,
        sequence: *const InstructionSequence,
    ) -> *mut BlockAssessments {
        let memory = Self::allocate(this, size_of::<BlockAssessments>());
        let p = memory as *mut BlockAssessments;
        BlockAssessments::construct(p, zone, spill_slot_delta, sequence);
        p
    }

    #[inline]
    pub unsafe fn make_bytecode_liveness_state_bytecode_liveness_state(
        this: *mut Self,
        other: *const BytecodeLivenessState,
        zone: *mut Self,
    ) -> *mut BytecodeLivenessState {
        let memory = Self::allocate(this, size_of::<BytecodeLivenessState>());
        let p = memory as *mut BytecodeLivenessState;
        BytecodeLivenessState::construct_with_other(p, other, zone);
        p
    }

    #[inline]
    pub unsafe fn make_bytecode_liveness_state_i32(
        this: *mut Self,
        register_count: i32,
        zone: *mut Self,
    ) -> *mut BytecodeLivenessState {
        let memory = Self::allocate(this, size_of::<BytecodeLivenessState>());
        let p = memory as *mut BytecodeLivenessState;
        BytecodeLivenessState::construct(p, register_count, zone);
        p
    }

    #[inline]
    pub unsafe fn make_cfg_builder(this: *mut Self, zone: *mut Self, scheduler: *mut Scheduler) -> *mut CFGBuilder {
        let memory = Self::allocate(this, size_of::<CFGBuilder>());
        let p = memory as *mut CFGBuilder;
        CFGBuilder::construct(p, zone, scheduler);
        p
    }

    #[inline]
    pub unsafe fn make_call_descriptor_2(
        this: *mut Self,
        kind: CallDescriptorKind,
        tag: CodeEntrypointTag,
        target_type: MachineType,
        target_loc: LinkageLocation,
        location_sig: *mut LocationSignature,
        param_slot_count: usize,
        properties: Flags<OperatorProperty, u8>,
        callee_saved_registers: RegListBase<Register>,
        callee_saved_fp_registers: RegListBase<XMMRegister>,
        flags: Flags<CallDescriptorFlag, u32>,
        debug_name: *const i8,
        allocatable_registers: RegListBase<Register>,
        return_slot_count: usize,
        signature_hash: usize,
        expected_parameter_count: u16,
    ) -> *mut CallDescriptor {
        let memory = Self::allocate(this, size_of::<CallDescriptor>());
        let p = memory as *mut CallDescriptor;
        CallDescriptor::construct(
            p,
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
        this: *mut Self,
        target: OptionalHeapObjectRef,
        frequency: f32,
        mode: SpeculationMode,
        call_feedback_content: CallFeedbackContent,
        slot_kind: FeedbackSlotKind,
    ) -> *mut CallFeedback {
        let memory = Self::allocate(this, size_of::<CallFeedback>());
        let p = memory as *mut CallFeedback;
        CallFeedback::construct(p, target, frequency, mode, call_feedback_content, slot_kind);
        p
    }

    #[inline]
    pub unsafe fn make_comment_operator(this: *mut Self, msg: *const i8) -> *mut CommentOperator {
        let memory = Self::allocate(this, size_of::<CommentOperator>());
        let p = memory as *mut CommentOperator;
        CommentOperator::construct(p, msg);
        p
    }

    #[inline]
    pub unsafe fn make_compilation_dependencies(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        zone: *mut Self,
    ) -> *mut CompilationDependencies {
        let memory = Self::allocate(this, size_of::<CompilationDependencies>());
        let p = memory as *mut CompilationDependencies;
        CompilationDependencies::construct(p, broker, zone);
        p
    }

    #[inline]
    pub unsafe fn make_element_access_feedback(
        this: *mut Self,
        zone: *mut Self,
        keyed_mode: *const KeyedAccessMode,
        slot_kind: FeedbackSlotKind,
    ) -> *mut ElementAccessFeedback {
        let memory = Self::allocate(this, size_of::<ElementAccessFeedback>());
        let p = memory as *mut ElementAccessFeedback;
        ElementAccessFeedback::construct(p, zone, keyed_mode, slot_kind);
        p
    }

    #[inline]
    pub unsafe fn make_escape_analysis_tracker(
        this: *mut Self,
        jsgraph: *mut JSGraph,
        reducer: *mut EffectGraphReducer,
        zone: *mut Self,
    ) -> *mut EscapeAnalysisTracker {
        let memory = Self::allocate(this, size_of::<EscapeAnalysisTracker>());
        let p = memory as *mut EscapeAnalysisTracker;
        EscapeAnalysisTracker::construct(p, jsgraph, reducer, zone);
        p
    }

    #[inline]
    pub unsafe fn make_frame(this: *mut Self, fixed_frame_size_in_slots: i32, zone: *mut Self) -> *mut Frame {
        let memory = Self::allocate(this, size_of::<Frame>());
        let p = memory as *mut Frame;
        Frame::construct(p, fixed_frame_size_in_slots, zone);
        p
    }

    #[inline]
    pub unsafe fn make_frame_state_descriptor(
        this: *mut Self,
        zone: *mut Self,
        type_: FrameStateType,
        bailout_id: BytecodeOffset,
        state_combine: OutputFrameStateCombine,
        parameters_count: u16,
        max_arguments: u16,
        locals_count: usize,
        stack_count: usize,
        shared_info: MaybeHandle<SharedFunctionInfo>,
        bytecode_array: MaybeHandle<BytecodeArray>,
        outer_state: *mut FrameStateDescriptor,
        wasm_liftoff_frame_size: u32,
        wasm_function_index: u32,
    ) -> *mut FrameStateDescriptor {
        let memory = Self::allocate(this, size_of::<FrameStateDescriptor>());
        let p = memory as *mut FrameStateDescriptor;
        FrameStateDescriptor::construct(
            p,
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
        this: *mut Self,
        cell: PropertyCellRef,
        slot_kind: FeedbackSlotKind,
    ) -> *mut GlobalAccessFeedback {
        let memory = Self::allocate(this, size_of::<GlobalAccessFeedback>());
        let p = memory as *mut GlobalAccessFeedback;
        GlobalAccessFeedback::construct_with_cell(p, cell, slot_kind);
        p
    }

    #[inline]
    pub unsafe fn make_global_access_feedback_context_ref(
        this: *mut Self,
        script_context: ContextRef,
        slot_index: i32,
        immutable: bool,
        slot_kind: FeedbackSlotKind,
    ) -> *mut GlobalAccessFeedback {
        let memory = Self::allocate(this, size_of::<GlobalAccessFeedback>());
        let p = memory as *mut GlobalAccessFeedback;
        GlobalAccessFeedback::construct_with_script_context(p, script_context, slot_index, immutable, slot_kind);
        p
    }

    #[inline]
    pub unsafe fn make_heap_constant_type(
        this: *mut Self,
        bitset: usize,
        heap_ref: HeapObjectRef,
    ) -> *mut HeapConstantType {
        let memory = Self::allocate(this, size_of::<HeapConstantType>());
        let p = memory as *mut HeapConstantType;
        HeapConstantType::construct(p, bitset, heap_ref);
        p
    }

    #[inline]
    pub unsafe fn make_homomorphic_property_access_feedback(
        this: *mut Self,
        name: NameRef,
        homomorphic_array: WeakHomomorphicFixedArrayRef,
        handler: TaggedSmi,
        slot_kind: FeedbackSlotKind,
    ) -> *mut HomomorphicPropertyAccessFeedback {
        let memory = Self::allocate(this, size_of::<HomomorphicPropertyAccessFeedback>());
        let p = memory as *mut HomomorphicPropertyAccessFeedback;
        HomomorphicPropertyAccessFeedback::construct(p, name, homomorphic_array, handler, slot_kind);
        p
    }

    #[inline]
    pub unsafe fn make_instruction_block(
        this: *mut Self,
        zone: *mut Self,
        rpo_number: RpoNumber,
        loop_header: RpoNumber,
        loop_end: RpoNumber,
        dominator: RpoNumber,
        deferred: bool,
        handler: bool,
    ) -> *mut InstructionBlock {
        let memory = Self::allocate(this, size_of::<InstructionBlock>());
        let p = memory as *mut InstructionBlock;
        InstructionBlock::construct(p, zone, rpo_number, loop_header, loop_end, dominator, deferred, handler);
        p
    }

    #[inline]
    pub unsafe fn make_instruction_scheduler(
        this: *mut Self,
        zone: *mut Self,
        sequence: *mut InstructionSequence,
    ) -> *mut InstructionScheduler {
        let memory = Self::allocate(this, size_of::<InstructionScheduler>());
        let p = memory as *mut InstructionScheduler;
        InstructionScheduler::construct(p, zone, sequence);
        p
    }

    #[inline]
    pub unsafe fn make_schedule_graph_node(
        this: *mut Self,
        zone: *mut Self,
        instr: *mut Instruction,
        resource: ArchInstResource,
    ) -> *mut ScheduleGraphNode {
        let memory = Self::allocate(this, size_of::<ScheduleGraphNode>());
        let p = memory as *mut ScheduleGraphNode;
        ScheduleGraphNode::construct(p, zone, instr, resource);
        p
    }

    #[inline]
    pub unsafe fn make_instruction_sequence(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Self,
        instruction_blocks: *mut InstructionBlocks,
    ) -> *mut InstructionSequence {
        let memory = Self::allocate(this, size_of::<InstructionSequence>());
        let p = memory as *mut InstructionSequence;
        InstructionSequence::construct(p, isolate, zone, instruction_blocks);
        p
    }

    #[inline]
    pub unsafe fn make_js_graph(
        this: *mut Self,
        isolate: *mut Isolate,
        graph: *mut TFGraph,
        common: *mut CommonOperatorBuilder,
        javascript: *mut JSOperatorBuilder,
        simplified: *mut SimplifiedOperatorBuilder,
        machine: *mut MachineOperatorBuilder,
    ) -> *mut JSGraph {
        let memory = Self::allocate(this, size_of::<JSGraph>());
        let p = memory as *mut JSGraph;
        JSGraph::construct(p, isolate, graph, common, javascript, simplified, machine);
        p
    }

    #[inline]
    pub unsafe fn make_js_to_wasm_frame_state_descriptor(
        this: *mut Self,
        zone: *mut Self,
        type_: FrameStateType,
        bailout_id: BytecodeOffset,
        state_combine: OutputFrameStateCombine,
        parameters_count: u16,
        locals_count: usize,
        stack_count: usize,
        shared_info: MaybeHandle<SharedFunctionInfo>,
        outer_state: *mut FrameStateDescriptor,
        wasm_signature: *const CanonicalSig,
    ) -> *mut JSToWasmFrameStateDescriptor {
        let memory = Self::allocate(this, size_of::<JSToWasmFrameStateDescriptor>());
        let p = memory as *mut JSToWasmFrameStateDescriptor;
        JSToWasmFrameStateDescriptor::construct(
            p,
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
    pub unsafe fn make_js_wasm_call_parameters(
        this: *mut Self,
        native_module: *mut NativeModule,
        function_index: i32,
        shared_fct_info: SharedFunctionInfoRef,
        feedback: *const FeedbackSource,
        internal_function: Handle<WasmInternalFunction>,
    ) -> *mut JSWasmCallParameters {
        let memory = Self::allocate(this, size_of::<JSWasmCallParameters>());
        let p = memory as *mut JSWasmCallParameters;
        JSWasmCallParameters::construct(p, native_module, function_index, shared_fct_info, feedback, internal_function);
        p
    }

    #[inline]
    pub unsafe fn make_live_range(
        this: *mut Self,
        relative_id: i32,
        rep: MachineRepresentation,
        top_level: *mut TopLevelLiveRange,
    ) -> *mut LiveRange {
        let memory = Self::allocate(this, size_of::<LiveRange>());
        let p = memory as *mut LiveRange;
        LiveRange::construct(p, relative_id, rep, top_level);
        p
    }

    #[inline]
    pub unsafe fn make_abstract_elements(
        this: *mut Self,
        object: *mut Node,
        index: *mut Node,
        value: *mut Node,
        representation: MachineRepresentation,
        zone: *mut Self,
    ) -> *mut AbstractElements {
        let memory = Self::allocate(this, size_of::<AbstractElements>());
        let p = memory as *mut AbstractElements;
        AbstractElements::construct_with_object(p, object, index, value, representation, zone);
        p
    }

    #[inline]
    pub unsafe fn make_abstract_field(
        this: *mut Self,
        object: *mut Node,
        info: LoadEliminationFieldInfo,
        zone: *mut Self,
    ) -> *mut AbstractField {
        let memory = Self::allocate(this, size_of::<AbstractField>());
        let p = memory as *mut AbstractField;
        AbstractField::construct_with_object(p, object, info, zone);
        p
    }

    #[inline]
    pub unsafe fn make_abstract_maps(
        this: *mut Self,
        object: *mut Node,
        maps: ZoneCompactSet<MapRef>,
        zone: *mut Self,
    ) -> *mut AbstractMaps {
        let memory = Self::allocate(this, size_of::<AbstractMaps>());
        let p = memory as *mut AbstractMaps;
        AbstractMaps::construct_with_object(p, object, maps, zone);
        p
    }

    #[inline]
    pub unsafe fn make_load_trusted_pointer_operator(
        this: *mut Self,
        offset: i32,
        tag: CppHeapPointerTagRange,
    ) -> *mut LoadTrustedPointerOperator {
        let memory = Self::allocate(this, size_of::<LoadTrustedPointerOperator>());
        let p = memory as *mut LoadTrustedPointerOperator;
        LoadTrustedPointerOperator::construct(p, offset, tag);
        p
    }

    #[inline]
    pub unsafe fn make_loop_info(
        this: *mut Self,
        parent_offset: i32,
        loop_start: i32,
        loop_end: i32,
        parameter_count: i32,
        register_count: i32,
        zone: *mut Self,
    ) -> *mut LoopInfo {
        let memory = Self::allocate(this, size_of::<LoopInfo>());
        let p = memory as *mut LoopInfo;
        LoopInfo::construct(p, parent_offset, loop_start, loop_end, parameter_count, register_count, zone);
        p
    }

    #[inline]
    pub unsafe fn make_loop_tree(this: *mut Self, num_nodes: usize, zone: *mut Self) -> *mut LoopTree {
        let memory = Self::allocate(this, size_of::<LoopTree>());
        let p = memory as *mut LoopTree;
        LoopTree::construct(p, num_nodes, zone);
        p
    }

    #[inline]
    pub unsafe fn make_machine_graph(
        this: *mut Self,
        graph: *mut TFGraph,
        common: *mut CommonOperatorBuilder,
        machine: *mut MachineOperatorBuilder,
    ) -> *mut MachineGraph {
        let memory = Self::allocate(this, size_of::<MachineGraph>());
        let p = memory as *mut MachineGraph;
        MachineGraph::construct(p, graph, common, machine);
        p
    }

    #[inline]
    pub unsafe fn make_machine_operator_builder(
        this: *mut Self,
        zone: *mut Self,
        word: MachineRepresentation,
        supported_operators: EnumSet<MachineOperatorBuilderFlag, usize>,
        alignment_requirements: AlignmentRequirements,
    ) -> *mut MachineOperatorBuilder {
        let memory = Self::allocate(this, size_of::<MachineOperatorBuilder>());
        let p = memory as *mut MachineOperatorBuilder;
        MachineOperatorBuilder::construct(p, zone, word, supported_operators, alignment_requirements);
        p
    }

    #[inline]
    pub unsafe fn make_mega_dom_property_access_feedback(
        this: *mut Self,
        info_ref: FunctionTemplateInfoRef,
        slot_kind: FeedbackSlotKind,
    ) -> *mut MegaDOMPropertyAccessFeedback {
        let memory = Self::allocate(this, size_of::<MegaDOMPropertyAccessFeedback>());
        let p = memory as *mut MegaDOMPropertyAccessFeedback;
        MegaDOMPropertyAccessFeedback::construct(p, info_ref, slot_kind);
        p
    }

    #[inline]
    pub unsafe fn make_named_access_feedback_optional_object_ref(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        name: NameRef,
        maps: *const ZoneVector<MapRef>,
        handlers: *const ZoneVector<OptionalObjectRef>,
        slot_kind: FeedbackSlotKind,
        has_deprecated_map_without_migration_target: bool,
    ) -> *mut NamedAccessFeedback {
        let memory = Self::allocate(this, size_of::<NamedAccessFeedback>());
        let p = memory as *mut NamedAccessFeedback;
        NamedAccessFeedback::construct_with_handlers(
            p,
            broker,
            name,
            maps,
            handlers,
            slot_kind,
            has_deprecated_map_without_migration_target,
        );
        p
    }

    #[inline]
    pub unsafe fn make_named_access_feedback_feedback_slot_kind(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        name: NameRef,
        maps: *const ZoneVector<MapRef>,
        slot_kind: FeedbackSlotKind,
        has_deprecated_map_without_migration_target: bool,
    ) -> *mut NamedAccessFeedback {
        let memory = Self::allocate(this, size_of::<NamedAccessFeedback>());
        let p = memory as *mut NamedAccessFeedback;
        NamedAccessFeedback::construct(p, broker, name, maps, slot_kind, has_deprecated_map_without_migration_target);
        p
    }

    #[inline]
    pub unsafe fn make_node_observation(
        this: *mut Self,
        node_observer: *mut NodeObserver,
        node: *const Node,
        zone: *mut Self,
    ) -> *mut NodeObservation {
        let memory = Self::allocate(this, size_of::<NodeObservation>());
        let p = memory as *mut NodeObservation;
        NodeObservation::construct(p, node_observer, node, zone);
        p
    }

    #[inline]
    pub unsafe fn make_object_data_object(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        object: Handle<Object>,
        kind: ObjectDataKind,
    ) -> *mut ObjectData {
        let memory = Self::allocate(this, size_of::<ObjectData>());
        let p = memory as *mut ObjectData;
        ObjectData::construct(p, broker, storage, object, kind);
        p
    }

    #[inline]
    pub unsafe fn make_object_data_instance_type(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        p3: InstanceType,
        object: Handle<Object>,
        kind: ObjectDataKind,
    ) -> *mut ObjectData {
        let memory = Self::allocate(this, size_of::<ObjectData>());
        let p = memory as *mut ObjectData;
        ObjectData::construct_instance_type(p, broker, storage, p3, object, kind);
        p
    }

    #[inline]
    pub unsafe fn make_operator(
        this: *mut Self,
        opcode: u16,
        properties: Flags<OperatorProperty, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
    ) -> *mut Operator {
        let memory = Self::allocate(this, size_of::<Operator>());
        let p = memory as *mut Operator;
        Operator::construct(
            p,
            opcode,
            properties,
            mnemonic,
            value_in,
            effect_in,
            control_in,
            value_out,
            effect_out,
            control_out,
        );
        p
    }

    #[inline]
    pub unsafe fn make_external_array_type(
        this: *mut Self,
        opcode: u16,
        properties: Flags<OperatorProperty, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ExternalArrayType,
    ) -> *mut Operator1<u32> {
        let memory = Self::allocate(this, size_of::<Operator1<u32>>());
        let p = memory as *mut Operator1<u32>;
        <Operator1<u32>>::construct_external_array_type(
            p,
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
        this: *mut Self,
        opcode: u16,
        properties: Flags<OperatorProperty, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: TrapId,
    ) -> *mut Operator1<i32> {
        let memory = Self::allocate(this, size_of::<Operator1<i32>>());
        let p = memory as *mut Operator1<i32>;
        <Operator1<i32>>::construct_trap_id(
            p,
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
        this: *mut Self,
        zone: *mut Self,
        origin: *const InstructionBlock,
        operand: InstructionOperand,
    ) -> *mut PendingAssessment {
        let memory = Self::allocate(this, size_of::<PendingAssessment>());
        let p = memory as *mut PendingAssessment;
        PendingAssessment::construct(p, zone, origin, operand);
        p
    }

    #[inline]
    pub unsafe fn make_phi_instruction(
        this: *mut Self,
        zone: *mut Self,
        virtual_register: i32,
        input_count: usize,
    ) -> *mut PhiInstruction {
        let memory = Self::allocate(this, size_of::<PhiInstruction>());
        let p = memory as *mut PhiInstruction;
        PhiInstruction::construct(p, zone, virtual_register, input_count);
        p
    }

    #[inline]
    pub unsafe fn make_proxy_feedback(
        this: *mut Self,
        name: NameRef,
        receiver_map: MapRef,
        target_map: MapRef,
        handler_map: MapRef,
        trap_method: ObjectRef,
        handler_smi: i32,
        frequency: f32,
        slot_kind: FeedbackSlotKind,
    ) -> *mut ProxyFeedback {
        let memory = Self::allocate(this, size_of::<ProxyFeedback>());
        let p = memory as *mut ProxyFeedback;
        ProxyFeedback::construct(
            p,
            name,
            receiver_map,
            target_map,
            handler_map,
            trap_method,
            handler_smi,
            frequency,
            slot_kind,
        );
        p
    }

    #[inline]
    pub unsafe fn make_refs_map(
        this: *mut Self,
        capacity: u32,
        match_: AddressMatcher,
        zone: *mut Self,
    ) -> *mut RefsMap {
        let memory = Self::allocate(this, size_of::<RefsMap>());
        let p = memory as *mut RefsMap;
        RefsMap::construct_with_capacity(p, capacity, match_, zone);
        p
    }

    #[inline]
    pub unsafe fn make_register_allocation_data(
        this: *mut Self,
        config: *const RegisterConfiguration,
        allocation_zone: *mut Self,
        frame: *mut Frame,
        code: *mut InstructionSequence,
        tick_counter: *mut TickCounter,
        debug_name: *const i8,
    ) -> *mut RegisterAllocationData {
        let memory = Self::allocate(this, size_of::<RegisterAllocationData>());
        let p = memory as *mut RegisterAllocationData;
        RegisterAllocationData::construct(p, config, allocation_zone, frame, code, tick_counter, debug_name);
        p
    }

    #[inline]
    pub unsafe fn make_phi_map_value(
        this: *mut Self,
        phi: *mut PhiInstruction,
        block: *const InstructionBlock,
        zone: *mut Self,
    ) -> *mut PhiMapValue {
        let memory = Self::allocate(this, size_of::<PhiMapValue>());
        let p = memory as *mut PhiMapValue;
        PhiMapValue::construct(p, phi, block, zone);
        p
    }

    #[inline]
    pub unsafe fn make_register_allocator_verifier(
        this: *mut Self,
        zone: *mut Self,
        sequence: *const InstructionSequence,
        frame: *const Frame,
    ) -> *mut RegisterAllocatorVerifier {
        let memory = Self::allocate(this, size_of::<RegisterAllocatorVerifier>());
        let p = memory as *mut RegisterAllocatorVerifier;
        RegisterAllocatorVerifier::construct(p, zone, sequence, frame);
        p
    }

    #[inline]
    pub unsafe fn make_schedule(this: *mut Self, zone: *mut Self, node_count_hint: usize) -> *mut Schedule {
        let memory = Self::allocate(this, size_of::<Schedule>());
        let p = memory as *mut Schedule;
        Schedule::construct(p, zone, node_count_hint);
        p
    }

    #[inline]
    pub unsafe fn make_simplified_lowering_verifier(
        this: *mut Self,
        zone: *mut Self,
        graph: *mut TFGraph,
    ) -> *mut SimplifiedLoweringVerifier {
        let memory = Self::allocate(this, size_of::<SimplifiedLoweringVerifier>());
        let p = memory as *mut SimplifiedLoweringVerifier;
        SimplifiedLoweringVerifier::construct(p, zone, graph);
        p
    }

    #[inline]
    pub unsafe fn make_special_rpo_numberer(
        this: *mut Self,
        zone: *mut Self,
        schedule: *mut Schedule,
    ) -> *mut SpecialRPONumberer {
        let memory = Self::allocate(this, size_of::<SpecialRPONumberer>());
        let p = memory as *mut SpecialRPONumberer;
        SpecialRPONumberer::construct(p, zone, schedule);
        p
    }

    #[inline]
    pub unsafe fn make_spill_range(
        this: *mut Self,
        parent: *mut TopLevelLiveRange,
        zone: *mut Self,
    ) -> *mut SpillRange {
        let memory = Self::allocate(this, size_of::<SpillRange>());
        let p = memory as *mut SpillRange;
        SpillRange::construct(p, parent, zone);
        p
    }

    #[inline]
    pub unsafe fn make_stack_slot_operator(
        this: *mut Self,
        size: i32,
        alignment: i32,
        is_tagged: bool,
    ) -> *mut StackSlotOperator {
        let memory = Self::allocate(this, size_of::<StackSlotOperator>());
        let p = memory as *mut StackSlotOperator;
        StackSlotOperator::construct(p, size, alignment, is_tagged);
        p
    }

    #[inline]
    pub unsafe fn make_top_level_live_range(
        this: *mut Self,
        vreg: i32,
        rep: MachineRepresentation,
        zone: *mut Self,
    ) -> *mut TopLevelLiveRange {
        let memory = Self::allocate(this, size_of::<TopLevelLiveRange>());
        let p = memory as *mut TopLevelLiveRange;
        TopLevelLiveRange::construct(p, vreg, rep, zone);
        p
    }

    #[inline]
    pub unsafe fn make_use_position(
        this: *mut Self,
        pos: LifetimePosition,
        operand: *mut InstructionOperand,
        hint: *mut rt::c_void,
        hint_type: UsePositionHintType,
    ) -> *mut UsePosition {
        let memory = Self::allocate(this, size_of::<UsePosition>());
        let p = memory as *mut UsePosition;
        UsePosition::construct(p, pos, operand, hint, hint_type);
        p
    }

    #[inline]
    pub unsafe fn make_virtual_object(
        this: *mut Self,
        var_states: *mut VariableTracker,
        id: u32,
        size: i32,
    ) -> *mut VirtualObject {
        let memory = Self::allocate(this, size_of::<VirtualObject>());
        let p = memory as *mut VirtualObject;
        VirtualObject::construct(p, var_states, id, size);
        p
    }

    #[inline]
    pub unsafe fn make_compare_chain_node(
        this: *mut Self,
        n: OpIndex,
        l: *mut CompareChainNode,
        r: *mut CompareChainNode,
    ) -> *mut CompareChainNode {
        let memory = Self::allocate(this, size_of::<CompareChainNode>());
        let p = memory as *mut CompareChainNode;
        CompareChainNode::construct(p, n, l, r);
        p
    }

    #[inline]
    pub unsafe fn make_graph_zone(
        this: *mut Self,
        graph_zone: *mut Self,
        origin: GraphOrigin,
        initial_capacity: usize,
    ) -> *mut Graph {
        let memory = Self::allocate(this, size_of::<Graph>());
        let p = memory as *mut Graph;
        Graph::construct(p, graph_zone, origin, initial_capacity);
        p
    }

    #[inline]
    pub unsafe fn make_simd128_use_map(this: *mut Self, graph: *const Graph, zone: *mut Self) -> *mut Simd128UseMap {
        let memory = Self::allocate(this, size_of::<Simd128UseMap>());
        let p = memory as *mut Simd128UseMap;
        Simd128UseMap::construct(p, graph, zone);
        p
    }

    #[inline]
    pub unsafe fn make_string_escape_analysis_reducer_deduplicator(
        this: *mut Self,
        string_ids: *const ZoneVector<ElidedStringPart>,
    ) -> *mut StringEscapeAnalysisReducerDeduplicator {
        let memory = Self::allocate(this, size_of::<StringEscapeAnalysisReducerDeduplicator>());
        let p = memory as *mut StringEscapeAnalysisReducerDeduplicator;
        StringEscapeAnalysisReducerDeduplicator::construct(p, string_ids);
        p
    }

    #[inline]
    pub unsafe fn make_wasm_shuffle_analyzer(
        this: *mut Self,
        phase_zone: *mut Self,
        input_graph: *const Graph,
    ) -> *mut WasmShuffleAnalyzer {
        let memory = Self::allocate(this, size_of::<WasmShuffleAnalyzer>());
        let p = memory as *mut WasmShuffleAnalyzer;
        WasmShuffleAnalyzer::construct(p, phase_zone, input_graph);
        p
    }

    #[inline]
    pub unsafe fn make_bytecode_register_optimizer(
        this: *mut Self,
        zone: *mut Self,
        register_allocator: *mut BytecodeRegisterAllocator,
        fixed_registers_count: i32,
        parameter_count: i32,
        bytecode_writer: *mut BytecodeRegisterOptimizerBytecodeWriter,
    ) -> *mut BytecodeRegisterOptimizer {
        let memory = Self::allocate(this, size_of::<BytecodeRegisterOptimizer>());
        let p = memory as *mut BytecodeRegisterOptimizer;
        BytecodeRegisterOptimizer::construct(
            p,
            zone,
            register_allocator,
            fixed_registers_count,
            parameter_count,
            bytecode_writer,
        );
        p
    }

    #[inline]
    pub unsafe fn make_register_info(
        this: *mut Self,
        reg: bytecode_register::Register,
        equivalence_id: u32,
        materialized: bool,
        allocated: bool,
    ) -> *mut RegisterInfo {
        let memory = Self::allocate(this, size_of::<RegisterInfo>());
        let p = memory as *mut RegisterInfo;
        RegisterInfo::construct(p, reg, equivalence_id, materialized, allocated);
        p
    }

    #[inline]
    pub unsafe fn make_constant_array_slice(
        this: *mut Self,
        zone: *mut Self,
        start_index: usize,
        capacity: usize,
        operand_size: OperandSize,
    ) -> *mut ConstantArraySlice {
        let memory = Self::allocate(this, size_of::<ConstantArraySlice>());
        let p = memory as *mut ConstantArraySlice;
        ConstantArraySlice::construct(p, zone, start_index, capacity, operand_size);
        p
    }

    #[inline]
    pub unsafe fn make_builtin_continuation_deopt_frame(
        this: *mut Self,
        builtin_id: Builtin,
        parameters: Vector<*mut ValueNode>,
        context: *mut ValueNode,
        maybe_js_target: OptionalJSFunctionRef,
        parent: *mut DeoptFrame,
    ) -> *mut BuiltinContinuationDeoptFrame {
        let memory = Self::allocate(this, size_of::<BuiltinContinuationDeoptFrame>());
        let p = memory as *mut BuiltinContinuationDeoptFrame;
        BuiltinContinuationDeoptFrame::construct(p, builtin_id, parameters, context, maybe_js_target, parent);
        p
    }

    #[inline]
    pub unsafe fn make_construct_invoke_stub_deopt_frame(
        this: *mut Self,
        unit: *const MaglevCompilationUnit,
        source_position: SourcePosition,
        receiver: *mut ValueNode,
        context: *mut ValueNode,
        parent: *mut DeoptFrame,
    ) -> *mut ConstructInvokeStubDeoptFrame {
        let memory = Self::allocate(this, size_of::<ConstructInvokeStubDeoptFrame>());
        let p = memory as *mut ConstructInvokeStubDeoptFrame;
        ConstructInvokeStubDeoptFrame::construct(p, unit, source_position, receiver, context, parent);
        p
    }

    #[inline]
    pub unsafe fn make_graph_maglev_compilation_info(
        this: *mut Self,
        info: *mut MaglevCompilationInfo,
    ) -> *mut maglev_graph::Graph {
        let memory = Self::allocate(this, size_of::<maglev_graph::Graph>());
        let p = memory as *mut maglev_graph::Graph;
        maglev_graph::Graph::construct(p, info);
        p
    }

    #[inline]
    pub unsafe fn make_inlined_arguments_deopt_frame(
        this: *mut Self,
        unit: *const MaglevCompilationUnit,
        bytecode_position: BytecodeOffset,
        closure: *mut ValueNode,
        arguments: Vector<*mut ValueNode>,
        parent: *mut DeoptFrame,
    ) -> *mut InlinedArgumentsDeoptFrame {
        let memory = Self::allocate(this, size_of::<InlinedArgumentsDeoptFrame>());
        let p = memory as *mut InlinedArgumentsDeoptFrame;
        InlinedArgumentsDeoptFrame::construct(p, unit, bytecode_position, closure, arguments, parent);
        p
    }

    #[inline]
    pub unsafe fn make_interpreted_deopt_frame(
        this: *mut Self,
        unit: *const MaglevCompilationUnit,
        frame_state: *mut CompactInterpreterFrameState,
        closure: *mut ValueNode,
        last_vo: *mut maglev_ir::VirtualObject,
        bytecode_position: BytecodeOffset,
        source_position: SourcePosition,
        parent: *mut DeoptFrame,
    ) -> *mut InterpretedDeoptFrame {
        let memory = Self::allocate(this, size_of::<InterpretedDeoptFrame>());
        let p = memory as *mut InterpretedDeoptFrame;
        InterpretedDeoptFrame::construct(
            p,
            unit,
            frame_state,
            closure,
            last_vo,
            bytecode_position,
            source_position,
            parent,
        );
        p
    }

    #[inline]
    pub unsafe fn make_loop_effects(this: *mut Self, loop_header: i32, zone: *mut Self) -> *mut LoopEffects {
        let memory = Self::allocate(this, size_of::<LoopEffects>());
        let p = memory as *mut LoopEffects;
        LoopEffects::construct(p, loop_header, zone);
        p
    }

    #[inline]
    pub unsafe fn make_loop_merge_point_interpreter_frame_state(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        merge_offset: i32,
        predecessor_count: i32,
        predecessors_so_far: i32,
        predecessors: *mut *mut maglev_basic_block::BasicBlock,
        liveness: *const BytecodeLivenessState,
    ) -> *mut LoopMergePointInterpreterFrameState {
        let memory = Self::allocate(this, size_of::<LoopMergePointInterpreterFrameState>());
        let p = memory as *mut LoopMergePointInterpreterFrameState;
        LoopMergePointInterpreterFrameState::construct(
            p,
            info,
            merge_offset,
            predecessor_count,
            predecessors_so_far,
            predecessors,
            liveness,
        );
        p
    }

    #[inline]
    pub unsafe fn make_with_args_maglev_caller_details(
        this: *mut Self,
        args: *const Vector<*mut ValueNode>,
        args_2: *mut *mut DeoptFrame,
        args_3: *mut unique_ptr<KnownNodeAspects, KnownNodeAspectsDeleter>,
        args_4: *mut *mut LoopEffects,
        args_5: *mut ZoneUnorderedMap<TupleValueNode, *mut maglev_ir::Node, hash<TupleValueNode>>,
        args_6: *mut CatchBlockDetails,
        args_7: *mut i32,
        args_8: *mut i32,
        args_9: *mut bool,
        args_10: *mut bool,
        args_11: *mut f32,
        args_12: *mut *mut InliningTreeDebugInfo,
    ) -> *mut MaglevCallerDetails {
        let memory = Self::allocate(this, size_of::<MaglevCallerDetails>());
        let p = memory as *mut MaglevCallerDetails;
        (*p).arguments = *args;
        (*p).deopt_frame = *args_2;
        (*p).known_node_aspects = unique_ptr::<KnownNodeAspects, KnownNodeAspectsDeleter>::new_move(args_3);
        (*p).loop_effects = *args_4;
        <ZoneUnorderedMap<TupleValueNode, *mut maglev_ir::Node, hash<TupleValueNode>>>::construct_copy(
            &raw mut (*p).unobserved_context_slot_stores,
            args_5,
        );
        (*p).catch_block = *args_6;
        (*p).loop_depth = *args_7;
        (*p).peeled_iteration_count = *args_8;
        (*p).is_eager_inline = *args_9;
        (*p).is_small_function = *args_10;
        (*p).call_frequency = *args_11;
        (*p).parent_inlining_tree_debug_info = *args_12;
        p
    }

    #[inline]
    pub unsafe fn make_maglev_compilation_unit_i32(
        this: *mut Self,
        info: *mut MaglevCompilationInfo,
        caller: *const MaglevCompilationUnit,
        register_count: i32,
        parameter_count: u16,
        max_arguments: u16,
    ) -> *mut MaglevCompilationUnit {
        let memory = Self::allocate(this, size_of::<MaglevCompilationUnit>());
        let p = memory as *mut MaglevCompilationUnit;
        MaglevCompilationUnit::construct_with_caller(p, info, caller, register_count, parameter_count, max_arguments);
        p
    }

    #[inline]
    pub unsafe fn make_maglev_compilation_unit_shared_function_info_ref(
        this: *mut Self,
        info: *mut MaglevCompilationInfo,
        caller: *const MaglevCompilationUnit,
        shared_function_info: SharedFunctionInfoRef,
        feedback_cell: FeedbackCellRef,
        context: *mut ValueNode,
        function: *mut ValueNode,
        bytecode: OptionalBytecodeArrayRef,
    ) -> *mut MaglevCompilationUnit {
        let memory = Self::allocate(this, size_of::<MaglevCompilationUnit>());
        let p = memory as *mut MaglevCompilationUnit;
        MaglevCompilationUnit::construct_with_caller_and_shared_function_info(
            p,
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
    pub unsafe fn make_maglev_compilation_unit(
        this: *mut Self,
        info: *mut MaglevCompilationInfo,
        function: DirectHandle<JSFunction>,
    ) -> *mut MaglevCompilationUnit {
        let memory = Self::allocate(this, size_of::<MaglevCompilationUnit>());
        let p = memory as *mut MaglevCompilationUnit;
        MaglevCompilationUnit::construct(p, info, function);
        p
    }

    #[inline]
    pub unsafe fn make_maglev_compilation_unit_shared_function_info(
        this: *mut Self,
        info: *mut MaglevCompilationInfo,
        function: DirectHandle<JSFunction>,
        shared_function_info: Handle<SharedFunctionInfo>,
        bytecode: Handle<BytecodeArray>,
    ) -> *mut MaglevCompilationUnit {
        let memory = Self::allocate(this, size_of::<MaglevCompilationUnit>());
        let p = memory as *mut MaglevCompilationUnit;
        MaglevCompilationUnit::construct_with_shared_function_info(p, info, function, shared_function_info, bytecode);
        p
    }

    #[inline]
    pub unsafe fn make_merge_point_interpreter_frame_state(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        merge_offset: i32,
        predecessor_count: i32,
        predecessors_so_far: i32,
        predecessors: *mut *mut maglev_basic_block::BasicBlock,
        type_: BasicBlockType,
        liveness: *const BytecodeLivenessState,
        context_scope_info: ContextScopeInfo,
    ) -> *mut MergePointInterpreterFrameState {
        let memory = Self::allocate(this, size_of::<MergePointInterpreterFrameState>());
        let p = memory as *mut MergePointInterpreterFrameState;
        MergePointInterpreterFrameState::construct(
            p,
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
    pub unsafe fn make_regalloc_value_node_info(
        this: *mut Self,
        zone: *mut Self,
        input_count: i32,
        representation: MachineRepresentation,
    ) -> *mut RegallocValueNodeInfo {
        let memory = Self::allocate(this, size_of::<RegallocValueNodeInfo>());
        let p = memory as *mut RegallocValueNodeInfo;
        RegallocValueNodeInfo::construct(p, zone, input_count, representation);
        p
    }

    #[inline]
    pub unsafe fn make_action_node(
        this: *mut Self,
        action_type: ActionType,
        on_success: *mut regexp_nodes::Node,
        flags: Flags<i32, i32, i32>,
        from: i32,
        to: i32,
        value: i32,
    ) -> *mut ActionNode {
        let memory = Self::allocate(this, size_of::<ActionNode>());
        let p = memory as *mut ActionNode;
        ActionNode::construct(p, action_type, on_success, flags, from, to, value);
        p
    }

    #[inline]
    pub unsafe fn make_alternative(this: *mut Self, nodes: *mut ZoneList<*mut Tree>) -> *mut Alternative {
        let memory = Self::allocate(this, size_of::<Alternative>());
        let p = memory as *mut Alternative;
        Alternative::construct(p, nodes);
        p
    }

    #[inline]
    pub unsafe fn make_boyer_moore_lookahead(
        this: *mut Self,
        length: i32,
        compiler: *mut Compiler,
        zone: *mut Self,
    ) -> *mut BoyerMooreLookahead {
        let memory = Self::allocate(this, size_of::<BoyerMooreLookahead>());
        let p = memory as *mut BoyerMooreLookahead;
        BoyerMooreLookahead::construct(p, length, compiler, zone);
        p
    }

    #[inline]
    pub unsafe fn make_class_ranges(
        this: *mut Self,
        zone: *mut Self,
        ranges: *mut ZoneList<CharacterRange>,
        class_ranges_flags: Flags<u32, u32, u32>,
    ) -> *mut ClassRanges {
        let memory = Self::allocate(this, size_of::<ClassRanges>());
        let p = memory as *mut ClassRanges;
        ClassRanges::construct(p, zone, ranges, class_ranges_flags);
        p
    }

    #[inline]
    pub unsafe fn make_class_set_expression(
        this: *mut Self,
        op: OperationType,
        is_negated: bool,
        may_contain_strings: bool,
        operands: *mut ZoneList<*mut Tree>,
    ) -> *mut ClassSetExpression {
        let memory = Self::allocate(this, size_of::<ClassSetExpression>());
        let p = memory as *mut ClassSetExpression;
        ClassSetExpression::construct(p, op, is_negated, may_contain_strings, operands);
        p
    }

    #[inline]
    pub unsafe fn make_class_set_operand(
        this: *mut Self,
        ranges: *mut ZoneList<CharacterRange>,
        strings: *mut CharacterClassStrings,
    ) -> *mut ClassSetOperand {
        let memory = Self::allocate(this, size_of::<ClassSetOperand>());
        let p = memory as *mut ClassSetOperand;
        ClassSetOperand::construct(p, ranges, strings);
        p
    }

    #[inline]
    pub unsafe fn make_disjunction(this: *mut Self, alternatives: *mut ZoneList<*mut Tree>) -> *mut Disjunction {
        let memory = Self::allocate(this, size_of::<Disjunction>());
        let p = memory as *mut Disjunction;
        Disjunction::construct(p, alternatives);
        p
    }

    #[inline]
    pub unsafe fn make_end_node(
        this: *mut Self,
        action: EndNodeAction,
        flags: Flags<i32, i32, i32>,
        zone: *mut Self,
    ) -> *mut EndNode {
        let memory = Self::allocate(this, size_of::<EndNode>());
        let p = memory as *mut EndNode;
        EndNode::construct(p, action, flags, zone);
        p
    }

    #[inline]
    pub unsafe fn make_negative_lookaround_choice_node(
        this: *mut Self,
        this_must_fail: GuardedAlternative,
        then_do_this: GuardedAlternative,
        flags: Flags<i32, i32, i32>,
        zone: *mut Self,
    ) -> *mut NegativeLookaroundChoiceNode {
        let memory = Self::allocate(this, size_of::<NegativeLookaroundChoiceNode>());
        let p = memory as *mut NegativeLookaroundChoiceNode;
        NegativeLookaroundChoiceNode::construct(p, this_must_fail, then_do_this, flags, zone);
        p
    }

    #[inline]
    pub unsafe fn make_text_node(
        this: *mut Self,
        that: *mut ClassRanges,
        read_backward: bool,
        on_success: *mut regexp_nodes::Node,
        flags: Flags<i32, i32, i32>,
    ) -> *mut TextNode {
        let memory = Self::allocate(this, size_of::<TextNode>());
        let p = memory as *mut TextNode;
        TextNode::construct(p, that, read_backward, on_success, flags);
        p
    }

    #[inline]
    pub unsafe fn make_canonical_sig(
        this: *mut Self,
        return_count: usize,
        parameter_count: usize,
        reps: *const CanonicalValueType,
        index: CanonicalTypeIndex,
    ) -> *mut CanonicalSig {
        let memory = Self::allocate(this, size_of::<CanonicalSig>());
        let p = memory as *mut CanonicalSig;
        CanonicalSig::construct(p, return_count, parameter_count, reps, index);
        p
    }

    #[inline]
    pub unsafe fn make_inlining_tree(
        this: *mut Self,
        shared: *mut InliningTreeData,
        function_index: u32,
        relative_call_count: f64,
        wire_byte_size: i32,
        caller_index: u32,
        feedback_slot: i32,
        the_case: i32,
        depth: u32,
    ) -> *mut InliningTree {
        let memory = Self::allocate(this, size_of::<InliningTree>());
        let p = memory as *mut InliningTree;
        InliningTree::construct(
            p,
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
    pub unsafe fn make_wasm_function_builder(
        this: *mut Self,
        builder: *mut WasmModuleBuilder,
    ) -> *mut WasmFunctionBuilder {
        let memory = Self::allocate(this, size_of::<WasmFunctionBuilder>());
        let p = memory as *mut WasmFunctionBuilder;
        WasmFunctionBuilder::construct(p, builder);
        p
    }

    #[inline]
    pub unsafe fn new_vector_less_equal_constraint(
        this: *mut Self,
        length: usize,
    ) -> Vector<ThreadedListBase<LessEqualConstraint, ThreadedListTraits<LessEqualConstraint>>> {
        let new_array = Self::allocate_array::<
            ThreadedListBase<LessEqualConstraint, ThreadedListTraits<LessEqualConstraint>>,
        >(this, length);
        memory::uninitialized_value_construct_n(new_array, length);
        Vector::with_data(new_array, length)
    }

    /// Allocates a Vector with 'length' elements and initializes them with
    /// 'value'.
    #[inline]
    pub unsafe fn new_vector_with_value(
        this: *mut Self,
        length: usize,
        value: NodeRangesBlockState,
    ) -> Vector<NodeRangesBlockState> {
        let new_array = Self::allocate_array_2::<NodeRangesBlockState>(this, length);
        uninitialized_fill_n::<NodeRangesBlockState, usize>(new_array, length, &raw const value);
        Vector::with_data(new_array, length)
    }

    #[inline]
    pub unsafe fn clone_vector_frame_state_data_instr(
        this: *mut Self,
        v: Vector<FrameStateDataInstr>,
    ) -> Vector<FrameStateDataInstr> {
        let new_array = Self::allocate_array_2::<FrameStateDataInstr>(this, v.size());
        uninitialized_copy::<*mut FrameStateDataInstr, FrameStateDataInstr>(v.begin(), v.end(), new_array);
        Vector::with_data(new_array, v.size())
    }

    /// Return array of 'length' elements back to Zone. These bytes can be reused
    /// for following allocations.
    ///
    /// When V8_ENABLE_PRECISE_ZONE_STATS is defined, the deallocated bytes are
    /// associated with the provided type_tag type.
    #[inline]
    pub unsafe fn delete_array(this: *mut Self, pointer: *mut *mut Block, length: usize) {}

    #[inline]
    pub unsafe fn segment_bytes_allocated(this: *const Self) -> usize {
        __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::to_usize(
            &raw const (*this).segment_bytes_allocated.base.base,
        )
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> *const i8 { (*this).name }

    /// Returns precise value of used zone memory, allowed to be called only
    /// from thread owning the zone.
    #[inline]
    pub unsafe fn allocation_size(this: *const Self) -> usize {
        let extra: usize = if !(*this).segment_head.is_null() {
            (*this).position.wrapping_sub(Segment::start((*this).segment_head))
        } else {
            0
        };
        __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::to_usize(&raw const (*this).allocation_size.base.base)
            .wrapping_add(extra)
    }

    /// When V8_ENABLE_PRECISE_ZONE_STATS is not defined, returns used zone memory
    /// not including the head segment.
    /// Can be called from threads not owning the zone.
    #[inline]
    pub unsafe fn allocation_size_for_tracing(this: *const Self) -> usize {
        __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::to_usize(&raw const (*this).allocation_size.base.base)
    }

    /// Returns number of bytes freed in this zone via Delete<T>()/DeleteArray<T>()
    /// calls. Returns non-zero values only when V8_ENABLE_PRECISE_ZONE_STATS is
    /// defined.
    #[inline]
    pub unsafe fn freed_size_for_tracing(this: *const Self) -> usize { 0 }

    #[inline]
    pub unsafe fn allocator(this: *const Self) -> *mut AccountingAllocator { (*this).allocator }

    /// All pointers returned from New() are 8-byte aligned.
    /// ASan requires 8-byte alignment. MIPS also requires 8-byte alignment.
    pub const ALIGNMENT_IN_BYTES: usize = 8;

    /// Never allocate segments smaller than this size in bytes.
    pub const MINIMUM_SEGMENT_SIZE: usize = (8 * KB) as usize;

    /// Never allocate segments larger than this size in bytes.
    pub const MAXIMUM_SEGMENT_SIZE: usize = (32 * KB) as usize;

    #[inline(always)]
    pub unsafe fn allocate_unchecked(this: *mut Self, size: usize) -> *mut rt::c_void {
        let result = (*this).position as *mut rt::c_void;
        (*this).position = (*this).position.wrapping_add(size);
        result
    }
}

impl rt::Destroy for Zone {
    #[inline(always)]
    unsafe fn destroy(this: *mut Zone) { Zone::destroy(this) }
}

pub trait ConstructWithZone: Sized {
    unsafe fn construct(this: *mut Self, zone: *mut Zone);
}

pub trait ConstructWithIsolate<IsolateT>: Sized {
    unsafe fn construct(
        this: *mut ClassScope,
        isolate: *mut IsolateT,
        zone: *mut Zone,
        ast_value_factory: *mut AstValueFactory,
        scope_info: Handle<ScopeInfo>,
    );
}

pub trait ConstructWithZoneAndScopeType: Sized {
    unsafe fn construct(
        this: *mut Self,
        zone: *mut Zone,
        scope_type: ScopeType,
        ast_value_factory: *mut AstValueFactory,
        scope_info: Handle<ScopeInfo>,
    );
}

pub trait ConstructWithOther<T>: Sized {
    unsafe fn construct(this: *mut Self, other: T);
}

pub trait ConstructWithGen: Sized {
    unsafe fn construct(this: *mut Self, gen_: *mut CodeGenerator, result: XMMRegister);
}

pub trait ConstructWithCallDescriptor: Sized {
    unsafe fn construct(this: *mut Self, call_descriptor: *const CallDescriptor);
}

pub trait ConstructWithGraph: Sized {
    unsafe fn construct(this: *mut Self, graph: *mut TFGraph);
}

pub trait ConstructWithMutableState<T>: Sized {
    unsafe fn construct(this: *mut Self, mutable_state: T, immutable_state: T);
}

pub trait ConstructWithBroker<T>: Sized {
    unsafe fn construct(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<T>,
        kind: ObjectDataKind,
    );
}

pub trait ConstructWithSlotKind: Sized {
    unsafe fn construct(this: *mut Self, slot_kind: FeedbackSlotKind);
}

pub trait ConstructCopy: Sized {
    unsafe fn construct_copy(this: *mut Self, other: *const Self);
}

pub trait Construct: Sized {
    unsafe fn construct(this: *mut Self);
}

pub trait ConstructWithOpcode<T>: Sized {
    unsafe fn construct(
        this: *mut Self,
        opcode: u16,
        properties: Flags<OperatorProperty, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: T,
    );
}

pub trait ConstructWithOptionalJsObjectRef<T>: Sized {
    unsafe fn construct(this: *mut Self, p1: T, p2: FeedbackSlotKind);
}

pub trait ConstructWithFeedback: Sized {
    unsafe fn construct(this: *mut Self, feedback: FeedbackSource, flags: BytecodeGraphBuilderFlags);
}

pub trait ConstructWithType: Sized {
    unsafe fn construct(this: *mut Self, type_: ValueType);
}

pub trait ConstructWithPreviousState: Sized {
    unsafe fn construct(
        this: *mut Self,
        previous_state: *mut Self,
        group_type: SubexpressionType,
        lookaround_type: LookaroundType,
        disjunction_capture_index: i32,
        capture_name: *const ZoneVector<u16>,
        flags: Flags<i32, i32, i32>,
        zone: *mut Zone,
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
    pub segment_head: *mut Segment,
}

/// Similar to the HandleScope, the ZoneScope defines a region of validity for
/// zone memory. All memory allocated in the given Zone during the scope's
/// lifetime is freed when the scope is destructed, i.e. the Zone is reset to
/// the state it was in when the scope was created.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneScope {
    pub zone: *mut Zone,
    pub snapshot: ZoneSnapshot,
}

impl ZoneScope {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone, snapshot: Zone::snapshot(zone) } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ZoneSnapshot::restore(&raw const (*this).snapshot, (*this).zone); }
}

impl rt::Destroy for ZoneScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneScope) { ZoneScope::destroy(this) }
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
    pub unsafe fn operator_delete(p1: *mut rt::c_void, p2: usize) { unreachable!() }
}

/// The ZoneAllocationPolicy is used to specialize generic data
/// structures to allocate themselves and their elements in the Zone.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocationPolicy {
    pub zone: *mut Zone,
}

impl ZoneAllocationPolicy {
    /// Creates unusable allocation policy.
    #[inline]
    pub unsafe fn new() -> Self { Self { zone: std::ptr::null_mut::<Zone>() } }

    #[inline]
    pub unsafe fn with_zone(zone: *mut Zone) -> Self { Self { zone } }

    #[inline(always)]
    pub unsafe fn allocate_array<T: Copy>(this: *mut Self, length: usize) -> *mut T {
        Zone::allocate_array::<T>((*this).zone(), length)
    }

    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone }
}

impl<T: Copy> AllocateArray<T> for ZoneAllocationPolicy {
    #[inline(always)]
    unsafe fn allocate_array(this: *mut Self, length: usize) -> *mut T {
        ZoneAllocationPolicy::allocate_array::<T>(this, length)
    }
}

pub const A_SAN_REDZONE_BYTES: usize = 0;

impl Zone {
    pub unsafe fn construct(this: *mut Self, allocator: *mut AccountingAllocator, name: *const i8) {
        (*this).allocation_size = atomic::<usize, AtomicBaseTrue<usize>>::from_d(0);
        (*this).segment_bytes_allocated = atomic::<usize, AtomicBaseTrue<usize>>::from_d(0);
        (*this).position = 0;
        (*this).limit = 0;
        (*this).allocator = allocator;
        (*this).segment_head = std::ptr::null_mut::<Segment>();
        (*this).name = name;
        (*this).sealed = false;
        AccountingAllocator::trace_zone_creation((*this).allocator, this);
    }

    pub unsafe fn destroy(this: *mut Self) { Self::delete_all(this); }
}

rt::forward!(Zone as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl Zone {
    pub unsafe fn asan_new(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        check!(!(*this).sealed, c"!sealed_");
        // Round up the requested size to fit the alignment.
        size = round_up_usize(size, Self::ALIGNMENT_IN_BYTES as isize);
        // Check if the requested size is available without expanding.
        let size_with_redzone = size + A_SAN_REDZONE_BYTES;
        if size_with_redzone > (*this).limit.wrapping_sub((*this).position) {
            Self::expand(this, size_with_redzone);
        }
        let result = (*this).position;
        (*this).position = (*this).position.wrapping_add(size_with_redzone);
        // Check that the result has the proper alignment and return it.
        result as *mut rt::c_void
    }

    /// Allows the zone to be safely reused. Releases the memory except for the
    /// last page, and fires zone destruction and creation events for the
    /// accounting allocator.
    pub unsafe fn reset(this: *mut Self) {
        if (*this).segment_head.is_null() {
            return;
        }
        let keep = (*this).segment_head;
        (*this).segment_head = Segment::next((*this).segment_head);
        if !(*this).segment_head.is_null() {
            // Reset the position to the end of the new head, and uncommit its
            // allocation size (which will be re-committed in delete_all).
            (*this).position = Segment::end((*this).segment_head);
            AtomicBaseTrue::<usize>::sub_assign(
                &raw mut (*this).allocation_size.base,
                Segment::end((*this).segment_head).wrapping_sub(Segment::start((*this).segment_head)),
            );
        }
        Segment::set_next(keep, std::ptr::null_mut::<Segment>());
        Self::delete_all(this);
        AccountingAllocator::trace_zone_creation((*this).allocator, this);
        // Un-poison the kept segment content so we can zap and reuse it.
        Segment::zap_contents(keep);
        (*this).segment_head = keep;
        (*this).position = round_up_usize(Segment::start(keep), Self::ALIGNMENT_IN_BYTES as isize);
        (*this).limit = Segment::end(keep);
    }

    pub unsafe fn snapshot(this: *const Self) -> ZoneSnapshot {
        rt::local!(v = ZoneSnapshot::construct(this));
        *v
    }

    /// Deletes all objects and free all memory allocated in the Zone.
    pub unsafe fn delete_all(this: *mut Self) {
        let mut current = (*this).segment_head;
        if !current.is_null() {
            // Commit the allocation_size of segment_head and disconnect the segments
            // list from the zone in order to ensure that tracing accounting allocator
            // will observe value including memory from the head segment.
            atomic::<usize, AtomicBaseTrue<usize>>::assign(
                &raw mut (*this).allocation_size,
                Self::allocation_size(this),
            );
            (*this).segment_head = std::ptr::null_mut::<Segment>();
        }
        AccountingAllocator::trace_zone_destruction((*this).allocator, this);
        // Traverse the chained list of segments and return them all to the allocator.
        while !current.is_null() {
            let next = Segment::next(current);
            AtomicBaseTrue::<usize>::sub_assign(
                &raw mut (*this).segment_bytes_allocated.base,
                Segment::total_size(current),
            );
            Self::release_segment(this, current);
            current = next;
        }
        (*this).limit = 0;
        (*this).position = 0;
        atomic::<usize, AtomicBaseTrue<usize>>::assign(&raw mut (*this).allocation_size, 0);
    }

    /// Releases the current segment without performing any local bookkeeping
    /// (e.g. tracking allocated bytes, maintaining linked lists, etc).
    pub unsafe fn release_segment(this: *mut Self, segment: *mut Segment) {
        // Un-poison the segment content so we can reuse or zap it later.
        AccountingAllocator::return_segment((*this).allocator, segment);
    }

    /// Expand the Zone to hold at least 'size' more bytes.
    /// Should only be called if there is not enough room in the Zone already.
    #[inline(never)]
    pub unsafe fn expand(this: *mut Self, size: usize) {
        // Make sure the requested size is already properly aligned and that
        // there isn't enough room in the Zone to satisfy the request.
        // Compute the new segment size. We use a 'high water mark'
        // strategy, where we increase the segment size every time we expand
        // except that we employ a maximum segment size when we delete. This
        // is to avoid excessive malloc() and free() overhead.
        //
        // TODO(409953791): This can be simplified when using the page pool for
        // managing zone memory as it works with equal-sized segments.
        let head = (*this).segment_head;
        let old_size: usize = if !head.is_null() { Segment::total_size(head) } else { 0 };
        let new_size_no_overhead = size.wrapping_add(old_size << 1);
        let mut new_size = SEGMENT_OVERHEAD.wrapping_add(new_size_no_overhead);
        let min_new_size = SEGMENT_OVERHEAD.wrapping_add(size);
        // Guard against integer overflow.
        if new_size_no_overhead < size || new_size < SEGMENT_OVERHEAD {
            V8::fatal_process_out_of_memory(std::ptr::null_mut::<Isolate>(), c"Zone".as_ptr(), NO_OOM_DETAILS.p());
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
            V8::fatal_process_out_of_memory(std::ptr::null_mut::<Isolate>(), c"Zone".as_ptr(), NO_OOM_DETAILS.p());
        }
        let segment = AccountingAllocator::allocate_segment((*this).allocator, new_size);
        if segment.is_null() {
            V8::fatal_process_out_of_memory(std::ptr::null_mut::<Isolate>(), c"Zone".as_ptr(), NO_OOM_DETAILS.p());
        }
        AtomicBaseTrue::<usize>::add_assign(
            &raw mut (*this).segment_bytes_allocated.base,
            Segment::total_size(segment),
        );
        Segment::set_zone(segment, this);
        Segment::set_next(segment, (*this).segment_head);
        // Commit the allocation_size of segment_head if any, in order to ensure
        // that tracing accounting allocator will observe value including memory
        // from the previous head segment.
        atomic::<usize, AtomicBaseTrue<usize>>::assign(&raw mut (*this).allocation_size, Self::allocation_size(this));
        (*this).segment_head = segment;
        AccountingAllocator::trace_allocate_segment((*this).allocator, segment);
        // Recompute 'top' and 'limit' based on the new segment.
        (*this).position = round_up_usize(Segment::start(segment), Self::ALIGNMENT_IN_BYTES as isize);
        (*this).limit = Segment::end(segment);
    }
}

pub const SEGMENT_OVERHEAD: usize = size_of::<Segment>() + Zone::ALIGNMENT_IN_BYTES;

impl Zone {
    #[inline(never)]
    pub unsafe fn expand_and_allocate(this: *mut Self, size: usize) -> *mut rt::c_void {
        Self::expand(this, size);
        Self::allocate_unchecked(this, size)
    }
}

impl ZoneSnapshot {
    pub unsafe fn construct(this: *mut Self, zone: *const Zone) {
        (*this).allocation_size = __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::to_usize(
            &raw const (*zone).allocation_size.base.base,
        );
        (*this).segment_bytes_allocated = __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::to_usize(
            &raw const (*zone).segment_bytes_allocated.base.base,
        );
        (*this).position = (*zone).position;
        (*this).limit = (*zone).limit;
        (*this).segment_head = (*zone).segment_head;
    }

    /// Reset the `Zone` from which this snapshot was taken to the state stored in
    /// this snapshot.
    pub unsafe fn restore(this: *const Self, zone: *mut Zone) {
        // Release segments up to the stored segment_head.
        let mut current = (*zone).segment_head;
        while current != (*this).segment_head {
            // If this check failed, then either you passed a wrong zone, or the zone
            // was reset to an earlier snapshot already. We cannot move forward again.
            check_not_null!(current, c"(current) != nullptr");
            let next = Segment::next(current);
            Zone::release_segment(zone, current);
            current = next;
        }
        // Un-poison the trailing segment content so we can reuse or zap it later.
        if !(*this).segment_head.is_null() {
            let start = (*this).position as *mut rt::c_void;
            Segment::end(current).wrapping_sub(start as usize);
        }
        // Reset the Zone to the stored state.
        atomic::<usize, AtomicBaseTrue<usize>>::assign(&raw mut (*zone).allocation_size, (*this).allocation_size);
        atomic::<usize, AtomicBaseTrue<usize>>::assign(
            &raw mut (*zone).segment_bytes_allocated,
            (*this).segment_bytes_allocated,
        );
        (*zone).position = (*this).position;
        (*zone).limit = (*this).limit;
        (*zone).segment_head = (*this).segment_head;
    }
}
