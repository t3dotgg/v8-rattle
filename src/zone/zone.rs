// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/zone.cc, src/zone/zone.h

use crate::include::v8_internal::{KB, TagRange};
use crate::lib::__atomic::atomic::{__Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, __atomic_base_usize_0};
use crate::lib::__functional::operations::__Cr_equal_to_7c429;
use crate::lib::__memory::uninitialized_algorithms::{
    __Cr_uninitialized_copy_T_T_T_71_3a0d7, __Cr_uninitialized_copy_T_T_T_71_e50c7,
    __Cr_uninitialized_value_construct_n_Entry_ptr_usize_232_69b79,
    __Cr_uninitialized_value_construct_n_Entry_ptr_usize_232_76667, uninitialized_fill_n_usize,
};
use crate::lib::__memory::unique_ptr::__Cr_unique_ptr_3dab3;
use crate::lib::__vector::vector::vector_void_ptr;
use crate::src::ast::ast::{
    ArrayLiteral, Assignment, AstNode_NodeType, AutoAccessorInfo, BinaryOperation, Call, CallNew,
    Call_TaggedTemplateTag, CaseClause, ClassLiteral, ClassLiteralProperty, ClassLiteralProperty_Kind,
    CompoundAssignment, Expression, FunctionLiteral, FunctionLiteral_EagerCompileHint, FunctionLiteral_ParameterFlag,
    ObjectLiteral, ObjectLiteralProperty, ObjectLiteralProperty_Kind, Statement, VariableProxy,
};
use crate::src::ast::ast_source_ranges::SourceRangeMap;
use crate::src::ast::ast_value_factory::{AstConsString, AstRawString, AstValueFactory};
use crate::src::ast::modules::SourceTextModuleDescriptor;
use crate::src::ast::scopes::{ClassScope, ClassScope_RareData, DeclarationScope, ModuleScope, Scope};
use crate::src::ast::variables::Variable;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::flags::Flags;
use crate::src::base::hashing::hash;
use crate::src::base::logging::{CmpLTImpl_usize_usize, V8_Fatal};
use crate::src::base::macros::RoundUp_usize;
use crate::src::base::threaded_list::ThreadedListBase_LessEqualConstraint_EmptyBase;
use crate::src::base::vector::{Vector_HAMT_ValueNode_ptr_Range, base_Vector_02473, base_Vector_d161b};
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::linkage_location::LinkageLocation;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::register_configuration::RegisterConfiguration;
use crate::src::codegen::reglist_base::RegListBase;
use crate::src::codegen::signature::Signature;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::codegen::x64::assembler_x64::Operand;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::common::globals::{
    BranchHint, CallFeedbackContent, CreateArgumentsType, ExternalArrayType, MaybeAssignedFlag, REPLMode, ScopeType,
    SpeculationMode, StubCallMode, TypeOfFeedback_Result_,
};
use crate::src::compiler::backend::code_generator::CodeGenerator;
use crate::src::compiler::backend::instruction::{
    FrameStateDescriptor, Instruction, InstructionBlock, InstructionOperand, InstructionSequence,
    JSToWasmFrameStateDescriptor, PhiInstruction, RpoNumber,
};
use crate::src::compiler::backend::instruction_codes::RecordWriteMode;
use crate::src::compiler::backend::instruction_scheduler::{
    ArchInstResource, InstructionScheduler, InstructionScheduler_ScheduleGraphNode,
};
use crate::src::compiler::backend::instruction_selector_impl::CompareChainNode;
use crate::src::compiler::backend::register_allocator::{
    LifetimePosition, LiveRange, RegisterAllocationData, RegisterAllocationData_PhiMapValue, SpillRange,
    TopLevelLiveRange, UsePosition, UsePositionHintType,
};
use crate::src::compiler::backend::register_allocator_verifier::{
    BlockAssessments, PendingAssessment, RegisterAllocatorVerifier, RegisterAllocatorVerifier_DelayedAssessments,
};
use crate::src::compiler::backend::x64::code_generator_x64::{
    OutOfLineLoadFloat32NaN, OutOfLineLoadFloat64NaN, OutOfLineRecordWrite, OutOfLineTruncateDoubleToI,
    OutOfLineVerifySkippedTrustedWriteBarrier, OutOfLineVerifySkippedWriteBarrier, WasmOutOfLineTrap,
};
use crate::src::compiler::backend::x64::unwinding_info_writer_x64::UnwindingInfoWriter;
use crate::src::compiler::bytecode_analysis::LoopInfo;
use crate::src::compiler::bytecode_graph_builder::BytecodeGraphBuilder_Environment;
use crate::src::compiler::bytecode_liveness_map::BytecodeLivenessState;
use crate::src::compiler::common_operator::{
    AssertParameters, CommonOperatorBuilder, CommonOperatorBuilder_Call_CallOperator,
    CommonOperatorBuilder_TailCall_TailCallOperator, DeoptimizeParameters, ExitMachineGraphParameters,
    IfValueParameters, LoadTrustedPointerOperator, ObjectStateInfo, ParameterInfo, RelocatablePtrConstantInfo,
    SLVerifierHintParameters, SelectParameters, SparseInputMask, TrapId, TypedObjectStateInfo, TypedStateValueInfo,
};
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::control_equivalence::ControlEquivalence_NodeData;
use crate::src::compiler::csa_load_elimination::{CsaLoadElimination_AbstractState, CsaLoadElimination_HalfState};
use crate::src::compiler::escape_analysis::{EffectGraphReducer, EscapeAnalysisTracker, VariableTracker, VirtualObject};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::frame::Frame;
use crate::src::compiler::frame_states::{FrameStateInfo, FrameStateType, OutputFrameStateCombine};
use crate::src::compiler::globals::StackCheckKind;
use crate::src::compiler::heap_refs::{
    AllocationSiteRef, BigIntData, BytecodeArrayRef, ContextRef, FeedbackCellRef, FixedArrayBaseData, FixedArrayData,
    FunctionTemplateInfoRef, HeapObjectData, HeapObjectRef, JSArrayData, JSArrayRef, JSBoundFunctionData,
    JSDataViewData, JSFunctionData, JSFunctionRef, JSFunctionWithPrototypeData, JSFunctionWithoutPrototypeData,
    JSGlobalObjectData, JSGlobalProxyData, JSObjectData, JSObjectRef, JSPrimitiveWrapperData, JSProxyData,
    JSReceiverData, JSTypedArrayData, MapData, MapRef, NameRef, ObjectData, ObjectDataKind, ObjectRef, OptionalRef,
    PropertyCellData, PropertyCellRef, RegExpBoilerplateDescriptionRef, ScopeInfoRef, ScriptContextTableData,
    SharedFunctionInfoRef, WeakHomomorphicFixedArrayRef,
};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::js_operator::{
    CallForwardVarargsParameters, CallParameters, CallRuntimeParameters, CloneObjectParameters,
    ConstructForwardVarargsParameters, ConstructParameters, ContextAccess, CreateArrayIteratorParameters,
    CreateArrayParameters, CreateBoundFunctionParameters, CreateCollectionIteratorParameters,
    CreateFunctionContextParameters, CreateGeneratorObjectParameters, CreateLiteralParameters,
    DefineNamedOwnPropertyParameters, EmbeddedHintParameter, FeedbackParameter, ForInParameters, ForOfNextParameters,
    GetIteratorParameters, GetTemplateObjectParameters, JSOperatorBuilder, JSWasmCallParameters, LoadGlobalParameters,
    NamedAccess, PropertyAccess, SetPrototypePropertiesParameters, StoreGlobalParameters,
};
use crate::src::compiler::linkage::{CallDescriptor, CallDescriptor_Kind};
use crate::src::compiler::load_elimination::{
    LoadElimination_AbstractElements, LoadElimination_AbstractField, LoadElimination_AbstractMaps,
    LoadElimination_AbstractState, LoadElimination_FieldInfo,
};
use crate::src::compiler::loop_analysis::LoopTree;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::machine_operator::{
    AtomicLoadParameters, AtomicStoreParameters, CommentOperator, LoadLaneParameters, MachineOperatorBuilder,
    MachineOperatorBuilder_AlignmentRequirements, MachineOperatorBuilder_Flag,
    MachineOperatorBuilder_LoadStackPointer_LoadStackPointerOperator,
    MachineOperatorBuilder_SetStackPointer_SetStackPointerOperator, S128ImmediateParameter, StackSlotOperator,
    StoreLaneParameters,
};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::{NodeObservation, NodeObserver, ObserveNodeManager};
use crate::src::compiler::node_origin_table::NodeOriginTable;
use crate::src::compiler::operator::{
    Operator, Operator1_304b, Operator1_4b7a, Operator1_5b53, Operator1_6b58, Operator1_AllocateParameters,
    Operator1_AssertParameters, Operator1_AtomicLoadParameters, Operator1_AtomicMemoryOrder,
    Operator1_AtomicStoreParameters, Operator1_BigIntOperationParameters, Operator1_CallForwardVarargsParameters,
    Operator1_CallParameters, Operator1_CallRuntimeParameters, Operator1_CheckFloat64HoleParameters,
    Operator1_CheckHomomorphicParameters, Operator1_CheckIfParameters, Operator1_CheckMapsParameters,
    Operator1_CheckMinusZeroParameters, Operator1_CheckParameters, Operator1_CheckTaggedInputParameters,
    Operator1_CloneObjectParameters, Operator1_ConstructParameters, Operator1_ContextAccess,
    Operator1_CreateArrayIteratorParameters, Operator1_CreateArrayParameters, Operator1_CreateBoundFunctionParameters,
    Operator1_CreateFunctionContextParameters, Operator1_CreateGeneratorObjectParameters,
    Operator1_CreateLiteralParameters, Operator1_DefineNamedOwnPropertyParameters, Operator1_DeoptimizeParameters,
    Operator1_ElementAccess, Operator1_ElementsTransition, Operator1_EmbeddedHintParameter,
    Operator1_ExitMachineGraphParameters, Operator1_ExternalReference, Operator1_FastApiCallParameters,
    Operator1_FeedbackParameter, Operator1_FeedbackSource, Operator1_FieldAccess, Operator1_Float64,
    Operator1_ForInParameters, Operator1_ForOfNextParameters, Operator1_FrameStateInfo,
    Operator1_GetIteratorParameters, Operator1_GetTemplateObjectParameters, Operator1_GrowFastElementsParameters,
    Operator1_Handle_FeedbackCell, Operator1_Handle_HeapObject, Operator1_IfValueParameters,
    Operator1_JSWasmCallParameters, Operator1_LoadDictionaryFieldParameters, Operator1_LoadGlobalParameters,
    Operator1_LoadLaneParameters, Operator1_NamedAccess, Operator1_NewArgumentsElementsParameters,
    Operator1_NumberOperationParameters, Operator1_ObjectAccess, Operator1_ObjectStateInfo, Operator1_ParameterInfo,
    Operator1_PropertyAccess, Operator1_RelocatablePtrConstantInfo, Operator1_S128ImmediateParameter,
    Operator1_SLVerifierHintParameters, Operator1_ScopeInfoRef, Operator1_SelectParameters,
    Operator1_SetPrototypePropertiesParameters, Operator1_SharedFunctionInfoRef, Operator1_SparseInputMask,
    Operator1_SpeculativeBigIntAsNParameters, Operator1_StoreGlobalParameters, Operator1_StoreLaneParameters,
    Operator1_Type, Operator1_TypedObjectStateInfo, Operator1_TypedStateValueInfo, Operator1_UseInfo,
    Operator1_WasmElementInfo, Operator1_WasmFieldInfo, Operator1_WasmTypeCheckConfig, Operator1_ZoneCompactSet_MapRef,
    Operator1_const_ArrayType_ptr, Operator1_const_i8_ptr, Operator1_f043, Operator1_f154, Operator1_f32,
    Operator1_f64, Operator1_i32, Operator1_isize, Operator1_u32, Operator1_usize,
};
use crate::src::compiler::processed_feedback::{
    BinaryOperationFeedback, CallFeedback, CompareOperationFeedback, ElementAccessFeedback, ForInFeedback,
    GlobalAccessFeedback, HomomorphicPropertyAccessFeedback, InstanceOfFeedback, InsufficientFeedback,
    JumpLoopFeedback, KeyedAccessMode, LiteralFeedback, MegaDOMPropertyAccessFeedback, NamedAccessFeedback,
    ProxyFeedback, RegExpLiteralFeedback, TemplateObjectFeedback, TypeOfOpFeedback,
};
use crate::src::compiler::refs_map::{AddressMatcher, RefsMap};
use crate::src::compiler::schedule::{BasicBlock, BasicBlock_Id, Schedule};
use crate::src::compiler::scheduler::{CFGBuilder, Scheduler, SpecialRPONumberer};
use crate::src::compiler::simplified_lowering_verifier::SimplifiedLoweringVerifier;
use crate::src::compiler::simplified_operator::{
    AllocateParameters, AssertNotNullOperator, BigIntOperationHint, BigIntOperationParameters,
    CheckFloat64HoleParameters, CheckHomomorphicParameters, CheckIfParameters, CheckMapsParameters,
    CheckMinusZeroParameters, CheckParameters, CheckTaggedInputParameters, ElementAccess, ElementsTransition,
    ElementsTransitionWithMultipleSources, FastApiCallParameters, FieldAccess, GrowFastElementsParameters,
    IsNotNullOperator, IsNullOperator, LoadDictionaryFieldParameters, NewArgumentsElementsParameters, NullOperator,
    NumberOperationParameters, ObjectAccess, SimplifiedOperatorBuilder,
    SimplifiedOperatorGlobalCache_CheckBoundsOperator, SimplifiedOperatorGlobalCache_CheckedUint32BoundsOperator,
    SimplifiedOperatorGlobalCache_CheckedUint64BoundsOperator, SpeculativeBigIntAsNParameters,
    TransitionAndStoreElementParameters, TransitionAndStoreNonNumberElementParameters,
    TransitionAndStoreNumberElementParameters, WasmElementInfo, WasmFieldInfo,
};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::{HeapConstantType, Type};
use crate::src::compiler::turboshaft::branch_elimination_reducer::BranchEliminationReducer_KnownCondition;
use crate::src::compiler::turboshaft::graph::{Block, Graph, Graph_Origin};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::layered_hash_map::LayeredHashMap_Entry;
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::{
    StringEscapeAnalysisReducer_6c3f_Deduplicator, StringEscapeAnalysisReducer_6c3f_ElidedStringPart,
};
use crate::src::compiler::turboshaft::use_map::Simd128UseMap;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer_Entry;
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::WasmShuffleAnalyzer;
use crate::src::compiler::use_info::UseInfo;
use crate::src::compiler::wasm_compiler_definitions::WasmTypeCheckConfig;
use crate::src::compiler::wasm_load_elimination::{WasmLoadElimination_AbstractState, WasmLoadElimination_HalfState};
use crate::src::copies::lib::__memory::uninitialized_algorithms::{
    uninitialized_value_construct_n_b39c, uninitialized_value_construct_n_b47f,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::init::v8::{V8, V8_kNoOOMDetails};
use crate::src::interpreter::bytecode_generator::BytecodeGenerator_FeedbackSlotCache;
use crate::src::interpreter::bytecode_label::BytecodeLabels;
use crate::src::interpreter::bytecode_operands::OperandSize;
use crate::src::interpreter::bytecode_register_allocator::BytecodeRegisterAllocator;
use crate::src::interpreter::bytecode_register_optimizer::{
    BytecodeRegisterOptimizer, BytecodeRegisterOptimizer_BytecodeWriter, BytecodeRegisterOptimizer_RegisterInfo,
};
use crate::src::interpreter::constant_array_builder::ConstantArrayBuilder_ConstantArraySlice;
use crate::src::interpreter::prototype_assignment_sequence_builder::ProtoAssignmentSeqBuilder;
use crate::src::maglev::hamt::HAMT;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_compilation_unit::{ContextScopeInfo, MaglevCompilationUnit};
use crate::src::maglev::maglev_graph::InliningTreeDebugInfo;
use crate::src::maglev::maglev_graph_builder::{CatchBlockDetails, MaglevCallSiteInfo, MaglevCallerDetails};
use crate::src::maglev::maglev_interpreter_frame_state::{
    CompactInterpreterFrameState, LoopEffects, LoopMergePointInterpreterFrameState, MergePointInterpreterFrameState,
    MergePointInterpreterFrameState_BasicBlockType, MergePointRegisterState,
};
use crate::src::maglev::maglev_ir::{
    BuiltinContinuationDeoptFrame, CallKnownJSFunction, ConstructInvokeStubDeoptFrame, DeoptFrame,
    InlinedArgumentsDeoptFrame, InterpretedDeoptFrame, ValueNode,
};
use crate::src::maglev::maglev_known_node_aspects::{KnownNodeAspects, KnownNodeAspects_Deleter};
use crate::src::maglev::maglev_range::Range;
use crate::src::maglev::maglev_range_analysis::NodeRanges_BlockState;
use crate::src::maglev::maglev_regalloc_node_info::RegallocValueNodeInfo;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::contexts::ScriptContextTable;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_cell::FeedbackCell;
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
use crate::src::objects::tagged::Tagged_Smi;
use crate::src::objects::type_hints::{BinaryOperationHint, CompareOperationHint, ForInHint};
use crate::src::parsing::import_attributes::ImportAttributes;
use crate::src::parsing::preparse_data::{PreparseDataBuilder, ProducedPreparseData};
use crate::src::parsing::preparse_data_impl::ZonePreparseData;
use crate::src::parsing::token::Token_Value;
use crate::src::regexp::regexp_ast::{
    Alternative, CharacterRange, ClassRanges, ClassSetExpression, ClassSetExpression_OperationType, ClassSetOperand,
    Disjunction, Lookaround_Type, Tree,
};
use crate::src::regexp::regexp_compiler::{BoyerMooreLookahead, Compiler};
use crate::src::regexp::regexp_nodes::{
    ActionNode, ActionNode_ActionType, EndNode, EndNode_Action, GuardedAlternative, NegativeLookaroundChoiceNode,
    TextNode,
};
use crate::src::regexp::regexp_parser::{Builder_0, Builder_1, ParserState, SubexpressionType};
use crate::src::sandbox::code_entrypoint_tag::CodeEntrypointTag;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::utils::bit_vector::BitVector;
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::scoped_list::ScopedList;
use crate::src::utils::utils::BytecodeOffset;
use crate::src::wasm::baseline::liftoff_compiler::{
    LiftoffCompiler_ElseState, LiftoffCompiler_FastPathEndState, LiftoffCompiler_TryInfo,
};
use crate::src::wasm::canonical_types::TypeCanonicalizer_CanonicalTypeVector_Segment;
use crate::src::wasm::inlining_tree::{InliningTree, InliningTree_Data};
use crate::src::wasm::struct_types::ArrayType;
use crate::src::wasm::value_type::{CanonicalSig, CanonicalTypeIndex, CanonicalValueType, ValueType};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_module_builder::{WasmFunctionBuilder, WasmModuleBuilder};
use crate::src::wasm::wasm_objects::WasmInternalFunction;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::src::zone::zone_containers::{
    CharacterClassStrings, ZoneUnorderedMap_tuple_ValueNode_ptr_i32_Node_ptr, ZoneUnorderedSet, ZoneVector,
    ZoneVector_379b, internal_ZoneMap_10317, internal_ZoneMap_b5bd3,
};
use crate::src::zone::zone_list::ZoneList;
use crate::src::zone::zone_segment::Segment;

pub const kASanRedzoneBytes: usize = 0;

impl Zone {
    pub unsafe fn ctor(this: *mut Self, allocator: *mut AccountingAllocator, name: *const i8) {
        (*this).allocation_size_ = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0);
        (*this).segment_bytes_allocated_ =
            __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0);
        (*this).position_ = 0;
        (*this).limit_ = 0;
        (*this).allocator_ = allocator;
        (*this).segment_head_ = std::ptr::null_mut::<Segment>();
        (*this).name_ = name;
        (*this).sealed_ = false;
        AccountingAllocator::TraceZoneCreation((*this).allocator_, this);
    }

    pub unsafe fn dtor(this: *mut Self) { Self::DeleteAll(this); }

    pub unsafe fn AsanNew(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        rt::check!(!(*this).sealed_, V8_Fatal, c"!sealed_");
        // Round up the requested size to fit the alignment.
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        // Check if the requested size is available without expanding.
        let size_with_redzone = size.wrapping_add(kASanRedzoneBytes);
        if size_with_redzone > (*this).limit_.wrapping_sub((*this).position_) {
            Self::Expand(this, size_with_redzone);
        }
        let result = (*this).position_;
        (*this).position_ = (*this).position_.wrapping_add(size_with_redzone);
        // Check that the result has the proper alignment and return it.
        result as *mut rt::c_void
    }

    /// Allows the zone to be safely reused. Releases the memory except for the
    /// last page, and fires zone destruction and creation events for the
    /// accounting allocator.
    pub unsafe fn Reset(this: *mut Self) {
        if (*this).segment_head_.is_null() {
            return;
        }
        let keep = (*this).segment_head_;
        (*this).segment_head_ = Segment::next((*this).segment_head_);
        if !(*this).segment_head_.is_null() {
            // Reset the position to the end of the new head, and uncommit its
            // allocation size (which will be re-committed in DeleteAll).
            (*this).position_ = Segment::end((*this).segment_head_);
            __Cr___atomic_base_b8bb1::<usize>::op_sub_assign(
                &raw mut (*this).allocation_size_.base,
                Segment::end((*this).segment_head_).wrapping_sub(Segment::start((*this).segment_head_)),
            );
        }
        Segment::set_next(keep, std::ptr::null_mut::<Segment>());
        Self::DeleteAll(this);
        AccountingAllocator::TraceZoneCreation((*this).allocator_, this);
        // Un-poison the kept segment content so we can zap and reuse it.
        Segment::ZapContents(keep);
        (*this).segment_head_ = keep;
        (*this).position_ = RoundUp_usize(Segment::start(keep), Self::kAlignmentInBytes as isize);
        (*this).limit_ = Segment::end(keep);
    }

    pub unsafe fn Snapshot(this: *const Self) -> ZoneSnapshot {
        rt::local!(v_1, ZoneSnapshot);
        ZoneSnapshot::ctor(v_1, this);
        *v_1
    }

    /// Deletes all objects and free all memory allocated in the Zone.
    pub unsafe fn DeleteAll(this: *mut Self) {
        let mut current = (*this).segment_head_;
        if !current.is_null() {
            // Commit the allocation_size_ of segment_head_ and disconnect the segments
            // list from the zone in order to ensure that tracing accounting allocator
            // will observe value including memory from the head segment.
            __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::op_assign(
                &raw mut (*this).allocation_size_,
                Self::allocation_size(this),
            );
            (*this).segment_head_ = std::ptr::null_mut::<Segment>();
        }
        AccountingAllocator::TraceZoneDestruction((*this).allocator_, this);
        // Traverse the chained list of segments and return them all to the allocator.
        while !current.is_null() {
            let next = Segment::next(current);
            __Cr___atomic_base_b8bb1::<usize>::op_sub_assign(
                &raw mut (*this).segment_bytes_allocated_.base,
                Segment::total_size(current),
            );
            Self::ReleaseSegment(this, current);
            current = next;
        }
        (*this).limit_ = 0;
        (*this).position_ = 0;
        __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::op_assign(&raw mut (*this).allocation_size_, 0);
    }

    /// Releases the current segment without performing any local bookkeeping
    /// (e.g. tracking allocated bytes, maintaining linked lists, etc).
    pub unsafe fn ReleaseSegment(this: *mut Self, segment: *mut Segment) {
        // Un-poison the segment content so we can reuse or zap it later.
        AccountingAllocator::ReturnSegment((*this).allocator_, segment);
    }

    /// Expand the Zone to hold at least 'size' more bytes.
    /// Should only be called if there is not enough room in the Zone already.
    #[inline(never)]
    pub unsafe fn Expand(this: *mut Self, size: usize) {
        // Make sure the requested size is already properly aligned and that
        // there isn't enough room in the Zone to satisfy the request.
        // Compute the new segment size. We use a 'high water mark'
        // strategy, where we increase the segment size every time we expand
        // except that we employ a maximum segment size when we delete. This
        // is to avoid excessive malloc() and free() overhead.
        //
        // TODO(409953791): This can be simplified when using the page pool for
        // managing zone memory as it works with equal-sized segments.
        let head = (*this).segment_head_;
        let old_size: usize = if !head.is_null() { Segment::total_size(head) } else { 0 };
        let new_size_no_overhead = size.wrapping_add(old_size << 1);
        let mut new_size = Zone_Expand_kSegmentOverhead.wrapping_add(new_size_no_overhead);
        let min_new_size = Zone_Expand_kSegmentOverhead.wrapping_add(size);
        // Guard against integer overflow.
        if new_size_no_overhead < size || new_size < Zone_Expand_kSegmentOverhead {
            V8::FatalProcessOutOfMemory(std::ptr::null_mut::<Isolate>(), c"Zone".as_ptr(), V8_kNoOOMDetails.p());
        }
        if new_size < Self::kMinimumSegmentSize {
            new_size = Self::kMinimumSegmentSize;
        } else if new_size >= Self::kMaximumSegmentSize {
            // Limit the size of new segments to avoid growing the segment size
            // exponentially, thus putting pressure on contiguous virtual address space.
            // All the while making sure to allocate a segment large enough to hold the
            // requested size.
            new_size = min_new_size.max(Self::kMaximumSegmentSize);
        }
        if new_size > 2147483647 {
            V8::FatalProcessOutOfMemory(std::ptr::null_mut::<Isolate>(), c"Zone".as_ptr(), V8_kNoOOMDetails.p());
        }
        let segment = AccountingAllocator::AllocateSegment((*this).allocator_, new_size);
        if segment.is_null() {
            V8::FatalProcessOutOfMemory(std::ptr::null_mut::<Isolate>(), c"Zone".as_ptr(), V8_kNoOOMDetails.p());
        }
        __Cr___atomic_base_b8bb1::<usize>::op_add_assign(
            &raw mut (*this).segment_bytes_allocated_.base,
            Segment::total_size(segment),
        );
        Segment::set_zone(segment, this);
        Segment::set_next(segment, (*this).segment_head_);
        // Commit the allocation_size_ of segment_head_ if any, in order to ensure
        // that tracing accounting allocator will observe value including memory
        // from the previous head segment.
        __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::op_assign(
            &raw mut (*this).allocation_size_,
            Self::allocation_size(this),
        );
        (*this).segment_head_ = segment;
        AccountingAllocator::TraceAllocateSegment((*this).allocator_, segment);
        // Recompute 'top' and 'limit' based on the new segment.
        (*this).position_ = RoundUp_usize(Segment::start(segment), Self::kAlignmentInBytes as isize);
        (*this).limit_ = Segment::end(segment);
    }
}

