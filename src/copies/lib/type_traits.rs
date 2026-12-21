//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__type_traits/integral_constant.h, third_party/libc++/src/include/__type_traits/invoke.h, third_party/libc++/src/include/__type_traits/make_unsigned.h

use crate::include::cppgc::internal::pointer_policies::WeakPersistentPolicy;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::v8_inspector::V8StackTraceId;
use crate::include::v8_local_handle::MaybeLocal;
use crate::include::v8_unwinder::MemoryRange;
use crate::include::v8_value::Value;
use crate::lib::algorithm::FindGenericClosure;
use crate::lib::functional::{LessVoid, less};
use crate::lib::memory::{UniquePtrPersistentNode, default_delete, shared_ptr, unique_ptr};
use crate::lib::optional::optional_3;
use crate::lib::tuple::{TupleI16I32U16_2, TupleI16I32U8, TupleI16U32Label, TupleI16U8, TupleI32, tuple_3, tuple_4};
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::pair;
use crate::lib::variant::monostate;
use crate::src::base::container_utils::{AllEqualClosureNodeUses, AllEqualClosureOpIndex, AllOfClosure};
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::label::Label;
use crate::src::codegen::tnode::TNode;
use crate::src::codegen::x64::register_x64::Register;
use crate::src::common::globals::VariableMode;
use crate::src::compiler::backend::instruction::{Instruction, RpoNumber};
use crate::src::compiler::backend::instruction_scheduler::{
    InstructionSchedulerScheduleClosure, InstructionSchedulerScheduleClosure_2, InstructionSchedulerScheduleClosure_3,
};
use crate::src::compiler::backend::register_allocator::{
    ActiveLiveRange, BlockStart, InactiveLiveRange, LifetimePosition, LiveRangeOrdering, TopLevelLiveRange, UseInterval,
};
use crate::src::compiler::backend::simd_shuffle::AllInRangeOrTopBitSetClosure;
use crate::src::compiler::escape_analysis::{EffectGraphReducerReduction, EscapeAnalysisClosure};
use crate::src::compiler::graph_assembler::{
    MaybeRabGsabClosure, TryComputeStaticElementShiftClosure, TryComputeStaticElementSizeClosure,
};
use crate::src::compiler::heap_refs::{JSFunctionRef, MapRef};
use crate::src::compiler::js_call_reducer::{
    IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure,
    IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_2,
    IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_3,
    IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_4, JSCallReducerAssemblerClosure,
    JSCallReducerAssemblerFor1ZeroUntilClosure, JSCallReducerAssemblerFor1ZeroUntilClosure_2,
    JSCallReducerAssemblerForZeroUntilClosure, JSCallReducerAssemblerForZeroUntilClosure_2,
    ReduceArrayPrototypeIndexOfIncludesClosure, ReduceStringPrototypeSliceClosure,
    ReduceStringPrototypeSubstringClosure,
};
use crate::src::compiler::js_native_context_specialization::{
    JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure,
    JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_2,
    JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_3,
    JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_4,
};
use crate::src::compiler::js_operator::PrintEmbeddedHintParameterClosure;
use crate::src::compiler::js_typed_lowering::{
    JSTypedLoweringReduceJSLoadContextClosure, JSTypedLoweringReduceJSLoadContextClosure_2,
};
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::map_inference::{AnyOfInstanceTypesUnsafeClosure, MapInferenceAllOfInstanceTypesUnsafeClosure};
use crate::src::compiler::node::Node;
use crate::src::compiler::pipeline::{
    NewBytecodeHandlerCompilationJobClosure, NewBytecodeHandlerCompilationJobTSAClosure,
    NewCSLinkageCodeStubBuiltinCompilationJobClosure, NewJSLinkageCodeStubBuiltinCompilationJobClosure,
};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::operations::{Opcode, SwitchOpCase};
use crate::src::compiler::turboshaft::wasm_revec_reducer::WasmRevecAnalyzerClosure;
use crate::src::compiler::turboshaft::wasm_wrappers::{
    WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure,
    WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure_2,
};
use crate::src::copies::base::once::{CallOnceClosure, CallOnceClosureCodeRange};
use crate::src::copies::lib::algorithm::{MaxElementCallClosure, UpperBoundCallClosure};
use crate::src::copies::lib::functional::logical_not;
use crate::src::copies::lib::tuple::TupleLabelU8;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::HashtableFreeFunctionsAccessEraseIfClosure;
use crate::src::debug::debug::{ClearAllDebuggerHintsClosure, RemoveAllCoverageInfosClosure};
use crate::src::debug::debug_interface::{GetPrivateMembersClosure, GetPrivateMembersClosure_2};
use crate::src::debug::debug_scopes::{
    DeclaresLocalsClosure, GetVariableInfoClosure, ScopeIteratorScopeType, ScopeObjectClosure,
};
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::execution::isolate::CompactMicrotaskQueuesClosure;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2};
use crate::src::handles::traced_handles::TryFindNodeClosure;
use crate::src::heap::base::worklist::WorklistLocal;
use crate::src::heap::cppgc_internal::free_list::{FreeListEntry, FreeListIsEmptyClosure};
use crate::src::heap::cppgc_internal::object_allocator::OutOfLineAllocateImplClosure;
use crate::src::heap::cppgc_internal::persistent_node::IterateClosure;
use crate::src::heap::cppgc_internal::prefinalizer_handler::PreFinalizer;
use crate::src::heap::cppgc_internal::stats_collector::StatsCollectorAllocationObserver;
use crate::src::heap::heap::{AllocateExternalBackingStoreClosure, Heap};
use crate::src::heap::local_heap::SleepInSafepointClosure;
use crate::src::heap::mark_compact::{ClearFlushedJsFunctionsClosure, ProcessJSWeakRefsClosure};
use crate::src::heap::marking_worklist::{
    ContextWorklistPair, LocalClosure, MarkingWorklistsIsEmptyClosure, MarkingWorklistsLocalPopContextClosure,
    MarkingWorklistsLocalPopContextClosure_2, MarkingWorklistsPrintClosure, ShareWorkClosure,
};
use crate::src::heap::memory_pool::{PooledPage, ReleaseUpToClosure};
use crate::src::heap::scavenger::ProcessWeakCellsClosure;
use crate::src::inspector::v8_debugger::AsyncParentForClosure;
use crate::src::maglev::maglev_ir;
use crate::src::maglev::maglev_assembler::{MaglevAssembler, MapCompare, ValueIsCompressed, ZoneLabelRef};
use crate::src::maglev::maglev_cse::HashNodeClosure;
use crate::src::maglev::maglev_graph_builder::{
    AllOfInstanceTypesUnsafeClosure, BuildCollectionIteratorStepClosure, BuildElementLoadOnJSArrayOrJSObjectClosure,
    MaglevGraphBuilder, MaglevGraphBuilderClosure, MaglevGraphBuilderClosure_2,
    MaglevGraphBuilderTryBuildNewConsStringClosure, MaglevGraphBuilderTryBuildNewConsStringClosure_2,
    MaglevGraphBuilderTryReduceArrayForEachClosure, MaglevGraphBuilderTryReduceArrayForEachClosure_2,
    MaglevGraphBuilderTryReduceArrayMapClosure, MaglevGraphBuilderTryReduceArrayMapClosure_2,
    MaglevGraphBuilderTryReduceArrayMapClosure_3, MaglevGraphBuilderTryReduceArrayMapClosure_4,
    MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure,
    MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure_2,
    MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure_3, TryBuildElementAccessOnStringClosure,
    TryBuildElementAccessOnTypedArrayClosure,
};
use crate::src::maglev::maglev_interpreter_frame_state::WritesContextSlotOffsetClosure;
use crate::src::maglev::maglev_ir::{
    BuiltinStringPrototypeCharCodeOrCodePointAtMode, CallWithSpreadArgsNoSpreadClosure, CheckInstanceType,
    CheckMapsWithMigration, CheckMapsWithMigrationAndDeopt, CheckType, CheckValueEqualsString,
    CheckedInternalizedString, ConstInput, ConstructWithSpreadArgsNoSpreadClosure, Float64ToSilencedFloat64,
    FunctionEntryStackCheck, HasInPrototypeChain, Input, LoadContextSlot, MigrateMapIfNeeded, NodeBaseInputsClosure,
    NodeBaseInputsClosure_2, RegisterSnapshot, RootConstant, StackArgsClosure, StoreContextSlotWithWriteBarrier,
    ToNumberOrNumeric, ValueNode,
};
use crate::src::maglev::maglev_known_node_aspects::KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure;
use crate::src::maglev::maglev_loop_peeler::{ExitEdge, RewireLoopConnectionsClosure};
use crate::src::maglev::maglev_post_hoc_optimizations_processors::TryCSEClosure;
use crate::src::maglev::maglev_pre_regalloc_codegen_processors::UsedNode;
use crate::src::maglev::maglev_reducer::{
    BranchBuilder, BranchResult, MaglevReducerEagerDeoptFrameScope, MaglevReducerLazyDeoptFrameScope, ReduceResult,
};
use crate::src::maglev::maglev_regalloc::SpillSlotInfo;
use crate::src::maglev::x64::maglev_ir_x64::ReduceInterruptBudgetType;
use crate::src::objects::backing_store::{
    BackingStoreTryAllocateAndPartiallyCommitMemoryClosure, BackingStoreTryAllocateAndPartiallyCommitMemoryClosure_2,
};
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::debug_objects::DebugInfo;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::js_plural_rules_internal::PopulateResolvedOptionsClosure;
use crate::src::objects::map::Map;
use crate::src::objects::map_updater::{
    MapUpdaterCompleteInobjectSlackTrackingClosure, MapUpdaterCompleteInobjectSlackTrackingClosure_2,
};
use crate::src::objects::objects::{Object, ObjectConversion};
use crate::src::objects::oddball::Boolean;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
use crate::src::objects::templates::NewInstanceClosure;
use crate::src::objects::union::Number;
use crate::src::profiler::heap_snapshot_generator::{CollectTemporaryNativeContextTagsClosure, HeapSnapshot};
use crate::src::regexp::regexp_bytecodes::{
    BytecodeOperandNamesOperandCheckBitInTable, BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd,
    BytecodeOperandNamesOperandSkipUntilBitInTable, BytecodeOperandNamesOperandSkipUntilChar,
    BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable, BytecodeOperandNamesOperandSkipUntilOneOfMasked,
    BytecodeOperandNamesOperandSkipUntilOneOfMasked3, BytecodeOperandsCheckBitInTable,
    BytecodeOperandsCheckNotCharacterAfterMinusAnd, BytecodeOperandsSkipUntilBitInTable, BytecodeOperandsSkipUntilChar,
    BytecodeOperandsSkipUntilGtOrNotBitInTable, BytecodeOperandsSkipUntilOneOfMasked,
    BytecodeOperandsSkipUntilOneOfMasked3,
};
use crate::src::regexp::regexp_code_generator::GetArgumentValuesAsTupleClosure;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::snapshot::embedded::embedded_data::BuiltinLookupEntry;
use crate::src::utils::sparse_bit_vector::EmptyClosure;
use crate::src::wasm::canonical_types::{CanonicalEquality, CanonicalType};
use crate::src::wasm::compilation_environment::{CompilationEventCallback, ReleaseAfterFinalEvent};
use crate::src::wasm::module_compiler::TriggerCallbacksClosure;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_debug::{DebugSideTableEntry, EntryPositionLess};
use crate::src::wasm::wasm_js::{
    ImplSetMoreFunctionsCanBeSerializedCallbackClosure, WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure,
};
use crate::src::wasm::wasm_module::WasmMemory;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::ctrl_t;
use rt::{Place as _, Ptr, Text as _};

impl integral_constant<Opcode> {
    pub const VALUE_ABORT_CSA_DCHECK: Opcode = Opcode::AbortCSADcheck;

    pub const VALUE_ALLOCATE: Opcode = Opcode::Allocate;

    pub const VALUE_ANY_CONVERT_EXTERN: Opcode = Opcode::AnyConvertExtern;

    pub const VALUE_ARGUMENTS_LENGTH: Opcode = Opcode::ArgumentsLength;

    pub const VALUE_ARRAY_ATOMIC_RMW: Opcode = Opcode::ArrayAtomicRMW;

    pub const VALUE_ARRAY_GET: Opcode = Opcode::ArrayGet;

    pub const VALUE_ARRAY_LENGTH: Opcode = Opcode::ArrayLength;

    pub const VALUE_ARRAY_SET: Opcode = Opcode::ArraySet;

    pub const VALUE_ASSERT_NOT_NULL: Opcode = Opcode::AssertNotNull;

    pub const VALUE_ASSUME_MAP: Opcode = Opcode::AssumeMap;

    pub const VALUE_ATOMIC_RMW: Opcode = Opcode::AtomicRMW;

    pub const VALUE_ATOMIC_WORD32_PAIR: Opcode = Opcode::AtomicWord32Pair;

    pub const VALUE_BIGINT_BINOP: Opcode = Opcode::BigIntBinop;

    pub const VALUE_BIGINT_COMPARISON: Opcode = Opcode::BigIntComparison;

    pub const VALUE_BIGINT_UNARY: Opcode = Opcode::BigIntUnary;

    pub const VALUE_BITCAST_WORD32_PAIR_TO_FLOAT64: Opcode = Opcode::BitcastWord32PairToFloat64;

    pub const VALUE_BRANCH: Opcode = Opcode::Branch;

    pub const VALUE_CALL: Opcode = Opcode::Call;

    pub const VALUE_CATCH_BLOCK_BEGIN: Opcode = Opcode::CatchBlockBegin;

    pub const VALUE_CHANGE: Opcode = Opcode::Change;

    pub const VALUE_CHANGE_OR_DEOPT: Opcode = Opcode::ChangeOrDeopt;

    pub const VALUE_CHECK_EQUALS_INTERNALIZED_STRING: Opcode = Opcode::CheckEqualsInternalizedString;

    pub const VALUE_CHECK_EXCEPTION: Opcode = Opcode::CheckException;

    pub const VALUE_CHECK_HOMOMORPHIC: Opcode = Opcode::CheckHomomorphic;

    pub const VALUE_CHECK_MAGLEV_TYPE: Opcode = Opcode::CheckMaglevType;

    pub const VALUE_CHECK_MAPS: Opcode = Opcode::CheckMaps;

    pub const VALUE_CHECK_TURBOSHAFT_TYPE_OF: Opcode = Opcode::CheckTurboshaftTypeOf;

    pub const VALUE_CHECKED_CLOSURE: Opcode = Opcode::CheckedClosure;

    pub const VALUE_COMMENT: Opcode = Opcode::Comment;

    pub const VALUE_COMPARE_MAPS: Opcode = Opcode::CompareMaps;

    pub const VALUE_COMPARISON: Opcode = Opcode::Comparison;

    pub const VALUE_CONSTANT: Opcode = Opcode::Constant;

    pub const VALUE_CONVERT: Opcode = Opcode::Convert;

    pub const VALUE_CONVERT_JS_PRIMITIVE_TO_OBJECT: Opcode = Opcode::ConvertJSPrimitiveToObject;

    pub const VALUE_CONVERT_JS_PRIMITIVE_TO_UNTAGGED: Opcode = Opcode::ConvertJSPrimitiveToUntagged;

    pub const VALUE_CONVERT_JS_PRIMITIVE_TO_UNTAGGED_OR_DEOPT: Opcode = Opcode::ConvertJSPrimitiveToUntaggedOrDeopt;

    pub const VALUE_CONVERT_UNTAGGED_TO_JS_PRIMITIVE: Opcode = Opcode::ConvertUntaggedToJSPrimitive;

    pub const VALUE_CONVERT_WORD_TO_SMI_OR_DEOPT: Opcode = Opcode::ConvertWordToSmiOrDeopt;

    pub const VALUE_DEAD: Opcode = Opcode::Dead;

    pub const VALUE_DEBUG_BREAK: Opcode = Opcode::DebugBreak;

    pub const VALUE_DEBUG_PRINT: Opcode = Opcode::DebugPrint;

    pub const VALUE_DEOPTIMIZE: Opcode = Opcode::Deoptimize;

    pub const VALUE_DEOPTIMIZE_IF: Opcode = Opcode::DeoptimizeIf;

    pub const VALUE_DIDNT_THROW: Opcode = Opcode::DidntThrow;

    pub const VALUE_DOUBLE_ARRAY_MIN_MAX: Opcode = Opcode::DoubleArrayMinMax;

    pub const VALUE_ENSURE_WRITABLE_FAST_ELEMENTS: Opcode = Opcode::EnsureWritableFastElements;

    pub const VALUE_EXTERN_CONVERT_ANY: Opcode = Opcode::ExternConvertAny;

    pub const VALUE_FAST_API_CALL: Opcode = Opcode::FastApiCall;

    pub const VALUE_FIND_ORDERED_HASH_ENTRY: Opcode = Opcode::FindOrderedHashEntry;

    pub const VALUE_FLOAT64_SAME_VALUE: Opcode = Opcode::Float64SameValue;

    pub const VALUE_FLOAT_BINOP: Opcode = Opcode::FloatBinop;

    pub const VALUE_FLOAT_IS: Opcode = Opcode::FloatIs;

    pub const VALUE_FLOAT_UNARY: Opcode = Opcode::FloatUnary;

    pub const VALUE_FRAME_CONSTANT: Opcode = Opcode::FrameConstant;

    pub const VALUE_FRAME_STATE: Opcode = Opcode::FrameState;

    pub const VALUE_GENERIC_BINOP: Opcode = Opcode::GenericBinop;

    pub const VALUE_GENERIC_UNOP: Opcode = Opcode::GenericUnop;

    pub const VALUE_GET_CONTINUATION_PRESERVED_EMBEDDER_DATA: Opcode = Opcode::GetContinuationPreservedEmbedderData;

    pub const VALUE_GLOBAL_GET: Opcode = Opcode::GlobalGet;

    pub const VALUE_GLOBAL_SET: Opcode = Opcode::GlobalSet;

    pub const VALUE_GOTO: Opcode = Opcode::Goto;

    pub const VALUE_IS_NULL: Opcode = Opcode::IsNull;

    pub const VALUE_IS_ROOT_CONSTANT: Opcode = Opcode::IsRootConstant;

    pub const VALUE_JS_STACK_CHECK: Opcode = Opcode::JSStackCheck;

    pub const VALUE_LOAD: Opcode = Opcode::Load;

    pub const VALUE_LOAD_DATA_VIEW_ELEMENT: Opcode = Opcode::LoadDataViewElement;

    pub const VALUE_LOAD_DICTIONARY_FIELD: Opcode = Opcode::LoadDictionaryField;

    pub const VALUE_LOAD_EXTERNAL_POINTER: Opcode = Opcode::LoadExternalPointer;

    pub const VALUE_LOAD_FIELD_BY_INDEX: Opcode = Opcode::LoadFieldByIndex;

    pub const VALUE_LOAD_MESSAGE: Opcode = Opcode::LoadMessage;

    pub const VALUE_LOAD_ROOT_REGISTER: Opcode = Opcode::LoadRootRegister;

    pub const VALUE_LOAD_STACK_ARGUMENT: Opcode = Opcode::LoadStackArgument;

    pub const VALUE_LOAD_STACK_POINTER: Opcode = Opcode::LoadStackPointer;

    pub const VALUE_LOAD_TRUSTED_POINTER: Opcode = Opcode::LoadTrustedPointer;

    pub const VALUE_LOAD_TYPED_ELEMENT: Opcode = Opcode::LoadTypedElement;

    pub const VALUE_MAJOR_GC_FOR_COMPILER_TESTING: Opcode = Opcode::MajorGCForCompilerTesting;

    pub const VALUE_MAKE_TUPLE: Opcode = Opcode::MakeTuple;