pub const Zone_Expand_kSegmentOverhead: usize = size_of::<Segment>() + Zone::kAlignmentInBytes;

impl Zone {
    #[inline(never)]
    pub unsafe fn ExpandAndAllocate(this: *mut Self, size: usize) -> *mut rt::c_void {
        Self::Expand(this, size);
        Self::AllocateUnchecked(this, size)
    }
}

impl ZoneSnapshot {
    pub unsafe fn ctor(this: *mut Self, zone: *const Zone) {
        (*this).allocation_size_ = __atomic_base_usize_0::to_usize(&raw const (*zone).allocation_size_.base.base);
        (*this).segment_bytes_allocated_ =
            __atomic_base_usize_0::to_usize(&raw const (*zone).segment_bytes_allocated_.base.base);
        (*this).position_ = (*zone).position_;
        (*this).limit_ = (*zone).limit_;
        (*this).segment_head_ = (*zone).segment_head_;
    }

    /// Reset the `Zone` from which this snapshot was taken to the state stored in
    /// this snapshot.
    pub unsafe fn Restore(this: *const Self, zone: *mut Zone) {
        // Release segments up to the stored segment_head_.
        let mut current = (*zone).segment_head_;
        while current != (*this).segment_head_ {
            // If this check failed, then either you passed a wrong zone, or the zone
            // was reset to an earlier snapshot already. We cannot move forward again.
            rt::check!(!current.is_null(), V8_Fatal, c"(current) != nullptr");
            let next = Segment::next(current);
            Zone::ReleaseSegment(zone, current);
            current = next;
        }
        // Un-poison the trailing segment content so we can reuse or zap it later.
        if !(*this).segment_head_.is_null() {
            let start = (*this).position_ as *mut rt::c_void;
            Segment::end(current).wrapping_sub(start as usize);
        }
        // Reset the Zone to the stored state.
        __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::op_assign(
            &raw mut (*zone).allocation_size_,
            (*this).allocation_size_,
        );
        __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::op_assign(
            &raw mut (*zone).segment_bytes_allocated_,
            (*this).segment_bytes_allocated_,
        );
        (*zone).position_ = (*this).position_;
        (*zone).limit_ = (*this).limit_;
        (*zone).segment_head_ = (*this).segment_head_;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Zone {
    /// The number of bytes allocated in this zone so far.
    pub allocation_size_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    /// The number of bytes allocated in segments.  Note that this number
    /// includes memory allocated from the OS but not yet allocated from
    /// the zone.
    pub segment_bytes_allocated_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    /// The free region in the current (front) segment is represented as
    /// the half-open interval [position, limit). The 'position' variable
    /// is guaranteed to be aligned as dictated by kAlignment.
    pub position_: usize,
    pub limit_: usize,
    pub allocator_: *mut AccountingAllocator,
    pub segment_head_: *mut Segment,
    pub name_: *const i8,
    pub sealed_: bool,
}

impl rt::Destroy for Zone {
    #[inline(always)]
    unsafe fn destroy(this: *mut Zone) { Zone::dtor(this) }
}

impl Zone {
    /// Allocate 'size' bytes of uninitialized memory in the Zone; expands the Zone
    /// by allocating new segments of memory on demand using AccountingAllocator
    /// (see AccountingAllocator::AllocateSegment()).
    ///
    /// When V8_ENABLE_PRECISE_ZONE_STATS is defined, the allocated bytes are
    /// associated with the provided TypeTag type.
    #[inline]
    pub unsafe fn Allocate(this: *mut Self, mut size: usize) -> *mut rt::c_void {
        size = RoundUp_usize(size, Self::kAlignmentInBytes as isize);
        if size > (*this).limit_.wrapping_sub((*this).position_) {
            return Self::ExpandAndAllocate(this, size);
        }
        Self::AllocateUnchecked(this, size)
    }

    /// Allocates memory for T instance and constructs object by calling respective
    /// Args... constructor.
    ///
    /// When V8_ENABLE_PRECISE_ZONE_STATS is defined, the allocated bytes are
    /// associated with the T type.
    #[inline]
    pub unsafe fn internal_New_T_102_41a51<T: Copy>(this: *mut Self, value: T) -> *mut T {
        let memory = Self::Allocate(this, size_of::<T>());
        rt::new_at(memory as *mut T, value)
    }

    #[inline]
    pub unsafe fn internal_New_Zone_ptr_102_e56ef<T: Copy>(
        this: *mut Self,
        zone: *mut Self,
    ) -> *mut internal_ZoneMap_10317<i32, T> {
        let memory = Self::Allocate(this, size_of::<internal_ZoneMap_10317<i32, T>>());
        let p_1 = memory as *mut internal_ZoneMap_10317<i32, T>;
        internal_ZoneMap_10317::<i32, T>::ctor(p_1, zone);
        p_1
    }

    #[inline]
    pub unsafe fn internal_New_Zone_ptr_102_01757<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        zone: *mut Self,
    ) -> *mut internal_ZoneMap_b5bd3<T, U, V> {
        let memory = Self::Allocate(this, size_of::<internal_ZoneMap_b5bd3<T, U, V>>());
        let p_1 = memory as *mut internal_ZoneMap_b5bd3<T, U, V>;
        internal_ZoneMap_b5bd3::<T, U, V>::ctor(p_1, zone);
        p_1
    }

    #[inline]
    pub unsafe fn New_Zone_ptr_usize_102<T: Copy>(
        this: *mut Self,
        zone: *mut Self,
        bucket_count: usize,
    ) -> *mut ZoneUnorderedSet<*mut T, hash<*mut T>, __Cr_equal_to_7c429<*mut T>> {
        let memory =
            Self::Allocate(this, size_of::<ZoneUnorderedSet<*mut T, hash<*mut T>, __Cr_equal_to_7c429<*mut T>>>());
        let p_1 = memory as *mut ZoneUnorderedSet<*mut T, hash<*mut T>, __Cr_equal_to_7c429<*mut T>>;
        ZoneUnorderedSet::<*mut T, hash<*mut T>, __Cr_equal_to_7c429<*mut T>>::ctor(p_1, zone, bucket_count);
        p_1
    }

    #[inline]
    pub unsafe fn internal_New_T_102_d0c89<T: Copy>(this: *mut Self, args: *const T) -> *mut T {
        let memory = Self::Allocate(this, size_of::<T>());
        rt::new_at(memory as *mut T, *args)
    }

    #[inline]
    pub unsafe fn New_MaglevCallerDetails_ref(
        this: *mut Self,
        args: *mut MaglevCallerDetails,
        args_2: *mut *mut CallKnownJSFunction,
        args_3: *mut FeedbackCellRef,
        args_4: *mut f32,
        args_5: *mut i32,
    ) -> *mut MaglevCallSiteInfo {
        let memory = Self::Allocate(this, size_of::<MaglevCallSiteInfo>());
        let p_1 = memory as *mut MaglevCallSiteInfo;
        MaglevCallerDetails::ctor(&raw mut (*p_1).caller_details, args);
        (*p_1).generic_call_node = *args_2;
        (*p_1).feedback_cell = *args_3;
        (*p_1).score = *args_4;
        (*p_1).bytecode_length = *args_5;
        p_1
    }

    /// Allocates uninitialized memory for 'length' number of T instances.
    ///
    /// When V8_ENABLE_PRECISE_ZONE_STATS is defined, the allocated bytes are
    /// associated with the provided TypeTag type. It might be useful to tag
    /// buffer allocations with meaningful names to make buffer allocation sites
    /// distinguishable between each other.
    #[inline]
    pub unsafe fn AllocateArray<T: Copy>(this: *mut Self, length: usize) -> *mut T {
        // Defense-in-depth: ensure that the multiplication does not overflow as
        // that would result in a too-small allocation and (likely) memory
        // corruption afterwards.
        let _cmp = CmpLTImpl_usize_usize(length, usize::MAX / size_of::<T>());
        rt::check!(_cmp, V8_Fatal, c"length < std::numeric_limits<size_t>::max() / sizeof(T)");
        Self::Allocate(this, length.wrapping_mul(size_of::<T>())) as *mut T
    }

    /// Allocates a Vector with 'length' uninitialized entries.
    #[inline]
    pub unsafe fn AllocateVector<T: Copy>(this: *mut Self, length: usize) -> base_Vector_02473<T> {
        let new_array = Self::AllocateArray::<T>(this, length);
        base_Vector_02473::<T>::new_T_usize(new_array, length)
    }

    /// Allocates a Vector with 'length' elements and value-constructs them.
    #[inline]
    pub unsafe fn internal_NewVector_usize_133_108ab<T: Copy>(
        this: *mut Self,
        length: usize,
    ) -> base_Vector_02473<LayeredHashMap_Entry<BranchEliminationReducer_KnownCondition<T>>> {
        let new_array =
            Self::AllocateArray::<LayeredHashMap_Entry<BranchEliminationReducer_KnownCondition<T>>>(this, length);
        __Cr_uninitialized_value_construct_n_Entry_ptr_usize_232_76667::<T>(new_array, length);
        base_Vector_02473::<LayeredHashMap_Entry<BranchEliminationReducer_KnownCondition<T>>>::new_T_usize(
            new_array, length,
        )
    }

    #[inline]
    pub unsafe fn internal_NewVector_usize_133_040bd<T: Copy>(
        this: *mut Self,
        length: usize,
    ) -> base_Vector_02473<ValueNumberingReducer_Entry<T>> {
        let new_array = Self::AllocateArray::<ValueNumberingReducer_Entry<T>>(this, length);
        __Cr_uninitialized_value_construct_n_Entry_ptr_usize_232_69b79::<T>(new_array, length);
        base_Vector_02473::<ValueNumberingReducer_Entry<T>>::new_T_usize(new_array, length)
    }

    #[inline]
    pub unsafe fn internal_CloneVector_T_149_8f0eb<T: Copy>(
        this: *mut Self,
        v: base_Vector_d161b<T>,
    ) -> base_Vector_02473<T> {
        let new_array = Self::AllocateArray::<T>(this, v.size());
        __Cr_uninitialized_copy_T_T_T_71_3a0d7::<T>(v.begin(), v.end(), new_array);
        base_Vector_02473::<T>::new_T_usize(new_array, v.size())
    }

    #[inline]
    pub unsafe fn internal_CloneVector_T_149_dd0fb<T: Copy>(
        this: *mut Self,
        v: base_Vector_02473<T>,
    ) -> base_Vector_02473<T> {
        let new_array = Self::AllocateArray::<T>(this, v.size());
        __Cr_uninitialized_copy_T_T_T_71_e50c7::<T>(v.begin(), v.end(), new_array);
        base_Vector_02473::<T>::new_T_usize(new_array, v.size())
    }

    #[inline]
    pub unsafe fn New_CallOperator(
        this: *mut Self,
        call_descriptor: *const CallDescriptor,
    ) -> *mut CommonOperatorBuilder_Call_CallOperator {
        let memory = Self::Allocate(this, size_of::<CommonOperatorBuilder_Call_CallOperator>());
        let p_1 = memory as *mut CommonOperatorBuilder_Call_CallOperator;
        CommonOperatorBuilder_Call_CallOperator::ctor(p_1, call_descriptor);
        p_1
    }

    #[inline]
    pub unsafe fn New_LoadStackPointerOperator(
        this: *mut Self,
    ) -> *mut MachineOperatorBuilder_LoadStackPointer_LoadStackPointerOperator {
        let memory =
            Self::Allocate(this, size_of::<MachineOperatorBuilder_LoadStackPointer_LoadStackPointerOperator>());
        let p_1 = memory as *mut MachineOperatorBuilder_LoadStackPointer_LoadStackPointerOperator;
        MachineOperatorBuilder_LoadStackPointer_LoadStackPointerOperator::ctor(p_1);
        p_1
    }

    #[inline]
    pub unsafe fn New_SetStackPointerOperator(
        this: *mut Self,
    ) -> *mut MachineOperatorBuilder_SetStackPointer_SetStackPointerOperator {
        let memory = Self::Allocate(this, size_of::<MachineOperatorBuilder_SetStackPointer_SetStackPointerOperator>());
        let p_1 = memory as *mut MachineOperatorBuilder_SetStackPointer_SetStackPointerOperator;
        MachineOperatorBuilder_SetStackPointer_SetStackPointerOperator::ctor(p_1);
        p_1
    }

    #[inline]
    pub unsafe fn New_TailCallOperator(
        this: *mut Self,
        call_descriptor: *const CallDescriptor,
    ) -> *mut CommonOperatorBuilder_TailCall_TailCallOperator {
        let memory = Self::Allocate(this, size_of::<CommonOperatorBuilder_TailCall_TailCallOperator>());
        let p_1 = memory as *mut CommonOperatorBuilder_TailCall_TailCallOperator;
        CommonOperatorBuilder_TailCall_TailCallOperator::ctor(p_1, call_descriptor);
        p_1
    }

    #[inline]
    pub unsafe fn New_ArrayLiteral(
        this: *mut Self,
        zone: *mut Self,
        values: *const ScopedList<*mut Expression, *mut rt::c_void>,
        first_spread_index: i32,
        pos: i32,
    ) -> *mut ArrayLiteral {
        let memory = Self::Allocate(this, size_of::<ArrayLiteral>());
        let p_1 = memory as *mut ArrayLiteral;
        ArrayLiteral::ctor(p_1, zone, values, first_spread_index, pos);
        p_1
    }

    #[inline]
    pub unsafe fn New_Assignment(
        this: *mut Self,
        type_: AstNode_NodeType,
        op: Token_Value,
        target: *mut Expression,
        value: *mut Expression,
        pos: i32,
    ) -> *mut Assignment {
        let memory = Self::Allocate(this, size_of::<Assignment>());
        let p_1 = memory as *mut Assignment;
        Assignment::ctor(p_1, type_, op, target, value, pos);
        p_1
    }

    #[inline]
    pub unsafe fn New_BitVector(this: *mut Self, length: i32, zone: *mut Self) -> *mut BitVector {
        let memory = Self::Allocate(this, size_of::<BitVector>());
        let p_1 = memory as *mut BitVector;
        BitVector::ctor_i32(p_1, length, zone);
        p_1
    }

    #[inline]
    pub unsafe fn New_Call_bool(
        this: *mut Self,
        zone: *mut Self,
        expression: *mut Expression,
        arguments: *const ScopedList<*mut Expression, *mut rt::c_void>,
        pos: i32,
        has_spread: bool,
        eval_scope_info_index: i32,
        optional_chain: bool,
    ) -> *mut Call {
        let memory = Self::Allocate(this, size_of::<Call>());
        let p_1 = memory as *mut Call;
        Call::ctor_bool(p_1, zone, expression, arguments, pos, has_spread, eval_scope_info_index, optional_chain);
        p_1
    }

    #[inline]
    pub unsafe fn New_Call(
        this: *mut Self,
        zone: *mut Self,
        expression: *mut Expression,
        arguments: *const ScopedList<*mut Expression, *mut rt::c_void>,
        pos: i32,
        tag: Call_TaggedTemplateTag,
    ) -> *mut Call {
        let memory = Self::Allocate(this, size_of::<Call>());
        let p_1 = memory as *mut Call;
        Call::ctor(p_1, zone, expression, arguments, pos, tag);
        p_1
    }

    #[inline]
    pub unsafe fn New_CallNew(
        this: *mut Self,
        zone: *mut Self,
        expression: *mut Expression,
        arguments: *const ScopedList<*mut Expression, *mut rt::c_void>,
        pos: i32,
        has_spread: bool,
    ) -> *mut CallNew {
        let memory = Self::Allocate(this, size_of::<CallNew>());
        let p_1 = memory as *mut CallNew;
        CallNew::ctor(p_1, zone, expression, arguments, pos, has_spread);
        p_1
    }

    #[inline]
    pub unsafe fn New_CaseClause(
        this: *mut Self,
        zone: *mut Self,
        label: *mut Expression,
        statements: *const ScopedList<*mut Statement, *mut rt::c_void>,
    ) -> *mut CaseClause {
        let memory = Self::Allocate(this, size_of::<CaseClause>());
        let p_1 = memory as *mut CaseClause;
        CaseClause::ctor(p_1, zone, label, statements);
        p_1
    }

    #[inline]
    pub unsafe fn New_ClassLiteral(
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
        let memory = Self::Allocate(this, size_of::<ClassLiteral>());
        let p_1 = memory as *mut ClassLiteral;
        ClassLiteral::ctor(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_ClassLiteralProperty_AutoAccessorInfo_ptr(
        this: *mut Self,
        key: *mut Expression,
        value: *mut Expression,
        auto_accessor_info: *mut AutoAccessorInfo,
        is_static: bool,
        is_computed_name: bool,
        is_private: bool,
    ) -> *mut ClassLiteralProperty {
        let memory = Self::Allocate(this, size_of::<ClassLiteralProperty>());
        let p_1 = memory as *mut ClassLiteralProperty;
        ClassLiteralProperty::ctor_AutoAccessorInfo_ptr(
            p_1,
            key,
            value,
            auto_accessor_info,
            is_static,
            is_computed_name,
            is_private,
        );
        p_1
    }

    #[inline]
    pub unsafe fn New_ClassLiteralProperty(
        this: *mut Self,
        key: *mut Expression,
        value: *mut Expression,
        kind: ClassLiteralProperty_Kind,
        is_static: bool,
        is_computed_name: bool,
        is_private: bool,
    ) -> *mut ClassLiteralProperty {
        let memory = Self::Allocate(this, size_of::<ClassLiteralProperty>());
        let p_1 = memory as *mut ClassLiteralProperty;
        ClassLiteralProperty::ctor(p_1, key, value, kind, is_static, is_computed_name, is_private);
        p_1
    }

    #[inline]
    pub unsafe fn New_ClassScope_Isolate_ptr(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Self,
        ast_value_factory: *mut AstValueFactory,
        scope_info: Handle<ScopeInfo>,
    ) -> *mut ClassScope {
        let memory = Self::Allocate(this, size_of::<ClassScope>());
        let p_1 = memory as *mut ClassScope;
        ClassScope::ctor_Isolate(p_1, isolate, zone, ast_value_factory, scope_info);
        p_1
    }

    #[inline]
    pub unsafe fn New_ClassScope_LocalIsolate_ptr(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        zone: *mut Self,
        ast_value_factory: *mut AstValueFactory,
        scope_info: Handle<ScopeInfo>,
    ) -> *mut ClassScope {
        let memory = Self::Allocate(this, size_of::<ClassScope>());
        let p_1 = memory as *mut ClassScope;
        ClassScope::ctor_LocalIsolate(p_1, isolate, zone, ast_value_factory, scope_info);
        p_1
    }

    #[inline]
    pub unsafe fn New_ClassScope(
        this: *mut Self,
        zone: *mut Self,
        outer_scope: *mut Scope,
        is_anonymous: bool,
    ) -> *mut ClassScope {
        let memory = Self::Allocate(this, size_of::<ClassScope>());
        let p_1 = memory as *mut ClassScope;
        ClassScope::ctor(p_1, zone, outer_scope, is_anonymous);
        p_1
    }

    #[inline]
    pub unsafe fn New_RareData(this: *mut Self, zone: *mut Self) -> *mut ClassScope_RareData {
        let memory = Self::Allocate(this, size_of::<ClassScope_RareData>());
        let p_1 = memory as *mut ClassScope_RareData;
        ClassScope_RareData::ctor(p_1, zone);
        p_1
    }

    #[inline]
    pub unsafe fn New_CompoundAssignment(
        this: *mut Self,
        op: Token_Value,
        target: *mut Expression,
        value: *mut Expression,
        pos: i32,
        binary_operation: *mut BinaryOperation,
    ) -> *mut CompoundAssignment {
        let memory = Self::Allocate(this, size_of::<CompoundAssignment>());
        let p_1 = memory as *mut CompoundAssignment;
        CompoundAssignment::ctor(p_1, op, target, value, pos, binary_operation);
        p_1
    }

    #[inline]
    pub unsafe fn New_DeclarationScope(
        this: *mut Self,
        zone: *mut Self,
        ast_value_factory: *mut AstValueFactory,
        repl_mode: REPLMode,
    ) -> *mut DeclarationScope {
        let memory = Self::Allocate(this, size_of::<DeclarationScope>());
        let p_1 = memory as *mut DeclarationScope;
        DeclarationScope::ctor(p_1, zone, ast_value_factory, repl_mode);
        p_1
    }

    #[inline]
    pub unsafe fn New_DeclarationScope_Scope_ptr(
        this: *mut Self,
        zone: *mut Self,
        outer_scope: *mut Scope,
        scope_type: ScopeType,
        function_kind: FunctionKind,
    ) -> *mut DeclarationScope {
        let memory = Self::Allocate(this, size_of::<DeclarationScope>());
        let p_1 = memory as *mut DeclarationScope;
        DeclarationScope::ctor_Scope_ptr(p_1, zone, outer_scope, scope_type, function_kind);
        p_1
    }

    #[inline]
    pub unsafe fn New_DeclarationScope_ScopeType(
        this: *mut Self,
        zone: *mut Self,
        scope_type: ScopeType,
        ast_value_factory: *mut AstValueFactory,
        scope_info: Handle<ScopeInfo>,
    ) -> *mut DeclarationScope {
        let memory = Self::Allocate(this, size_of::<DeclarationScope>());
        let p_1 = memory as *mut DeclarationScope;
        DeclarationScope::ctor_ScopeType(p_1, zone, scope_type, ast_value_factory, scope_info);
        p_1
    }

    #[inline]
    pub unsafe fn New_FunctionLiteral(
        this: *mut Self,
        zone: *mut Self,
        name: *const AstConsString,
        ast_value_factory: *mut AstValueFactory,
        scope: *mut DeclarationScope,
        body: *const ScopedList<*mut Statement, *mut rt::c_void>,
        expected_property_count: i32,
        parameter_count: i32,
        function_length: i32,
        function_syntax_kind: FunctionSyntaxKind,
        has_duplicate_parameters: FunctionLiteral_ParameterFlag,
        eager_compile_hint: FunctionLiteral_EagerCompileHint,
        position: i32,
        has_braces: bool,
        function_literal_id: i32,
        produced_preparse_data: *mut ProducedPreparseData,
    ) -> *mut FunctionLiteral {
        let memory = Self::Allocate(this, size_of::<FunctionLiteral>());
        let p_1 = memory as *mut FunctionLiteral;
        FunctionLiteral::ctor(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_ImportAttributes(this: *mut Self, zone: *mut Self) -> *mut ImportAttributes {
        let memory = Self::Allocate(this, size_of::<ImportAttributes>());
        let p_1 = memory as *mut ImportAttributes;
        ImportAttributes::ctor(p_1, zone);
        p_1
    }

    #[inline]
    pub unsafe fn New_ModuleScope(
        this: *mut Self,
        scope_info: Handle<ScopeInfo>,
        avfactory: *mut AstValueFactory,
    ) -> *mut ModuleScope {
        let memory = Self::Allocate(this, size_of::<ModuleScope>());
        let p_1 = memory as *mut ModuleScope;
        ModuleScope::ctor(p_1, scope_info, avfactory);
        p_1
    }

    #[inline]
    pub unsafe fn New_ModuleScope_DeclarationScope_ptr(
        this: *mut Self,
        script_scope: *mut DeclarationScope,
        avfactory: *mut AstValueFactory,
    ) -> *mut ModuleScope {
        let memory = Self::Allocate(this, size_of::<ModuleScope>());
        let p_1 = memory as *mut ModuleScope;
        ModuleScope::ctor_DeclarationScope_ptr(p_1, script_scope, avfactory);
        p_1
    }

    #[inline]
    pub unsafe fn New_ObjectLiteral(
        this: *mut Self,
        zone: *mut Self,
        properties: *const ScopedList<*mut ObjectLiteralProperty, *mut rt::c_void>,
        boilerplate_properties: u32,
        pos: i32,
        has_rest_property: bool,
        home_object: *mut Variable,
    ) -> *mut ObjectLiteral {
        let memory = Self::Allocate(this, size_of::<ObjectLiteral>());
        let p_1 = memory as *mut ObjectLiteral;
        ObjectLiteral::ctor(p_1, zone, properties, boilerplate_properties, pos, has_rest_property, home_object);
        p_1
    }

    #[inline]
    pub unsafe fn New_ObjectLiteralProperty_AstValueFactory_ptr(
        this: *mut Self,
        ast_value_factory: *mut AstValueFactory,
        key: *mut Expression,
        value: *mut Expression,
        is_computed_name: bool,
    ) -> *mut ObjectLiteralProperty {
        let memory = Self::Allocate(this, size_of::<ObjectLiteralProperty>());
        let p_1 = memory as *mut ObjectLiteralProperty;
        ObjectLiteralProperty::ctor_AstValueFactory_ptr(p_1, ast_value_factory, key, value, is_computed_name);
        p_1
    }

    #[inline]
    pub unsafe fn New_ObjectLiteralProperty(
        this: *mut Self,
        key: *mut Expression,
        value: *mut Expression,
        kind: ObjectLiteralProperty_Kind,
        is_computed_name: bool,
    ) -> *mut ObjectLiteralProperty {
        let memory = Self::Allocate(this, size_of::<ObjectLiteralProperty>());
        let p_1 = memory as *mut ObjectLiteralProperty;
        ObjectLiteralProperty::ctor(p_1, key, value, kind, is_computed_name);
        p_1
    }

    #[inline]
    pub unsafe fn New_PreparseDataBuilder(
        this: *mut Self,
        zone: *mut Self,
        parent_builder: *mut PreparseDataBuilder,
        children_buffer: *mut vector_void_ptr,
    ) -> *mut PreparseDataBuilder {
        let memory = Self::Allocate(this, size_of::<PreparseDataBuilder>());
        let p_1 = memory as *mut PreparseDataBuilder;
        PreparseDataBuilder::ctor(p_1, zone, parent_builder, children_buffer);
        p_1
    }

    #[inline]
    pub unsafe fn New_ProtoAssignmentSeqBuilder(
        this: *mut Self,
        properties: *mut ZoneVector_379b,
    ) -> *mut ProtoAssignmentSeqBuilder {
        let memory = Self::Allocate(this, size_of::<ProtoAssignmentSeqBuilder>());
        let p_1 = memory as *mut ProtoAssignmentSeqBuilder;
        ProtoAssignmentSeqBuilder::ctor(p_1, properties);
        p_1
    }

    #[inline]
    pub unsafe fn New_Scope_AstRawString_ptr(
        this: *mut Self,
        zone: *mut Self,
        catch_variable_name: *const AstRawString,
        maybe_assigned: MaybeAssignedFlag,
        scope_info: Handle<ScopeInfo>,
    ) -> *mut Scope {
        let memory = Self::Allocate(this, size_of::<Scope>());
        let p_1 = memory as *mut Scope;
        Scope::ctor_AstRawString_ptr(p_1, zone, catch_variable_name, maybe_assigned, scope_info);
        p_1
    }

    #[inline]
    pub unsafe fn New_Scope(
        this: *mut Self,
        zone: *mut Self,
        outer_scope: *mut Scope,
        scope_type: ScopeType,
    ) -> *mut Scope {
        let memory = Self::Allocate(this, size_of::<Scope>());
        let p_1 = memory as *mut Scope;
        Scope::ctor_Scope_ptr(p_1, zone, outer_scope, scope_type);
        p_1
    }

    #[inline]
    pub unsafe fn New_Scope_ScopeType(
        this: *mut Self,
        zone: *mut Self,
        scope_type: ScopeType,
        ast_value_factory: *mut AstValueFactory,
        scope_info: Handle<ScopeInfo>,
    ) -> *mut Scope {
        let memory = Self::Allocate(this, size_of::<Scope>());
        let p_1 = memory as *mut Scope;
        Scope::ctor_AstValueFactory_ptr(p_1, zone, scope_type, ast_value_factory, scope_info);
        p_1
    }

    #[inline]
    pub unsafe fn New_SourceRangeMap(this: *mut Self, zone: *mut Self) -> *mut SourceRangeMap {
        let memory = Self::Allocate(this, size_of::<SourceRangeMap>());
        let p_1 = memory as *mut SourceRangeMap;
        SourceRangeMap::ctor(p_1, zone);
        p_1
    }

    #[inline]
    pub unsafe fn New_SourceTextModuleDescriptor(this: *mut Self, zone: *mut Self) -> *mut SourceTextModuleDescriptor {
        let memory = Self::Allocate(this, size_of::<SourceTextModuleDescriptor>());
        let p_1 = memory as *mut SourceTextModuleDescriptor;
        SourceTextModuleDescriptor::ctor(p_1, zone);
        p_1
    }

    #[inline]
    pub unsafe fn New_UnorderedStringSet(this: *mut Self, zone: *mut Self) -> *mut UnorderedStringSet {
        let memory = Self::Allocate(this, size_of::<UnorderedStringSet>());
        let p_1 = memory as *mut UnorderedStringSet;
        UnorderedStringSet::ctor(p_1, zone);
        p_1
    }

    #[inline]
    pub unsafe fn New_Variable(this: *mut Self, other: *mut Variable) -> *mut Variable {
        let memory = Self::Allocate(this, size_of::<Variable>());
        let p_1 = memory as *mut Variable;
        Variable::ctor(p_1, other);
        p_1
    }

    #[inline]
    pub unsafe fn New_VariableProxy(this: *mut Self, copy_from: *const VariableProxy) -> *mut VariableProxy {
        let memory = Self::Allocate(this, size_of::<VariableProxy>());
        let p_1 = memory as *mut VariableProxy;
        VariableProxy::ctor(p_1, copy_from);
        p_1
    }

    #[inline]
    pub unsafe fn New_VariableProxy_Variable_ptr(
        this: *mut Self,
        var: *mut Variable,
        start_position: i32,
    ) -> *mut VariableProxy {
        let memory = Self::Allocate(this, size_of::<VariableProxy>());
        let p_1 = memory as *mut VariableProxy;
        VariableProxy::ctor_Variable_ptr(p_1, var, start_position);
        p_1
    }

    #[inline]
    pub unsafe fn New_ZonePreparseData(
        this: *mut Self,
        zone: *mut Self,
        byte_data: *mut base_Vector_02473<u8>,
        children_length: i32,
    ) -> *mut ZonePreparseData {
        let memory = Self::Allocate(this, size_of::<ZonePreparseData>());
        let p_1 = memory as *mut ZonePreparseData;
        ZonePreparseData::ctor(p_1, zone, byte_data, children_length);
        p_1
    }

    #[inline]
    pub unsafe fn New_OutOfLineLoadFloat32NaN(
        this: *mut Self,
        gen_: *mut CodeGenerator,
        result: XMMRegister,
    ) -> *mut OutOfLineLoadFloat32NaN {
        let memory = Self::Allocate(this, size_of::<OutOfLineLoadFloat32NaN>());
        let p_1 = memory as *mut OutOfLineLoadFloat32NaN;
        OutOfLineLoadFloat32NaN::ctor(p_1, gen_, result);
        p_1
    }

    #[inline]
    pub unsafe fn New_OutOfLineLoadFloat64NaN(
        this: *mut Self,
        gen_: *mut CodeGenerator,
        result: XMMRegister,
    ) -> *mut OutOfLineLoadFloat64NaN {
        let memory = Self::Allocate(this, size_of::<OutOfLineLoadFloat64NaN>());
        let p_1 = memory as *mut OutOfLineLoadFloat64NaN;
        OutOfLineLoadFloat64NaN::ctor(p_1, gen_, result);
        p_1
    }

    #[inline]
    pub unsafe fn New_OutOfLineRecordWrite(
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
        let memory = Self::Allocate(this, size_of::<OutOfLineRecordWrite>());
        let p_1 = memory as *mut OutOfLineRecordWrite;
        OutOfLineRecordWrite::ctor(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_OutOfLineTruncateDoubleToI(
        this: *mut Self,
        gen_: *mut CodeGenerator,
        result: Register,
        input: XMMRegister,
        stub_mode: StubCallMode,
        unwinding_info_writer: *mut UnwindingInfoWriter,
    ) -> *mut OutOfLineTruncateDoubleToI {
        let memory = Self::Allocate(this, size_of::<OutOfLineTruncateDoubleToI>());
        let p_1 = memory as *mut OutOfLineTruncateDoubleToI;
        OutOfLineTruncateDoubleToI::ctor(p_1, gen_, result, input, stub_mode, unwinding_info_writer);
        p_1
    }

    #[inline]
    pub unsafe fn New_f98b(
        this: *mut Self,
        gen_: *mut CodeGenerator,
        object: Register,
        value: Register,
    ) -> *mut OutOfLineVerifySkippedTrustedWriteBarrier {
        let memory = Self::Allocate(this, size_of::<OutOfLineVerifySkippedTrustedWriteBarrier>());
        let p_1 = memory as *mut OutOfLineVerifySkippedTrustedWriteBarrier;
        OutOfLineVerifySkippedTrustedWriteBarrier::ctor(p_1, gen_, object, value);
        p_1
    }

    #[inline]
    pub unsafe fn New_7442(
        this: *mut Self,
        gen_: *mut CodeGenerator,
        object: Register,
        value: Register,
        scratch: Register,
    ) -> *mut OutOfLineVerifySkippedWriteBarrier {
        let memory = Self::Allocate(this, size_of::<OutOfLineVerifySkippedWriteBarrier>());
        let p_1 = memory as *mut OutOfLineVerifySkippedWriteBarrier;
        OutOfLineVerifySkippedWriteBarrier::ctor(p_1, gen_, object, value, scratch);
        p_1
    }

    #[inline]
    pub unsafe fn New_WasmOutOfLineTrap(
        this: *mut Self,
        gen_: *mut CodeGenerator,
        instr: *mut Instruction,
    ) -> *mut WasmOutOfLineTrap {
        let memory = Self::Allocate(this, size_of::<WasmOutOfLineTrap>());
        let p_1 = memory as *mut WasmOutOfLineTrap;
        WasmOutOfLineTrap::ctor(p_1, gen_, instr);
        p_1
    }

    #[inline]
    pub unsafe fn New_AssertNotNullOperator(
        this: *mut Self,
        type_: ValueType,
        trap_id: TrapId,
    ) -> *mut AssertNotNullOperator {
        let memory = Self::Allocate(this, size_of::<AssertNotNullOperator>());
        let p_1 = memory as *mut AssertNotNullOperator;
        AssertNotNullOperator::ctor(p_1, type_, trap_id);
        p_1
    }

    #[inline]
    pub unsafe fn New_BasicBlock(this: *mut Self, zone: *mut Self, id: BasicBlock_Id) -> *mut BasicBlock {
        let memory = Self::Allocate(this, size_of::<BasicBlock>());
        let p_1 = memory as *mut BasicBlock;
        BasicBlock::ctor(p_1, zone, id);
        p_1
    }

    #[inline]
    pub unsafe fn New_BigIntData(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<BigInt>,
        kind: ObjectDataKind,
    ) -> *mut BigIntData {
        let memory = Self::Allocate(this, size_of::<BigIntData>());
        let p_1 = memory as *mut BigIntData;
        BigIntData::ctor(p_1, broker, storage, instance_type, object, kind);
        p_1
    }

    #[inline]
    pub unsafe fn New_BinaryOperationFeedback(
        this: *mut Self,
        p1: BinaryOperationHint,
        p2: FeedbackSlotKind,
    ) -> *mut BinaryOperationFeedback {
        let memory = Self::Allocate(this, size_of::<BinaryOperationFeedback>());
        let p_1 = memory as *mut BinaryOperationFeedback;
        BinaryOperationFeedback::ctor(p_1, p1, p2);
        p_1
    }

    #[inline]
    pub unsafe fn New_BlockAssessments(
        this: *mut Self,
        zone: *mut Self,
        spill_slot_delta: i32,
        sequence: *const InstructionSequence,
    ) -> *mut BlockAssessments {
        let memory = Self::Allocate(this, size_of::<BlockAssessments>());
        let p_1 = memory as *mut BlockAssessments;
        BlockAssessments::ctor(p_1, zone, spill_slot_delta, sequence);
        p_1
    }

    #[inline]
    pub unsafe fn New_Environment(
        this: *mut Self,
        other: *const BytecodeGraphBuilder_Environment,
    ) -> *mut BytecodeGraphBuilder_Environment {
        let memory = Self::Allocate(this, size_of::<BytecodeGraphBuilder_Environment>());
        let p_1 = memory as *mut BytecodeGraphBuilder_Environment;
        BytecodeGraphBuilder_Environment::ctor(p_1, other);
        p_1
    }

    #[inline]
    pub unsafe fn New_BytecodeLivenessState_BytecodeLivenessState_ref(
        this: *mut Self,
        other: *const BytecodeLivenessState,
        zone: *mut Self,
    ) -> *mut BytecodeLivenessState {
        let memory = Self::Allocate(this, size_of::<BytecodeLivenessState>());
        let p_1 = memory as *mut BytecodeLivenessState;
        BytecodeLivenessState::ctor_BytecodeLivenessState_ref(p_1, other, zone);
        p_1
    }

    #[inline]
    pub unsafe fn New_BytecodeLivenessState(
        this: *mut Self,
        register_count: i32,
        zone: *mut Self,
    ) -> *mut BytecodeLivenessState {
        let memory = Self::Allocate(this, size_of::<BytecodeLivenessState>());
        let p_1 = memory as *mut BytecodeLivenessState;
        BytecodeLivenessState::ctor(p_1, register_count, zone);
        p_1
    }

    #[inline]
    pub unsafe fn New_CFGBuilder(this: *mut Self, zone: *mut Self, scheduler: *mut Scheduler) -> *mut CFGBuilder {
        let memory = Self::Allocate(this, size_of::<CFGBuilder>());
        let p_1 = memory as *mut CFGBuilder;
        CFGBuilder::ctor(p_1, zone, scheduler);
        p_1
    }

    #[inline]
    pub unsafe fn New_CallDescriptor(
        this: *mut Self,
        kind: CallDescriptor_Kind,
        tag: CodeEntrypointTag,
        target_type: MachineType,
        target_loc: LinkageLocation,
        location_sig: *mut Signature<LinkageLocation>,
        param_slot_count: usize,
        properties: Flags<u8, u8>,
        callee_saved_registers: RegListBase<Register>,
        callee_saved_fp_registers: RegListBase<XMMRegister>,
        flags: Flags<u32, u32>,
        debug_name: *const i8,
        allocatable_registers: RegListBase<Register>,
        return_slot_count: usize,
        signature_hash: usize,
        expected_parameter_count: u16,
    ) -> *mut CallDescriptor {
        let memory = Self::Allocate(this, size_of::<CallDescriptor>());
        let p_1 = memory as *mut CallDescriptor;
        CallDescriptor::ctor(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_CallFeedback(
        this: *mut Self,
        target: OptionalRef<HeapObjectRef>,
        frequency: f32,
        mode: SpeculationMode,
        call_feedback_content: CallFeedbackContent,
        slot_kind: FeedbackSlotKind,
    ) -> *mut CallFeedback {
        let memory = Self::Allocate(this, size_of::<CallFeedback>());
        let p_1 = memory as *mut CallFeedback;
        CallFeedback::ctor(p_1, target, frequency, mode, call_feedback_content, slot_kind);
        p_1
    }

    #[inline]
    pub unsafe fn New_CommentOperator(this: *mut Self, msg: *const i8) -> *mut CommentOperator {
        let memory = Self::Allocate(this, size_of::<CommentOperator>());
        let p_1 = memory as *mut CommentOperator;
        CommentOperator::ctor(p_1, msg);
        p_1
    }

    #[inline]
    pub unsafe fn New_CommonOperatorBuilder(this: *mut Self, zone: *mut Self) -> *mut CommonOperatorBuilder {
        let memory = Self::Allocate(this, size_of::<CommonOperatorBuilder>());
        let p_1 = memory as *mut CommonOperatorBuilder;
        CommonOperatorBuilder::ctor(p_1, zone);
        p_1
    }

    #[inline]
    pub unsafe fn New_CompareOperationFeedback(
        this: *mut Self,
        p1: CompareOperationHint,
        p2: FeedbackSlotKind,
    ) -> *mut CompareOperationFeedback {
        let memory = Self::Allocate(this, size_of::<CompareOperationFeedback>());
        let p_1 = memory as *mut CompareOperationFeedback;
        CompareOperationFeedback::ctor(p_1, p1, p2);
        p_1
    }

    #[inline]
    pub unsafe fn New_CompilationDependencies(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        zone: *mut Self,
    ) -> *mut CompilationDependencies {
        let memory = Self::Allocate(this, size_of::<CompilationDependencies>());
        let p_1 = memory as *mut CompilationDependencies;
        CompilationDependencies::ctor(p_1, broker, zone);
        p_1
    }

    #[inline]
    pub unsafe fn New_NodeData(this: *mut Self, zone: *mut Self) -> *mut ControlEquivalence_NodeData {
        let memory = Self::Allocate(this, size_of::<ControlEquivalence_NodeData>());
        let p_1 = memory as *mut ControlEquivalence_NodeData;
        ControlEquivalence_NodeData::ctor(p_1, zone);
        p_1
    }

    #[inline]
    pub unsafe fn internal_New_AbstractState_HalfState_HalfState_102_26abe(
        this: *mut Self,
        mutable_state: CsaLoadElimination_HalfState,
        immutable_state: CsaLoadElimination_HalfState,
    ) -> *mut CsaLoadElimination_AbstractState {
        let memory = Self::Allocate(this, size_of::<CsaLoadElimination_AbstractState>());
        let p_1 = memory as *mut CsaLoadElimination_AbstractState;
        CsaLoadElimination_AbstractState::ctor_HalfState(p_1, mutable_state, immutable_state);
        p_1
    }

    #[inline]
    pub unsafe fn New_HalfState(this: *mut Self, zone: *mut Self) -> *mut CsaLoadElimination_HalfState {
        let memory = Self::Allocate(this, size_of::<CsaLoadElimination_HalfState>());
        let p_1 = memory as *mut CsaLoadElimination_HalfState;
        CsaLoadElimination_HalfState::ctor(p_1, zone);
        p_1
    }

    #[inline]
    pub unsafe fn New_ElementAccessFeedback(
        this: *mut Self,
        zone: *mut Self,
        keyed_mode: *const KeyedAccessMode,
        slot_kind: FeedbackSlotKind,
    ) -> *mut ElementAccessFeedback {
        let memory = Self::Allocate(this, size_of::<ElementAccessFeedback>());
        let p_1 = memory as *mut ElementAccessFeedback;
        ElementAccessFeedback::ctor_Zone_ptr(p_1, zone, keyed_mode, slot_kind);
        p_1
    }

    #[inline]
    pub unsafe fn New_EscapeAnalysisTracker(
        this: *mut Self,
        jsgraph: *mut JSGraph,
        reducer: *mut EffectGraphReducer,
        zone: *mut Self,
    ) -> *mut EscapeAnalysisTracker {
        let memory = Self::Allocate(this, size_of::<EscapeAnalysisTracker>());
        let p_1 = memory as *mut EscapeAnalysisTracker;
        EscapeAnalysisTracker::ctor(p_1, jsgraph, reducer, zone);
        p_1
    }

    #[inline]
    pub unsafe fn New_FixedArrayBaseData(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<FixedArrayBase>,
        kind: ObjectDataKind,
    ) -> *mut FixedArrayBaseData {
        let memory = Self::Allocate(this, size_of::<FixedArrayBaseData>());
        let p_1 = memory as *mut FixedArrayBaseData;
        FixedArrayBaseData::ctor(p_1, broker, storage, instance_type, object, kind);
        p_1
    }

    #[inline]
    pub unsafe fn New_FixedArrayData(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<FixedArray>,
        kind: ObjectDataKind,
    ) -> *mut FixedArrayData {
        let memory = Self::Allocate(this, size_of::<FixedArrayData>());
        let p_1 = memory as *mut FixedArrayData;
        FixedArrayData::ctor(p_1, broker, storage, instance_type, object, kind);
        p_1
    }

    #[inline]
    pub unsafe fn New_ForInFeedback(this: *mut Self, p1: ForInHint, p2: FeedbackSlotKind) -> *mut ForInFeedback {
        let memory = Self::Allocate(this, size_of::<ForInFeedback>());
        let p_1 = memory as *mut ForInFeedback;
        ForInFeedback::ctor(p_1, p1, p2);
        p_1
    }

    #[inline]
    pub unsafe fn New_Frame(this: *mut Self, fixed_frame_size_in_slots: i32, zone: *mut Self) -> *mut Frame {
        let memory = Self::Allocate(this, size_of::<Frame>());
        let p_1 = memory as *mut Frame;
        Frame::ctor(p_1, fixed_frame_size_in_slots, zone);
        p_1
    }

    #[inline]
    pub unsafe fn New_FrameStateDescriptor(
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
        let memory = Self::Allocate(this, size_of::<FrameStateDescriptor>());
        let p_1 = memory as *mut FrameStateDescriptor;
        FrameStateDescriptor::ctor(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_GlobalAccessFeedback_PropertyCellRef(
        this: *mut Self,
        cell: PropertyCellRef,
        slot_kind: FeedbackSlotKind,
    ) -> *mut GlobalAccessFeedback {
        let memory = Self::Allocate(this, size_of::<GlobalAccessFeedback>());
        let p_1 = memory as *mut GlobalAccessFeedback;
        GlobalAccessFeedback::ctor_PropertyCellRef(p_1, cell, slot_kind);
        p_1
    }

    #[inline]
    pub unsafe fn New_GlobalAccessFeedback_ContextRef(
        this: *mut Self,
        script_context: ContextRef,
        slot_index: i32,
        immutable: bool,
        slot_kind: FeedbackSlotKind,
    ) -> *mut GlobalAccessFeedback {
        let memory = Self::Allocate(this, size_of::<GlobalAccessFeedback>());
        let p_1 = memory as *mut GlobalAccessFeedback;
        GlobalAccessFeedback::ctor_ContextRef(p_1, script_context, slot_index, immutable, slot_kind);
        p_1
    }

    #[inline]
    pub unsafe fn New_GlobalAccessFeedback(this: *mut Self, slot_kind: FeedbackSlotKind) -> *mut GlobalAccessFeedback {
        let memory = Self::Allocate(this, size_of::<GlobalAccessFeedback>());
        let p_1 = memory as *mut GlobalAccessFeedback;
        GlobalAccessFeedback::ctor(p_1, slot_kind);
        p_1
    }

    #[inline]
    pub unsafe fn New_HeapConstantType(
        this: *mut Self,
        bitset: usize,
        heap_ref: HeapObjectRef,
    ) -> *mut HeapConstantType {
        let memory = Self::Allocate(this, size_of::<HeapConstantType>());
        let p_1 = memory as *mut HeapConstantType;
        HeapConstantType::ctor(p_1, bitset, heap_ref);
        p_1
    }

    #[inline]
    pub unsafe fn New_HeapObjectData(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<HeapObject>,
        kind: ObjectDataKind,
    ) -> *mut HeapObjectData {
        let memory = Self::Allocate(this, size_of::<HeapObjectData>());
        let p_1 = memory as *mut HeapObjectData;
        HeapObjectData::ctor(p_1, broker, storage, instance_type, object, kind);
        p_1
    }

    #[inline]
    pub unsafe fn New_271c(
        this: *mut Self,
        name: NameRef,
        homomorphic_array: WeakHomomorphicFixedArrayRef,
        handler: Tagged_Smi,
        slot_kind: FeedbackSlotKind,
    ) -> *mut HomomorphicPropertyAccessFeedback {
        let memory = Self::Allocate(this, size_of::<HomomorphicPropertyAccessFeedback>());
        let p_1 = memory as *mut HomomorphicPropertyAccessFeedback;
        HomomorphicPropertyAccessFeedback::ctor(p_1, name, homomorphic_array, handler, slot_kind);
        p_1
    }

    #[inline]
    pub unsafe fn New_InstanceOfFeedback(
        this: *mut Self,
        p1: OptionalRef<JSObjectRef>,
        p2: FeedbackSlotKind,
    ) -> *mut InstanceOfFeedback {
        let memory = Self::Allocate(this, size_of::<InstanceOfFeedback>());
        let p_1 = memory as *mut InstanceOfFeedback;
        InstanceOfFeedback::ctor(p_1, p1, p2);
        p_1
    }

    #[inline]
    pub unsafe fn New_InstructionBlock(
        this: *mut Self,
        zone: *mut Self,
        rpo_number: RpoNumber,
        loop_header: RpoNumber,
        loop_end: RpoNumber,
        dominator: RpoNumber,
        deferred: bool,
        handler: bool,
    ) -> *mut InstructionBlock {
        let memory = Self::Allocate(this, size_of::<InstructionBlock>());
        let p_1 = memory as *mut InstructionBlock;
        InstructionBlock::ctor(p_1, zone, rpo_number, loop_header, loop_end, dominator, deferred, handler);
        p_1
    }

    #[inline]
    pub unsafe fn New_InstructionScheduler(
        this: *mut Self,
        zone: *mut Self,
        sequence: *mut InstructionSequence,
    ) -> *mut InstructionScheduler {
        let memory = Self::Allocate(this, size_of::<InstructionScheduler>());
        let p_1 = memory as *mut InstructionScheduler;
        InstructionScheduler::ctor(p_1, zone, sequence);
        p_1
    }

    #[inline]
    pub unsafe fn New_ScheduleGraphNode(
        this: *mut Self,
        zone: *mut Self,
        instr: *mut Instruction,
        resource: ArchInstResource,
    ) -> *mut InstructionScheduler_ScheduleGraphNode {
        let memory = Self::Allocate(this, size_of::<InstructionScheduler_ScheduleGraphNode>());
        let p_1 = memory as *mut InstructionScheduler_ScheduleGraphNode;
        InstructionScheduler_ScheduleGraphNode::ctor(p_1, zone, instr, resource);
        p_1
    }

    #[inline]
    pub unsafe fn New_InstructionSequence(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Self,
        instruction_blocks: *mut ZoneVector<*mut InstructionBlock>,
    ) -> *mut InstructionSequence {
        let memory = Self::Allocate(this, size_of::<InstructionSequence>());
        let p_1 = memory as *mut InstructionSequence;
        InstructionSequence::ctor(p_1, isolate, zone, instruction_blocks);
        p_1
    }

    #[inline]
    pub unsafe fn New_InsufficientFeedback(this: *mut Self, slot_kind: FeedbackSlotKind) -> *mut InsufficientFeedback {
        let memory = Self::Allocate(this, size_of::<InsufficientFeedback>());
        let p_1 = memory as *mut InsufficientFeedback;
        InsufficientFeedback::ctor(p_1, slot_kind);
        p_1
    }

    #[inline]
    pub unsafe fn New_IsNotNullOperator(this: *mut Self, type_: ValueType) -> *mut IsNotNullOperator {
        let memory = Self::Allocate(this, size_of::<IsNotNullOperator>());
        let p_1 = memory as *mut IsNotNullOperator;
        IsNotNullOperator::ctor(p_1, type_);
        p_1
    }

    #[inline]
    pub unsafe fn New_IsNullOperator(this: *mut Self, type_: ValueType) -> *mut IsNullOperator {
        let memory = Self::Allocate(this, size_of::<IsNullOperator>());
        let p_1 = memory as *mut IsNullOperator;
        IsNullOperator::ctor(p_1, type_);
        p_1
    }

    #[inline]
    pub unsafe fn New_JSArrayData(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<JSArray>,
        kind: ObjectDataKind,
    ) -> *mut JSArrayData {
        let memory = Self::Allocate(this, size_of::<JSArrayData>());
        let p_1 = memory as *mut JSArrayData;
        JSArrayData::ctor(p_1, broker, storage, instance_type, object, kind);
        p_1
    }

    #[inline]
    pub unsafe fn New_JSBoundFunctionData(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<JSBoundFunction>,
        kind: ObjectDataKind,
    ) -> *mut JSBoundFunctionData {
        let memory = Self::Allocate(this, size_of::<JSBoundFunctionData>());
        let p_1 = memory as *mut JSBoundFunctionData;
        JSBoundFunctionData::ctor(p_1, broker, storage, instance_type, object, kind);
        p_1
    }

    #[inline]
    pub unsafe fn New_JSDataViewData(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<JSDataView>,
        kind: ObjectDataKind,
    ) -> *mut JSDataViewData {
        let memory = Self::Allocate(this, size_of::<JSDataViewData>());
        let p_1 = memory as *mut JSDataViewData;
        JSDataViewData::ctor(p_1, broker, storage, instance_type, object, kind);
        p_1
    }

    #[inline]
    pub unsafe fn New_JSFunctionData(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<JSFunction>,
        kind: ObjectDataKind,
    ) -> *mut JSFunctionData {
        let memory = Self::Allocate(this, size_of::<JSFunctionData>());
        let p_1 = memory as *mut JSFunctionData;
        JSFunctionData::ctor(p_1, broker, storage, instance_type, object, kind);
        p_1
    }

    #[inline]
    pub unsafe fn New_JSFunctionWithPrototypeData(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<JSFunction>,
        kind: ObjectDataKind,
    ) -> *mut JSFunctionWithPrototypeData {
        let memory = Self::Allocate(this, size_of::<JSFunctionWithPrototypeData>());
        let p_1 = memory as *mut JSFunctionWithPrototypeData;
        JSFunctionWithPrototypeData::ctor(p_1, broker, storage, instance_type, object, kind);
        p_1
    }

    #[inline]
    pub unsafe fn New_JSFunctionWithoutPrototypeData(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<JSFunction>,
        kind: ObjectDataKind,
    ) -> *mut JSFunctionWithoutPrototypeData {
        let memory = Self::Allocate(this, size_of::<JSFunctionWithoutPrototypeData>());
        let p_1 = memory as *mut JSFunctionWithoutPrototypeData;
        JSFunctionWithoutPrototypeData::ctor(p_1, broker, storage, instance_type, object, kind);
        p_1
    }

    #[inline]
    pub unsafe fn New_JSGlobalObjectData(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<JSGlobalObject>,
        kind: ObjectDataKind,
    ) -> *mut JSGlobalObjectData {
        let memory = Self::Allocate(this, size_of::<JSGlobalObjectData>());
        let p_1 = memory as *mut JSGlobalObjectData;
        JSGlobalObjectData::ctor(p_1, broker, storage, instance_type, object, kind);
        p_1
    }

    #[inline]
    pub unsafe fn New_JSGlobalProxyData(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<JSGlobalProxy>,
        kind: ObjectDataKind,
    ) -> *mut JSGlobalProxyData {
        let memory = Self::Allocate(this, size_of::<JSGlobalProxyData>());
        let p_1 = memory as *mut JSGlobalProxyData;
        JSGlobalProxyData::ctor(p_1, broker, storage, instance_type, object, kind);
        p_1
    }

    #[inline]
    pub unsafe fn New_JSGraph(
        this: *mut Self,
        isolate: *mut Isolate,
        graph: *mut TFGraph,
        common: *mut CommonOperatorBuilder,
        javascript: *mut JSOperatorBuilder,
        simplified: *mut SimplifiedOperatorBuilder,
        machine: *mut MachineOperatorBuilder,
    ) -> *mut JSGraph {
        let memory = Self::Allocate(this, size_of::<JSGraph>());
        let p_1 = memory as *mut JSGraph;
        JSGraph::ctor(p_1, isolate, graph, common, javascript, simplified, machine);
        p_1
    }

    #[inline]
    pub unsafe fn New_JSObjectData(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<JSObject>,
        kind: ObjectDataKind,
    ) -> *mut JSObjectData {
        let memory = Self::Allocate(this, size_of::<JSObjectData>());
        let p_1 = memory as *mut JSObjectData;
        JSObjectData::ctor(p_1, broker, storage, instance_type, object, kind);
        p_1
    }

    #[inline]
    pub unsafe fn New_JSOperatorBuilder(this: *mut Self, zone: *mut Self) -> *mut JSOperatorBuilder {
        let memory = Self::Allocate(this, size_of::<JSOperatorBuilder>());
        let p_1 = memory as *mut JSOperatorBuilder;
        JSOperatorBuilder::ctor(p_1, zone);
        p_1
    }

    #[inline]
    pub unsafe fn New_JSPrimitiveWrapperData(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<JSPrimitiveWrapper>,
        kind: ObjectDataKind,
    ) -> *mut JSPrimitiveWrapperData {
        let memory = Self::Allocate(this, size_of::<JSPrimitiveWrapperData>());
        let p_1 = memory as *mut JSPrimitiveWrapperData;
        JSPrimitiveWrapperData::ctor(p_1, broker, storage, instance_type, object, kind);
        p_1
    }

    #[inline]
    pub unsafe fn New_JSProxyData(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<JSProxy>,
        kind: ObjectDataKind,
    ) -> *mut JSProxyData {
        let memory = Self::Allocate(this, size_of::<JSProxyData>());
        let p_1 = memory as *mut JSProxyData;
        JSProxyData::ctor(p_1, broker, storage, instance_type, object, kind);
        p_1
    }

    #[inline]
    pub unsafe fn New_JSReceiverData(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<JSReceiver>,
        kind: ObjectDataKind,
    ) -> *mut JSReceiverData {
        let memory = Self::Allocate(this, size_of::<JSReceiverData>());
        let p_1 = memory as *mut JSReceiverData;
        JSReceiverData::ctor(p_1, broker, storage, instance_type, object, kind);
        p_1
    }

    #[inline]
    pub unsafe fn New_JSToWasmFrameStateDescriptor(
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
        let memory = Self::Allocate(this, size_of::<JSToWasmFrameStateDescriptor>());
        let p_1 = memory as *mut JSToWasmFrameStateDescriptor;
        JSToWasmFrameStateDescriptor::ctor(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_JSTypedArrayData(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<JSTypedArray>,
        kind: ObjectDataKind,
    ) -> *mut JSTypedArrayData {
        let memory = Self::Allocate(this, size_of::<JSTypedArrayData>());
        let p_1 = memory as *mut JSTypedArrayData;
        JSTypedArrayData::ctor(p_1, broker, storage, instance_type, object, kind);
        p_1
    }

    #[inline]
    pub unsafe fn New_JSWasmCallParameters(
        this: *mut Self,
        native_module: *mut NativeModule,
        function_index: i32,
        shared_fct_info: SharedFunctionInfoRef,
        feedback: *const FeedbackSource,
        internal_function: Handle<WasmInternalFunction>,
    ) -> *mut JSWasmCallParameters {
        let memory = Self::Allocate(this, size_of::<JSWasmCallParameters>());
        let p_1 = memory as *mut JSWasmCallParameters;
        JSWasmCallParameters::ctor(p_1, native_module, function_index, shared_fct_info, feedback, internal_function);
        p_1
    }

    #[inline]
    pub unsafe fn New_JumpLoopFeedback(
        this: *mut Self,
        p1: SpeculationMode,
        p2: FeedbackSlotKind,
    ) -> *mut JumpLoopFeedback {
        let memory = Self::Allocate(this, size_of::<JumpLoopFeedback>());
        let p_1 = memory as *mut JumpLoopFeedback;
        JumpLoopFeedback::ctor(p_1, p1, p2);
        p_1
    }

    #[inline]
    pub unsafe fn New_LiteralFeedback(
        this: *mut Self,
        p1: AllocationSiteRef,
        p2: FeedbackSlotKind,
    ) -> *mut LiteralFeedback {
        let memory = Self::Allocate(this, size_of::<LiteralFeedback>());
        let p_1 = memory as *mut LiteralFeedback;
        LiteralFeedback::ctor(p_1, p1, p2);
        p_1
    }

    #[inline]
    pub unsafe fn New_LiveRange(
        this: *mut Self,
        relative_id: i32,
        rep: MachineRepresentation,
        top_level: *mut TopLevelLiveRange,
    ) -> *mut LiveRange {
        let memory = Self::Allocate(this, size_of::<LiveRange>());
        let p_1 = memory as *mut LiveRange;
        LiveRange::ctor(p_1, relative_id, rep, top_level);
        p_1
    }

    #[inline]
    pub unsafe fn New_AbstractElements_Node_ptr(
        this: *mut Self,
        object: *mut Node,
        index: *mut Node,
        value: *mut Node,
        representation: MachineRepresentation,
        zone: *mut Self,
    ) -> *mut LoadElimination_AbstractElements {
        let memory = Self::Allocate(this, size_of::<LoadElimination_AbstractElements>());
        let p_1 = memory as *mut LoadElimination_AbstractElements;
        LoadElimination_AbstractElements::ctor_Node_ptr(p_1, object, index, value, representation, zone);
        p_1
    }

    #[inline]
    pub unsafe fn New_AbstractElements(this: *mut Self, zone: *mut Self) -> *mut LoadElimination_AbstractElements {
        let memory = Self::Allocate(this, size_of::<LoadElimination_AbstractElements>());
        let p_1 = memory as *mut LoadElimination_AbstractElements;
        LoadElimination_AbstractElements::ctor(p_1, zone);
        p_1
    }

    #[inline]
    pub unsafe fn New_AbstractField_Node_ptr(
        this: *mut Self,
        object: *mut Node,
        info: LoadElimination_FieldInfo,
        zone: *mut Self,
    ) -> *mut LoadElimination_AbstractField {
        let memory = Self::Allocate(this, size_of::<LoadElimination_AbstractField>());
        let p_1 = memory as *mut LoadElimination_AbstractField;
        LoadElimination_AbstractField::ctor_Node_ptr(p_1, object, info, zone);
        p_1
    }

    #[inline]
    pub unsafe fn New_AbstractField_AbstractField_ref(
        this: *mut Self,
        p1: *const LoadElimination_AbstractField,
    ) -> *mut LoadElimination_AbstractField {
        let memory = Self::Allocate(this, size_of::<LoadElimination_AbstractField>());
        let p_1 = memory as *mut LoadElimination_AbstractField;
        LoadElimination_AbstractField::ctor_AbstractField_ref(p_1, p1);
        p_1
    }

    #[inline]
    pub unsafe fn New_AbstractField(this: *mut Self, zone: *mut Self) -> *mut LoadElimination_AbstractField {
        let memory = Self::Allocate(this, size_of::<LoadElimination_AbstractField>());
        let p_1 = memory as *mut LoadElimination_AbstractField;
        LoadElimination_AbstractField::ctor(p_1, zone);
        p_1
    }

    #[inline]
    pub unsafe fn New_AbstractMaps_Node_ptr(
        this: *mut Self,
        object: *mut Node,
        maps: ZoneCompactSet<MapRef>,
        zone: *mut Self,
    ) -> *mut LoadElimination_AbstractMaps {
        let memory = Self::Allocate(this, size_of::<LoadElimination_AbstractMaps>());
        let p_1 = memory as *mut LoadElimination_AbstractMaps;
        LoadElimination_AbstractMaps::ctor_Node_ptr(p_1, object, maps, zone);
        p_1
    }

    #[inline]
    pub unsafe fn New_AbstractMaps_AbstractMaps_ref(
        this: *mut Self,
        p1: *const LoadElimination_AbstractMaps,
    ) -> *mut LoadElimination_AbstractMaps {
        let memory = Self::Allocate(this, size_of::<LoadElimination_AbstractMaps>());
        let p_1 = memory as *mut LoadElimination_AbstractMaps;
        LoadElimination_AbstractMaps::ctor_AbstractMaps_ref(p_1, p1);
        p_1
    }

    #[inline]
    pub unsafe fn New_AbstractMaps(this: *mut Self, zone: *mut Self) -> *mut LoadElimination_AbstractMaps {
        let memory = Self::Allocate(this, size_of::<LoadElimination_AbstractMaps>());
        let p_1 = memory as *mut LoadElimination_AbstractMaps;
        LoadElimination_AbstractMaps::ctor(p_1, zone);
        p_1
    }

    #[inline]
    pub unsafe fn New_AbstractState(this: *mut Self) -> *mut LoadElimination_AbstractState {
        let memory = Self::Allocate(this, size_of::<LoadElimination_AbstractState>());
        let p_1 = memory as *mut LoadElimination_AbstractState;
        LoadElimination_AbstractState::ctor(p_1);
        p_1
    }

    #[inline]
    pub unsafe fn New_LoadTrustedPointerOperator(
        this: *mut Self,
        offset: i32,
        tag: TagRange,
    ) -> *mut LoadTrustedPointerOperator {
        let memory = Self::Allocate(this, size_of::<LoadTrustedPointerOperator>());
        let p_1 = memory as *mut LoadTrustedPointerOperator;
        LoadTrustedPointerOperator::ctor(p_1, offset, tag);
        p_1
    }

    #[inline]
    pub unsafe fn New_LoopInfo(
        this: *mut Self,
        parent_offset: i32,
        loop_start: i32,
        loop_end: i32,
        parameter_count: i32,
        register_count: i32,
        zone: *mut Self,
    ) -> *mut LoopInfo {
        let memory = Self::Allocate(this, size_of::<LoopInfo>());
        let p_1 = memory as *mut LoopInfo;
        LoopInfo::ctor_i32_i32_i32_i32_i32_Zone_ptr(
            p_1,
            parent_offset,
            loop_start,
            loop_end,
            parameter_count,
            register_count,
            zone,
        );
        p_1
    }

    #[inline]
    pub unsafe fn New_LoopTree(this: *mut Self, num_nodes: usize, zone: *mut Self) -> *mut LoopTree {
        let memory = Self::Allocate(this, size_of::<LoopTree>());
        let p_1 = memory as *mut LoopTree;
        LoopTree::ctor(p_1, num_nodes, zone);
        p_1
    }

    #[inline]
    pub unsafe fn New_MachineGraph(
        this: *mut Self,
        graph: *mut TFGraph,
        common: *mut CommonOperatorBuilder,
        machine: *mut MachineOperatorBuilder,
    ) -> *mut MachineGraph {
        let memory = Self::Allocate(this, size_of::<MachineGraph>());
        let p_1 = memory as *mut MachineGraph;
        MachineGraph::ctor(p_1, graph, common, machine);
        p_1
    }

    #[inline]
    pub unsafe fn New_MachineOperatorBuilder(
        this: *mut Self,
        zone: *mut Self,
        word: MachineRepresentation,
        supportedOperators: EnumSet<MachineOperatorBuilder_Flag, usize>,
        alignmentRequirements: MachineOperatorBuilder_AlignmentRequirements,
    ) -> *mut MachineOperatorBuilder {
        let memory = Self::Allocate(this, size_of::<MachineOperatorBuilder>());
        let p_1 = memory as *mut MachineOperatorBuilder;
        MachineOperatorBuilder::ctor(p_1, zone, word, supportedOperators, alignmentRequirements);
        p_1
    }

    #[inline]
    pub unsafe fn New_MapData(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<Map>,
        kind: ObjectDataKind,
    ) -> *mut MapData {
        let memory = Self::Allocate(this, size_of::<MapData>());
        let p_1 = memory as *mut MapData;
        MapData::ctor(p_1, broker, storage, instance_type, object, kind);
        p_1
    }

    #[inline]
    pub unsafe fn New_MegaDOMPropertyAccessFeedback(
        this: *mut Self,
        info_ref: FunctionTemplateInfoRef,
        slot_kind: FeedbackSlotKind,
    ) -> *mut MegaDOMPropertyAccessFeedback {
        let memory = Self::Allocate(this, size_of::<MegaDOMPropertyAccessFeedback>());
        let p_1 = memory as *mut MegaDOMPropertyAccessFeedback;
        MegaDOMPropertyAccessFeedback::ctor(p_1, info_ref, slot_kind);
        p_1
    }

    #[inline]
    pub unsafe fn New_NamedAccessFeedback_ZoneVector_OptionalObjectRef_ref(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        name: NameRef,
        maps: *const ZoneVector<MapRef>,
        handlers: *const ZoneVector<OptionalRef<ObjectRef>>,
        slot_kind: FeedbackSlotKind,
        has_deprecated_map_without_migration_target: bool,
    ) -> *mut NamedAccessFeedback {
        let memory = Self::Allocate(this, size_of::<NamedAccessFeedback>());
        let p_1 = memory as *mut NamedAccessFeedback;
        NamedAccessFeedback::ctor_ZoneVector_OptionalObjectRef_ref(
            p_1,
            broker,
            name,
            maps,
            handlers,
            slot_kind,
            has_deprecated_map_without_migration_target,
        );
        p_1
    }

    #[inline]
    pub unsafe fn New_NamedAccessFeedback(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        name: NameRef,
        maps: *const ZoneVector<MapRef>,
        slot_kind: FeedbackSlotKind,
        has_deprecated_map_without_migration_target: bool,
    ) -> *mut NamedAccessFeedback {
        let memory = Self::Allocate(this, size_of::<NamedAccessFeedback>());
        let p_1 = memory as *mut NamedAccessFeedback;
        NamedAccessFeedback::ctor(p_1, broker, name, maps, slot_kind, has_deprecated_map_without_migration_target);
        p_1
    }

    #[inline]
    pub unsafe fn New_NodeObservation(
        this: *mut Self,
        node_observer: *mut NodeObserver,
        node: *const Node,
        zone: *mut Self,
    ) -> *mut NodeObservation {
        let memory = Self::Allocate(this, size_of::<NodeObservation>());
        let p_1 = memory as *mut NodeObservation;
        NodeObservation::ctor(p_1, node_observer, node, zone);
        p_1
    }

    #[inline]
    pub unsafe fn New_NodeOriginTable_TFGraph_ptr(this: *mut Self, graph: *mut TFGraph) -> *mut NodeOriginTable {
        let memory = Self::Allocate(this, size_of::<NodeOriginTable>());
        let p_1 = memory as *mut NodeOriginTable;
        NodeOriginTable::ctor_TFGraph_ptr(p_1, graph);
        p_1
    }

    #[inline]
    pub unsafe fn New_NodeOriginTable(this: *mut Self, zone: *mut Self) -> *mut NodeOriginTable {
        let memory = Self::Allocate(this, size_of::<NodeOriginTable>());
        let p_1 = memory as *mut NodeOriginTable;
        NodeOriginTable::ctor(p_1, zone);
        p_1
    }

    #[inline]
    pub unsafe fn New_NullOperator(this: *mut Self, type_: ValueType) -> *mut NullOperator {
        let memory = Self::Allocate(this, size_of::<NullOperator>());
        let p_1 = memory as *mut NullOperator;
        NullOperator::ctor(p_1, type_);
        p_1
    }

    #[inline]
    pub unsafe fn New_ObjectData(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        object: Handle<Object>,
        kind: ObjectDataKind,
    ) -> *mut ObjectData {
        let memory = Self::Allocate(this, size_of::<ObjectData>());
        let p_1 = memory as *mut ObjectData;
        ObjectData::ctor(p_1, broker, storage, object, kind);
        p_1
    }

    #[inline]
    pub unsafe fn New_ObjectData_InstanceType(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        p3: InstanceType,
        object: Handle<Object>,
        kind: ObjectDataKind,
    ) -> *mut ObjectData {
        let memory = Self::Allocate(this, size_of::<ObjectData>());
        let p_1 = memory as *mut ObjectData;
        ObjectData::ctor_InstanceType(p_1, broker, storage, p3, object, kind);
        p_1
    }

    #[inline]
    pub unsafe fn New_ObserveNodeManager(this: *mut Self, zone: *mut Self) -> *mut ObserveNodeManager {
        let memory = Self::Allocate(this, size_of::<ObserveNodeManager>());
        let p_1 = memory as *mut ObserveNodeManager;
        ObserveNodeManager::ctor(p_1, zone);
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
    ) -> *mut Operator {
        let memory = Self::Allocate(this, size_of::<Operator>());
        let p_1 = memory as *mut Operator;
        Operator::ctor(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_const_i8_ptr(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: *const i8,
    ) -> *mut Operator1_const_i8_ptr {
        let memory = Self::Allocate(this, size_of::<Operator1_const_i8_ptr>());
        let p_1 = memory as *mut Operator1_const_i8_ptr;
        Operator1_const_i8_ptr::ctor_i8_ptr(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_const_ArrayType_ptr(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: *const ArrayType,
    ) -> *mut Operator1_const_ArrayType_ptr {
        let memory = Self::Allocate(this, size_of::<Operator1_const_ArrayType_ptr>());
        let p_1 = memory as *mut Operator1_const_ArrayType_ptr;
        Operator1_const_ArrayType_ptr::ctor_ArrayType_ptr(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_f64(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: f64,
    ) -> *mut Operator1_f64 {
        let memory = Self::Allocate(this, size_of::<Operator1_f64>());
        let p_1 = memory as *mut Operator1_f64;
        Operator1_f64::ctor_f64(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_f32(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: f32,
    ) -> *mut Operator1_f32 {
        let memory = Self::Allocate(this, size_of::<Operator1_f32>());
        let p_1 = memory as *mut Operator1_f32;
        Operator1_f32::ctor(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_i32(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: i32,
    ) -> *mut Operator1_i32 {
        let memory = Self::Allocate(this, size_of::<Operator1_i32>());
        let p_1 = memory as *mut Operator1_i32;
        Operator1_i32::ctor_i32(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_isize(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: isize,
    ) -> *mut Operator1_isize {
        let memory = Self::Allocate(this, size_of::<Operator1_isize>());
        let p_1 = memory as *mut Operator1_isize;
        Operator1_isize::ctor_isize(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_u32(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: u32,
    ) -> *mut Operator1_u32 {
        let memory = Self::Allocate(this, size_of::<Operator1_u32>());
        let p_1 = memory as *mut Operator1_u32;
        Operator1_u32::ctor_u32(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_usize(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: usize,
    ) -> *mut Operator1_usize {
        let memory = Self::Allocate(this, size_of::<Operator1_usize>());
        let p_1 = memory as *mut Operator1_usize;
        Operator1_usize::ctor_usize(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_AtomicMemoryOrder(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: AtomicMemoryOrder,
    ) -> *mut Operator1_AtomicMemoryOrder {
        let memory = Self::Allocate(this, size_of::<Operator1_AtomicMemoryOrder>());
        let p_1 = memory as *mut Operator1_AtomicMemoryOrder;
        Operator1_AtomicMemoryOrder::ctor_AtomicMemoryOrder(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_BranchHint(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: BranchHint,
    ) -> *mut Operator1_AtomicMemoryOrder {
        let memory = Self::Allocate(this, size_of::<Operator1_AtomicMemoryOrder>());
        let p_1 = memory as *mut Operator1_AtomicMemoryOrder;
        Operator1_AtomicMemoryOrder::ctor_BranchHint(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_CreateArgumentsType(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CreateArgumentsType,
    ) -> *mut Operator1_AtomicMemoryOrder {
        let memory = Self::Allocate(this, size_of::<Operator1_AtomicMemoryOrder>());
        let p_1 = memory as *mut Operator1_AtomicMemoryOrder;
        Operator1_AtomicMemoryOrder::ctor_CreateArgumentsType(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_ElementsKind(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ElementsKind,
    ) -> *mut Operator1_AtomicMemoryOrder {
        let memory = Self::Allocate(this, size_of::<Operator1_AtomicMemoryOrder>());
        let p_1 = memory as *mut Operator1_AtomicMemoryOrder;
        Operator1_AtomicMemoryOrder::ctor_ElementsKind(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_ExternalArrayType(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ExternalArrayType,
    ) -> *mut Operator1_u32 {
        let memory = Self::Allocate(this, size_of::<Operator1_u32>());
        let p_1 = memory as *mut Operator1_u32;
        Operator1_u32::ctor_ExternalArrayType(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_ExternalReference(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ExternalReference,
    ) -> *mut Operator1_ExternalReference {
        let memory = Self::Allocate(this, size_of::<Operator1_ExternalReference>());
        let p_1 = memory as *mut Operator1_ExternalReference;
        Operator1_ExternalReference::ctor_ExternalReference(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_Float64(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: Float64,
    ) -> *mut Operator1_Float64 {
        let memory = Self::Allocate(this, size_of::<Operator1_Float64>());
        let p_1 = memory as *mut Operator1_Float64;
        Operator1_Float64::ctor_Float64(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_Handle_FeedbackCell(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: Handle<FeedbackCell>,
    ) -> *mut Operator1_Handle_FeedbackCell {
        let memory = Self::Allocate(this, size_of::<Operator1_Handle_FeedbackCell>());
        let p_1 = memory as *mut Operator1_Handle_FeedbackCell;
        Operator1_Handle_FeedbackCell::ctor_Handle_FeedbackCell(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_Handle_HeapObject(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: Handle<HeapObject>,
    ) -> *mut Operator1_Handle_HeapObject {
        let memory = Self::Allocate(this, size_of::<Operator1_Handle_HeapObject>());
        let p_1 = memory as *mut Operator1_Handle_HeapObject;
        Operator1_Handle_HeapObject::ctor_Handle_HeapObject(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_MachineRepresentation(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: MachineRepresentation,
    ) -> *mut Operator1_AtomicMemoryOrder {
        let memory = Self::Allocate(this, size_of::<Operator1_AtomicMemoryOrder>());
        let p_1 = memory as *mut Operator1_AtomicMemoryOrder;
        Operator1_AtomicMemoryOrder::ctor_MachineRepresentation(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_ZoneCompactSet_MapRef(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ZoneCompactSet<MapRef>,
    ) -> *mut Operator1_ZoneCompactSet_MapRef {
        let memory = Self::Allocate(this, size_of::<Operator1_ZoneCompactSet_MapRef>());
        let p_1 = memory as *mut Operator1_ZoneCompactSet_MapRef;
        Operator1_ZoneCompactSet_MapRef::ctor_ZoneCompactSet_MapRef(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_54d3(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: TransitionAndStoreElementParameters,
    ) -> *mut Operator1_4b7a {
        let memory = Self::Allocate(this, size_of::<Operator1_4b7a>());
        let p_1 = memory as *mut Operator1_4b7a;
        Operator1_4b7a::ctor_TransitionAndStoreElementParameters(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_5bf1(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: TransitionAndStoreNonNumberElementParameters,
    ) -> *mut Operator1_6b58 {
        let memory = Self::Allocate(this, size_of::<Operator1_6b58>());
        let p_1 = memory as *mut Operator1_6b58;
        Operator1_6b58::ctor_TransitionAndStoreNonNumberElementParameters(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_cd6e(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: TransitionAndStoreNumberElementParameters,
    ) -> *mut Operator1_f154 {
        let memory = Self::Allocate(this, size_of::<Operator1_f154>());
        let p_1 = memory as *mut Operator1_f154;
        Operator1_f154::ctor_TransitionAndStoreNumberElementParameters(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_AllocateParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: AllocateParameters,
    ) -> *mut Operator1_AllocateParameters {
        let memory = Self::Allocate(this, size_of::<Operator1_AllocateParameters>());
        let p_1 = memory as *mut Operator1_AllocateParameters;
        Operator1_AllocateParameters::ctor_AllocateParameters(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_AssertParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: AssertParameters,
    ) -> *mut Operator1_AssertParameters {
        let memory = Self::Allocate(this, size_of::<Operator1_AssertParameters>());
        let p_1 = memory as *mut Operator1_AssertParameters;
        Operator1_AssertParameters::ctor_AssertParameters(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_AtomicLoadParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: AtomicLoadParameters,
    ) -> *mut Operator1_AtomicLoadParameters {
        let memory = Self::Allocate(this, size_of::<Operator1_AtomicLoadParameters>());
        let p_1 = memory as *mut Operator1_AtomicLoadParameters;
        Operator1_AtomicLoadParameters::ctor_AtomicLoadParameters(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_AtomicStoreParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: AtomicStoreParameters,
    ) -> *mut Operator1_AtomicStoreParameters {
        let memory = Self::Allocate(this, size_of::<Operator1_AtomicStoreParameters>());
        let p_1 = memory as *mut Operator1_AtomicStoreParameters;
        Operator1_AtomicStoreParameters::ctor_AtomicStoreParameters(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_BigIntOperationHint(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: BigIntOperationHint,
    ) -> *mut Operator1_AtomicMemoryOrder {
        let memory = Self::Allocate(this, size_of::<Operator1_AtomicMemoryOrder>());
        let p_1 = memory as *mut Operator1_AtomicMemoryOrder;
        Operator1_AtomicMemoryOrder::ctor_BigIntOperationHint(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_472e(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: BigIntOperationParameters,
    ) -> *mut Operator1_BigIntOperationParameters {
        let memory = Self::Allocate(this, size_of::<Operator1_BigIntOperationParameters>());
        let p_1 = memory as *mut Operator1_BigIntOperationParameters;
        Operator1_BigIntOperationParameters::ctor_BigIntOperationParameters(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_a76e(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CallForwardVarargsParameters,
    ) -> *mut Operator1_CallForwardVarargsParameters {
        let memory = Self::Allocate(this, size_of::<Operator1_CallForwardVarargsParameters>());
        let p_1 = memory as *mut Operator1_CallForwardVarargsParameters;
        Operator1_CallForwardVarargsParameters::ctor_CallForwardVarargsParameters(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_CallParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CallParameters,
    ) -> *mut Operator1_CallParameters {
        let memory = Self::Allocate(this, size_of::<Operator1_CallParameters>());
        let p_1 = memory as *mut Operator1_CallParameters;
        Operator1_CallParameters::ctor_CallParameters(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_CallRuntimeParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CallRuntimeParameters,
    ) -> *mut Operator1_CallRuntimeParameters {
        let memory = Self::Allocate(this, size_of::<Operator1_CallRuntimeParameters>());
        let p_1 = memory as *mut Operator1_CallRuntimeParameters;
        Operator1_CallRuntimeParameters::ctor_CallRuntimeParameters(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_6231(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CheckFloat64HoleParameters,
    ) -> *mut Operator1_CheckFloat64HoleParameters {
        let memory = Self::Allocate(this, size_of::<Operator1_CheckFloat64HoleParameters>());
        let p_1 = memory as *mut Operator1_CheckFloat64HoleParameters;
        Operator1_CheckFloat64HoleParameters::ctor_CheckFloat64HoleParameters(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_b1b9(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CheckHomomorphicParameters,
    ) -> *mut Operator1_CheckHomomorphicParameters {
        let memory = Self::Allocate(this, size_of::<Operator1_CheckHomomorphicParameters>());
        let p_1 = memory as *mut Operator1_CheckHomomorphicParameters;
        Operator1_CheckHomomorphicParameters::ctor_CheckHomomorphicParameters(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_CheckIfParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CheckIfParameters,
    ) -> *mut Operator1_CheckIfParameters {
        let memory = Self::Allocate(this, size_of::<Operator1_CheckIfParameters>());
        let p_1 = memory as *mut Operator1_CheckIfParameters;
        Operator1_CheckIfParameters::ctor_CheckIfParameters(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_CheckMapsParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CheckMapsParameters,
    ) -> *mut Operator1_CheckMapsParameters {
        let memory = Self::Allocate(this, size_of::<Operator1_CheckMapsParameters>());
        let p_1 = memory as *mut Operator1_CheckMapsParameters;
        Operator1_CheckMapsParameters::ctor_CheckMapsParameters(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_469a(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CheckMinusZeroParameters,
    ) -> *mut Operator1_CheckMinusZeroParameters {
        let memory = Self::Allocate(this, size_of::<Operator1_CheckMinusZeroParameters>());
        let p_1 = memory as *mut Operator1_CheckMinusZeroParameters;
        Operator1_CheckMinusZeroParameters::ctor_CheckMinusZeroParameters(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_CheckParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CheckParameters,
    ) -> *mut Operator1_CheckParameters {
        let memory = Self::Allocate(this, size_of::<Operator1_CheckParameters>());
        let p_1 = memory as *mut Operator1_CheckParameters;
        Operator1_CheckParameters::ctor_CheckParameters(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_536c(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CheckTaggedInputParameters,
    ) -> *mut Operator1_CheckTaggedInputParameters {
        let memory = Self::Allocate(this, size_of::<Operator1_CheckTaggedInputParameters>());
        let p_1 = memory as *mut Operator1_CheckTaggedInputParameters;
        Operator1_CheckTaggedInputParameters::ctor_CheckTaggedInputParameters(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_CloneObjectParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CloneObjectParameters,
    ) -> *mut Operator1_CloneObjectParameters {
        let memory = Self::Allocate(this, size_of::<Operator1_CloneObjectParameters>());
        let p_1 = memory as *mut Operator1_CloneObjectParameters;
        Operator1_CloneObjectParameters::ctor_CloneObjectParameters(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_09b1(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ConstructForwardVarargsParameters,
    ) -> *mut Operator1_f043 {
        let memory = Self::Allocate(this, size_of::<Operator1_f043>());
        let p_1 = memory as *mut Operator1_f043;
        Operator1_f043::ctor_ConstructForwardVarargsParameters(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_ConstructParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ConstructParameters,
    ) -> *mut Operator1_ConstructParameters {
        let memory = Self::Allocate(this, size_of::<Operator1_ConstructParameters>());
        let p_1 = memory as *mut Operator1_ConstructParameters;
        Operator1_ConstructParameters::ctor_ConstructParameters(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_ContextAccess(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ContextAccess,
    ) -> *mut Operator1_ContextAccess {
        let memory = Self::Allocate(this, size_of::<Operator1_ContextAccess>());
        let p_1 = memory as *mut Operator1_ContextAccess;
        Operator1_ContextAccess::ctor_ContextAccess(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_a381(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CreateArrayIteratorParameters,
    ) -> *mut Operator1_CreateArrayIteratorParameters {
        let memory = Self::Allocate(this, size_of::<Operator1_CreateArrayIteratorParameters>());
        let p_1 = memory as *mut Operator1_CreateArrayIteratorParameters;
        Operator1_CreateArrayIteratorParameters::ctor_CreateArrayIteratorParameters(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_CreateArrayParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CreateArrayParameters,
    ) -> *mut Operator1_CreateArrayParameters {
        let memory = Self::Allocate(this, size_of::<Operator1_CreateArrayParameters>());
        let p_1 = memory as *mut Operator1_CreateArrayParameters;
        Operator1_CreateArrayParameters::ctor_CreateArrayParameters(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_1823(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CreateBoundFunctionParameters,
    ) -> *mut Operator1_CreateBoundFunctionParameters {
        let memory = Self::Allocate(this, size_of::<Operator1_CreateBoundFunctionParameters>());
        let p_1 = memory as *mut Operator1_CreateBoundFunctionParameters;
        Operator1_CreateBoundFunctionParameters::ctor_CreateBoundFunctionParameters(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_0f05(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CreateCollectionIteratorParameters,
    ) -> *mut Operator1_304b {
        let memory = Self::Allocate(this, size_of::<Operator1_304b>());
        let p_1 = memory as *mut Operator1_304b;
        Operator1_304b::ctor_CreateCollectionIteratorParameters(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_e473(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CreateFunctionContextParameters,
    ) -> *mut Operator1_CreateFunctionContextParameters {
        let memory = Self::Allocate(this, size_of::<Operator1_CreateFunctionContextParameters>());
        let p_1 = memory as *mut Operator1_CreateFunctionContextParameters;
        Operator1_CreateFunctionContextParameters::ctor_CreateFunctionContextParameters(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_658c(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CreateGeneratorObjectParameters,
    ) -> *mut Operator1_CreateGeneratorObjectParameters {
        let memory = Self::Allocate(this, size_of::<Operator1_CreateGeneratorObjectParameters>());
        let p_1 = memory as *mut Operator1_CreateGeneratorObjectParameters;
        Operator1_CreateGeneratorObjectParameters::ctor_CreateGeneratorObjectParameters(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_cd96(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: CreateLiteralParameters,
    ) -> *mut Operator1_CreateLiteralParameters {
        let memory = Self::Allocate(this, size_of::<Operator1_CreateLiteralParameters>());
        let p_1 = memory as *mut Operator1_CreateLiteralParameters;
        Operator1_CreateLiteralParameters::ctor_CreateLiteralParameters(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_9ca9(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: DefineNamedOwnPropertyParameters,
    ) -> *mut Operator1_DefineNamedOwnPropertyParameters {
        let memory = Self::Allocate(this, size_of::<Operator1_DefineNamedOwnPropertyParameters>());
        let p_1 = memory as *mut Operator1_DefineNamedOwnPropertyParameters;
        Operator1_DefineNamedOwnPropertyParameters::ctor_DefineNamedOwnPropertyParameters(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_DeoptimizeParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: DeoptimizeParameters,
    ) -> *mut Operator1_DeoptimizeParameters {
        let memory = Self::Allocate(this, size_of::<Operator1_DeoptimizeParameters>());
        let p_1 = memory as *mut Operator1_DeoptimizeParameters;
        Operator1_DeoptimizeParameters::ctor_DeoptimizeParameters(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_ElementAccess(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ElementAccess,
    ) -> *mut Operator1_ElementAccess {
        let memory = Self::Allocate(this, size_of::<Operator1_ElementAccess>());
        let p_1 = memory as *mut Operator1_ElementAccess;
        Operator1_ElementAccess::ctor_ElementAccess(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_ElementsTransition(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ElementsTransition,
    ) -> *mut Operator1_ElementsTransition {
        let memory = Self::Allocate(this, size_of::<Operator1_ElementsTransition>());
        let p_1 = memory as *mut Operator1_ElementsTransition;
        Operator1_ElementsTransition::ctor_ElementsTransition(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_43d6(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ElementsTransitionWithMultipleSources,
    ) -> *mut Operator1_5b53 {
        let memory = Self::Allocate(this, size_of::<Operator1_5b53>());
        let p_1 = memory as *mut Operator1_5b53;
        Operator1_5b53::ctor_ElementsTransitionWithMultipleSources(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_EmbeddedHintParameter(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: EmbeddedHintParameter,
    ) -> *mut Operator1_EmbeddedHintParameter {
        let memory = Self::Allocate(this, size_of::<Operator1_EmbeddedHintParameter>());
        let p_1 = memory as *mut Operator1_EmbeddedHintParameter;
        Operator1_EmbeddedHintParameter::ctor_EmbeddedHintParameter(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_6d34(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ExitMachineGraphParameters,
    ) -> *mut Operator1_ExitMachineGraphParameters {
        let memory = Self::Allocate(this, size_of::<Operator1_ExitMachineGraphParameters>());
        let p_1 = memory as *mut Operator1_ExitMachineGraphParameters;
        Operator1_ExitMachineGraphParameters::ctor_ExitMachineGraphParameters(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_FastApiCallParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: FastApiCallParameters,
    ) -> *mut Operator1_FastApiCallParameters {
        let memory = Self::Allocate(this, size_of::<Operator1_FastApiCallParameters>());
        let p_1 = memory as *mut Operator1_FastApiCallParameters;
        Operator1_FastApiCallParameters::ctor_FastApiCallParameters(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_FeedbackParameter(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: FeedbackParameter,
    ) -> *mut Operator1_FeedbackParameter {
        let memory = Self::Allocate(this, size_of::<Operator1_FeedbackParameter>());
        let p_1 = memory as *mut Operator1_FeedbackParameter;
        Operator1_FeedbackParameter::ctor_FeedbackParameter(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_FeedbackSource(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: FeedbackSource,
    ) -> *mut Operator1_FeedbackSource {
        let memory = Self::Allocate(this, size_of::<Operator1_FeedbackSource>());
        let p_1 = memory as *mut Operator1_FeedbackSource;
        Operator1_FeedbackSource::ctor_FeedbackSource(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_FieldAccess(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: FieldAccess,
    ) -> *mut Operator1_FieldAccess {
        let memory = Self::Allocate(this, size_of::<Operator1_FieldAccess>());
        let p_1 = memory as *mut Operator1_FieldAccess;
        Operator1_FieldAccess::ctor_FieldAccess(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_ForInParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ForInParameters,
    ) -> *mut Operator1_ForInParameters {
        let memory = Self::Allocate(this, size_of::<Operator1_ForInParameters>());
        let p_1 = memory as *mut Operator1_ForInParameters;
        Operator1_ForInParameters::ctor_ForInParameters(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_ForOfNextParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ForOfNextParameters,
    ) -> *mut Operator1_ForOfNextParameters {
        let memory = Self::Allocate(this, size_of::<Operator1_ForOfNextParameters>());
        let p_1 = memory as *mut Operator1_ForOfNextParameters;
        Operator1_ForOfNextParameters::ctor_ForOfNextParameters(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_FrameStateInfo(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: FrameStateInfo,
    ) -> *mut Operator1_FrameStateInfo {
        let memory = Self::Allocate(this, size_of::<Operator1_FrameStateInfo>());
        let p_1 = memory as *mut Operator1_FrameStateInfo;
        Operator1_FrameStateInfo::ctor_FrameStateInfo(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_GetIteratorParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: GetIteratorParameters,
    ) -> *mut Operator1_GetIteratorParameters {
        let memory = Self::Allocate(this, size_of::<Operator1_GetIteratorParameters>());
        let p_1 = memory as *mut Operator1_GetIteratorParameters;
        Operator1_GetIteratorParameters::ctor_GetIteratorParameters(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_41e7(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: GetTemplateObjectParameters,
    ) -> *mut Operator1_GetTemplateObjectParameters {
        let memory = Self::Allocate(this, size_of::<Operator1_GetTemplateObjectParameters>());
        let p_1 = memory as *mut Operator1_GetTemplateObjectParameters;
        Operator1_GetTemplateObjectParameters::ctor_GetTemplateObjectParameters(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_4ea0(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: GrowFastElementsParameters,
    ) -> *mut Operator1_GrowFastElementsParameters {
        let memory = Self::Allocate(this, size_of::<Operator1_GrowFastElementsParameters>());
        let p_1 = memory as *mut Operator1_GrowFastElementsParameters;
        Operator1_GrowFastElementsParameters::ctor_GrowFastElementsParameters(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_IfValueParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: IfValueParameters,
    ) -> *mut Operator1_IfValueParameters {
        let memory = Self::Allocate(this, size_of::<Operator1_IfValueParameters>());
        let p_1 = memory as *mut Operator1_IfValueParameters;
        Operator1_IfValueParameters::ctor_IfValueParameters(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_JSWasmCallParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: JSWasmCallParameters,
    ) -> *mut Operator1_JSWasmCallParameters {
        let memory = Self::Allocate(this, size_of::<Operator1_JSWasmCallParameters>());
        let p_1 = memory as *mut Operator1_JSWasmCallParameters;
        Operator1_JSWasmCallParameters::ctor_JSWasmCallParameters(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_bb6d(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: LoadDictionaryFieldParameters,
    ) -> *mut Operator1_LoadDictionaryFieldParameters {
        let memory = Self::Allocate(this, size_of::<Operator1_LoadDictionaryFieldParameters>());
        let p_1 = memory as *mut Operator1_LoadDictionaryFieldParameters;
        Operator1_LoadDictionaryFieldParameters::ctor_LoadDictionaryFieldParameters(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_LoadGlobalParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: LoadGlobalParameters,
    ) -> *mut Operator1_LoadGlobalParameters {
        let memory = Self::Allocate(this, size_of::<Operator1_LoadGlobalParameters>());
        let p_1 = memory as *mut Operator1_LoadGlobalParameters;
        Operator1_LoadGlobalParameters::ctor_LoadGlobalParameters(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_LoadLaneParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: LoadLaneParameters,
    ) -> *mut Operator1_LoadLaneParameters {
        let memory = Self::Allocate(this, size_of::<Operator1_LoadLaneParameters>());
        let p_1 = memory as *mut Operator1_LoadLaneParameters;
        Operator1_LoadLaneParameters::ctor_LoadLaneParameters(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_NamedAccess(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: NamedAccess,
    ) -> *mut Operator1_NamedAccess {
        let memory = Self::Allocate(this, size_of::<Operator1_NamedAccess>());
        let p_1 = memory as *mut Operator1_NamedAccess;
        Operator1_NamedAccess::ctor_NamedAccess(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_f89f(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: NewArgumentsElementsParameters,
    ) -> *mut Operator1_NewArgumentsElementsParameters {
        let memory = Self::Allocate(this, size_of::<Operator1_NewArgumentsElementsParameters>());
        let p_1 = memory as *mut Operator1_NewArgumentsElementsParameters;
        Operator1_NewArgumentsElementsParameters::ctor_NewArgumentsElementsParameters(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_2983(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: NumberOperationParameters,
    ) -> *mut Operator1_NumberOperationParameters {
        let memory = Self::Allocate(this, size_of::<Operator1_NumberOperationParameters>());
        let p_1 = memory as *mut Operator1_NumberOperationParameters;
        Operator1_NumberOperationParameters::ctor_NumberOperationParameters(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_ObjectAccess(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ObjectAccess,
    ) -> *mut Operator1_ObjectAccess {
        let memory = Self::Allocate(this, size_of::<Operator1_ObjectAccess>());
        let p_1 = memory as *mut Operator1_ObjectAccess;
        Operator1_ObjectAccess::ctor_ObjectAccess(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_ObjectStateInfo(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ObjectStateInfo,
    ) -> *mut Operator1_ObjectStateInfo {
        let memory = Self::Allocate(this, size_of::<Operator1_ObjectStateInfo>());
        let p_1 = memory as *mut Operator1_ObjectStateInfo;
        Operator1_ObjectStateInfo::ctor_ObjectStateInfo(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_ParameterInfo(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ParameterInfo,
    ) -> *mut Operator1_ParameterInfo {
        let memory = Self::Allocate(this, size_of::<Operator1_ParameterInfo>());
        let p_1 = memory as *mut Operator1_ParameterInfo;
        Operator1_ParameterInfo::ctor_ParameterInfo(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_PropertyAccess(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: PropertyAccess,
    ) -> *mut Operator1_PropertyAccess {
        let memory = Self::Allocate(this, size_of::<Operator1_PropertyAccess>());
        let p_1 = memory as *mut Operator1_PropertyAccess;
        Operator1_PropertyAccess::ctor_PropertyAccess(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_da73(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: RelocatablePtrConstantInfo,
    ) -> *mut Operator1_RelocatablePtrConstantInfo {
        let memory = Self::Allocate(this, size_of::<Operator1_RelocatablePtrConstantInfo>());
        let p_1 = memory as *mut Operator1_RelocatablePtrConstantInfo;
        Operator1_RelocatablePtrConstantInfo::ctor_RelocatablePtrConstantInfo(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_cbcf(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: SLVerifierHintParameters,
    ) -> *mut Operator1_SLVerifierHintParameters {
        let memory = Self::Allocate(this, size_of::<Operator1_SLVerifierHintParameters>());
        let p_1 = memory as *mut Operator1_SLVerifierHintParameters;
        Operator1_SLVerifierHintParameters::ctor_SLVerifierHintParameters(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_ScopeInfoRef(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: ScopeInfoRef,
    ) -> *mut Operator1_ScopeInfoRef {
        let memory = Self::Allocate(this, size_of::<Operator1_ScopeInfoRef>());
        let p_1 = memory as *mut Operator1_ScopeInfoRef;
        Operator1_ScopeInfoRef::ctor_ScopeInfoRef(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_SelectParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: SelectParameters,
    ) -> *mut Operator1_SelectParameters {
        let memory = Self::Allocate(this, size_of::<Operator1_SelectParameters>());
        let p_1 = memory as *mut Operator1_SelectParameters;
        Operator1_SelectParameters::ctor_SelectParameters(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_d5cb(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: SetPrototypePropertiesParameters,
    ) -> *mut Operator1_SetPrototypePropertiesParameters {
        let memory = Self::Allocate(this, size_of::<Operator1_SetPrototypePropertiesParameters>());
        let p_1 = memory as *mut Operator1_SetPrototypePropertiesParameters;
        Operator1_SetPrototypePropertiesParameters::ctor_SetPrototypePropertiesParameters(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_SharedFunctionInfoRef(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: SharedFunctionInfoRef,
    ) -> *mut Operator1_SharedFunctionInfoRef {
        let memory = Self::Allocate(this, size_of::<Operator1_SharedFunctionInfoRef>());
        let p_1 = memory as *mut Operator1_SharedFunctionInfoRef;
        Operator1_SharedFunctionInfoRef::ctor_SharedFunctionInfoRef(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_S128ImmediateParameter(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: S128ImmediateParameter,
    ) -> *mut Operator1_S128ImmediateParameter {
        let memory = Self::Allocate(this, size_of::<Operator1_S128ImmediateParameter>());
        let p_1 = memory as *mut Operator1_S128ImmediateParameter;
        Operator1_S128ImmediateParameter::ctor_S128ImmediateParameter(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_SparseInputMask(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: SparseInputMask,
    ) -> *mut Operator1_SparseInputMask {
        let memory = Self::Allocate(this, size_of::<Operator1_SparseInputMask>());
        let p_1 = memory as *mut Operator1_SparseInputMask;
        Operator1_SparseInputMask::ctor_SparseInputMask(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_ce42(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: SpeculativeBigIntAsNParameters,
    ) -> *mut Operator1_SpeculativeBigIntAsNParameters {
        let memory = Self::Allocate(this, size_of::<Operator1_SpeculativeBigIntAsNParameters>());
        let p_1 = memory as *mut Operator1_SpeculativeBigIntAsNParameters;
        Operator1_SpeculativeBigIntAsNParameters::ctor_SpeculativeBigIntAsNParameters(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_StackCheckKind(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: StackCheckKind,
    ) -> *mut Operator1_AtomicMemoryOrder {
        let memory = Self::Allocate(this, size_of::<Operator1_AtomicMemoryOrder>());
        let p_1 = memory as *mut Operator1_AtomicMemoryOrder;
        Operator1_AtomicMemoryOrder::ctor_StackCheckKind(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_StoreGlobalParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: StoreGlobalParameters,
    ) -> *mut Operator1_StoreGlobalParameters {
        let memory = Self::Allocate(this, size_of::<Operator1_StoreGlobalParameters>());
        let p_1 = memory as *mut Operator1_StoreGlobalParameters;
        Operator1_StoreGlobalParameters::ctor_StoreGlobalParameters(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_StoreLaneParameters(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: StoreLaneParameters,
    ) -> *mut Operator1_StoreLaneParameters {
        let memory = Self::Allocate(this, size_of::<Operator1_StoreLaneParameters>());
        let p_1 = memory as *mut Operator1_StoreLaneParameters;
        Operator1_StoreLaneParameters::ctor_StoreLaneParameters(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_TrapId(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: TrapId,
    ) -> *mut Operator1_i32 {
        let memory = Self::Allocate(this, size_of::<Operator1_i32>());
        let p_1 = memory as *mut Operator1_i32;
        Operator1_i32::ctor_TrapId(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_Type(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: Type,
    ) -> *mut Operator1_Type {
        let memory = Self::Allocate(this, size_of::<Operator1_Type>());
        let p_1 = memory as *mut Operator1_Type;
        Operator1_Type::ctor_Type(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_TypedObjectStateInfo(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: TypedObjectStateInfo,
    ) -> *mut Operator1_TypedObjectStateInfo {
        let memory = Self::Allocate(this, size_of::<Operator1_TypedObjectStateInfo>());
        let p_1 = memory as *mut Operator1_TypedObjectStateInfo;
        Operator1_TypedObjectStateInfo::ctor_TypedObjectStateInfo(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_TypedStateValueInfo(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: TypedStateValueInfo,
    ) -> *mut Operator1_TypedStateValueInfo {
        let memory = Self::Allocate(this, size_of::<Operator1_TypedStateValueInfo>());
        let p_1 = memory as *mut Operator1_TypedStateValueInfo;
        Operator1_TypedStateValueInfo::ctor_TypedStateValueInfo(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_UseInfo(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: UseInfo,
    ) -> *mut Operator1_UseInfo {
        let memory = Self::Allocate(this, size_of::<Operator1_UseInfo>());
        let p_1 = memory as *mut Operator1_UseInfo;
        Operator1_UseInfo::ctor_UseInfo(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_WasmElementInfo(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: WasmElementInfo,
    ) -> *mut Operator1_WasmElementInfo {
        let memory = Self::Allocate(this, size_of::<Operator1_WasmElementInfo>());
        let p_1 = memory as *mut Operator1_WasmElementInfo;
        Operator1_WasmElementInfo::ctor_WasmElementInfo(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_WasmFieldInfo(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: WasmFieldInfo,
    ) -> *mut Operator1_WasmFieldInfo {
        let memory = Self::Allocate(this, size_of::<Operator1_WasmFieldInfo>());
        let p_1 = memory as *mut Operator1_WasmFieldInfo;
        Operator1_WasmFieldInfo::ctor_WasmFieldInfo(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_Operator1_WasmTypeCheckConfig(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        mnemonic: *const i8,
        value_in: usize,
        effect_in: usize,
        control_in: usize,
        value_out: usize,
        effect_out: usize,
        control_out: usize,
        parameter: WasmTypeCheckConfig,
    ) -> *mut Operator1_WasmTypeCheckConfig {
        let memory = Self::Allocate(this, size_of::<Operator1_WasmTypeCheckConfig>());
        let p_1 = memory as *mut Operator1_WasmTypeCheckConfig;
        Operator1_WasmTypeCheckConfig::ctor_WasmTypeCheckConfig(
            p_1,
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
        p_1
    }

    #[inline]
    pub unsafe fn New_PendingAssessment(
        this: *mut Self,
        zone: *mut Self,
        origin: *const InstructionBlock,
        operand: InstructionOperand,
    ) -> *mut PendingAssessment {
        let memory = Self::Allocate(this, size_of::<PendingAssessment>());
        let p_1 = memory as *mut PendingAssessment;
        PendingAssessment::ctor(p_1, zone, origin, operand);
        p_1
    }

    #[inline]
    pub unsafe fn New_PhiInstruction(
        this: *mut Self,
        zone: *mut Self,
        virtual_register: i32,
        input_count: usize,
    ) -> *mut PhiInstruction {
        let memory = Self::Allocate(this, size_of::<PhiInstruction>());
        let p_1 = memory as *mut PhiInstruction;
        PhiInstruction::ctor(p_1, zone, virtual_register, input_count);
        p_1
    }

    #[inline]
    pub unsafe fn New_PropertyCellData(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<PropertyCell>,
        kind: ObjectDataKind,
    ) -> *mut PropertyCellData {
        let memory = Self::Allocate(this, size_of::<PropertyCellData>());
        let p_1 = memory as *mut PropertyCellData;
        PropertyCellData::ctor(p_1, broker, storage, instance_type, object, kind);
        p_1
    }

    #[inline]
    pub unsafe fn New_ProxyFeedback(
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
        let memory = Self::Allocate(this, size_of::<ProxyFeedback>());
        let p_1 = memory as *mut ProxyFeedback;
        ProxyFeedback::ctor(
            p_1,
            name,
            receiver_map,
            target_map,
            handler_map,
            trap_method,
            handler_smi,
            frequency,
            slot_kind,
        );
        p_1
    }

    #[inline]
    pub unsafe fn New_RefsMap(this: *mut Self, capacity: u32, match_: AddressMatcher, zone: *mut Self) -> *mut RefsMap {
        let memory = Self::Allocate(this, size_of::<RefsMap>());
        let p_1 = memory as *mut RefsMap;
        RefsMap::ctor_u32(p_1, capacity, match_, zone);
        p_1
    }

    #[inline]
    pub unsafe fn New_RegExpLiteralFeedback(
        this: *mut Self,
        p1: RegExpBoilerplateDescriptionRef,
        p2: FeedbackSlotKind,
    ) -> *mut RegExpLiteralFeedback {
        let memory = Self::Allocate(this, size_of::<RegExpLiteralFeedback>());
        let p_1 = memory as *mut RegExpLiteralFeedback;
        RegExpLiteralFeedback::ctor(p_1, p1, p2);
        p_1
    }

    #[inline]
    pub unsafe fn New_RegisterAllocationData(
        this: *mut Self,
        config: *const RegisterConfiguration,
        allocation_zone: *mut Self,
        frame: *mut Frame,
        code: *mut InstructionSequence,
        tick_counter: *mut TickCounter,
        debug_name: *const i8,
    ) -> *mut RegisterAllocationData {
        let memory = Self::Allocate(this, size_of::<RegisterAllocationData>());
        let p_1 = memory as *mut RegisterAllocationData;
        RegisterAllocationData::ctor(p_1, config, allocation_zone, frame, code, tick_counter, debug_name);
        p_1
    }

    #[inline]
    pub unsafe fn New_PhiMapValue(
        this: *mut Self,
        phi: *mut PhiInstruction,
        block: *const InstructionBlock,
        zone: *mut Self,
    ) -> *mut RegisterAllocationData_PhiMapValue {
        let memory = Self::Allocate(this, size_of::<RegisterAllocationData_PhiMapValue>());
        let p_1 = memory as *mut RegisterAllocationData_PhiMapValue;
        RegisterAllocationData_PhiMapValue::ctor(p_1, phi, block, zone);
        p_1
    }

    #[inline]
    pub unsafe fn New_RegisterAllocatorVerifier(
        this: *mut Self,
        zone: *mut Self,
        sequence: *const InstructionSequence,
        frame: *const Frame,
    ) -> *mut RegisterAllocatorVerifier {
        let memory = Self::Allocate(this, size_of::<RegisterAllocatorVerifier>());
        let p_1 = memory as *mut RegisterAllocatorVerifier;
        RegisterAllocatorVerifier::ctor(p_1, zone, sequence, frame);
        p_1
    }

    #[inline]
    pub unsafe fn New_DelayedAssessments(
        this: *mut Self,
        zone: *mut Self,
    ) -> *mut RegisterAllocatorVerifier_DelayedAssessments {
        let memory = Self::Allocate(this, size_of::<RegisterAllocatorVerifier_DelayedAssessments>());
        let p_1 = memory as *mut RegisterAllocatorVerifier_DelayedAssessments;
        RegisterAllocatorVerifier_DelayedAssessments::ctor(p_1, zone);
        p_1
    }

    #[inline]
    pub unsafe fn New_Schedule(this: *mut Self, zone: *mut Self, node_count_hint: usize) -> *mut Schedule {
        let memory = Self::Allocate(this, size_of::<Schedule>());
        let p_1 = memory as *mut Schedule;
        Schedule::ctor(p_1, zone, node_count_hint);
        p_1
    }

    #[inline]
    pub unsafe fn New_ScriptContextTableData(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        storage: *mut *mut ObjectData,
        instance_type: InstanceType,
        object: Handle<ScriptContextTable>,
        kind: ObjectDataKind,
    ) -> *mut ScriptContextTableData {
        let memory = Self::Allocate(this, size_of::<ScriptContextTableData>());
        let p_1 = memory as *mut ScriptContextTableData;
        ScriptContextTableData::ctor(p_1, broker, storage, instance_type, object, kind);
        p_1
    }

    #[inline]
    pub unsafe fn New_SimplifiedLoweringVerifier(
        this: *mut Self,
        zone: *mut Self,
        graph: *mut TFGraph,
    ) -> *mut SimplifiedLoweringVerifier {
        let memory = Self::Allocate(this, size_of::<SimplifiedLoweringVerifier>());
        let p_1 = memory as *mut SimplifiedLoweringVerifier;
        SimplifiedLoweringVerifier::ctor(p_1, zone, graph);
        p_1
    }

    #[inline]
    pub unsafe fn New_SimplifiedOperatorBuilder(this: *mut Self, zone: *mut Self) -> *mut SimplifiedOperatorBuilder {
        let memory = Self::Allocate(this, size_of::<SimplifiedOperatorBuilder>());
        let p_1 = memory as *mut SimplifiedOperatorBuilder;
        SimplifiedOperatorBuilder::ctor(p_1, zone);
        p_1
    }

    #[inline]
    pub unsafe fn New_CheckBoundsOperator(
        this: *mut Self,
        feedback: FeedbackSource,
        flags: Flags<u8, u8>,
    ) -> *mut SimplifiedOperatorGlobalCache_CheckBoundsOperator {
        let memory = Self::Allocate(this, size_of::<SimplifiedOperatorGlobalCache_CheckBoundsOperator>());
        let p_1 = memory as *mut SimplifiedOperatorGlobalCache_CheckBoundsOperator;
        SimplifiedOperatorGlobalCache_CheckBoundsOperator::ctor(p_1, feedback, flags);
        p_1
    }

    #[inline]
    pub unsafe fn New_CheckedUint32BoundsOperator(
        this: *mut Self,
        feedback: FeedbackSource,
        flags: Flags<u8, u8>,
    ) -> *mut SimplifiedOperatorGlobalCache_CheckedUint32BoundsOperator {
        let memory = Self::Allocate(this, size_of::<SimplifiedOperatorGlobalCache_CheckedUint32BoundsOperator>());
        let p_1 = memory as *mut SimplifiedOperatorGlobalCache_CheckedUint32BoundsOperator;
        SimplifiedOperatorGlobalCache_CheckedUint32BoundsOperator::ctor(p_1, feedback, flags);
        p_1
    }

    #[inline]
    pub unsafe fn New_CheckedUint64BoundsOperator(
        this: *mut Self,
        feedback: FeedbackSource,
        flags: Flags<u8, u8>,
    ) -> *mut SimplifiedOperatorGlobalCache_CheckedUint64BoundsOperator {
        let memory = Self::Allocate(this, size_of::<SimplifiedOperatorGlobalCache_CheckedUint64BoundsOperator>());
        let p_1 = memory as *mut SimplifiedOperatorGlobalCache_CheckedUint64BoundsOperator;
        SimplifiedOperatorGlobalCache_CheckedUint64BoundsOperator::ctor(p_1, feedback, flags);
        p_1
    }

    #[inline]
    pub unsafe fn New_SourcePositionTable(this: *mut Self, graph: *mut TFGraph) -> *mut SourcePositionTable {
        let memory = Self::Allocate(this, size_of::<SourcePositionTable>());
        let p_1 = memory as *mut SourcePositionTable;
        SourcePositionTable::ctor(p_1, graph);
        p_1
    }

    #[inline]
    pub unsafe fn New_SpecialRPONumberer(
        this: *mut Self,
        zone: *mut Self,
        schedule: *mut Schedule,
    ) -> *mut SpecialRPONumberer {
        let memory = Self::Allocate(this, size_of::<SpecialRPONumberer>());
        let p_1 = memory as *mut SpecialRPONumberer;
        SpecialRPONumberer::ctor(p_1, zone, schedule);
        p_1
    }

    #[inline]
    pub unsafe fn New_SpillRange(this: *mut Self, parent: *mut TopLevelLiveRange, zone: *mut Self) -> *mut SpillRange {
        let memory = Self::Allocate(this, size_of::<SpillRange>());
        let p_1 = memory as *mut SpillRange;
        SpillRange::ctor(p_1, parent, zone);
        p_1
    }

    #[inline]
    pub unsafe fn New_StackSlotOperator(
        this: *mut Self,
        size: i32,
        alignment: i32,
        is_tagged: bool,
    ) -> *mut StackSlotOperator {
        let memory = Self::Allocate(this, size_of::<StackSlotOperator>());
        let p_1 = memory as *mut StackSlotOperator;
        StackSlotOperator::ctor(p_1, size, alignment, is_tagged);
        p_1
    }

    #[inline]
    pub unsafe fn New_TFGraph(this: *mut Self, zone: *mut Self) -> *mut TFGraph {
        let memory = Self::Allocate(this, size_of::<TFGraph>());
        let p_1 = memory as *mut TFGraph;
        TFGraph::ctor(p_1, zone);
        p_1
    }

    #[inline]
    pub unsafe fn New_TemplateObjectFeedback(
        this: *mut Self,
        p1: JSArrayRef,
        p2: FeedbackSlotKind,
    ) -> *mut TemplateObjectFeedback {
        let memory = Self::Allocate(this, size_of::<TemplateObjectFeedback>());
        let p_1 = memory as *mut TemplateObjectFeedback;
        TemplateObjectFeedback::ctor(p_1, p1, p2);
        p_1
    }

    #[inline]
    pub unsafe fn New_TopLevelLiveRange(
        this: *mut Self,
        vreg: i32,
        rep: MachineRepresentation,
        zone: *mut Self,
    ) -> *mut TopLevelLiveRange {
        let memory = Self::Allocate(this, size_of::<TopLevelLiveRange>());
        let p_1 = memory as *mut TopLevelLiveRange;
        TopLevelLiveRange::ctor(p_1, vreg, rep, zone);
        p_1
    }

    #[inline]
    pub unsafe fn New_TypeOfOpFeedback(
        this: *mut Self,
        p1: TypeOfFeedback_Result_,
        p2: FeedbackSlotKind,
    ) -> *mut TypeOfOpFeedback {
        let memory = Self::Allocate(this, size_of::<TypeOfOpFeedback>());
        let p_1 = memory as *mut TypeOfOpFeedback;
        TypeOfOpFeedback::ctor(p_1, p1, p2);
        p_1
    }

    #[inline]
    pub unsafe fn New_UsePosition(
        this: *mut Self,
        pos: LifetimePosition,
        operand: *mut InstructionOperand,
        hint: *mut rt::c_void,
        hint_type: UsePositionHintType,
    ) -> *mut UsePosition {
        let memory = Self::Allocate(this, size_of::<UsePosition>());
        let p_1 = memory as *mut UsePosition;
        UsePosition::ctor(p_1, pos, operand, hint, hint_type);
        p_1
    }

    #[inline]
    pub unsafe fn New_VirtualObject(
        this: *mut Self,
        var_states: *mut VariableTracker,
        id: u32,
        size: i32,
    ) -> *mut VirtualObject {
        let memory = Self::Allocate(this, size_of::<VirtualObject>());
        let p_1 = memory as *mut VirtualObject;
        VirtualObject::ctor(p_1, var_states, id, size);
        p_1
    }

    #[inline]
    pub unsafe fn internal_New_AbstractState_HalfState_HalfState_102_92b7a(
        this: *mut Self,
        mutable_state: WasmLoadElimination_HalfState,
        immutable_state: WasmLoadElimination_HalfState,
    ) -> *mut WasmLoadElimination_AbstractState {
        let memory = Self::Allocate(this, size_of::<WasmLoadElimination_AbstractState>());
        let p_1 = memory as *mut WasmLoadElimination_AbstractState;
        WasmLoadElimination_AbstractState::ctor_HalfState(p_1, mutable_state, immutable_state);
        p_1
    }

    #[inline]
    pub unsafe fn New_CompareChainNode(
        this: *mut Self,
        n: OpIndex,
        l: *mut CompareChainNode,
        r: *mut CompareChainNode,
    ) -> *mut CompareChainNode {
        let memory = Self::Allocate(this, size_of::<CompareChainNode>());
        let p_1 = memory as *mut CompareChainNode;
        CompareChainNode::ctor(p_1, n, l, r);
        p_1
    }

    #[inline]
    pub unsafe fn New_Graph_Zone_ptr(
        this: *mut Self,
        graph_zone: *mut Self,
        origin: Graph_Origin,
        initial_capacity: usize,
    ) -> *mut Graph {
        let memory = Self::Allocate(this, size_of::<Graph>());
        let p_1 = memory as *mut Graph;
        Graph::ctor(p_1, graph_zone, origin, initial_capacity);
        p_1
    }

    #[inline]
    pub unsafe fn New_Simd128UseMap(this: *mut Self, graph: *const Graph, zone: *mut Self) -> *mut Simd128UseMap {
        let memory = Self::Allocate(this, size_of::<Simd128UseMap>());
        let p_1 = memory as *mut Simd128UseMap;
        Simd128UseMap::ctor(p_1, graph, zone);
        p_1
    }

    #[inline]
    pub unsafe fn New_Deduplicator(
        this: *mut Self,
        string_ids: *const ZoneVector<StringEscapeAnalysisReducer_6c3f_ElidedStringPart>,
    ) -> *mut StringEscapeAnalysisReducer_6c3f_Deduplicator {
        let memory = Self::Allocate(this, size_of::<StringEscapeAnalysisReducer_6c3f_Deduplicator>());
        let p_1 = memory as *mut StringEscapeAnalysisReducer_6c3f_Deduplicator;
        StringEscapeAnalysisReducer_6c3f_Deduplicator::ctor(p_1, string_ids);
        p_1
    }

    #[inline]
    pub unsafe fn New_WasmShuffleAnalyzer(
        this: *mut Self,
        phase_zone: *mut Self,
        input_graph: *const Graph,
    ) -> *mut WasmShuffleAnalyzer {
        let memory = Self::Allocate(this, size_of::<WasmShuffleAnalyzer>());
        let p_1 = memory as *mut WasmShuffleAnalyzer;
        WasmShuffleAnalyzer::ctor(p_1, phase_zone, input_graph);
        p_1
    }

    #[inline]
    pub unsafe fn New_FeedbackSlotCache(this: *mut Self, zone: *mut Self) -> *mut BytecodeGenerator_FeedbackSlotCache {
        let memory = Self::Allocate(this, size_of::<BytecodeGenerator_FeedbackSlotCache>());
        let p_1 = memory as *mut BytecodeGenerator_FeedbackSlotCache;
        BytecodeGenerator_FeedbackSlotCache::ctor(p_1, zone);
        p_1
    }

    #[inline]
    pub unsafe fn New_BytecodeLabels(this: *mut Self, zone: *mut Self) -> *mut BytecodeLabels {
        let memory = Self::Allocate(this, size_of::<BytecodeLabels>());
        let p_1 = memory as *mut BytecodeLabels;
        BytecodeLabels::ctor(p_1, zone);
        p_1
    }

    #[inline]
    pub unsafe fn New_BytecodeRegisterOptimizer(
        this: *mut Self,
        zone: *mut Self,
        register_allocator: *mut BytecodeRegisterAllocator,
        fixed_registers_count: i32,
        parameter_count: i32,
        bytecode_writer: *mut BytecodeRegisterOptimizer_BytecodeWriter,
    ) -> *mut BytecodeRegisterOptimizer {
        let memory = Self::Allocate(this, size_of::<BytecodeRegisterOptimizer>());
        let p_1 = memory as *mut BytecodeRegisterOptimizer;
        BytecodeRegisterOptimizer::ctor(
            p_1,
            zone,
            register_allocator,
            fixed_registers_count,
            parameter_count,
            bytecode_writer,
        );
        p_1
    }

    #[inline]
    pub unsafe fn New_RegisterInfo(
        this: *mut Self,
        reg: crate::src::interpreter::bytecode_register::Register,
        equivalence_id: u32,
        materialized: bool,
        allocated: bool,
    ) -> *mut BytecodeRegisterOptimizer_RegisterInfo {
        let memory = Self::Allocate(this, size_of::<BytecodeRegisterOptimizer_RegisterInfo>());
        let p_1 = memory as *mut BytecodeRegisterOptimizer_RegisterInfo;
        BytecodeRegisterOptimizer_RegisterInfo::ctor(p_1, reg, equivalence_id, materialized, allocated);
        p_1
    }

    #[inline]
    pub unsafe fn New_ConstantArraySlice(
        this: *mut Self,
        zone: *mut Self,
        start_index: usize,
        capacity: usize,
        operand_size: OperandSize,
    ) -> *mut ConstantArrayBuilder_ConstantArraySlice {
        let memory = Self::Allocate(this, size_of::<ConstantArrayBuilder_ConstantArraySlice>());
        let p_1 = memory as *mut ConstantArrayBuilder_ConstantArraySlice;
        ConstantArrayBuilder_ConstantArraySlice::ctor(p_1, zone, start_index, capacity, operand_size);
        p_1
    }

    #[inline]
    pub unsafe fn New_BuiltinContinuationDeoptFrame(
        this: *mut Self,
        builtin_id: Builtin,
        parameters: base_Vector_02473<*mut ValueNode>,
        context: *mut ValueNode,
        maybe_js_target: OptionalRef<JSFunctionRef>,
        parent: *mut DeoptFrame,
    ) -> *mut BuiltinContinuationDeoptFrame {
        let memory = Self::Allocate(this, size_of::<BuiltinContinuationDeoptFrame>());
        let p_1 = memory as *mut BuiltinContinuationDeoptFrame;
        BuiltinContinuationDeoptFrame::ctor(p_1, builtin_id, parameters, context, maybe_js_target, parent);
        p_1
    }

    #[inline]
    pub unsafe fn New_ConstructInvokeStubDeoptFrame(
        this: *mut Self,
        unit: *const MaglevCompilationUnit,
        source_position: SourcePosition,
        receiver: *mut ValueNode,
        context: *mut ValueNode,
        parent: *mut DeoptFrame,
    ) -> *mut ConstructInvokeStubDeoptFrame {
        let memory = Self::Allocate(this, size_of::<ConstructInvokeStubDeoptFrame>());
        let p_1 = memory as *mut ConstructInvokeStubDeoptFrame;
        ConstructInvokeStubDeoptFrame::ctor(p_1, unit, source_position, receiver, context, parent);
        p_1
    }

    #[inline]
    pub unsafe fn New_Graph(
        this: *mut Self,
        info: *mut MaglevCompilationInfo,
    ) -> *mut crate::src::maglev::maglev_graph::Graph {
        let memory = Self::Allocate(this, size_of::<crate::src::maglev::maglev_graph::Graph>());
        let p_1 = memory as *mut crate::src::maglev::maglev_graph::Graph;
        crate::src::maglev::maglev_graph::Graph::ctor(p_1, info);
        p_1
    }

    #[inline]
    pub unsafe fn New_InlinedArgumentsDeoptFrame(
        this: *mut Self,
        unit: *const MaglevCompilationUnit,
        bytecode_position: BytecodeOffset,
        closure: *mut ValueNode,
        arguments: base_Vector_02473<*mut ValueNode>,
        parent: *mut DeoptFrame,
    ) -> *mut InlinedArgumentsDeoptFrame {
        let memory = Self::Allocate(this, size_of::<InlinedArgumentsDeoptFrame>());
        let p_1 = memory as *mut InlinedArgumentsDeoptFrame;
        InlinedArgumentsDeoptFrame::ctor(p_1, unit, bytecode_position, closure, arguments, parent);
        p_1
    }

    #[inline]
    pub unsafe fn New_InterpretedDeoptFrame(
        this: *mut Self,
        unit: *const MaglevCompilationUnit,
        frame_state: *mut CompactInterpreterFrameState,
        closure: *mut ValueNode,
        last_vo: *mut crate::src::maglev::maglev_ir::VirtualObject,
        bytecode_position: BytecodeOffset,
        source_position: SourcePosition,
        parent: *mut DeoptFrame,
    ) -> *mut InterpretedDeoptFrame {
        let memory = Self::Allocate(this, size_of::<InterpretedDeoptFrame>());
        let p_1 = memory as *mut InterpretedDeoptFrame;
        InterpretedDeoptFrame::ctor(
            p_1,
            unit,
            frame_state,
            closure,
            last_vo,
            bytecode_position,
            source_position,
            parent,
        );
        p_1
    }

    #[inline]
    pub unsafe fn New_LoopEffects(this: *mut Self, loop_header: i32, zone: *mut Self) -> *mut LoopEffects {
        let memory = Self::Allocate(this, size_of::<LoopEffects>());
        let p_1 = memory as *mut LoopEffects;
        LoopEffects::ctor(p_1, loop_header, zone);
        p_1
    }

    #[inline]
    pub unsafe fn New_c8a8(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        merge_offset: i32,
        predecessor_count: i32,
        predecessors_so_far: i32,
        predecessors: *mut *mut crate::src::maglev::maglev_basic_block::BasicBlock,
        liveness: *const BytecodeLivenessState,
    ) -> *mut LoopMergePointInterpreterFrameState {
        let memory = Self::Allocate(this, size_of::<LoopMergePointInterpreterFrameState>());
        let p_1 = memory as *mut LoopMergePointInterpreterFrameState;
        LoopMergePointInterpreterFrameState::ctor(
            p_1,
            info,
            merge_offset,
            predecessor_count,
            predecessors_so_far,
            predecessors,
            liveness,
        );
        p_1
    }

    #[inline]
    pub unsafe fn New_8f50(
        this: *mut Self,
        args: *const base_Vector_02473<*mut ValueNode>,
        args_2: *mut *mut DeoptFrame,
        args_3: *mut __Cr_unique_ptr_3dab3<KnownNodeAspects, KnownNodeAspects_Deleter>,
        args_4: *mut *mut LoopEffects,
        args_5: *mut ZoneUnorderedMap_tuple_ValueNode_ptr_i32_Node_ptr,
        args_6: *mut CatchBlockDetails,
        args_7: *mut i32,
        args_8: *mut i32,
        args_9: *mut bool,
        args_10: *mut bool,
        args_11: *mut f32,
        args_12: *mut *mut InliningTreeDebugInfo,
    ) -> *mut MaglevCallerDetails {
        let memory = Self::Allocate(this, size_of::<MaglevCallerDetails>());
        let p_1 = memory as *mut MaglevCallerDetails;
        (*p_1).arguments = *args;
        (*p_1).deopt_frame = *args_2;
        (*p_1).known_node_aspects = __Cr_unique_ptr_3dab3::<KnownNodeAspects, KnownNodeAspects_Deleter>::new(args_3);
        (*p_1).loop_effects = *args_4;
        ZoneUnorderedMap_tuple_ValueNode_ptr_i32_Node_ptr::internal_ctor_ZoneUnorderedMap_tuple_ValueNode_ptr_i32_Node_p_827b4(&raw mut (*p_1).unobserved_context_slot_stores, args_5);
        (*p_1).catch_block = *args_6;
        (*p_1).loop_depth = *args_7;
        (*p_1).peeled_iteration_count = *args_8;
        (*p_1).is_eager_inline = *args_9;
        (*p_1).is_small_function = *args_10;
        (*p_1).call_frequency = *args_11;
        (*p_1).parent_inlining_tree_debug_info = *args_12;
        p_1
    }

    #[inline]
    pub unsafe fn internal_New_MaglevCompilationUnit_MaglevCompilationInfo_ptr_MaglevCompilationUnit_d1008(
        this: *mut Self,
        info: *mut MaglevCompilationInfo,
        caller: *const MaglevCompilationUnit,
        register_count: i32,
        parameter_count: u16,
        max_arguments: u16,
    ) -> *mut MaglevCompilationUnit {
        let memory = Self::Allocate(this, size_of::<MaglevCompilationUnit>());
        let p_1 = memory as *mut MaglevCompilationUnit;
        MaglevCompilationUnit::maglev_ctor_MaglevCompilationInfo_ptr_MaglevCompilationUnit_660b7(
            p_1,
            info,
            caller,
            register_count,
            parameter_count,
            max_arguments,
        );
        p_1
    }

    #[inline]
    pub unsafe fn internal_New_MaglevCompilationUnit_MaglevCompilationInfo_ptr_MaglevCompilationUnit_93860(
        this: *mut Self,
        info: *mut MaglevCompilationInfo,
        caller: *const MaglevCompilationUnit,
        shared_function_info: SharedFunctionInfoRef,
        feedback_cell: FeedbackCellRef,
        context: *mut ValueNode,
        function: *mut ValueNode,
        bytecode: OptionalRef<BytecodeArrayRef>,
    ) -> *mut MaglevCompilationUnit {
        let memory = Self::Allocate(this, size_of::<MaglevCompilationUnit>());
        let p_1 = memory as *mut MaglevCompilationUnit;
        MaglevCompilationUnit::maglev_ctor_MaglevCompilationInfo_ptr_MaglevCompilationUnit_6f148(
            p_1,
            info,
            caller,
            shared_function_info,
            feedback_cell,
            context,
            function,
            bytecode,
        );
        p_1
    }

    #[inline]
    pub unsafe fn New_MaglevCompilationUnit(
        this: *mut Self,
        info: *mut MaglevCompilationInfo,
        function: DirectHandle<JSFunction>,
    ) -> *mut MaglevCompilationUnit {
        let memory = Self::Allocate(this, size_of::<MaglevCompilationUnit>());
        let p_1 = memory as *mut MaglevCompilationUnit;
        MaglevCompilationUnit::ctor(p_1, info, function);
        p_1
    }

    #[inline]
    pub unsafe fn New_MaglevCompilationUnit_Handle_SharedFunctionInfo(
        this: *mut Self,
        info: *mut MaglevCompilationInfo,
        function: DirectHandle<JSFunction>,
        shared_function_info: Handle<SharedFunctionInfo>,
        bytecode: Handle<BytecodeArray>,
    ) -> *mut MaglevCompilationUnit {
        let memory = Self::Allocate(this, size_of::<MaglevCompilationUnit>());
        let p_1 = memory as *mut MaglevCompilationUnit;
        MaglevCompilationUnit::ctor_Handle_SharedFunctionInfo(p_1, info, function, shared_function_info, bytecode);
        p_1
    }

    #[inline]
    pub unsafe fn New_MergePointInterpreterFrameState(
        this: *mut Self,
        info: *const MaglevCompilationUnit,
        merge_offset: i32,
        predecessor_count: i32,
        predecessors_so_far: i32,
        predecessors: *mut *mut crate::src::maglev::maglev_basic_block::BasicBlock,
        type_: MergePointInterpreterFrameState_BasicBlockType,
        liveness: *const BytecodeLivenessState,
        context_scope_info: ContextScopeInfo,
    ) -> *mut MergePointInterpreterFrameState {
        let memory = Self::Allocate(this, size_of::<MergePointInterpreterFrameState>());
        let p_1 = memory as *mut MergePointInterpreterFrameState;
        MergePointInterpreterFrameState::ctor(
            p_1,
            info,
            merge_offset,
            predecessor_count,
            predecessors_so_far,
            predecessors,
            type_,
            liveness,
            context_scope_info,
        );
        p_1
    }

    #[inline]
    pub unsafe fn New_MergePointRegisterState(this: *mut Self) -> *mut MergePointRegisterState {
        let memory = Self::Allocate(this, size_of::<MergePointRegisterState>());
        let p_1 = memory as *mut MergePointRegisterState;
        MergePointRegisterState::ctor(p_1);
        p_1
    }

    #[inline]
    pub unsafe fn New_RegallocValueNodeInfo(
        this: *mut Self,
        zone: *mut Self,
        input_count: i32,
        representation: MachineRepresentation,
    ) -> *mut RegallocValueNodeInfo {
        let memory = Self::Allocate(this, size_of::<RegallocValueNodeInfo>());
        let p_1 = memory as *mut RegallocValueNodeInfo;
        RegallocValueNodeInfo::ctor(p_1, zone, input_count, representation);
        p_1
    }

    #[inline]
    pub unsafe fn New_ParserState_0(
        this: *mut Self,
        previous_state: *mut ParserState<0, Builder_0>,
        group_type: SubexpressionType,
        lookaround_type: Lookaround_Type,
        disjunction_capture_index: i32,
        capture_name: *const ZoneVector<u16>,
        flags: Flags<i32, i32>,
        zone: *mut Self,
    ) -> *mut ParserState<0, Builder_0> {
        let memory = Self::Allocate(this, size_of::<ParserState<0, Builder_0>>());
        let p_1 = memory as *mut ParserState<0, Builder_0>;
        ParserState::<0, Builder_0>::ctor(
            p_1,
            previous_state,
            group_type,
            lookaround_type,
            disjunction_capture_index,
            capture_name,
            flags,
            zone,
        );
        p_1
    }

    #[inline]
    pub unsafe fn New_ParserState_1(
        this: *mut Self,
        previous_state: *mut ParserState<1, Builder_1>,
        group_type: SubexpressionType,
        lookaround_type: Lookaround_Type,
        disjunction_capture_index: i32,
        capture_name: *const ZoneVector<u16>,
        flags: Flags<i32, i32>,
        zone: *mut Self,
    ) -> *mut ParserState<1, Builder_1> {
        let memory = Self::Allocate(this, size_of::<ParserState<1, Builder_1>>());
        let p_1 = memory as *mut ParserState<1, Builder_1>;
        ParserState::<1, Builder_1>::ctor_ParserState_1_ptr(
            p_1,
            previous_state,
            group_type,
            lookaround_type,
            disjunction_capture_index,
            capture_name,
            flags,
            zone,
        );
        p_1
    }

    #[inline]
    pub unsafe fn New_ActionNode(
        this: *mut Self,
        action_type: ActionNode_ActionType,
        on_success: *mut crate::src::regexp::regexp_nodes::Node,
        flags: Flags<i32, i32>,
        from: i32,
        to: i32,
        value: i32,
    ) -> *mut ActionNode {
        let memory = Self::Allocate(this, size_of::<ActionNode>());
        let p_1 = memory as *mut ActionNode;
        ActionNode::ctor(p_1, action_type, on_success, flags, from, to, value);
        p_1
    }

    #[inline]
    pub unsafe fn New_Alternative(this: *mut Self, nodes: *mut ZoneList<*mut Tree>) -> *mut Alternative {
        let memory = Self::Allocate(this, size_of::<Alternative>());
        let p_1 = memory as *mut Alternative;
        Alternative::ctor(p_1, nodes);
        p_1
    }

    #[inline]
    pub unsafe fn New_BoyerMooreLookahead(
        this: *mut Self,
        length: i32,
        compiler: *mut Compiler,
        zone: *mut Self,
    ) -> *mut BoyerMooreLookahead {
        let memory = Self::Allocate(this, size_of::<BoyerMooreLookahead>());
        let p_1 = memory as *mut BoyerMooreLookahead;
        BoyerMooreLookahead::ctor(p_1, length, compiler, zone);
        p_1
    }

    #[inline]
    pub unsafe fn New_ClassRanges(
        this: *mut Self,
        zone: *mut Self,
        ranges: *mut ZoneList<CharacterRange>,
        class_ranges_flags: Flags<u32, u32>,
    ) -> *mut ClassRanges {
        let memory = Self::Allocate(this, size_of::<ClassRanges>());
        let p_1 = memory as *mut ClassRanges;
        ClassRanges::ctor(p_1, zone, ranges, class_ranges_flags);
        p_1
    }

    #[inline]
    pub unsafe fn New_ClassSetExpression(
        this: *mut Self,
        op: ClassSetExpression_OperationType,
        is_negated: bool,
        may_contain_strings: bool,
        operands: *mut ZoneList<*mut Tree>,
    ) -> *mut ClassSetExpression {
        let memory = Self::Allocate(this, size_of::<ClassSetExpression>());
        let p_1 = memory as *mut ClassSetExpression;
        ClassSetExpression::ctor(p_1, op, is_negated, may_contain_strings, operands);
        p_1
    }

    #[inline]
    pub unsafe fn New_ClassSetOperand(
        this: *mut Self,
        ranges: *mut ZoneList<CharacterRange>,
        strings: *mut CharacterClassStrings,
    ) -> *mut ClassSetOperand {
        let memory = Self::Allocate(this, size_of::<ClassSetOperand>());
        let p_1 = memory as *mut ClassSetOperand;
        ClassSetOperand::ctor(p_1, ranges, strings);
        p_1
    }

    #[inline]
    pub unsafe fn New_Disjunction(this: *mut Self, alternatives: *mut ZoneList<*mut Tree>) -> *mut Disjunction {
        let memory = Self::Allocate(this, size_of::<Disjunction>());
        let p_1 = memory as *mut Disjunction;
        Disjunction::ctor(p_1, alternatives);
        p_1
    }

    #[inline]
    pub unsafe fn New_EndNode(
        this: *mut Self,
        action: EndNode_Action,
        flags: Flags<i32, i32>,
        zone: *mut Self,
    ) -> *mut EndNode {
        let memory = Self::Allocate(this, size_of::<EndNode>());
        let p_1 = memory as *mut EndNode;
        EndNode::ctor(p_1, action, flags, zone);
        p_1
    }

    #[inline]
    pub unsafe fn New_NegativeLookaroundChoiceNode(
        this: *mut Self,
        this_must_fail: GuardedAlternative,
        then_do_this: GuardedAlternative,
        flags: Flags<i32, i32>,
        zone: *mut Self,
    ) -> *mut NegativeLookaroundChoiceNode {
        let memory = Self::Allocate(this, size_of::<NegativeLookaroundChoiceNode>());
        let p_1 = memory as *mut NegativeLookaroundChoiceNode;
        NegativeLookaroundChoiceNode::ctor(p_1, this_must_fail, then_do_this, flags, zone);
        p_1
    }

    #[inline]
    pub unsafe fn New_TextNode(
        this: *mut Self,
        that: *mut ClassRanges,
        read_backward: bool,
        on_success: *mut crate::src::regexp::regexp_nodes::Node,
        flags: Flags<i32, i32>,
    ) -> *mut TextNode {
        let memory = Self::Allocate(this, size_of::<TextNode>());
        let p_1 = memory as *mut TextNode;
        TextNode::ctor(p_1, that, read_backward, on_success, flags);
        p_1
    }

    #[inline]
    pub unsafe fn New_ElseState(this: *mut Self, zone: *mut Self) -> *mut LiftoffCompiler_ElseState {
        let memory = Self::Allocate(this, size_of::<LiftoffCompiler_ElseState>());
        let p_1 = memory as *mut LiftoffCompiler_ElseState;
        LiftoffCompiler_ElseState::ctor(p_1, zone);
        p_1
    }

    #[inline]
    pub unsafe fn New_FastPathEndState(this: *mut Self, zone: *mut Self) -> *mut LiftoffCompiler_FastPathEndState {
        let memory = Self::Allocate(this, size_of::<LiftoffCompiler_FastPathEndState>());
        let p_1 = memory as *mut LiftoffCompiler_FastPathEndState;
        LiftoffCompiler_FastPathEndState::ctor(p_1, zone);
        p_1
    }

    #[inline]
    pub unsafe fn New_TryInfo(this: *mut Self, zone: *mut Self) -> *mut LiftoffCompiler_TryInfo {
        let memory = Self::Allocate(this, size_of::<LiftoffCompiler_TryInfo>());
        let p_1 = memory as *mut LiftoffCompiler_TryInfo;
        LiftoffCompiler_TryInfo::ctor(p_1, zone);
        p_1
    }

    #[inline]
    pub unsafe fn New_CanonicalSig(
        this: *mut Self,
        return_count: usize,
        parameter_count: usize,
        reps: *const CanonicalValueType,
        index: CanonicalTypeIndex,
    ) -> *mut CanonicalSig {
        let memory = Self::Allocate(this, size_of::<CanonicalSig>());
        let p_1 = memory as *mut CanonicalSig;
        CanonicalSig::ctor(p_1, return_count, parameter_count, reps, index);
        p_1
    }

    #[inline]
    pub unsafe fn New_InliningTree(
        this: *mut Self,
        shared: *mut InliningTree_Data,
        function_index: u32,
        relative_call_count: f64,
        wire_byte_size: i32,
        caller_index: u32,
        feedback_slot: i32,
        the_case: i32,
        depth: u32,
    ) -> *mut InliningTree {
        let memory = Self::Allocate(this, size_of::<InliningTree>());
        let p_1 = memory as *mut InliningTree;
        InliningTree::ctor(
            p_1,
            shared,
            function_index,
            relative_call_count,
            wire_byte_size,
            caller_index,
            feedback_slot,
            the_case,
            depth,
        );
        p_1
    }

    #[inline]
    pub unsafe fn New_Segment(this: *mut Self) -> *mut TypeCanonicalizer_CanonicalTypeVector_Segment {
        let memory = Self::Allocate(this, size_of::<TypeCanonicalizer_CanonicalTypeVector_Segment>());
        let p_1 = memory as *mut TypeCanonicalizer_CanonicalTypeVector_Segment;
        TypeCanonicalizer_CanonicalTypeVector_Segment::ctor(p_1);
        p_1
    }

    #[inline]
    pub unsafe fn New_WasmFunctionBuilder(
        this: *mut Self,
        builder: *mut WasmModuleBuilder,
    ) -> *mut WasmFunctionBuilder {
        let memory = Self::Allocate(this, size_of::<WasmFunctionBuilder>());
        let p_1 = memory as *mut WasmFunctionBuilder;
        WasmFunctionBuilder::ctor(p_1, builder);
        p_1
    }

    #[inline]
    pub unsafe fn NewVector_2fd3(
        this: *mut Self,
        length: usize,
    ) -> base_Vector_02473<ThreadedListBase_LessEqualConstraint_EmptyBase> {
        let new_array = Self::AllocateArray::<ThreadedListBase_LessEqualConstraint_EmptyBase>(this, length);
        uninitialized_value_construct_n_b47f(new_array, length);
        base_Vector_02473::<ThreadedListBase_LessEqualConstraint_EmptyBase>::new_T_usize(new_array, length)
    }

    #[inline]
    pub unsafe fn NewVector_8249(this: *mut Self, length: usize) -> Vector_HAMT_ValueNode_ptr_Range {
        let new_array = Self::AllocateArray::<HAMT<*mut ValueNode, Range>>(this, length);
        uninitialized_value_construct_n_b39c(new_array, length);
        Vector_HAMT_ValueNode_ptr_Range::new_T_usize(new_array, length)
    }

    /// Allocates a Vector with 'length' elements and initializes them with
    /// 'value'.
    #[inline]
    pub unsafe fn NewVector_BlockState_BlockState_array(
        this: *mut Self,
        length: usize,
        value: NodeRanges_BlockState,
    ) -> base_Vector_02473<u8> {
        let new_array = Self::AllocateArray::<NodeRanges_BlockState>(this, length);
        uninitialized_fill_n_usize::<NodeRanges_BlockState>(new_array, length, &raw const value);
        base_Vector_02473::<u8>::new_T_usize(new_array, length)
    }

    /// Return array of 'length' elements back to Zone. These bytes can be reused
    /// for following allocations.
    ///
    /// When V8_ENABLE_PRECISE_ZONE_STATS is defined, the deallocated bytes are
    /// associated with the provided TypeTag type.
    #[inline]
    pub unsafe fn DeleteArray_Block_ptr_Block_ptr_array(this: *mut Self, pointer: *mut *mut Block, length: usize) {}

    #[inline]
    pub unsafe fn segment_bytes_allocated(this: *const Self) -> usize {
        __atomic_base_usize_0::to_usize(&raw const (*this).segment_bytes_allocated_.base.base)
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> *const i8 { (*this).name_ }

    /// Returns precise value of used zone memory, allowed to be called only
    /// from thread owning the zone.
    #[inline]
    pub unsafe fn allocation_size(this: *const Self) -> usize {
        let extra: usize = if !(*this).segment_head_.is_null() {
            (*this).position_.wrapping_sub(Segment::start((*this).segment_head_))
        } else {
            0
        };
        __atomic_base_usize_0::to_usize(&raw const (*this).allocation_size_.base.base).wrapping_add(extra)
    }

    /// When V8_ENABLE_PRECISE_ZONE_STATS is not defined, returns used zone memory
    /// not including the head segment.
    /// Can be called from threads not owning the zone.
    #[inline]
    pub unsafe fn allocation_size_for_tracing(this: *const Self) -> usize {
        __atomic_base_usize_0::to_usize(&raw const (*this).allocation_size_.base.base)
    }

    /// Returns number of bytes freed in this zone via Delete<T>()/DeleteArray<T>()
    /// calls. Returns non-zero values only when V8_ENABLE_PRECISE_ZONE_STATS is
    /// defined.
    #[inline]
    pub unsafe fn freed_size_for_tracing(this: *const Self) -> usize { 0 }

    #[inline]
    pub unsafe fn allocator(this: *const Self) -> *mut AccountingAllocator { (*this).allocator_ }

    /// All pointers returned from New() are 8-byte aligned.
    /// ASan requires 8-byte alignment. MIPS also requires 8-byte alignment.
    pub const kAlignmentInBytes: usize = 8;

    /// Never allocate segments smaller than this size in bytes.
    pub const kMinimumSegmentSize: usize = (8 * KB) as usize;

    /// Never allocate segments larger than this size in bytes.
    pub const kMaximumSegmentSize: usize = (32 * KB) as usize;

    #[inline(always)]
    pub unsafe fn AllocateUnchecked(this: *mut Self, size: usize) -> *mut rt::c_void {
        let result = (*this).position_ as *mut rt::c_void;
        (*this).position_ = (*this).position_.wrapping_add(size);
        result
    }
}

/// A `ZoneSnapshot` stores the allocation state of a zone. The zone can later be
/// reset to that state, effectively deleting all memory which was allocated in
/// the zone after taking the snapshot.
/// See `ZoneScope` for an example usage of `ZoneSnapshot`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneSnapshot {
    pub allocation_size_: usize,
    pub segment_bytes_allocated_: usize,
    pub position_: usize,
    pub limit_: usize,
    pub segment_head_: *mut Segment,
}

/// Similar to the HandleScope, the ZoneScope defines a region of validity for
/// zone memory. All memory allocated in the given Zone during the scope's
/// lifetime is freed when the scope is destructed, i.e. the Zone is reset to
/// the state it was in when the scope was created.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneScope {
    pub zone_: *mut Zone,
    pub snapshot_: ZoneSnapshot,
}

impl rt::Destroy for ZoneScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneScope) { ZoneScope::dtor(this) }
}

impl ZoneScope {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone, snapshot_: Zone::Snapshot(zone) } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneSnapshot::Restore(&raw const (*this).snapshot_, (*this).zone_); }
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
    /// Zone::DeleteAll() to delete all zone objects in one go.
    /// Note, that descructors will not be called.
    #[inline]
    pub unsafe fn op_delete(p1: *mut rt::c_void, p2: usize) { rt::fatal!(V8_Fatal, c"unreachable code") }
}

/// The ZoneAllocationPolicy is used to specialize generic data
/// structures to allocate themselves and their elements in the Zone.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocationPolicy {
    pub zone_: *mut Zone,
}

impl ZoneAllocationPolicy {
    /// Creates unusable allocation policy.
    #[inline]
    pub unsafe fn new() -> Self { Self { zone_: std::ptr::null_mut::<Zone>() } }

    #[inline]
    pub unsafe fn new_Zone_ptr(zone: *mut Zone) -> Self { Self { zone_: zone } }

    #[inline(always)]
    pub unsafe fn AllocateArray<T: Copy>(this: *mut Self, length: usize) -> *mut T {
        Zone::AllocateArray::<T>((*this).zone(), length)
    }

    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}