    pub const VALUE_MAYBE_GROW_FAST_ELEMENTS: Opcode = Opcode::MaybeGrowFastElements;

    pub const VALUE_MEMORY_BARRIER: Opcode = Opcode::MemoryBarrier;

    pub const VALUE_MEMORY_COPY: Opcode = Opcode::MemoryCopy;

    pub const VALUE_MEMORY_FILL: Opcode = Opcode::MemoryFill;

    pub const VALUE_NEW_ARGUMENTS_ELEMENTS: Opcode = Opcode::NewArgumentsElements;

    pub const VALUE_NEW_ARRAY: Opcode = Opcode::NewArray;

    pub const VALUE_NEW_CONS_STRING: Opcode = Opcode::NewConsString;

    pub const VALUE_NULL: Opcode = Opcode::Null;

    pub const VALUE_OBJECT_IS: Opcode = Opcode::ObjectIs;

    pub const VALUE_OBJECT_IS_NUMERIC_VALUE: Opcode = Opcode::ObjectIsNumericValue;

    pub const VALUE_OSR_VALUE: Opcode = Opcode::OsrValue;

    pub const VALUE_OVERFLOW_CHECKED_BINOP: Opcode = Opcode::OverflowCheckedBinop;

    pub const VALUE_OVERFLOW_CHECKED_UNARY: Opcode = Opcode::OverflowCheckedUnary;

    pub const VALUE_PARAMETER: Opcode = Opcode::Parameter;

    pub const VALUE_PAUSE: Opcode = Opcode::Pause;

    pub const VALUE_PENDING_LOOP_PHI: Opcode = Opcode::PendingLoopPhi;

    pub const VALUE_PHI: Opcode = Opcode::Phi;

    pub const VALUE_PREPARE_FOR_LOOP: Opcode = Opcode::PrepareForLoop;

    pub const VALUE_PROCESS_WASM_ARGUMENT: Opcode = Opcode::ProcessWasmArgument;

    pub const VALUE_PROJECTION: Opcode = Opcode::Projection;

    pub const VALUE_RETAIN: Opcode = Opcode::Retain;

    pub const VALUE_RETURN: Opcode = Opcode::Return;

    pub const VALUE_ROOT_CONSTANT: Opcode = Opcode::RootConstant;

    pub const VALUE_RTT_CANON: Opcode = Opcode::RttCanon;

    pub const VALUE_RUNTIME_ABORT: Opcode = Opcode::RuntimeAbort;

    pub const VALUE_SAME_VALUE: Opcode = Opcode::SameValue;

    pub const VALUE_SELECT: Opcode = Opcode::Select;

    pub const VALUE_SET_CONTINUATION_PRESERVED_EMBEDDER_DATA: Opcode = Opcode::SetContinuationPreservedEmbedderData;

    pub const VALUE_SET_STACK_POINTER: Opcode = Opcode::SetStackPointer;

    pub const VALUE_SHIFT: Opcode = Opcode::Shift;

    pub const VALUE_SIMD128_BINOP: Opcode = Opcode::Simd128Binop;

    pub const VALUE_SIMD128_CONSTANT: Opcode = Opcode::Simd128Constant;

    pub const VALUE_SIMD128_EXTRACT_LANE: Opcode = Opcode::Simd128ExtractLane;

    pub const VALUE_SIMD128_LANE_MEMORY: Opcode = Opcode::Simd128LaneMemory;

    pub const VALUE_SIMD128_LOAD_PAIR_DEINTERLEAVE: Opcode = Opcode::Simd128LoadPairDeinterleave;

    pub const VALUE_SIMD128_LOAD_TRANSFORM: Opcode = Opcode::Simd128LoadTransform;

    pub const VALUE_SIMD128_MOVE_LANE: Opcode = Opcode::Simd128MoveLane;

    pub const VALUE_SIMD128_REDUCE: Opcode = Opcode::Simd128Reduce;

    pub const VALUE_SIMD128_REPLACE_LANE: Opcode = Opcode::Simd128ReplaceLane;

    pub const VALUE_SIMD128_SHIFT: Opcode = Opcode::Simd128Shift;

    pub const VALUE_SIMD128_SHUFFLE: Opcode = Opcode::Simd128Shuffle;

    pub const VALUE_SIMD128_SPLAT: Opcode = Opcode::Simd128Splat;

    pub const VALUE_SIMD128_TERNARY: Opcode = Opcode::Simd128Ternary;

    pub const VALUE_SIMD128_TEST: Opcode = Opcode::Simd128Test;

    pub const VALUE_SIMD128_UNARY: Opcode = Opcode::Simd128Unary;

    pub const VALUE_SIMD256_BINOP: Opcode = Opcode::Simd256Binop;

    pub const VALUE_SIMD256_CONSTANT: Opcode = Opcode::Simd256Constant;

    pub const VALUE_SIMD256_EXTRACT128_LANE: Opcode = Opcode::Simd256Extract128Lane;

    pub const VALUE_SIMD256_LOAD_TRANSFORM: Opcode = Opcode::Simd256LoadTransform;

    pub const VALUE_SIMD256_PERMQ: Opcode = Opcode::Simd256Permq;

    pub const VALUE_SIMD256_SHIFT: Opcode = Opcode::Simd256Shift;

    pub const VALUE_SIMD256_SHUFD: Opcode = Opcode::Simd256Shufd;

    pub const VALUE_SIMD256_SHUFPS: Opcode = Opcode::Simd256Shufps;

    pub const VALUE_SIMD256_SPLAT: Opcode = Opcode::Simd256Splat;

    pub const VALUE_SIMD256_TERNARY: Opcode = Opcode::Simd256Ternary;

    pub const VALUE_SIMD256_UNARY: Opcode = Opcode::Simd256Unary;

    pub const VALUE_SIMD256_UNPACK: Opcode = Opcode::Simd256Unpack;

    pub const VALUE_SIMD_PACK128_TO256: Opcode = Opcode::SimdPack128To256;

    pub const VALUE_STACK_POINTER_GREATER_THAN: Opcode = Opcode::StackPointerGreaterThan;

    pub const VALUE_STACK_SLOT: Opcode = Opcode::StackSlot;

    pub const VALUE_STATIC_ASSERT: Opcode = Opcode::StaticAssert;

    pub const VALUE_STORE: Opcode = Opcode::Store;

    pub const VALUE_STORE_DATA_VIEW_ELEMENT: Opcode = Opcode::StoreDataViewElement;

    pub const VALUE_STORE_MESSAGE: Opcode = Opcode::StoreMessage;

    pub const VALUE_STORE_TYPED_ELEMENT: Opcode = Opcode::StoreTypedElement;

    pub const VALUE_STRING_AS_WTF16: Opcode = Opcode::StringAsWtf16;

    pub const VALUE_STRING_AT: Opcode = Opcode::StringAt;

    pub const VALUE_STRING_COMPARISON: Opcode = Opcode::StringComparison;

    pub const VALUE_STRING_CONCAT: Opcode = Opcode::StringConcat;

    pub const VALUE_STRING_FROM_CODE_POINT_AT: Opcode = Opcode::StringFromCodePointAt;

    pub const VALUE_STRING_INDEX_OF: Opcode = Opcode::StringIndexOf;

    pub const VALUE_STRING_LENGTH: Opcode = Opcode::StringLength;

    pub const VALUE_STRING_LOCALE_COMPARE_INTL: Opcode = Opcode::StringLocaleCompareIntl;

    pub const VALUE_STRING_OR_ODDBALL_STRICT_EQUAL: Opcode = Opcode::StringOrOddballStrictEqual;

    pub const VALUE_STRING_PREPARE_FOR_GET_CODE_UNIT: Opcode = Opcode::StringPrepareForGetCodeUnit;

    pub const VALUE_STRING_SLICE: Opcode = Opcode::StringSlice;

    pub const VALUE_STRING_SUBSTRING: Opcode = Opcode::StringSubstring;

    pub const VALUE_STRING_TO_CASE_INTL: Opcode = Opcode::StringToCaseIntl;

    pub const VALUE_STRUCT_ATOMIC_RMW: Opcode = Opcode::StructAtomicRMW;

    pub const VALUE_STRUCT_GET: Opcode = Opcode::StructGet;

    pub const VALUE_STRUCT_SET: Opcode = Opcode::StructSet;

    pub const VALUE_SWITCH: Opcode = Opcode::Switch;

    pub const VALUE_TAGGED_BITCAST: Opcode = Opcode::TaggedBitcast;

    pub const VALUE_TAIL_CALL: Opcode = Opcode::TailCall;

    pub const VALUE_TO_NUMBER_OR_NUMERIC: Opcode = Opcode::ToNumberOrNumeric;

    pub const VALUE_TRANSITION_AND_STORE_ARRAY_ELEMENT: Opcode = Opcode::TransitionAndStoreArrayElement;

    pub const VALUE_TRANSITION_ELEMENTS_KIND: Opcode = Opcode::TransitionElementsKind;

    pub const VALUE_TRANSITION_ELEMENTS_KIND_OR_CHECK_MAP: Opcode = Opcode::TransitionElementsKindOrCheckMap;

    pub const VALUE_TRAP_IF: Opcode = Opcode::TrapIf;

    pub const VALUE_TRUNCATE_JS_PRIMITIVE_TO_UNTAGGED: Opcode = Opcode::TruncateJSPrimitiveToUntagged;

    pub const VALUE_TRUNCATE_JS_PRIMITIVE_TO_WORD32_OR_DEOPT: Opcode = Opcode::TruncateJSPrimitiveToWord32OrDeopt;

    pub const VALUE_TRY_CHANGE: Opcode = Opcode::TryChange;

    pub const VALUE_TYPED_ARRAY_LENGTH: Opcode = Opcode::TypedArrayLength;

    pub const VALUE_UNREACHABLE: Opcode = Opcode::Unreachable;

    pub const VALUE_WASM_ALLOCATE_ARRAY: Opcode = Opcode::WasmAllocateArray;

    pub const VALUE_WASM_ALLOCATE_STRUCT: Opcode = Opcode::WasmAllocateStruct;

    pub const VALUE_WASM_FX_ARG_BUFFER: Opcode = Opcode::WasmFXArgBuffer;

    pub const VALUE_WASM_INC_COVERAGE_COUNTER: Opcode = Opcode::WasmIncCoverageCounter;

    pub const VALUE_WASM_REF_FUNC: Opcode = Opcode::WasmRefFunc;

    pub const VALUE_WASM_STACK_CHECK: Opcode = Opcode::WasmStackCheck;

    pub const VALUE_WASM_TRAP: Opcode = Opcode::WasmTrap;

    pub const VALUE_WASM_TYPE_ANNOTATION: Opcode = Opcode::WasmTypeAnnotation;

    pub const VALUE_WASM_TYPE_CAST: Opcode = Opcode::WasmTypeCast;

    pub const VALUE_WASM_TYPE_CHECK: Opcode = Opcode::WasmTypeCheck;

    pub const VALUE_WEAK_COLLECTION_GET: Opcode = Opcode::WeakCollectionGet;

    pub const VALUE_WORD32_PAIR_BINOP: Opcode = Opcode::Word32PairBinop;

    pub const VALUE_WORD64_ADD3: Opcode = Opcode::Word64Add3;

    pub const VALUE_WORD64_ADD_SUB128_BINOP: Opcode = Opcode::Word64AddSub128Binop;

    pub const VALUE_WORD64_MUL_WIDE: Opcode = Opcode::Word64MulWide;

    pub const VALUE_WORD_BINOP: Opcode = Opcode::WordBinop;

    pub const VALUE_WORD_BINOP_DEOPT_ON_OVERFLOW: Opcode = Opcode::WordBinopDeoptOnOverflow;

    pub const VALUE_WORD_UNARY: Opcode = Opcode::WordUnary;
}

#[inline]
pub unsafe fn __invoke_all_of_closure(__args: Ptr<AllOfClosure>, __args_2: bool) -> bool { __args.call(__args_2) }

#[inline]
pub unsafe fn __invoke_all_equal_closure_op_index(__args: Ptr<AllEqualClosureOpIndex>, __args_2: OpIndex) -> bool {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_all_equal_closure_node(__args: Ptr<AllEqualClosureNodeUses>, __args_2: Ptr<Node>) -> bool {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_call_once_closure_2(__args: Ptr<CallOnceClosureCodeRange>) { __args.call(); }

#[inline]
pub unsafe fn __invoke_call_once_closure(__args: Ptr<CallOnceClosure>) { __args.call(); }

#[inline]
pub unsafe fn __invoke_schedule_closure(
    __args: Ptr<InstructionSchedulerScheduleClosure_2>,
    __args_2: Ptr<Instruction>,
) {
    __args.call(__args_2);
}

#[inline]
pub unsafe fn __invoke_schedule_closure_2(
    __args: Ptr<InstructionSchedulerScheduleClosure>,
    __args_2: Ptr<Instruction>,
) {
    __args.call(__args_2);
}

#[inline]
pub unsafe fn __invoke_schedule_closure_3(
    __args: Ptr<InstructionSchedulerScheduleClosure_3>,
    __args_2: Ptr<Instruction>,
) {
    __args.call(__args_2);
}

#[inline]
pub unsafe fn __invoke_rpo_number(__args: impl Fn(RpoNumber) -> bool + Copy, __args_2: RpoNumber) -> bool {
    __args(__args_2)
}

#[inline]
pub unsafe fn __invoke_inactive_live_range(
    __args: impl Fn(InactiveLiveRange) -> bool + Copy,
    __args_2: InactiveLiveRange,
) -> bool {
    __args(__args_2)
}

#[inline]
pub unsafe fn __invoke_lifetime_position(
    __args: impl Fn(LifetimePosition, UseInterval) -> bool + Copy,
    __args_2: LifetimePosition,
    __args_3: UseInterval,
) -> bool {
    __args(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_active_live_range(
    __args: impl Fn(ActiveLiveRange) -> bool + Copy,
    __args_2: ActiveLiveRange,
) -> bool {
    __args(__args_2)
}

#[inline]
pub unsafe fn __invoke_block_start(
    __args: impl Fn(BlockStart, LifetimePosition) -> bool + Copy,
    __args_2: BlockStart,
    __args_3: LifetimePosition,
) -> bool {
    __args(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_all_in_range_or_top_bit_set_closure(
    __args: Ptr<AllInRangeOrTopBitSetClosure>,
    __args_2: u8,
) -> bool {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_escape_analysis_closure(
    __args: Ptr<EscapeAnalysisClosure>,
    __args_2: Ptr<Node>,
    __args_3: Ptr<EffectGraphReducerReduction>,
) {
    __args.call(__args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_maybe_rab_gsab_closure(__args: Ptr<MaybeRabGsabClosure>, __args_2: ElementsKind) -> bool {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_try_compute_static_element_shift_closure(
    __args: Ptr<TryComputeStaticElementShiftClosure>,
    __args_2: ElementsKind,
) -> bool {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_try_compute_static_element_size_closure(
    __args: Ptr<TryComputeStaticElementSizeClosure>,
    __args_2: ElementsKind,
) -> bool {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_reduce_string_prototype_substring_closure(
    __args: Ptr<ReduceStringPrototypeSubstringClosure>,
) -> TNode<Smi> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_reduce_string_prototype_slice_closure(
    __args: Ptr<ReduceStringPrototypeSliceClosure>,
) -> TNode<Smi> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_reduce_array_prototype_reduce_closure(
    __args: Ptr<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure>,
    __args_2: TNode<Number>,
) -> TNode<Number> {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_reduce_array_prototype_reduce_closure_2(
    __args: Ptr<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_2>,
    __args_2: TNode<Number>,
) -> TNode<Boolean> {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_reduce_array_prototype_reduce_closure_3(
    __args: Ptr<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_3>,
    __args_2: TNode<Number>,
) -> TNode<Number> {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_reduce_array_prototype_reduce_closure_4(
    __args: Ptr<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_4>,
    __args_2: TNode<Number>,
) -> TNode<Boolean> {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_reduce_array_prototype_index_of_includes_closure(
    __args: Ptr<ReduceArrayPrototypeIndexOfIncludesClosure>,
) -> TNode<Smi> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_for_zero_until_closure(
    __args: Ptr<JSCallReducerAssemblerForZeroUntilClosure>,
    __args_2: TNode<Number>,
) -> TNode<Boolean> {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_for_zero_until_closure_2(
    __args: Ptr<JSCallReducerAssemblerForZeroUntilClosure_2>,
    __args_2: TNode<Number>,
) -> TNode<Number> {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_for1_zero_until_closure(
    __args: Ptr<JSCallReducerAssemblerFor1ZeroUntilClosure>,
    __args_2: TNode<Number>,
) -> TNode<Boolean> {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_for1_zero_until_closure_2(
    __args: Ptr<JSCallReducerAssemblerFor1ZeroUntilClosure_2>,
    __args_2: TNode<Number>,
) -> TNode<Number> {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_js_call_reducer_assembler_closure(
    __args: Ptr<JSCallReducerAssemblerClosure>,
    __args_2: Ptr<Node>,
) {
    __args.call(__args_2);
}

#[inline]
pub unsafe fn __invoke_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure(
    __args: Ptr<JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure>,
    __args_2: Ptr<Node>,
) {
    __args.call(__args_2);
}

#[inline]
pub unsafe fn __invoke_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure_2(
    __args: Ptr<JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_2>,
    __args_2: Ptr<Node>,
) {
    __args.call(__args_2);
}

#[inline]
pub unsafe fn __invoke_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure_3(
    __args: Ptr<JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_3>,
    __args_2: Ptr<Node>,
) {
    __args.call(__args_2);
}

#[inline]
pub unsafe fn __invoke_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure_4(
    __args: Ptr<JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_4>,
    __args_2: Ptr<Node>,
) {
    __args.call(__args_2);
}

#[inline]
pub unsafe fn __invoke_print_embedded_hint_parameter_closure(
    __args: Ptr<PrintEmbeddedHintParameterClosure>,
    __args_2: monostate,
) {
    __args.call_monostate(__args_2);
}

#[inline]
pub unsafe fn __invoke_reduce_js_load_context_closure(
    __args: Ptr<JSTypedLoweringReduceJSLoadContextClosure>,
) -> TNode<Number> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_reduce_js_load_context_closure_2(
    __args: Ptr<JSTypedLoweringReduceJSLoadContextClosure_2>,
) -> TNode<Number> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_all_of_instance_types_unsafe_closure(
    __args: Ptr<MapInferenceAllOfInstanceTypesUnsafeClosure>,
    __args_2: MapRef,
) -> bool {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_any_of_instance_types_unsafe_closure(
    __args: Ptr<AnyOfInstanceTypesUnsafeClosure>,
    __args_2: MapRef,
) -> bool {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_new_cs_linkage_code_stub_builtin_compilation_job_closure(
    __args: Ptr<NewCSLinkageCodeStubBuiltinCompilationJobClosure>,
    __args_2: Ptr<Zone>,
) -> Ptr<CallDescriptor> {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_new_js_linkage_code_stub_builtin_compilation_job_closure(
    __args: Ptr<NewJSLinkageCodeStubBuiltinCompilationJobClosure>,
    __args_2: Ptr<Zone>,
) -> Ptr<CallDescriptor> {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_new_bytecode_handler_compilation_job_closure(
    __args: Ptr<NewBytecodeHandlerCompilationJobClosure>,
    __args_2: Ptr<Zone>,
) -> Ptr<CallDescriptor> {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_new_bytecode_handler_compilation_job_tsa_closure(
    __args: Ptr<NewBytecodeHandlerCompilationJobTSAClosure>,
    __args_2: Ptr<Zone>,
) -> Ptr<CallDescriptor> {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_switch_op_case_switch_op_case(
    __args: impl Fn(SwitchOpCase, SwitchOpCase) -> bool + Copy,
    __args_2: SwitchOpCase,
    __args_3: SwitchOpCase,
) -> bool {
    __args(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_switch_op_case_closure(
    __args: impl Fn(SwitchOpCase) -> bool + Copy,
    __args_2: SwitchOpCase,
) -> bool {
    __args(__args_2)
}

#[inline]
pub unsafe fn __invoke_get_private_members_closure(
    __args: Ptr<GetPrivateMembersClosure>,
    __args_2: VariableMode,
    __args_3: Handle_2<String>,
    __args_4: Handle<Object>,
) {
    __args.call(__args_2, DirectHandle::from_handle(__args_3), DirectHandle::from_handle(__args_4));
}

#[inline]
pub unsafe fn __invoke_get_private_members_closure_2(
    __args: Ptr<GetPrivateMembersClosure_2>,
    __args_2: VariableMode,
    __args_3: Handle_2<String>,
    __args_4: Handle<Object>,
) {
    __args.call(__args_2, DirectHandle::from_handle(__args_3), DirectHandle::from_handle(__args_4));
}

#[inline]
pub unsafe fn __invoke_declares_locals_closure(
    __args: Ptr<DeclaresLocalsClosure>,
    __args_2: DirectHandle<String>,
    __args_3: DirectHandle<Object, Handle<Object>>,
    __args_4: ScopeIteratorScopeType,
) -> bool {
    __args.call(__args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_get_variable_info_closure(
    __args: Ptr<GetVariableInfoClosure>,
    __args_2: DirectHandle<String>,
    __args_3: DirectHandle<Object, Handle<Object>>,
    __args_4: ScopeIteratorScopeType,
) -> bool {
    __args.call(__args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_scope_object_closure(
    __args: Ptr<ScopeObjectClosure>,
    __args_2: DirectHandle<String>,
    __args_3: DirectHandle<Object, Handle<Object>>,
    __args_4: ScopeIteratorScopeType,
) -> bool {
    __args.call(__args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_remove_all_coverage_infos_closure(
    __args: Ptr<RemoveAllCoverageInfosClosure>,
    __args_2: Handle_2<DebugInfo>,
) {
    __args.call(DirectHandle::from_handle(__args_2));
}

#[inline]
pub unsafe fn __invoke_clear_all_debugger_hints_closure(
    __args: Ptr<ClearAllDebuggerHintsClosure>,
    __args_2: Handle_2<DebugInfo>,
) {
    __args.call(DirectHandle::from_handle(__args_2));
}

#[inline]
pub unsafe fn __invoke_memory_range(
    __args: impl Fn(MemoryRange, MemoryRange) -> bool + Copy,
    __args_2: MemoryRange,
    __args_3: MemoryRange,
) -> bool {
    __args(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_compact_microtask_queues_closure(
    __args: Ptr<CompactMicrotaskQueuesClosure>,
    __args_2: Ptr<BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>,
) -> bool {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_try_find_node_closure(
    __args: Ptr<TryFindNodeClosure>,
    __args_2: Ptr<rt::c_void>,
    __args_3: pair<Ptr<rt::c_void>, Ptr<rt::c_void>>,
) -> bool {
    __args.call(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_is_empty_closure_free_list_entry(
    __args: Ptr<FreeListIsEmptyClosure>,
    __args_2: Ptr<FreeListEntry>,
) -> bool {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_iterate_closure(__args: Ptr<IterateClosure>, __args_2: UniquePtrPersistentNode) -> bool {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_pre_finalizer(__args: impl Fn(PreFinalizer) -> bool + Copy, __args_2: PreFinalizer) -> bool {
    __args(__args_2)
}

#[inline]
pub unsafe fn __invoke_sleep_in_safepoint_closure(__args: Ptr<SleepInSafepointClosure>) { __args.call(); }

#[inline]
pub unsafe fn __invoke_clear_flushed_js_functions_closure(
    __args: Ptr<ClearFlushedJsFunctionsClosure>,
    __args_2: TaggedHeapObject,
    __args_3: CompressedObjectSlot,
    __args_4: TaggedHeapObject,
) {
    __args.call(__args_2, __args_3, TaggedObject::from_tagged_impl(__args_4.base));
}

#[inline]
pub unsafe fn __invoke_process_js_weak_refs_closure(
    __args: Ptr<ProcessJSWeakRefsClosure>,
    __args_2: TaggedHeapObject,
    __args_3: CompressedObjectSlot,
    __args_4: TaggedHeapObject,
) {
    __args.call(__args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_local_closure(__args: Ptr<LocalClosure>, __args_2: ContextWorklistPair) {
    __args.call(__args_2);
}

#[inline]
pub unsafe fn __invoke_share_work_closure(
    __args: Ptr<ShareWorkClosure>,
    __args_2: Ptr<WorklistLocal<TaggedHeapObject, 64>>,
) {
    __args.call(__args_2);
}

#[inline]
pub unsafe fn __invoke_pop_context_closure(
    __args: Ptr<MarkingWorklistsLocalPopContextClosure>,
    __args_2: pair<usize, u32>,
) -> bool {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_pop_context_closure_2(
    __args: Ptr<MarkingWorklistsLocalPopContextClosure_2>,
    __args_2: pair<usize, u32>,
) -> bool {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_print_closure(__args: Ptr<MarkingWorklistsPrintClosure>, __args_2: Ptr<ContextWorklistPair>) {
    __args.call(__args_2);
}

#[inline]
pub unsafe fn __invoke_is_empty_closure_context_worklist_pair(
    __args: Ptr<MarkingWorklistsIsEmptyClosure>,
    __args_2: ContextWorklistPair,
) -> bool {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_release_up_to_closure(__args: Ptr<ReleaseUpToClosure>, __args_2: Ptr<PooledPage>) -> bool {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_process_weak_cells_closure(
    __args: Ptr<ProcessWeakCellsClosure>,
    __args_2: TaggedHeapObject,
    __args_3: CompressedObjectSlot,
    __args_4: TaggedHeapObject,
) {
    __args.call(__args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_async_parent_for_closure(
    __args: Ptr<AsyncParentForClosure>,
    __args_2: Ptr<pair<i32, V8StackTraceId>>,
) -> bool {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_hash_node_closure(
    __args: Ptr<HashNodeClosure<CheckInstanceType>>,
    __args_2: Ptr<CheckType>,
    __args_3: Ptr<InstanceType>,
    __args_4: Ptr<InstanceType>,
) -> usize {
    __args.call_instance_type(__args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_all_of_instance_types_unsafe_closure_2(
    __args: Ptr<AllOfInstanceTypesUnsafeClosure>,
    __args_2: MapRef,
) -> bool {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_build_collection_iterator_step_closure(
    __args: Ptr<BuildCollectionIteratorStepClosure>,
    __args_2: pair<InstanceType, MapRef>,
) -> bool {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_writes_context_slot_offset_closure(
    __args: Ptr<WritesContextSlotOffsetClosure>,
    __args_2: Ptr<tuple_3<Ptr<ValueNode>>>,
) -> bool {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_stack_args_closure(__args: Ptr<StackArgsClosure>, __args_2: i32) -> Input {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_args_no_spread_closure(__args: Ptr<CallWithSpreadArgsNoSpreadClosure>, __args_2: i32) -> Input {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_args_no_spread_closure_2(
    __args: Ptr<ConstructWithSpreadArgsNoSpreadClosure>,
    __args_2: i32,
) -> Input {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_inputs_closure(__args: Ptr<NodeBaseInputsClosure>, __args_2: i32) -> Input {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_inputs_closure_2(__args: Ptr<NodeBaseInputsClosure_2>, __args_2: i32) -> ConstInput {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_clear_unstable_node_aspects_for_elements_transition_closure(
    __args: Ptr<KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure>,
    __args_2: MapRef,
) -> bool {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_rewire_loop_connections_closure(
    __args: Ptr<RewireLoopConnectionsClosure>,
    __args_2: Ptr<ExitEdge>,
) -> i32 {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_try_cse_closure_check_type(
    __args: Ptr<TryCSEClosure<CheckInstanceType>>,
    __args_2: Ptr<CheckType>,
    __args_3: Ptr<InstanceType>,
    __args_4: Ptr<InstanceType>,
) -> Ptr<CheckInstanceType> {
    __args.call_instance_type(__args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_try_cse_closure_try_cse_closure(
    __args: Ptr<TryCSEClosure<Float64ToSilencedFloat64>>,
) -> Ptr<Float64ToSilencedFloat64> {
    __args.call_recompute_known_node_aspects_processor()
}

#[inline]
pub unsafe fn __invoke_spill_slot_info(
    __args: impl Fn(SpillSlotInfo, u32) -> bool + Copy,
    __args_2: SpillSlotInfo,
    __args_3: u32,
) -> bool {
    __args(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_u32_spill_slot_info(
    __args: impl Fn(u32, SpillSlotInfo) -> bool + Copy,
    __args_2: u32,
    __args_3: SpillSlotInfo,
) -> bool {
    __args(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_populate_resolved_options_closure(
    __args: Ptr<PopulateResolvedOptionsClosure>,
    __args_2: Ptr<i8>,
) {
    __args.call(__args_2);
}

#[inline]
pub unsafe fn __invoke_complete_inobject_slack_tracking_closure(
    __args: Ptr<MapUpdaterCompleteInobjectSlackTrackingClosure>,
    __args_2: Tagged<Map>,
) {
    __args.call(__args_2);
}

#[inline]
pub unsafe fn __invoke_complete_inobject_slack_tracking_closure_2(
    __args: Ptr<MapUpdaterCompleteInobjectSlackTrackingClosure_2>,
    __args_2: Tagged<Map>,
) {
    __args.call(__args_2);
}

#[inline]
pub unsafe fn __invoke_new_instance_closure(__args: Ptr<NewInstanceClosure>, __args_2: MaybeLocal<Value>) -> bool {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_i32(__args: impl Fn(i32) -> u32 + Copy, __args_2: i32) -> u32 { __args(__args_2) }

#[inline]
pub unsafe fn __invoke_heap_snapshot(
    __args: impl Fn(unique_ptr<HeapSnapshot, default_delete<HeapSnapshot>>) -> bool + Copy,
    __args_2: unique_ptr<HeapSnapshot, default_delete<HeapSnapshot>>,
) -> bool {
    __args(__args_2)
}

#[inline]
pub unsafe fn __invoke_collect_temporary_native_context_tags_closure(
    __args: Ptr<CollectTemporaryNativeContextTagsClosure>,
    __args_2: Handle_2<NativeContext>,
) {
    __args.call(DirectHandle::from_handle(__args_2));
}

#[inline]
pub unsafe fn __invoke_get_argument_values_as_tuple_closure(
    ret: Ptr<TupleLabelU8>,
    __args: Ptr<GetArgumentValuesAsTupleClosure<BytecodeOperandsCheckBitInTable>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
    __args_3: integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
) {
    __args.call_with_2_ops_bytecode_operands(ret, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_get_argument_values_as_tuple_closure_bytecode_operand_names_operand(
    __args: Ptr<GetArgumentValuesAsTupleClosure<BytecodeOperandsCheckNotCharacterAfterMinusAnd>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
    __args_3: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
    __args_4: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
    __args_5: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
) -> tuple_4<u16, u16, u16, Ptr<Label>> {
    __args.call_with_4_ops(__args_2, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __invoke_get_argument_values_as_tuple_closure_get_argument_values_as_tuple_closure(
    ret: Ptr<TupleI16I32U8>,
    __args: Ptr<GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilBitInTable>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandSkipUntilBitInTable>,
    __args_3: integral_constant<BytecodeOperandNamesOperandSkipUntilBitInTable>,
    __args_4: integral_constant<BytecodeOperandNamesOperandSkipUntilBitInTable>,
    __args_5: integral_constant<BytecodeOperandNamesOperandSkipUntilBitInTable>,
    __args_6: integral_constant<BytecodeOperandNamesOperandSkipUntilBitInTable>,
    __args_7: integral_constant<BytecodeOperandNamesOperandSkipUntilBitInTable>,
) {
    __args.call_with_6_ops(ret, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7);
}

#[inline]
pub unsafe fn __invoke_get_argument_values_as_tuple_closure_get_argument_values_as_tuple_closure_2(
    __args: Ptr<GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilChar>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>,
    __args_3: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>,
    __args_4: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>,
    __args_5: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>,
    __args_6: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>,
    __args_7: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>,
) -> TupleI16I32U16_2 {
    __args.call_with_6_ops(__args_2, __args_3, __args_4, __args_5, __args_6, __args_7)
}

#[inline]
pub unsafe fn __invoke_get_argument_values_as_tuple_closure_bytecode_operand_names_operand_bytecode_operand_names_operand(
    ret: Ptr<TupleI16U8>,
    __args: Ptr<GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilGtOrNotBitInTable>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
    __args_3: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
    __args_4: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
    __args_5: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
    __args_6: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
    __args_7: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
    __args_8: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
) {
    __args.call_with_7_ops_bytecode_operands(ret, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8);
}

#[inline]
pub unsafe fn __invoke_get_argument_values_as_tuple_closure_bytecode_operand_names_operand_bytecode_operand_names_operand_2(
    ret: Ptr<TupleI32<i16, ZoneVector<u8>, Ptr<Label>>>,
    __args: Ptr<GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilOneOfMasked3>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_3: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_4: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_5: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_6: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_7: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_8: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_9: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_10: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_11: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_12: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_13: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_14: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_15: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_16: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_17: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_18: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_19: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_20: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_21: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
) {
    __args.call_with_20_ops(
        ret, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10, __args_11,
        __args_12, __args_13, __args_14, __args_15, __args_16, __args_17, __args_18, __args_19, __args_20, __args_21,
    );
}

#[inline]
pub unsafe fn __invoke_get_argument_values_as_tuple_closure_bytecode_operand_names_operand_get_argument_values_as_tuple_closure(
    __args: Ptr<GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilOneOfMasked>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
    __args_3: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
    __args_4: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
    __args_5: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
    __args_6: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
    __args_7: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
    __args_8: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
    __args_9: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
    __args_10: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
    __args_11: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
    __args_12: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
    __args_13: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
) -> TupleI16U32Label {
    __args.call_with_12_ops(
        __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10, __args_11,
        __args_12, __args_13,
    )
}

#[inline]
pub unsafe fn __invoke_u32_builtin_lookup_entry(
    __args: impl Fn(u32, BuiltinLookupEntry) -> bool + Copy,
    __args_2: u32,
    __args_3: BuiltinLookupEntry,
) -> bool {
    __args(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_empty_closure(__args: Ptr<EmptyClosure>, __args_2: usize) -> bool { __args.call(__args_2) }

#[inline]
pub unsafe fn __invoke_trigger_callbacks_closure(
    __args: Ptr<TriggerCallbacksClosure>,
    __args_2: unique_ptr<CompilationEventCallback, default_delete<CompilationEventCallback>>,
) -> ReleaseAfterFinalEvent {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_set_more_functions_can_be_serialized_callback_closure(
    __args: Ptr<ImplSetMoreFunctionsCanBeSerializedCallbackClosure>,
    __args_2: shared_ptr<NativeModule>,
) {
    __args.call(__args_2);
}

#[inline]
pub unsafe fn __invoke_set_more_functions_can_be_serialized_callback_closure_2(
    __args: Ptr<WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure>,
    __args_2: shared_ptr<NativeModule>,
) {
    __args.call(__args_2);
}

#[inline]
pub unsafe fn __invoke_u32_usize(__args: impl Fn(u32, usize) -> bool + Copy, __args_2: u32, __args_3: usize) -> bool {
    __args(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_erase_if_closure(
    __args: Ptr<HashtableFreeFunctionsAccessEraseIfClosure>,
    __args_2: Ptr<ctrl_t>,
    __args_3: Ptr<rt::c_void>,
) {
    __args.call(__args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_bool(__args: impl Fn(bool) -> bool + Copy, __args_2: bool) -> bool { __args(__args_2) }

#[inline]
pub unsafe fn __invoke_context_worklist_pair(
    __args: impl Fn(ContextWorklistPair) -> bool + Copy,
    __args_2: ContextWorklistPair,
) -> bool {
    __args(__args_2)
}

#[inline]
pub unsafe fn __invoke_find_generic_closure(
    __args: Ptr<FindGenericClosure<Ptr<Ptr<StatsCollectorAllocationObserver>>, Ptr<rt::c_void>>>,
    __args_2: Ptr<StatsCollectorAllocationObserver>,
) -> bool {
    __args.call_allocation_observer(__args_2)
}

#[inline]
pub unsafe fn __invoke_call_closure_isize(
    __args: Ptr<MaxElementCallClosure>,
    __args_2: isize,
    __args_3: isize,
) -> bool {
    __args.call(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_call_closure_i32(__args: Ptr<UpperBoundCallClosure>, __args_2: i32, __args_3: i32) -> bool {
    __args.call(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_fn_instance_type(
    __args: Option<unsafe fn(InstanceType) -> bool>,
    __args_2: InstanceType,
) -> bool {
    rt::known(__args)(__args_2)
}

#[inline]
pub unsafe fn __invoke_fn_variable_mode(__args: Option<unsafe fn(u8) -> bool>, __args_2: VariableMode) -> bool {
    rt::known(__args)(__args_2 as u8)
}

#[inline]
pub unsafe fn __invoke_member_canonical_equality(
    __args: Ptr<rt::MemberFn>,
    __args_2: Ptr<CanonicalEquality>,
    __args_3: Ptr<CanonicalType>,
    __args_4: Ptr<CanonicalType>,
) -> bool {
    (*__args).get::<unsafe fn(*mut CanonicalEquality, *const CanonicalType, *const CanonicalType) -> bool, _>(__args_2)(
        (*__args).adjust(__args_2).raw(),
        __args_3.raw(),
        __args_4.raw(),
    )
}

#[inline]
pub unsafe fn __invoke_build_wasm_stack_entry_wrapper_closure(
    __args: Ptr<WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure>,
    __args_2: usize,
    __args_3: i32,
) {
    __args.call(__args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_build_wasm_stack_entry_wrapper_closure_2(
    __args: Ptr<WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure_2>,
    __args_2: usize,
    __args_3: i32,
) {
    __args.call(__args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_out_of_line_allocate_impl_closure(__args: Ptr<OutOfLineAllocateImplClosure>) -> Ptr<rt::c_void> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_allocate_external_backing_store_closure(
    __args: Ptr<AllocateExternalBackingStoreClosure>,
) -> Ptr<rt::c_void> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_try_build_new_cons_string_closure(
    __args: Ptr<MaglevGraphBuilderTryBuildNewConsStringClosure>,
) -> Ptr<ValueNode> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_try_build_new_cons_string_closure_2(
    __args: Ptr<MaglevGraphBuilderTryBuildNewConsStringClosure_2>,
) -> Ptr<ValueNode> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_try_reduce_type_of_closure_branch_builder(
    __args: Ptr<MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure>,
    __args_2: Ptr<BranchBuilder<MaglevGraphBuilder>>,
) -> BranchResult {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_try_reduce_type_of_closure_try_reduce_type_of_closure(
    __args: Ptr<MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure_2>,
) -> Ptr<ValueNode> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_try_reduce_type_of_closure_try_reduce_type_of_closure_2(
    __args: Ptr<MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure_3>,
) -> Ptr<ValueNode> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_try_build_element_access_on_string_closure(
    __args: Ptr<TryBuildElementAccessOnStringClosure>,
) -> Ptr<RootConstant> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_try_build_element_access_on_typed_array_closure(
    __args: Ptr<TryBuildElementAccessOnTypedArrayClosure>,
) -> Ptr<RootConstant> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_build_element_load_on_js_array_or_js_object_closure(
    __args: Ptr<BuildElementLoadOnJSArrayOrJSObjectClosure>,
) -> Ptr<RootConstant> {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_try_reduce_array_for_each_closure(
    ret: Ptr<MaglevReducerLazyDeoptFrameScope<MaglevGraphBuilder>>,
    __args: Ptr<MaglevGraphBuilderTryReduceArrayForEachClosure>,
    __args_2: JSFunctionRef,
    __args_3: Ptr<ValueNode>,
    __args_4: Ptr<ValueNode>,
    __args_5: Ptr<ValueNode>,
    __args_6: Ptr<ValueNode>,
    __args_7: Ptr<ValueNode>,
    __args_8: Ptr<ValueNode>,
) {
    __args.call(ret, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8);
}

#[inline]
pub unsafe fn __invoke_try_reduce_array_for_each_closure_2(
    ret: Ptr<MaglevReducerEagerDeoptFrameScope<MaglevGraphBuilder>>,
    __args: Ptr<MaglevGraphBuilderTryReduceArrayForEachClosure_2>,
    __args_2: JSFunctionRef,
    __args_3: Ptr<ValueNode>,
    __args_4: Ptr<ValueNode>,
    __args_5: Ptr<ValueNode>,
    __args_6: Ptr<ValueNode>,
    __args_7: Ptr<ValueNode>,
    __args_8: Ptr<ValueNode>,
) {
    __args.call(ret, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8);
}

#[inline]
pub unsafe fn __invoke_try_reduce_array_map_closure_value_node_move(
    __args: Ptr<MaglevGraphBuilderTryReduceArrayMapClosure_3>,
    __args_2: Ptr<ValueNode>,
) -> ReduceResult {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_try_reduce_array_map_closure_try_reduce_array_map_closure(
    __args: Ptr<MaglevGraphBuilderTryReduceArrayMapClosure_4>,
    __args_2: Ptr<ValueNode>,
    __args_3: Ptr<ValueNode>,
) -> ReduceResult {
    __args.call(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_try_reduce_array_map_closure_value_node(
    ret: Ptr<MaglevReducerLazyDeoptFrameScope<MaglevGraphBuilder>>,
    __args: Ptr<MaglevGraphBuilderTryReduceArrayMapClosure>,
    __args_2: JSFunctionRef,
    __args_3: Ptr<ValueNode>,
    __args_4: Ptr<ValueNode>,
    __args_5: Ptr<ValueNode>,
    __args_6: Ptr<ValueNode>,
    __args_7: Ptr<ValueNode>,
    __args_8: Ptr<ValueNode>,
) {
    __args.call(ret, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8);
}

#[inline]
pub unsafe fn __invoke_try_reduce_array_map_closure_value_node_2(
    ret: Ptr<MaglevReducerEagerDeoptFrameScope<MaglevGraphBuilder>>,
    __args: Ptr<MaglevGraphBuilderTryReduceArrayMapClosure_2>,
    __args_2: JSFunctionRef,
    __args_3: Ptr<ValueNode>,
    __args_4: Ptr<ValueNode>,
    __args_5: Ptr<ValueNode>,
    __args_6: Ptr<ValueNode>,
    __args_7: Ptr<ValueNode>,
    __args_8: Ptr<ValueNode>,
) {
    __args.call(ret, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8);
}

#[inline]
pub unsafe fn __invoke_try_allocate_and_partially_commit_memory_closure(
    __args: Ptr<BackingStoreTryAllocateAndPartiallyCommitMemoryClosure>,
) -> bool {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_try_allocate_and_partially_commit_memory_closure_2(
    __args: Ptr<BackingStoreTryAllocateAndPartiallyCommitMemoryClosure_2>,
) -> bool {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_maglev_graph_builder_closure(__args: Ptr<MaglevGraphBuilderClosure>) -> ReduceResult {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_maglev_graph_builder_closure_2(__args: Ptr<MaglevGraphBuilderClosure_2>) -> ReduceResult {
    __args.call()
}

#[inline]
pub unsafe fn __invoke_value_node(
    __args: less<Ptr<ValueNode>>,
    __args_2: Ptr<ValueNode>,
    __args_3: Ptr<ValueNode>,
) -> bool {
    __args.call(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_void(__args: LessVoid, __args_2: u32, __args_3: u32) -> bool {
    __args.call_u32(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_usize(__args: logical_not, __args_2: usize) -> bool { __args.call(__args_2) }

#[inline]
pub unsafe fn __invoke_live_range_ordering(
    __args: LiveRangeOrdering,
    __args_2: Ptr<TopLevelLiveRange>,
    __args_3: Ptr<TopLevelLiveRange>,
) -> bool {
    __args.call(__args_2.cast(), __args_3.cast())
}

#[inline]
pub unsafe fn __invoke_wasm_revec_analyzer_closure(
    __args: Ptr<WasmRevecAnalyzerClosure>,
    __args_2: Ptr<WasmMemory>,
) -> bool {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_member_used_node(__args: Ptr<isize>, __args_2: Ptr<UsedNode>) -> Ptr<Ptr<ValueNode>> {
    __args_2.cast::<u8>().offset(*__args).cast()
}

#[inline]
pub unsafe fn __invoke_entry_position_less(
    __args: EntryPositionLess,
    __args_2: Ptr<DebugSideTableEntry>,
    __args_3: Ptr<DebugSideTableEntry>,
) -> bool {
    __args.call(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_fn_bool(
    __args: Option<unsafe fn(*mut Heap, usize, usize, bool)>,
    __args_2: Ptr<Heap>,
    __args_3: usize,
    __args_4: usize,
    __args_5: bool,
) {
    rt::known(__args)(__args_2.raw(), __args_3, __args_4, __args_5);
}

#[inline]
pub unsafe fn __invoke_fn_object_conversion(
    __args: Option<unsafe fn(*mut MaglevAssembler, i32, u8, u8, *mut ToNumberOrNumeric, usize)>,
    __args_2: Ptr<MaglevAssembler>,
    __args_3: ObjectConversion,
    __args_4: Register,
    __args_5: Register,
    __args_6: Ptr<ToNumberOrNumeric>,
    __args_7: ZoneLabelRef,
) {
    rt::known(__args)(
        __args_2.raw(),
        __args_3 as i32,
        rt::same_bytes(__args_4),
        rt::same_bytes(__args_5),
        __args_6.raw(),
        rt::same_bytes(__args_7),
    );
}

#[inline]
pub unsafe fn __invoke_fn_fn_register(
    __args: Option<
        unsafe fn(*mut MaglevAssembler, u8, u8, u8, u8, *mut StoreContextSlotWithWriteBarrier, usize, usize),
    >,
    __args_2: Ptr<MaglevAssembler>,
    __args_3: Register,
    __args_4: Register,
    __args_5: Register,
    __args_6: Register,
    __args_7: Ptr<StoreContextSlotWithWriteBarrier>,
    __args_8: ZoneLabelRef,
    __args_9: ZoneLabelRef,
) {
    rt::known(__args)(
        __args_2.raw(),
        rt::same_bytes(__args_3),
        rt::same_bytes(__args_4),
        rt::same_bytes(__args_5),
        rt::same_bytes(__args_6),
        __args_7.raw(),
        rt::same_bytes(__args_8),
        rt::same_bytes(__args_9),
    );
}

#[inline]
pub unsafe fn __invoke_fn_register_maglev_assembler(
    __args: Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, RegisterSnapshot, usize)>,
    __args_2: Ptr<MaglevAssembler>,
    __args_3: Register,
    __args_4: Register,
    __args_5: Register,
    __args_6: RegisterSnapshot,
    __args_7: ZoneLabelRef,
) {
    rt::known(__args)(
        __args_2.raw(),
        rt::same_bytes(__args_3),
        rt::same_bytes(__args_4),
        rt::same_bytes(__args_5),
        __args_6,
        rt::same_bytes(__args_7),
    );
}

#[inline]
pub unsafe fn __invoke_fn_register_register(
    __args: Option<unsafe fn(*mut MaglevAssembler, u8, u8, *mut LoadContextSlot, usize)>,
    __args_2: Ptr<MaglevAssembler>,
    __args_3: Register,
    __args_4: Register,
    __args_5: Ptr<LoadContextSlot>,
    __args_6: ZoneLabelRef,
) {
    rt::known(__args)(
        __args_2.raw(),
        rt::same_bytes(__args_3),
        rt::same_bytes(__args_4),
        __args_5.raw(),
        rt::same_bytes(__args_6),
    );
}

#[inline]
pub unsafe fn __invoke_fn_fn_register_snapshot(
    __args: Option<unsafe fn(*mut MaglevAssembler, u8, u8, RegisterSnapshot, usize, bool, usize, u16)>,
    __args_2: Ptr<MaglevAssembler>,
    __args_3: Register,
    __args_4: Register,
    __args_5: RegisterSnapshot,
    __args_6: MapRef,
    __args_7: bool,
    __args_8: ZoneLabelRef,
    __args_9: optional_3<Register>,
) {
    rt::known(__args)(
        __args_2.raw(),
        rt::same_bytes(__args_3),
        rt::same_bytes(__args_4),
        __args_5,
        rt::same_bytes(__args_6),
        __args_7,
        rt::same_bytes(__args_8),
        rt::same_bytes(__args_9),
    );
}

#[inline]
pub unsafe fn __invoke_fn_zone_label_ref(
    __args: Option<unsafe fn(*mut MaglevAssembler, u8, usize)>,
    __args_2: Ptr<MaglevAssembler>,
    __args_3: Register,
    __args_4: ZoneLabelRef,
) {
    rt::known(__args)(__args_2.raw(), rt::same_bytes(__args_3), rt::same_bytes(__args_4));
}

#[inline]
pub unsafe fn __invoke_fn_maglev_assembler_zone_label_ref(
    __args: Option<unsafe fn(*mut MaglevAssembler, u32, RegisterSnapshot, usize, u8, u8, u8)>,
    __args_2: Ptr<MaglevAssembler>,
    __args_3: BuiltinStringPrototypeCharCodeOrCodePointAtMode,
    __args_4: RegisterSnapshot,
    __args_5: ZoneLabelRef,
    __args_6: Register,
    __args_7: Register,
    __args_8: Register,
) {
    rt::known(__args)(
        __args_2.raw(),
        __args_3 as u32,
        __args_4,
        rt::same_bytes(__args_5),
        rt::same_bytes(__args_6),
        rt::same_bytes(__args_7),
        rt::same_bytes(__args_8),
    );
}

#[inline]
pub unsafe fn __invoke_fn_deoptimize_reason(
    __args: Option<unsafe fn(*mut MaglevAssembler, *mut CheckValueEqualsString, usize, u8)>,
    __args_2: Ptr<MaglevAssembler>,
    __args_3: Ptr<CheckValueEqualsString>,
    __args_4: ZoneLabelRef,
    __args_5: DeoptimizeReason,
) {
    rt::known(__args)(__args_2.raw(), __args_3.raw(), rt::same_bytes(__args_4), __args_5 as u8);
}

#[inline]
pub unsafe fn __invoke_fn_register_snapshot_zone_label_ref(
    __args: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, i32, usize)>,
    __args_2: Ptr<MaglevAssembler>,
    __args_3: RegisterSnapshot,
    __args_4: Register,
    __args_5: Builtin,
    __args_6: i32,
    __args_7: ZoneLabelRef,
) {
    rt::known(__args)(__args_2.raw(), __args_3, rt::same_bytes(__args_4), __args_5, __args_6, rt::same_bytes(__args_7));
}

#[inline]
pub unsafe fn __invoke_fn_register_snapshot_zone_label_ref_2(
    __args: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, u8, usize)>,
    __args_2: Ptr<MaglevAssembler>,
    __args_3: RegisterSnapshot,
    __args_4: Register,
    __args_5: Builtin,
    __args_6: Register,
    __args_7: ZoneLabelRef,
) {
    rt::known(__args)(
        __args_2.raw(),
        __args_3,
        rt::same_bytes(__args_4),
        __args_5,
        rt::same_bytes(__args_6),
        rt::same_bytes(__args_7),
    );
}

#[inline]
pub unsafe fn __invoke_fn_zone_label_ref_2(
    __args: Option<
        unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, u8, u8, u8, u8, *mut HasInPrototypeChain, usize, usize),
    >,
    __args_2: Ptr<MaglevAssembler>,
    __args_3: RegisterSnapshot,
    __args_4: Register,
    __args_5: Register,
    __args_6: Register,
    __args_7: Register,
    __args_8: Register,
    __args_9: Ptr<HasInPrototypeChain>,
    __args_10: ZoneLabelRef,
    __args_11: ZoneLabelRef,
) {
    rt::known(__args)(
        __args_2.raw(),
        __args_3,
        rt::same_bytes(__args_4),
        rt::same_bytes(__args_5),
        rt::same_bytes(__args_6),
        rt::same_bytes(__args_7),
        rt::same_bytes(__args_8),
        __args_9.raw(),
        rt::same_bytes(__args_10),
        rt::same_bytes(__args_11),
    );
}

#[inline]
pub unsafe fn __invoke_fn_check_maps_with_migration_and_deopt(
    __args: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, MapCompare, *mut CheckMapsWithMigrationAndDeopt)>,
    __args_2: Ptr<MaglevAssembler>,
    __args_3: RegisterSnapshot,
    __args_4: Ptr<MapCompare>,
    __args_5: Ptr<CheckMapsWithMigrationAndDeopt>,
) {
    rt::known(__args)(__args_2.raw(), __args_3, *__args_4, __args_5.raw());
}

#[inline]
pub unsafe fn __invoke_fn_register_snapshot_register(
    __args: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, u8)>,
    __args_2: Ptr<MaglevAssembler>,
    __args_3: RegisterSnapshot,
    __args_4: ZoneLabelRef,
    __args_5: Register,
    __args_6: Register,
    __args_7: Register,
) {
    rt::known(__args)(
        __args_2.raw(),
        __args_3,
        rt::same_bytes(__args_4),
        rt::same_bytes(__args_5),
        rt::same_bytes(__args_6),
        rt::same_bytes(__args_7),
    );
}

#[inline]
pub unsafe fn __invoke_fn_register_snapshot_migrate_map_if_needed(
    __args: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, *mut MigrateMapIfNeeded)>,
    __args_2: Ptr<MaglevAssembler>,
    __args_3: RegisterSnapshot,
    __args_4: ZoneLabelRef,
    __args_5: Register,
    __args_6: Register,
    __args_7: Ptr<MigrateMapIfNeeded>,
) {
    rt::known(__args)(
        __args_2.raw(),
        __args_3,
        rt::same_bytes(__args_4),
        rt::same_bytes(__args_5),
        rt::same_bytes(__args_6),
        __args_7.raw(),
    );
}

#[inline]
pub unsafe fn __invoke_fn_zone_label_ref_move(
    __args: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, MapCompare, *mut CheckMapsWithMigration)>,
    __args_2: Ptr<MaglevAssembler>,
    __args_3: RegisterSnapshot,
    __args_4: ZoneLabelRef,
    __args_5: Ptr<MapCompare>,
    __args_6: Ptr<CheckMapsWithMigration>,
) {
    rt::known(__args)(__args_2.raw(), __args_3, rt::same_bytes(__args_4), *__args_5, __args_6.raw());
}

#[inline]
pub unsafe fn __invoke_fn_maglev_assembler_i32(
    __args: Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, TrustedPointerTag)>,
    __args_2: Ptr<MaglevAssembler>,
    __args_3: ZoneLabelRef,
    __args_4: Register,
    __args_5: i32,
    __args_6: Register,
    __args_7: RegisterSnapshot,
    __args_8: TrustedPointerTag,
) {
    rt::known(__args)(
        __args_2.raw(),
        rt::same_bytes(__args_3),
        rt::same_bytes(__args_4),
        __args_5,
        rt::same_bytes(__args_6),
        __args_7,
        __args_8,
    );
}

#[inline]
pub unsafe fn __invoke_fn_maglev_assembler_i32_2(
    __args: Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, u32)>,
    __args_2: Ptr<MaglevAssembler>,
    __args_3: ZoneLabelRef,
    __args_4: Register,
    __args_5: i32,
    __args_6: Register,
    __args_7: RegisterSnapshot,
    __args_8: ValueIsCompressed,
) {
    rt::known(__args)(
        __args_2.raw(),
        rt::same_bytes(__args_3),
        rt::same_bytes(__args_4),
        __args_5,
        rt::same_bytes(__args_6),
        __args_7,
        __args_8 as u32,
    );
}

#[inline]
pub unsafe fn __invoke_fn_maglev_assembler_register(
    __args: Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, RegisterSnapshot, u32)>,
    __args_2: Ptr<MaglevAssembler>,
    __args_3: ZoneLabelRef,
    __args_4: Register,
    __args_5: Register,
    __args_6: Register,
    __args_7: RegisterSnapshot,
    __args_8: ValueIsCompressed,
) {
    rt::known(__args)(
        __args_2.raw(),
        rt::same_bytes(__args_3),
        rt::same_bytes(__args_4),
        rt::same_bytes(__args_5),
        rt::same_bytes(__args_6),
        __args_7,
        __args_8 as u32,
    );
}

#[inline]
pub unsafe fn __invoke_fn_register_zone_label_ref(
    __args: Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, RegisterSnapshot)>,
    __args_2: Ptr<MaglevAssembler>,
    __args_3: ZoneLabelRef,
    __args_4: Register,
    __args_5: Register,
    __args_6: RegisterSnapshot,
) {
    rt::known(__args)(
        __args_2.raw(),
        rt::same_bytes(__args_3),
        rt::same_bytes(__args_4),
        rt::same_bytes(__args_5),
        __args_6,
    );
}

#[inline]
pub unsafe fn __invoke_fn_checked_internalized_string(
    __args: Option<unsafe fn(*mut MaglevAssembler, usize, *mut CheckedInternalizedString, u8, u8)>,
    __args_2: Ptr<MaglevAssembler>,
    __args_3: ZoneLabelRef,
    __args_4: Ptr<CheckedInternalizedString>,
    __args_5: Register,
    __args_6: Register,
) {
    rt::known(__args)(
        __args_2.raw(),
        rt::same_bytes(__args_3),
        __args_4.raw(),
        rt::same_bytes(__args_5),
        rt::same_bytes(__args_6),
    );
}

#[inline]
pub unsafe fn __invoke_fn_function_entry_stack_check(
    __args: Option<unsafe fn(*mut MaglevAssembler, usize, *mut FunctionEntryStackCheck, Builtin, i32)>,
    __args_2: Ptr<MaglevAssembler>,
    __args_3: ZoneLabelRef,
    __args_4: Ptr<FunctionEntryStackCheck>,
    __args_5: Builtin,
    __args_6: i32,
) {
    rt::known(__args)(__args_2.raw(), rt::same_bytes(__args_3), __args_4.raw(), __args_5, __args_6);
}

#[inline]
pub unsafe fn __invoke_fn_node(
    __args: Option<unsafe fn(*mut MaglevAssembler, usize, *mut maglev_ir::Node)>,
    __args_2: Ptr<MaglevAssembler>,
    __args_3: ZoneLabelRef,
    __args_4: Ptr<maglev_ir::Node>,
) {
    rt::known(__args)(__args_2.raw(), rt::same_bytes(__args_3), __args_4.raw());
}

#[inline]
pub unsafe fn __invoke_fn_reduce_interrupt_budget_type(
    __args: Option<unsafe fn(*mut MaglevAssembler, usize, *mut maglev_ir::Node, i32)>,
    __args_2: Ptr<MaglevAssembler>,
    __args_3: ZoneLabelRef,
    __args_4: Ptr<maglev_ir::Node>,
    __args_5: ReduceInterruptBudgetType,
) {
    rt::known(__args)(__args_2.raw(), rt::same_bytes(__args_3), __args_4.raw(), __args_5 as i32);
}

#[inline]
pub unsafe fn __to_unsigned_like(__x: i16) -> u16 { __x as u16 }
