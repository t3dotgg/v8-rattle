// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/code-assembler.h

use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::initializer_list::{InitializerListMachineType, initializer_list};
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::ostream::{basic_ostream, print_str, print_string};
use crate::lib::sstream::{basic_ostringstream, basic_stringstream};
use crate::lib::string::basic_string;
use crate::lib::utility::{
    PairMachineTypeExternalReference, PairMachineTypeInt32T, PairMachineTypeIntPtrT, PairMachineTypeIrRegExpData,
    PairMachineTypeRawPtrT, PairMachineTypeString, pair,
};
use crate::opaque::JSDispatchHandleAliasTag;
use crate::src::base::macros::{Use, implicit_cast, use_};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::CallInterfaceDescriptor;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{
    Float16RawBitsT, Float32T, Float64T, Int16T, Int32T, Int8T, IntPtrT, JSDispatchHandleT, MachineTypeOfHeapObject,
    MachineTypeOfObject, MachineTypeOfSmi, MachineTypeOf_2, RawPtrT, Simd128T, TNode, TNodeAccessCheckInfo,
    TNodeArrayList, TNodeAsyncGeneratorRequest, TNodeByteArrayFixedArray, TNodeByteArraySmi, TNodeCellSmi,
    TNodeCellUndefined, TNodeCode, TNodeCoverageInfo, TNodeCppGCManagedBase, TNodeDescriptorArray, TNodeFeedbackVector,
    TNodeFixedArraySmi, TNodeFixedArrayUndefined, TNodeFixedDoubleArray, TNodeFunctionTemplateInfo,
    TNodeFunctionTemplateRareData, TNodeHeapNumberSmi, TNodeHeapNumberUninitializedHeapNumber, TNodeInterceptorInfo,
    TNodeJSArrayBuffer, TNodeJSFinalizationRegistry, TNodeJSFunctionSmi, TNodeJSFunctionUndefined,
    TNodeJSModuleNamespace, TNodeJSObject, TNodeJSObjectOrUndefined, TNodeJSPromise, TNodeJSProxy, TNodeJSReceiver,
    TNodeLoadHandler, TNodeMap, TNodeName, TNodeNullJSReceiver, TNodeNullWasmCustomMapWrapper, TNodeNumber,
    TNodeObjectTemplateInfo, TNodePromiseReaction, TNodePrototypeSharedClosureInfo, TNodeScopeInfo,
    TNodeScriptSharedFunctionInfo, TNodeScriptUndefined, TNodeSharedFunctionInfoSmi, TNodeSharedFunctionInfoUndefined,
    TNodeSmiTheHole, TNodeSmiTrustedFixedArray, TNodeSmiUndefined, TNodeSmiWeakArrayList, TNodeSourceTextModule,
    TNodeStackTraceInfo, TNodeString, TNodeTheHole, TNodeUndefinedWeakArrayList, TNodeUndefinedWeakCell,
    TNodeWasmImportData, TNodeWeakArrayList, Uint16T, Uint32T, Uint64T, Uint8T, UintPtrT, Word32T, WordT,
};
use crate::src::common::globals::{
    AllocationAlignment, BinaryOperationFeedbackType, CompareOperationFeedbackType,
    DefineKeyedOwnPropertyInLiteralFlag, ForInFeedback, INVALID_DISPATCH_HANDLE_STATIC, IterationKind,
    KeyedAccessStoreMode, LanguageMode, SaveFPRegsMode, StubCallMode, TypeofMode, js_parameter_count,
    print_keyed_access_store_mode,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::common::operation::Operation;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerCheckedNode, CodeAssemblerCheckedNodeObjectFromTyped,
    CodeAssemblerCheckedNodeObjectNoFromTyped, CodeAssemblerCheckedNodeRegExpData, CodeAssemblerCheckedNodeSmi,
    CodeAssemblerCheckedNodeTrustedObject, CodeAssemblerVariable, MessageWithSourceLocation,
    TypedCodeAssemblerVariable,
};
use crate::src::compiler::node::Node;
use crate::src::flags::flags::FlagValues;
use crate::src::ic::handler_configuration::StoreHandler;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::arguments::JSArgumentsObject;
use crate::src::objects::bytecode_array::{BytecodeArray, BytecodeWrapper};
use crate::src::objects::code::{Code, CodeWrapper};
use crate::src::objects::contexts::{Context, ContextField, NativeContext, ScriptContextTable};
use crate::src::objects::data_handler::DataHandler;
use crate::src::objects::debug_objects::StackTraceInfo;
use crate::src::objects::descriptor_array::EnumCache;
use crate::src::objects::dictionary::SimpleNameDictionary;
use crate::src::objects::elements_kind::{ElementsKind, print_elements_kind};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::{ClosureFeedbackCellArray, FeedbackSlotKind, FeedbackVector};
use crate::src::objects::fixed_array::{FixedArray, TrustedFixedArray, WeakArrayList, WeakHomomorphicFixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::foreign::Foreign;
use crate::src::objects::hash_table::{EphemeronHashTable, ObjectHashTable};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_array::{JSArray, JSArrayIterator};
use crate::src::objects::js_collection::{
    JSMap, JSMapIterator, JSSet, JSSetIterator, JSWeakCollection, JSWeakMap, JSWeakSet,
};
use crate::src::objects::js_function::{JSBoundFunction, JSFunction, JSFunctionWithPrototype, JSWrappedFunction};
use crate::src::objects::js_generator::{JSAsyncFunctionObject, JSAsyncGeneratorObject, JSGeneratorObject, ResumeMode};
use crate::src::objects::js_list_format::JSListFormat;
use crate::src::objects::js_objects::{
    JSAsyncFromSyncIterator, JSDate, JSGlobalObject, JSObject, JSPrimitiveWrapper, JSReceiver,
};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::js_proxy::{AccessKind, JSProxy};
use crate::src::objects::js_regexp::{
    AtomRegExpData, IrRegExpData, JSRegExp, JSRegExpFlag, RegExpData, RegExpDataType, RegExpDataWrapper,
};
use crate::src::objects::js_weak_refs::JSFinalizationRegistry;
use crate::src::objects::literal_objects::{
    ArrayBoilerplateDescription, ObjectBoilerplateDescription, RegExpBoilerplateDescription,
};
use crate::src::objects::managed::CppGCManagedBase;
use crate::src::objects::map::Map;
use crate::src::objects::megadom_handler::MegaDomHandler;
use crate::src::objects::microtask::{AsyncResumeTaskKind, Microtask};
use crate::src::objects::module::{JSModuleNamespace, Module};
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::number_string_cache::{DoubleStringCache, SmiStringCache};
use crate::src::objects::objects::{Object, OnNonExistent};
use crate::src::objects::oddball::{Boolean, Oddball, Undefined};
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashSet, OrderedNameDictionary};
use crate::src::objects::promise::PromiseCapability;
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::{PreparseData, SharedFunctionInfo};
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::string::{ExternalString, InternalizedString, String};
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::tagged_index::TaggedIndex;
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::turbofan_types::TurbofanType;
use crate::src::objects::union::{
    Union, UnionBigInt_2, UnionBooleanNullFixedArray, UnionBooleanNullFunctionTemplateInfo,
    UnionBooleanPromiseReaction, UnionBooleanSmiSourceTextModule, UnionBooleanSmiString,
    UnionFeedbackVectorClosureFeedbackCellArray, UnionFixedArrayBreakPoint, UnionHeapNumberArrayList,
    UnionHeapNumberBigInt, UnionHeapNumberSharedFunctionInfo, UnionHeapNumberSmi, UnionHeapNumberTheHole,
    UnionHeapObject, UnionHeapObjectWeakHeapObject, UnionJSFunctionJSWrappedFunction, UnionJSFunctionUndefined,
    UnionJSGeneratorObjectJSFunction, UnionMapTheHole, UnionPromiseCapability, UnionPropertyArrayFixedArrayBase,
    UnionScopeInfo, UnionSharedFunctionInfo, UnionSmiFixedArray, UnionSmiForeign, UnionSmiInterceptorInfo,
    UnionSmiScopeInfo, UnionSymbol,
};
use crate::src::roots::roots::RootIndex;
use crate::src::runtime::runtime::FunctionId;
use crate::src::wasm::wasm_builtin_list::BuiltinLookup;
use crate::src::wasm::wasm_objects::{
    WasmCustomMap, WasmExportedFunctionData, WasmFuncRef, WasmInternalFunction, WasmModuleObject, WasmStackObject,
};
use crate::src::zone::zone::Zone;
use rt::offset_of;

impl CodeAssemblerCheckedNode<FixedArrayBase, true> {
    #[inline]
    pub unsafe fn to_ordered_name_dictionary_t_node(this: *mut Self) -> TNode<OrderedNameDictionary> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }
}

impl CodeAssemblerCheckedNode<HeapObject, true> {
    #[inline]
    pub unsafe fn to_js_set_t_node(this: *mut Self) -> TNode<JSSet> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_oddball_t_node(this: *mut Self) -> TNode<Oddball> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_store_handler_t_node(this: *mut Self) -> TNode<StoreHandler> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }
}

impl CodeAssemblerCheckedNode<JSReceiver, true> {
    #[inline]
    pub unsafe fn to_js_bound_function_t_node(this: *mut Self) -> TNode<JSBoundFunction> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_function_with_prototype_t_node(this: *mut Self) -> TNode<JSFunctionWithPrototype> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }
}

impl CodeAssemblerCheckedNode<Object, false> {
    #[inline]
    pub unsafe fn to_array_boilerplate_description_t_node(this: *mut Self) -> TNode<ArrayBoilerplateDescription> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_bytecode_wrapper_t_node(this: *mut Self) -> TNode<BytecodeWrapper> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_cpp_gc_managed_base_t_node(this: *mut Self) -> TNode<CppGCManagedBase> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_enum_cache_t_node(this: *mut Self) -> TNode<EnumCache> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_feedback_cell_t_node(this: *mut Self) -> TNode<FeedbackCell> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_foreign_t_node(this: *mut Self) -> TNode<Foreign> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_internalized_string_t_node(this: *mut Self) -> TNode<InternalizedString> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_finalization_registry_t_node(this: *mut Self) -> TNode<JSFinalizationRegistry> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_weak_collection_t_node(this: *mut Self) -> TNode<JSWeakCollection> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_module_t_node(this: *mut Self) -> TNode<Module> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_object_hash_table_t_node(this: *mut Self) -> TNode<ObjectHashTable> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_preparse_data_t_node(this: *mut Self) -> TNode<PreparseData> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_promise_capability_t_node(this: *mut Self) -> TNode<PromiseCapability> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_regexp_data_wrapper_t_node(this: *mut Self) -> TNode<RegExpDataWrapper> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_script_t_node(this: *mut Self) -> TNode<Script> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_stack_trace_info_t_node(this: *mut Self) -> TNode<StackTraceInfo> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_tagged_index_t_node(this: *mut Self) -> TNode<TaggedIndex> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_turbofan_type_t_node(this: *mut Self) -> TNode<TurbofanType> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_access_check_info_union_t_node(this: *mut Self) -> TNodeAccessCheckInfo {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeAccessCheckInfo::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_array_list_union_t_node(this: *mut Self) -> TNodeArrayList {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeArrayList::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_async_generator_request_union_t_node(this: *mut Self) -> TNodeAsyncGeneratorRequest {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeAsyncGeneratorRequest::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_bigint_union_t_node(this: *mut Self) -> TNode<UnionBooleanNullFixedArray> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_bigint_union_t_node_2(this: *mut Self) -> TNode<UnionBooleanNullFunctionTemplateInfo> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_bigint_union_t_node_3(this: *mut Self) -> TNode<UnionBooleanPromiseReaction> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_bigint_union_t_node_4(this: *mut Self) -> TNode<UnionBooleanSmiSourceTextModule> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_bigint_union_t_node_5(this: *mut Self) -> TNode<UnionBooleanSmiString> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_bigint_union_t_node_6(this: *mut Self) -> TNode<UnionHeapNumberSmi> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_break_point_union_t_node(this: *mut Self) -> TNode<UnionFixedArrayBreakPoint> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_byte_array_union_t_node(this: *mut Self) -> TNodeByteArrayFixedArray {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeByteArrayFixedArray::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_byte_array_union_t_node_2(this: *mut Self) -> TNodeByteArraySmi {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeByteArraySmi::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_cell_union_t_node(this: *mut Self) -> TNodeCellSmi {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeCellSmi::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_cell_union_t_node_2(this: *mut Self) -> TNodeCellUndefined {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeCellUndefined::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_closure_feedback_cell_array_union_t_node(
        this: *mut Self,
    ) -> TNode<UnionFeedbackVectorClosureFeedbackCellArray> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_code_union_t_node(this: *mut Self) -> TNodeCode {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeCode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_coverage_info_union_t_node(this: *mut Self) -> TNodeCoverageInfo {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeCoverageInfo::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_cpp_gc_managed_base_union_t_node(this: *mut Self) -> TNodeCppGCManagedBase {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeCppGCManagedBase::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_descriptor_array_union_t_node(this: *mut Self) -> TNodeDescriptorArray {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeDescriptorArray::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_feedback_metadata_union_t_node(this: *mut Self) -> TNode<UnionScopeInfo> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_fixed_array_union_t_node(this: *mut Self) -> TNode<UnionSharedFunctionInfo> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_fixed_array_union_t_node_2(this: *mut Self) -> TNode<UnionSmiFixedArray> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_fixed_array_union_t_node_3(this: *mut Self) -> TNodeFixedArraySmi {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeFixedArraySmi::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_fixed_array_union_t_node_4(this: *mut Self) -> TNodeFixedArrayUndefined {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeFixedArrayUndefined::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_fixed_array_base_union_t_node(this: *mut Self) -> TNode<UnionPropertyArrayFixedArrayBase> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_fixed_double_array_union_t_node(this: *mut Self) -> TNodeFixedDoubleArray {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeFixedDoubleArray::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_foreign_union_t_node(this: *mut Self) -> TNode<UnionSmiForeign> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_function_template_info_union_t_node(this: *mut Self) -> TNodeFunctionTemplateInfo {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeFunctionTemplateInfo::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_function_template_rare_data_union_t_node(this: *mut Self) -> TNodeFunctionTemplateRareData {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeFunctionTemplateRareData::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_heap_number_union_t_node(this: *mut Self) -> TNodeHeapNumberSmi {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeHeapNumberSmi::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_interceptor_info_union_t_node(this: *mut Self) -> TNode<UnionSmiInterceptorInfo> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_interceptor_info_union_t_node_2(this: *mut Self) -> TNodeInterceptorInfo {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeInterceptorInfo::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_array_buffer_union_t_node(this: *mut Self) -> TNodeJSArrayBuffer {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeJSArrayBuffer::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_bound_function_union_t_node(this: *mut Self) -> TNode<UnionJSFunctionJSWrappedFunction> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_bound_function_union_t_node_2(this: *mut Self) -> TNode<UnionJSFunctionUndefined> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_finalization_registry_union_t_node(this: *mut Self) -> TNodeJSFinalizationRegistry {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeJSFinalizationRegistry::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_function_union_t_node(this: *mut Self) -> TNode<UnionJSGeneratorObjectJSFunction> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_function_union_t_node_2(this: *mut Self) -> TNodeJSFunctionSmi {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeJSFunctionSmi::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_function_union_t_node_3(this: *mut Self) -> TNodeJSFunctionUndefined {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeJSFunctionUndefined::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_module_namespace_union_t_node(this: *mut Self) -> TNodeJSModuleNamespace {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeJSModuleNamespace::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_object_union_t_node(this: *mut Self) -> TNodeJSObject {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeJSObject::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_object_or_undefined_t_node(this: *mut Self) -> TNodeJSObjectOrUndefined {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeJSObjectOrUndefined::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_promise_union_t_node(this: *mut Self) -> TNode<UnionPromiseCapability> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_promise_union_t_node_2(this: *mut Self) -> TNodeJSPromise {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeJSPromise::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_proxy_union_t_node(this: *mut Self) -> TNodeJSProxy {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeJSProxy::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_receiver_union_t_node(this: *mut Self) -> TNode<UnionSymbol> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_receiver_union_t_node_2(this: *mut Self) -> TNodeJSReceiver {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeJSReceiver::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_load_handler_union_t_node(this: *mut Self) -> TNodeLoadHandler {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeLoadHandler::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_map_union_t_node(this: *mut Self) -> TNodeMap {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeMap::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_name_union_t_node(this: *mut Self) -> TNodeName {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeName::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_null_union_t_node(this: *mut Self) -> TNodeNullWasmCustomMapWrapper {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeNullWasmCustomMapWrapper::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_object_template_info_union_t_node(this: *mut Self) -> TNodeObjectTemplateInfo {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeObjectTemplateInfo::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_promise_reaction_union_t_node(this: *mut Self) -> TNodePromiseReaction {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodePromiseReaction::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_prototype_shared_closure_info_union_t_node(this: *mut Self) -> TNodePrototypeSharedClosureInfo {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodePrototypeSharedClosureInfo::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_scope_info_union_t_node(this: *mut Self) -> TNode<UnionSmiScopeInfo> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_scope_info_union_t_node_2(this: *mut Self) -> TNodeScopeInfo {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeScopeInfo::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_script_union_t_node(this: *mut Self) -> TNodeScriptSharedFunctionInfo {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeScriptSharedFunctionInfo::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_script_union_t_node_2(this: *mut Self) -> TNodeScriptUndefined {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeScriptUndefined::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_shared_function_info_union_t_node(this: *mut Self) -> TNodeSharedFunctionInfoSmi {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeSharedFunctionInfoSmi::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_shared_function_info_union_t_node_2(this: *mut Self) -> TNodeSharedFunctionInfoUndefined {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeSharedFunctionInfoUndefined::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_smi_union_t_node(this: *mut Self) -> TNodeSmiTheHole {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeSmiTheHole::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_smi_union_t_node_2(this: *mut Self) -> TNodeSmiUndefined {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeSmiUndefined::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_smi_union_t_node_3(this: *mut Self) -> TNodeSmiWeakArrayList {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeSmiWeakArrayList::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_source_text_module_union_t_node(this: *mut Self) -> TNodeSourceTextModule {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeSourceTextModule::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_stack_trace_info_union_t_node(this: *mut Self) -> TNodeStackTraceInfo {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeStackTraceInfo::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_string_union_t_node(this: *mut Self) -> TNodeString {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeString::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_undefined_union_t_node(this: *mut Self) -> TNodeUndefinedWeakArrayList {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeUndefinedWeakArrayList::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_undefined_union_t_node_2(this: *mut Self) -> TNodeUndefinedWeakCell {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeUndefinedWeakCell::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_weak_array_list_union_t_node(this: *mut Self) -> TNodeWeakArrayList {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeWeakArrayList::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_wasm_custom_map_t_node(this: *mut Self) -> TNode<WasmCustomMap> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_wasm_func_ref_t_node(this: *mut Self) -> TNode<WasmFuncRef> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_wasm_module_object_t_node(this: *mut Self) -> TNode<WasmModuleObject> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_wasm_stack_object_t_node(this: *mut Self) -> TNode<WasmStackObject> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_weak_array_list_t_node(this: *mut Self) -> TNode<WeakArrayList> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }
}

impl CodeAssemblerCheckedNodeObjectNoFromTyped {
    #[inline]
    pub unsafe fn to_smi_union_t_node(this: *mut Self) -> TNodeSmiTrustedFixedArray {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeSmiTrustedFixedArray::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_wasm_import_data_union_t_node(this: *mut Self) -> TNodeWasmImportData {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeWasmImportData::unchecked_cast((*this).node)
    }
}

impl CodeAssemblerCheckedNode<Object, true> {
    #[inline]
    pub unsafe fn to_accessor_info_t_node(this: *mut Self) -> TNode<AccessorInfo> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_code_wrapper_t_node(this: *mut Self) -> TNode<CodeWrapper> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_double_string_cache_t_node(this: *mut Self) -> TNode<DoubleStringCache> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_arguments_object_t_node(this: *mut Self) -> TNode<JSArgumentsObject> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_array_iterator_t_node(this: *mut Self) -> TNode<JSArrayIterator> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_async_from_sync_iterator_t_node(this: *mut Self) -> TNode<JSAsyncFromSyncIterator> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_date_t_node(this: *mut Self) -> TNode<JSDate> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_global_object_t_node(this: *mut Self) -> TNode<JSGlobalObject> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_list_format_t_node(this: *mut Self) -> TNode<JSListFormat> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_set_iterator_t_node(this: *mut Self) -> TNode<JSSetIterator> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_regexp_boilerplate_description_t_node(this: *mut Self) -> TNode<RegExpBoilerplateDescription> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_script_context_table_t_node(this: *mut Self) -> TNode<ScriptContextTable> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_simple_name_dictionary_t_node(this: *mut Self) -> TNode<SimpleNameDictionary> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_smi_string_cache_t_node(this: *mut Self) -> TNode<SmiStringCache> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_source_text_module_t_node(this: *mut Self) -> TNode<SourceTextModule> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_heap_number_union_t_node(this: *mut Self) -> TNodeHeapNumberUninitializedHeapNumber {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeHeapNumberUninitializedHeapNumber::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_receiver_union_t_node(this: *mut Self) -> TNode<UnionMapTheHole> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_null_union_t_node(this: *mut Self) -> TNodeNullJSReceiver {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeNullJSReceiver::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_smi_union_t_node(this: *mut Self) -> TNode<UnionHeapNumberArrayList> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_any_or_shared_function_info_t_node(
        this: *mut Self,
    ) -> TNode<UnionHeapNumberSharedFunctionInfo> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_smi_union_t_node_2(this: *mut Self) -> TNode<UnionHeapNumberTheHole> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_the_hole_union_t_node(this: *mut Self) -> TNodeTheHole {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeTheHole::unchecked_cast((*this).node)
    }
}

impl CodeAssemblerCheckedNodeObjectFromTyped {
    #[inline]
    pub unsafe fn to_trusted_object_t_node(this: *mut Self) -> TNode<TrustedObject> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }
}

impl CodeAssemblerCheckedNodeRegExpData {
    #[inline]
    pub unsafe fn to_atom_regexp_data_t_node(this: *mut Self) -> TNode<AtomRegExpData> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_ir_regexp_data_t_node(this: *mut Self) -> TNode<IrRegExpData> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }
}

impl CodeAssemblerCheckedNode<String, true> {
    #[inline]
    pub unsafe fn to_external_string_t_node(this: *mut Self) -> TNode<ExternalString> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }
}

impl CodeAssemblerCheckedNodeTrustedObject {
    #[inline]
    pub unsafe fn to_regexp_data_t_node(this: *mut Self) -> TNode<RegExpData> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_wasm_exported_function_data_t_node(this: *mut Self) -> TNode<WasmExportedFunctionData> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }
}

impl CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true> {
    #[inline]
    pub unsafe fn to_js_map_t_node(this: *mut Self) -> TNode<JSMap> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_module_namespace_t_node(this: *mut Self) -> TNode<JSModuleNamespace> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_weak_map_t_node(this: *mut Self) -> TNode<JSWeakMap> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_weak_set_t_node(this: *mut Self) -> TNode<JSWeakSet> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }
}

impl CodeAssemblerCheckedNode<UnionHeapObject, true> {
    #[inline]
    pub unsafe fn to_mega_dom_handler_t_node(this: *mut Self) -> TNode<MegaDomHandler> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_heap_object_reference_t_node(this: *mut Self) -> TNode<UnionHeapObjectWeakHeapObject> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_weak_homomorphic_fixed_array_t_node(this: *mut Self) -> TNode<WeakHomomorphicFixedArray> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }
}

impl CodeAssembler {
    /// Since TrustedCasts are inherently unsafe the "legitimation" shall document
    /// the reasoning behind its safe use.
    #[inline]
    pub unsafe fn trusted_cast_atom_regexp_data(
        this: *mut Self,
        value: TNode<RegExpData>,
        legitimation: *const i8,
        location: *const i8,
    ) -> TNode<AtomRegExpData> {
        CodeAssemblerCheckedNodeRegExpData::to_atom_regexp_data_t_node(
            &mut Self::trusted_cast_impl_t_node::<RegExpData>(this, value, location),
        )
    }

    #[inline]
    pub unsafe fn trusted_cast_bytecode_array(
        this: *mut Self,
        value: TNode<Object>,
        legitimation: *const i8,
        location: *const i8,
    ) -> TNode<BytecodeArray> {
        CodeAssemblerCheckedNodeObjectFromTyped::to_bytecode_array_t_node(
            &mut Self::trusted_cast_impl_t_node::<Object>(this, value, location),
        )
    }

    #[inline]
    pub unsafe fn trusted_cast_ir_regexp_data(
        this: *mut Self,
        value: TNode<RegExpData>,
        legitimation: *const i8,
        location: *const i8,
    ) -> TNode<IrRegExpData> {
        CodeAssemblerCheckedNodeRegExpData::to_ir_regexp_data_t_node(&mut Self::trusted_cast_impl_t_node::<RegExpData>(
            this, value, location,
        ))
    }

    #[inline]
    pub unsafe fn trusted_cast_regexp_data(
        this: *mut Self,
        value: TNode<TrustedObject>,
        legitimation: *const i8,
        location: *const i8,
    ) -> TNode<RegExpData> {
        CodeAssemblerCheckedNodeTrustedObject::to_regexp_data_t_node(
            &mut Self::trusted_cast_impl_t_node::<TrustedObject>(this, value, location),
        )
    }

    #[inline]
    pub unsafe fn trusted_cast_trusted_fixed_array(
        this: *mut Self,
        value: TNodeSmiTrustedFixedArray,
        legitimation: *const i8,
        location: *const i8,
    ) -> TNode<TrustedFixedArray> {
        CodeAssemblerCheckedNodeSmi::to_trusted_fixed_array_t_node(&mut Self::trusted_cast_impl_t_node::<
            Union<Smi, TrustedFixedArray>,
        >(this, value, location))
    }

    #[inline]
    pub unsafe fn trusted_cast_trusted_object(
        this: *mut Self,
        value: TNode<Object>,
        legitimation: *const i8,
        location: *const i8,
    ) -> TNode<TrustedObject> {
        CodeAssemblerCheckedNodeObjectFromTyped::to_trusted_object_t_node(
            &mut Self::trusted_cast_impl_t_node::<Object>(this, value, location),
        )
    }

    #[inline]
    pub unsafe fn trusted_cast_wasm_exported_function_data(
        this: *mut Self,
        value: TNode<TrustedObject>,
        legitimation: *const i8,
        location: *const i8,
    ) -> TNode<WasmExportedFunctionData> {
        CodeAssemblerCheckedNodeTrustedObject::to_wasm_exported_function_data_t_node(
            &mut Self::trusted_cast_impl_t_node::<TrustedObject>(this, value, location),
        )
    }

    #[inline]
    pub unsafe fn trusted_cast_wasm_internal_function(
        this: *mut Self,
        value: TNode<TrustedObject>,
        legitimation: *const i8,
        location: *const i8,
    ) -> TNode<WasmInternalFunction> {
        CodeAssemblerCheckedNodeTrustedObject::to_wasm_internal_function_t_node(&mut Self::trusted_cast_impl_t_node::<
            TrustedObject,
        >(this, value, location))
    }

    #[inline]
    pub unsafe fn trusted_cast_node_bytecode_array(
        this: *mut Self,
        value: *mut Node,
        legitimation: *const i8,
        location: *const i8,
    ) -> TNode<BytecodeArray> {
        CodeAssemblerCheckedNodeObjectNoFromTyped::to_bytecode_array_t_node(&mut Self::trusted_cast_impl(
            this, value, location,
        ))
    }

    #[inline]
    pub unsafe fn trusted_cast_node_code(
        this: *mut Self,
        value: *mut Node,
        legitimation: *const i8,
        location: *const i8,
    ) -> TNode<Code> {
        CodeAssemblerCheckedNodeObjectNoFromTyped::to_code_t_node(&mut Self::trusted_cast_impl(this, value, location))
    }

    #[inline]
    pub unsafe fn trusted_cast_node_smi(
        this: *mut Self,
        value: *mut Node,
        legitimation: *const i8,
        location: *const i8,
    ) -> TNode<Smi> {
        CodeAssemblerCheckedNodeObjectNoFromTyped::to_smi_t_node(&mut Self::trusted_cast_impl(this, value, location))
    }

    #[inline]
    pub unsafe fn trusted_cast_node_trusted_fixed_array(
        this: *mut Self,
        value: *mut Node,
        legitimation: *const i8,
        location: *const i8,
    ) -> TNode<TrustedFixedArray> {
        CodeAssemblerCheckedNodeObjectNoFromTyped::to_trusted_fixed_array_t_node(&mut Self::trusted_cast_impl(
            this, value, location,
        ))
    }

    #[inline]
    pub unsafe fn trusted_cast_node_smi_union(
        this: *mut Self,
        value: *mut Node,
        legitimation: *const i8,
        location: *const i8,
    ) -> TNodeSmiTrustedFixedArray {
        CodeAssemblerCheckedNodeObjectNoFromTyped::to_smi_union_t_node(&mut Self::trusted_cast_impl(
            this, value, location,
        ))
    }

    #[inline]
    pub unsafe fn trusted_cast_node_wasm_import_data(
        this: *mut Self,
        value: *mut Node,
        legitimation: *const i8,
        location: *const i8,
    ) -> TNodeWasmImportData {
        CodeAssemblerCheckedNodeObjectNoFromTyped::to_wasm_import_data_union_t_node(&mut Self::trusted_cast_impl(
            this, value, location,
        ))
    }

    #[inline]
    pub unsafe fn trusted_cast_node_wasm_internal_function(
        this: *mut Self,
        value: *mut Node,
        legitimation: *const i8,
        location: *const i8,
    ) -> TNode<WasmInternalFunction> {
        CodeAssemblerCheckedNodeObjectNoFromTyped::to_wasm_internal_function_t_node(&mut Self::trusted_cast_impl(
            this, value, location,
        ))
    }

    #[inline]
    pub unsafe fn smi_constant_operation(this: *mut Self, value: Operation) -> TNode<Smi> {
        Self::smi_constant_i32(this, value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_use_counter_feature(this: *mut Self, value: UseCounterFeature) -> TNode<Smi> {
        Self::smi_constant_i32(this, value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_abort_reason(this: *mut Self, value: AbortReason) -> TNode<Smi> {
        Self::smi_constant_i32(this, value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_allocation_alignment(this: *mut Self, value: AllocationAlignment) -> TNode<Smi> {
        Self::smi_constant_i32(this, value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_async_resume_task_kind(this: *mut Self, value: AsyncResumeTaskKind) -> TNode<Smi> {
        Self::smi_constant_i32(this, value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_binary_operation_feedback_type(
        this: *mut Self,
        value: BinaryOperationFeedbackType,
    ) -> TNode<Smi> {
        Self::smi_constant_i32(this, value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_builtin(this: *mut Self, value: Builtin) -> TNode<Smi> {
        Self::smi_constant_i32(this, value)
    }

    #[inline]
    pub unsafe fn smi_constant_compare_operation_feedback_type(
        this: *mut Self,
        value: CompareOperationFeedbackType,
    ) -> TNode<Smi> {
        Self::smi_constant_i32(this, value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_context_field(this: *mut Self, value: ContextField) -> TNode<Smi> {
        Self::smi_constant_i32(this, value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_define_keyed_own_property_in_literal_flag(
        this: *mut Self,
        value: DefineKeyedOwnPropertyInLiteralFlag,
    ) -> TNode<Smi> {
        Self::smi_constant_i32(this, value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_feedback_slot_kind(this: *mut Self, value: FeedbackSlotKind) -> TNode<Smi> {
        Self::smi_constant_i32(this, value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_for_in_feedback(this: *mut Self, value: ForInFeedback) -> TNode<Smi> {
        Self::smi_constant_i32(this, value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_iteration_kind(this: *mut Self, value: IterationKind) -> TNode<Smi> {
        Self::smi_constant_i32(this, value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_resume_mode(this: *mut Self, value: ResumeMode) -> TNode<Smi> {
        Self::smi_constant_i32(this, value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_access_kind(this: *mut Self, value: AccessKind) -> TNode<Smi> {
        Self::smi_constant_i32(this, value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_js_regexp_flag(this: *mut Self, value: JSRegExpFlag) -> TNode<Smi> {
        Self::smi_constant_i32(this, value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_language_mode(this: *mut Self, value: LanguageMode) -> TNode<Smi> {
        Self::smi_constant_i32(this, value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_message_template(this: *mut Self, value: MessageTemplate) -> TNode<Smi> {
        Self::smi_constant_i32(this, value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_on_non_existent(this: *mut Self, value: OnNonExistent) -> TNode<Smi> {
        Self::smi_constant_i32(this, value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_regexp_data_type(this: *mut Self, value: RegExpDataType) -> TNode<Smi> {
        Self::smi_constant_i32(this, value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_typeof_mode(this: *mut Self, value: TypeofMode) -> TNode<Smi> {
        Self::smi_constant_i32(this, value as i32)
    }

    #[inline]
    pub unsafe fn parameter_allocation_site(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<AllocationSite> {
        rt::object!(message = basic_stringstream::construct());
        basic_ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            basic_ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.file_name(),
                    ),
                    c":".as_ptr(),
                ),
                loc.line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t, basic_string<i8>);
            basic_stringstream::str(t.p(), message);
            <basic_string<i8>>::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    basic_stringstream::str(t.p(), message);
                    t.live()
                })),
            );
        }
        <CodeAssemblerCheckedNode<Object, false>>::to_allocation_site_t_node(&mut Self::cast(
            this,
            Self::untyped_parameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn parameter_array_boilerplate_description(
        this: *mut Self,
        value: i32,
        loc: SourceLocation,
    ) -> TNode<ArrayBoilerplateDescription> {
        rt::object!(message = basic_stringstream::construct());
        basic_ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            basic_ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.file_name(),
                    ),
                    c":".as_ptr(),
                ),
                loc.line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t, basic_string<i8>);
            basic_stringstream::str(t.p(), message);
            <basic_string<i8>>::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    basic_stringstream::str(t.p(), message);
                    t.live()
                })),
            );
        }
        <CodeAssemblerCheckedNode<Object, false>>::to_array_boilerplate_description_t_node(&mut Self::cast(
            this,
            Self::untyped_parameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn parameter_boolean(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<Boolean> {
        rt::object!(message = basic_stringstream::construct());
        basic_ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            basic_ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.file_name(),
                    ),
                    c":".as_ptr(),
                ),
                loc.line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t, basic_string<i8>);
            basic_stringstream::str(t.p(), message);
            <basic_string<i8>>::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    basic_stringstream::str(t.p(), message);
                    t.live()
                })),
            );
        }
        <CodeAssemblerCheckedNode<Object, false>>::to_boolean_t_node(&mut Self::cast(
            this,
            Self::untyped_parameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn parameter_data_handler(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<DataHandler> {
        rt::object!(message = basic_stringstream::construct());
        basic_ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            basic_ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.file_name(),
                    ),
                    c":".as_ptr(),
                ),
                loc.line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t, basic_string<i8>);
            basic_stringstream::str(t.p(), message);
            <basic_string<i8>>::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    basic_stringstream::str(t.p(), message);
                    t.live()
                })),
            );
        }
        <CodeAssemblerCheckedNode<Object, false>>::to_data_handler_t_node(&mut Self::cast(
            this,
            Self::untyped_parameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn parameter_ephemeron_hash_table(
        this: *mut Self,
        value: i32,
        loc: SourceLocation,
    ) -> TNode<EphemeronHashTable> {
        rt::object!(message = basic_stringstream::construct());
        basic_ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            basic_ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.file_name(),
                    ),
                    c":".as_ptr(),
                ),
                loc.line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t, basic_string<i8>);
            basic_stringstream::str(t.p(), message);
            <basic_string<i8>>::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    basic_stringstream::str(t.p(), message);
                    t.live()
                })),
            );
        }
        <CodeAssemblerCheckedNode<Object, false>>::to_ephemeron_hash_table_t_node(&mut Self::cast(
            this,
            Self::untyped_parameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn parameter_feedback_cell(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<FeedbackCell> {
        rt::object!(message = basic_stringstream::construct());
        basic_ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            basic_ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.file_name(),
                    ),
                    c":".as_ptr(),
                ),
                loc.line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t, basic_string<i8>);
            basic_stringstream::str(t.p(), message);
            <basic_string<i8>>::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    basic_stringstream::str(t.p(), message);
                    t.live()
                })),
            );
        }
        <CodeAssemblerCheckedNode<Object, false>>::to_feedback_cell_t_node(&mut Self::cast(
            this,
            Self::untyped_parameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn parameter_feedback_vector(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<FeedbackVector> {
        rt::object!(message = basic_stringstream::construct());
        basic_ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            basic_ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.file_name(),
                    ),
                    c":".as_ptr(),
                ),
                loc.line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t, basic_string<i8>);
            basic_stringstream::str(t.p(), message);
            <basic_string<i8>>::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    basic_stringstream::str(t.p(), message);
                    t.live()
                })),
            );
        }
        <CodeAssemblerCheckedNode<Object, false>>::to_feedback_vector_t_node(&mut Self::cast(
            this,
            Self::untyped_parameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn parameter_fixed_array(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<FixedArray> {
        rt::object!(message = basic_stringstream::construct());
        basic_ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            basic_ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.file_name(),
                    ),
                    c":".as_ptr(),
                ),
                loc.line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t, basic_string<i8>);
            basic_stringstream::str(t.p(), message);
            <basic_string<i8>>::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    basic_stringstream::str(t.p(), message);
                    t.live()
                })),
            );
        }
        <CodeAssemblerCheckedNode<Object, false>>::to_fixed_array_t_node(&mut Self::cast(
            this,
            Self::untyped_parameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn parameter_fixed_array_base(
        this: *mut Self,
        value: i32,
        loc: SourceLocation,
    ) -> TNode<FixedArrayBase> {
        rt::object!(message = basic_stringstream::construct());
        basic_ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            basic_ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.file_name(),
                    ),
                    c":".as_ptr(),
                ),
                loc.line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t, basic_string<i8>);
            basic_stringstream::str(t.p(), message);
            <basic_string<i8>>::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    basic_stringstream::str(t.p(), message);
                    t.live()
                })),
            );
        }
        <CodeAssemblerCheckedNode<Object, false>>::to_fixed_array_base_t_node(&mut Self::cast(
            this,
            Self::untyped_parameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn parameter_heap_object(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<HeapObject> {
        rt::object!(message = basic_stringstream::construct());
        basic_ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            basic_ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.file_name(),
                    ),
                    c":".as_ptr(),
                ),
                loc.line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t, basic_string<i8>);
            basic_stringstream::str(t.p(), message);
            <basic_string<i8>>::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    basic_stringstream::str(t.p(), message);
                    t.live()
                })),
            );
        }
        <CodeAssemblerCheckedNode<Object, false>>::to_heap_object_t_node(&mut Self::cast(
            this,
            Self::untyped_parameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn parameter_js_array(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<JSArray> {
        rt::object!(message = basic_stringstream::construct());
        basic_ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            basic_ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.file_name(),
                    ),
                    c":".as_ptr(),
                ),
                loc.line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t, basic_string<i8>);
            basic_stringstream::str(t.p(), message);
            <basic_string<i8>>::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    basic_stringstream::str(t.p(), message);
                    t.live()
                })),
            );
        }
        <CodeAssemblerCheckedNode<Object, false>>::to_js_array_t_node(&mut Self::cast(
            this,
            Self::untyped_parameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn parameter_js_async_function_object(
        this: *mut Self,
        value: i32,
        loc: SourceLocation,
    ) -> TNode<JSAsyncFunctionObject> {
        rt::object!(message = basic_stringstream::construct());
        basic_ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            basic_ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.file_name(),
                    ),
                    c":".as_ptr(),
                ),
                loc.line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t, basic_string<i8>);
            basic_stringstream::str(t.p(), message);
            <basic_string<i8>>::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    basic_stringstream::str(t.p(), message);
                    t.live()
                })),
            );
        }
        <CodeAssemblerCheckedNode<Object, false>>::to_js_async_function_object_t_node(&mut Self::cast(
            this,
            Self::untyped_parameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn parameter_js_async_generator_object(
        this: *mut Self,
        value: i32,
        loc: SourceLocation,
    ) -> TNode<JSAsyncGeneratorObject> {
        rt::object!(message = basic_stringstream::construct());
        basic_ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            basic_ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.file_name(),
                    ),
                    c":".as_ptr(),
                ),
                loc.line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t, basic_string<i8>);
            basic_stringstream::str(t.p(), message);
            <basic_string<i8>>::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    basic_stringstream::str(t.p(), message);
                    t.live()
                })),
            );
        }
        <CodeAssemblerCheckedNode<Object, false>>::to_js_async_generator_object_t_node(&mut Self::cast(
            this,
            Self::untyped_parameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn parameter_js_function(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<JSFunction> {
        rt::object!(message = basic_stringstream::construct());
        basic_ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            basic_ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.file_name(),
                    ),
                    c":".as_ptr(),
                ),
                loc.line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t, basic_string<i8>);
            basic_stringstream::str(t.p(), message);
            <basic_string<i8>>::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    basic_stringstream::str(t.p(), message);
                    t.live()
                })),
            );
        }
        <CodeAssemblerCheckedNode<Object, false>>::to_js_function_t_node(&mut Self::cast(
            this,
            Self::untyped_parameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn parameter_js_generator_object(
        this: *mut Self,
        value: i32,
        loc: SourceLocation,
    ) -> TNode<JSGeneratorObject> {
        rt::object!(message = basic_stringstream::construct());
        basic_ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            basic_ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.file_name(),
                    ),
                    c":".as_ptr(),
                ),
                loc.line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t, basic_string<i8>);
            basic_stringstream::str(t.p(), message);
            <basic_string<i8>>::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    basic_stringstream::str(t.p(), message);
                    t.live()
                })),
            );
        }
        <CodeAssemblerCheckedNode<Object, false>>::to_js_generator_object_t_node(&mut Self::cast(
            this,
            Self::untyped_parameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn parameter_js_map_iterator(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<JSMapIterator> {
        rt::object!(message = basic_stringstream::construct());
        basic_ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            basic_ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.file_name(),
                    ),
                    c":".as_ptr(),
                ),
                loc.line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t, basic_string<i8>);
            basic_stringstream::str(t.p(), message);
            <basic_string<i8>>::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    basic_stringstream::str(t.p(), message);
                    t.live()
                })),
            );
        }
        <CodeAssemblerCheckedNode<Object, false>>::to_js_map_iterator_t_node(&mut Self::cast(
            this,
            Self::untyped_parameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn parameter_js_object(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<JSObject> {
        rt::object!(message = basic_stringstream::construct());
        basic_ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            basic_ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.file_name(),
                    ),
                    c":".as_ptr(),
                ),
                loc.line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t, basic_string<i8>);
            basic_stringstream::str(t.p(), message);
            <basic_string<i8>>::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    basic_stringstream::str(t.p(), message);
                    t.live()
                })),
            );
        }
        <CodeAssemblerCheckedNode<Object, false>>::to_js_object_t_node(&mut Self::cast(
            this,
            Self::untyped_parameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn parameter_js_primitive_wrapper(
        this: *mut Self,
        value: i32,
        loc: SourceLocation,
    ) -> TNode<JSPrimitiveWrapper> {
        rt::object!(message = basic_stringstream::construct());
        basic_ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            basic_ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.file_name(),
                    ),
                    c":".as_ptr(),
                ),
                loc.line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t, basic_string<i8>);
            basic_stringstream::str(t.p(), message);
            <basic_string<i8>>::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    basic_stringstream::str(t.p(), message);
                    t.live()
                })),
            );
        }
        <CodeAssemblerCheckedNode<Object, false>>::to_js_primitive_wrapper_t_node(&mut Self::cast(
            this,
            Self::untyped_parameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn parameter_js_promise(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<JSPromise> {
        rt::object!(message = basic_stringstream::construct());
        basic_ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            basic_ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.file_name(),
                    ),
                    c":".as_ptr(),
                ),
                loc.line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t, basic_string<i8>);
            basic_stringstream::str(t.p(), message);
            <basic_string<i8>>::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    basic_stringstream::str(t.p(), message);
                    t.live()
                })),
            );
        }
        <CodeAssemblerCheckedNode<Object, false>>::to_js_promise_t_node(&mut Self::cast(
            this,
            Self::untyped_parameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn parameter_js_proxy(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<JSProxy> {
        rt::object!(message = basic_stringstream::construct());
        basic_ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            basic_ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.file_name(),
                    ),
                    c":".as_ptr(),
                ),
                loc.line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t, basic_string<i8>);
            basic_stringstream::str(t.p(), message);
            <basic_string<i8>>::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    basic_stringstream::str(t.p(), message);
                    t.live()
                })),
            );
        }
        <CodeAssemblerCheckedNode<Object, false>>::to_js_proxy_t_node(&mut Self::cast(
            this,
            Self::untyped_parameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn parameter_js_receiver(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<JSReceiver> {
        rt::object!(message = basic_stringstream::construct());
        basic_ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            basic_ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.file_name(),
                    ),
                    c":".as_ptr(),
                ),
                loc.line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t, basic_string<i8>);
            basic_stringstream::str(t.p(), message);
            <basic_string<i8>>::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    basic_stringstream::str(t.p(), message);
                    t.live()
                })),
            );
        }
        <CodeAssemblerCheckedNode<Object, false>>::to_js_receiver_t_node(&mut Self::cast(
            this,
            Self::untyped_parameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn parameter_js_regexp(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<JSRegExp> {
        rt::object!(message = basic_stringstream::construct());
        basic_ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            basic_ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.file_name(),
                    ),
                    c":".as_ptr(),
                ),
                loc.line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t, basic_string<i8>);
            basic_stringstream::str(t.p(), message);
            <basic_string<i8>>::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    basic_stringstream::str(t.p(), message);
                    t.live()
                })),
            );
        }
        <CodeAssemblerCheckedNode<Object, false>>::to_js_regexp_t_node(&mut Self::cast(
            this,
            Self::untyped_parameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn parameter_js_weak_collection(
        this: *mut Self,
        value: i32,
        loc: SourceLocation,
    ) -> TNode<JSWeakCollection> {
        rt::object!(message = basic_stringstream::construct());
        basic_ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            basic_ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.file_name(),
                    ),
                    c":".as_ptr(),
                ),
                loc.line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t, basic_string<i8>);
            basic_stringstream::str(t.p(), message);
            <basic_string<i8>>::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    basic_stringstream::str(t.p(), message);
                    t.live()
                })),
            );
        }
        <CodeAssemblerCheckedNode<Object, false>>::to_js_weak_collection_t_node(&mut Self::cast(
            this,
            Self::untyped_parameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn parameter_js_wrapped_function(
        this: *mut Self,
        value: i32,
        loc: SourceLocation,
    ) -> TNode<JSWrappedFunction> {
        rt::object!(message = basic_stringstream::construct());
        basic_ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            basic_ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.file_name(),
                    ),
                    c":".as_ptr(),
                ),
                loc.line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t, basic_string<i8>);
            basic_stringstream::str(t.p(), message);
            <basic_string<i8>>::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    basic_stringstream::str(t.p(), message);
                    t.live()
                })),
            );
        }
        <CodeAssemblerCheckedNode<Object, false>>::to_js_wrapped_function_t_node(&mut Self::cast(
            this,
            Self::untyped_parameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn parameter_map(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<Map> {
        rt::object!(message = basic_stringstream::construct());
        basic_ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            basic_ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.file_name(),
                    ),
                    c":".as_ptr(),
                ),
                loc.line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t, basic_string<i8>);
            basic_stringstream::str(t.p(), message);
            <basic_string<i8>>::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    basic_stringstream::str(t.p(), message);
                    t.live()
                })),
            );
        }
        <CodeAssemblerCheckedNode<Object, false>>::to_map_t_node(&mut Self::cast(
            this,
            Self::untyped_parameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn parameter_microtask(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<Microtask> {
        rt::object!(message = basic_stringstream::construct());
        basic_ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            basic_ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.file_name(),
                    ),
                    c":".as_ptr(),
                ),
                loc.line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t, basic_string<i8>);
            basic_stringstream::str(t.p(), message);
            <basic_string<i8>>::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    basic_stringstream::str(t.p(), message);
                    t.live()
                })),
            );
        }
        <CodeAssemblerCheckedNode<Object, false>>::to_microtask_t_node(&mut Self::cast(
            this,
            Self::untyped_parameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn parameter_name(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<Name> {
        rt::object!(message = basic_stringstream::construct());
        basic_ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            basic_ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.file_name(),
                    ),
                    c":".as_ptr(),
                ),
                loc.line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t, basic_string<i8>);
            basic_stringstream::str(t.p(), message);
            <basic_string<i8>>::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    basic_stringstream::str(t.p(), message);
                    t.live()
                })),
            );
        }
        <CodeAssemblerCheckedNode<Object, false>>::to_name_t_node(&mut Self::cast(
            this,
            Self::untyped_parameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn parameter_native_context(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<NativeContext> {
        rt::object!(message = basic_stringstream::construct());
        basic_ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            basic_ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.file_name(),
                    ),
                    c":".as_ptr(),
                ),
                loc.line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t, basic_string<i8>);
            basic_stringstream::str(t.p(), message);
            <basic_string<i8>>::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    basic_stringstream::str(t.p(), message);
                    t.live()
                })),
            );
        }
        <CodeAssemblerCheckedNode<Object, false>>::to_native_context_t_node(&mut Self::cast(
            this,
            Self::untyped_parameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn parameter_object(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<Object> {
        rt::object!(message = basic_stringstream::construct());
        basic_ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            basic_ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.file_name(),
                    ),
                    c":".as_ptr(),
                ),
                loc.line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t, basic_string<i8>);
            basic_stringstream::str(t.p(), message);
            <basic_string<i8>>::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    basic_stringstream::str(t.p(), message);
                    t.live()
                })),
            );
        }
        <CodeAssemblerCheckedNode<Object, false>>::to_object_t_node(&mut Self::cast(
            this,
            Self::untyped_parameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn parameter_object_boilerplate_description(
        this: *mut Self,
        value: i32,
        loc: SourceLocation,
    ) -> TNode<ObjectBoilerplateDescription> {
        rt::object!(message = basic_stringstream::construct());
        basic_ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            basic_ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.file_name(),
                    ),
                    c":".as_ptr(),
                ),
                loc.line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t, basic_string<i8>);
            basic_stringstream::str(t.p(), message);
            <basic_string<i8>>::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    basic_stringstream::str(t.p(), message);
                    t.live()
                })),
            );
        }
        <CodeAssemblerCheckedNode<Object, false>>::to_object_boilerplate_description_t_node(&mut Self::cast(
            this,
            Self::untyped_parameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn parameter_ordered_hash_map(
        this: *mut Self,
        value: i32,
        loc: SourceLocation,
    ) -> TNode<OrderedHashMap> {
        rt::object!(message = basic_stringstream::construct());
        basic_ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            basic_ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.file_name(),
                    ),
                    c":".as_ptr(),
                ),
                loc.line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t, basic_string<i8>);
            basic_stringstream::str(t.p(), message);
            <basic_string<i8>>::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    basic_stringstream::str(t.p(), message);
                    t.live()
                })),
            );
        }
        <CodeAssemblerCheckedNode<Object, false>>::to_ordered_hash_map_t_node(&mut Self::cast(
            this,
            Self::untyped_parameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn parameter_ordered_hash_set(
        this: *mut Self,
        value: i32,
        loc: SourceLocation,
    ) -> TNode<OrderedHashSet> {
        rt::object!(message = basic_stringstream::construct());
        basic_ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            basic_ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.file_name(),
                    ),
                    c":".as_ptr(),
                ),
                loc.line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t, basic_string<i8>);
            basic_stringstream::str(t.p(), message);
            <basic_string<i8>>::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    basic_stringstream::str(t.p(), message);
                    t.live()
                })),
            );
        }
        <CodeAssemblerCheckedNode<Object, false>>::to_ordered_hash_set_t_node(&mut Self::cast(
            this,
            Self::untyped_parameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn parameter_regexp_match_info(
        this: *mut Self,
        value: i32,
        loc: SourceLocation,
    ) -> TNode<RegExpMatchInfo> {
        rt::object!(message = basic_stringstream::construct());
        basic_ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            basic_ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.file_name(),
                    ),
                    c":".as_ptr(),
                ),
                loc.line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t, basic_string<i8>);
            basic_stringstream::str(t.p(), message);
            <basic_string<i8>>::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    basic_stringstream::str(t.p(), message);
                    t.live()
                })),
            );
        }
        <CodeAssemblerCheckedNode<Object, false>>::to_regexp_match_info_t_node(&mut Self::cast(
            this,
            Self::untyped_parameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn parameter_shared_function_info(
        this: *mut Self,
        value: i32,
        loc: SourceLocation,
    ) -> TNode<SharedFunctionInfo> {
        rt::object!(message = basic_stringstream::construct());
        basic_ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            basic_ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.file_name(),
                    ),
                    c":".as_ptr(),
                ),
                loc.line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t, basic_string<i8>);
            basic_stringstream::str(t.p(), message);
            <basic_string<i8>>::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    basic_stringstream::str(t.p(), message);
                    t.live()
                })),
            );
        }
        <CodeAssemblerCheckedNode<Object, false>>::to_shared_function_info_t_node(&mut Self::cast(
            this,
            Self::untyped_parameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn parameter_string(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<String> {
        rt::object!(message = basic_stringstream::construct());
        basic_ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            basic_ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.file_name(),
                    ),
                    c":".as_ptr(),
                ),
                loc.line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t, basic_string<i8>);
            basic_stringstream::str(t.p(), message);
            <basic_string<i8>>::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    basic_stringstream::str(t.p(), message);
                    t.live()
                })),
            );
        }
        <CodeAssemblerCheckedNode<Object, false>>::to_string_t_node(&mut Self::cast(
            this,
            Self::untyped_parameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn parameter_symbol(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<Symbol> {
        rt::object!(message = basic_stringstream::construct());
        basic_ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            basic_ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.file_name(),
                    ),
                    c":".as_ptr(),
                ),
                loc.line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t, basic_string<i8>);
            basic_stringstream::str(t.p(), message);
            <basic_string<i8>>::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    basic_stringstream::str(t.p(), message);
                    t.live()
                })),
            );
        }
        <CodeAssemblerCheckedNode<Object, false>>::to_symbol_t_node(&mut Self::cast(
            this,
            Self::untyped_parameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn parameter_tagged_index(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<TaggedIndex> {
        rt::object!(message = basic_stringstream::construct());
        basic_ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            basic_ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.file_name(),
                    ),
                    c":".as_ptr(),
                ),
                loc.line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t, basic_string<i8>);
            basic_stringstream::str(t.p(), message);
            <basic_string<i8>>::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    basic_stringstream::str(t.p(), message);
                    t.live()
                })),
            );
        }
        <CodeAssemblerCheckedNode<Object, false>>::to_tagged_index_t_node(&mut Self::cast(
            this,
            Self::untyped_parameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn parameter_feedback_vector_union(
        this: *mut Self,
        value: i32,
        loc: SourceLocation,
    ) -> TNodeFeedbackVector {
        rt::object!(message = basic_stringstream::construct());
        basic_ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            basic_ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.file_name(),
                    ),
                    c":".as_ptr(),
                ),
                loc.line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t, basic_string<i8>);
            basic_stringstream::str(t.p(), message);
            <basic_string<i8>>::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    basic_stringstream::str(t.p(), message);
                    t.live()
                })),
            );
        }
        <CodeAssemblerCheckedNode<Object, false>>::to_feedback_vector_union_t_node(&mut Self::cast(
            this,
            Self::untyped_parameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn parameter_js_any_not_smi(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<UnionBigInt_2> {
        rt::object!(message = basic_stringstream::construct());
        basic_ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            basic_ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.file_name(),
                    ),
                    c":".as_ptr(),
                ),
                loc.line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t, basic_string<i8>);
            basic_stringstream::str(t.p(), message);
            <basic_string<i8>>::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    basic_stringstream::str(t.p(), message);
                    t.live()
                })),
            );
        }
        <CodeAssemblerCheckedNode<Object, false>>::to_js_any_not_smi_t_node(&mut Self::cast(
            this,
            Self::untyped_parameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn parameter_js_any(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<UnionHeapNumberBigInt> {
        rt::object!(message = basic_stringstream::construct());
        basic_ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            basic_ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.file_name(),
                    ),
                    c":".as_ptr(),
                ),
                loc.line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t, basic_string<i8>);
            basic_stringstream::str(t.p(), message);
            <basic_string<i8>>::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    basic_stringstream::str(t.p(), message);
                    t.live()
                })),
            );
        }
        <CodeAssemblerCheckedNode<Object, false>>::to_js_any_t_node(&mut Self::cast(
            this,
            Self::untyped_parameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn parameter_number(this: *mut Self, value: i32, loc: SourceLocation) -> TNodeNumber {
        rt::object!(message = basic_stringstream::construct());
        basic_ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            basic_ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.file_name(),
                    ),
                    c":".as_ptr(),
                ),
                loc.line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t, basic_string<i8>);
            basic_stringstream::str(t.p(), message);
            <basic_string<i8>>::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    basic_stringstream::str(t.p(), message);
                    t.live()
                })),
            );
        }
        <CodeAssemblerCheckedNode<Object, false>>::to_number_t_node(&mut Self::cast(
            this,
            Self::untyped_parameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn comment_message_with_source_location(this: *mut Self, message: MessageWithSourceLocation) {
        if !FlagValues::CODE_COMMENTS.to_bool() {
            return;
        }
        rt::object!(s = basic_ostringstream::construct());
        use_!(Use::new::<basic_ostream>(print_str(s as *mut basic_ostream, message.message)));
        if message.loc.to_bool() {
            {
                rt::temp!(t, basic_string<i8>);
                print_string(print_str(s as *mut basic_ostream, c" - ".as_ptr()), {
                    SourceLocation::to_string(t.p(), &raw const message.loc);
                    t.live()
                });
            }
        }
        {
            rt::temp!(t, basic_string<i8>);
            basic_ostringstream::str_mut(t.p(), s);
            Self::emit_comment(this, t.live());
        }
    }

    #[inline]
    pub unsafe fn comment_i8(
        this: *mut Self,
        message: MessageWithSourceLocation,
        args: *const [i8; 18],
        args_3: *const [i8; 5],
        args_4: *const [i8; 18],
    ) {
        if !FlagValues::CODE_COMMENTS.to_bool() {
            return;
        }
        rt::object!(s = basic_ostringstream::construct());
        {
            let unused_tmp_array_for_use_macro: [Use; 4] = [
                Use::new::<basic_ostream>(print_str(s as *mut basic_ostream, message.message)),
                Use::new::<basic_ostream>(print_str(s as *mut basic_ostream, args as *const i8)),
                Use::new::<basic_ostream>(print_str(s as *mut basic_ostream, args_3 as *const i8)),
                Use::new::<basic_ostream>(print_str(s as *mut basic_ostream, args_4 as *const i8)),
            ];
        }
        if message.loc.to_bool() {
            {
                rt::temp!(t, basic_string<i8>);
                print_string(print_str(s as *mut basic_ostream, c" - ".as_ptr()), {
                    SourceLocation::to_string(t.p(), &raw const message.loc);
                    t.live()
                });
            }
        }
        {
            rt::temp!(t, basic_string<i8>);
            basic_ostringstream::str_mut(t.p(), s);
            Self::emit_comment(this, t.live());
        }
    }

    #[inline]
    pub unsafe fn comment_elements_kind(
        this: *mut Self,
        message: MessageWithSourceLocation,
        args: *mut ElementsKind,
        args_3: *const [i8; 5],
        args_4: *mut ElementsKind,
    ) {
        if !FlagValues::CODE_COMMENTS.to_bool() {
            return;
        }
        rt::object!(s = basic_ostringstream::construct());
        {
            let unused_tmp_array_for_use_macro: [Use; 4] = [
                Use::new::<basic_ostream>(print_str(s as *mut basic_ostream, message.message)),
                Use::new::<basic_ostream>(print_elements_kind(s as *mut basic_ostream, *args)),
                Use::new::<basic_ostream>(print_str(s as *mut basic_ostream, args_3 as *const i8)),
                Use::new::<basic_ostream>(print_elements_kind(s as *mut basic_ostream, *args_4)),
            ];
        }
        if message.loc.to_bool() {
            {
                rt::temp!(t, basic_string<i8>);
                print_string(print_str(s as *mut basic_ostream, c" - ".as_ptr()), {
                    SourceLocation::to_string(t.p(), &raw const message.loc);
                    t.live()
                });
            }
        }
        {
            rt::temp!(t, basic_string<i8>);
            basic_ostringstream::str_mut(t.p(), s);
            Self::emit_comment(this, t.live());
        }
    }

    #[inline]
    pub unsafe fn comment_keyed_access_store_mode(
        this: *mut Self,
        message: MessageWithSourceLocation,
        args: *mut KeyedAccessStoreMode,
    ) {
        if !FlagValues::CODE_COMMENTS.to_bool() {
            return;
        }
        rt::object!(s = basic_ostringstream::construct());
        use_!(
            Use::new::<basic_ostream>(print_str(s as *mut basic_ostream, message.message)),
            Use::new::<basic_ostream>(print_keyed_access_store_mode(s as *mut basic_ostream, *args))
        );
        if message.loc.to_bool() {
            {
                rt::temp!(t, basic_string<i8>);
                print_string(print_str(s as *mut basic_ostream, c" - ".as_ptr()), {
                    SourceLocation::to_string(t.p(), &raw const message.loc);
                    t.live()
                });
            }
        }
        {
            rt::temp!(t, basic_string<i8>);
            basic_ostringstream::str_mut(t.p(), s);
            Self::emit_comment(this, t.live());
        }
    }

    #[inline]
    pub unsafe fn load_heap_object(this: *mut Self, base: *mut Node) -> TNode<HeapObject> {
        Self::unchecked_cast::<HeapObject>(this, Self::load_machine_type(this, MachineTypeOfHeapObject::VALUE, base))
    }

    #[inline]
    pub unsafe fn load_int32_t(this: *mut Self, base: *mut Node) -> TNode<Int32T> {
        Self::unchecked_cast::<Int32T>(this, Self::load_machine_type(this, MachineTypeOf_2::<Int32T>::VALUE, base))
    }

    #[inline]
    pub unsafe fn load_int_ptr_t(this: *mut Self, base: *mut Node) -> TNode<IntPtrT> {
        Self::unchecked_cast::<IntPtrT>(this, Self::load_machine_type(this, MachineTypeOf_2::<IntPtrT>::VALUE, base))
    }

    #[inline]
    pub unsafe fn load_object(this: *mut Self, base: *mut Node) -> TNode<Object> {
        Self::unchecked_cast::<Object>(this, Self::load_machine_type(this, MachineTypeOfObject::VALUE, base))
    }

    #[inline]
    pub unsafe fn load_simd128_t(this: *mut Self, base: *mut Node) -> TNode<Simd128T> {
        Self::unchecked_cast::<Simd128T>(this, Self::load_machine_type(this, MachineTypeOf_2::<Simd128T>::VALUE, base))
    }

    #[inline]
    pub unsafe fn load_uint16_t(this: *mut Self, base: *mut Node) -> TNode<Uint16T> {
        Self::unchecked_cast::<Uint16T>(this, Self::load_machine_type(this, MachineTypeOf_2::<Uint16T>::VALUE, base))
    }

    #[inline]
    pub unsafe fn load_uint32_t(this: *mut Self, base: *mut Node) -> TNode<Uint32T> {
        Self::unchecked_cast::<Uint32T>(this, Self::load_machine_type(this, MachineTypeOf_2::<Uint32T>::VALUE, base))
    }

    #[inline]
    pub unsafe fn load_uint64_t(this: *mut Self, base: *mut Node) -> TNode<Uint64T> {
        Self::unchecked_cast::<Uint64T>(this, Self::load_machine_type(this, MachineTypeOf_2::<Uint64T>::VALUE, base))
    }

    #[inline]
    pub unsafe fn load_uint8_t(this: *mut Self, base: *mut Node) -> TNode<Uint8T> {
        Self::unchecked_cast::<Uint8T>(this, Self::load_machine_type(this, MachineTypeOf_2::<Uint8T>::VALUE, base))
    }

    #[inline]
    pub unsafe fn load_uint_ptr_t(this: *mut Self, base: *mut Node) -> TNode<UintPtrT> {
        Self::unchecked_cast::<UintPtrT>(this, Self::load_machine_type(this, MachineTypeOf_2::<UintPtrT>::VALUE, base))
    }

    #[inline]
    pub unsafe fn load_with_offset_float16_raw_bits_t(
        this: *mut Self,
        base: *mut Node,
        offset: TNode<WordT>,
    ) -> TNode<Float16RawBitsT> {
        Self::unchecked_cast::<Float16RawBitsT>(
            this,
            Self::load_machine_type_with_offset(
                this,
                MachineTypeOf_2::<Float16RawBitsT>::VALUE,
                base,
                offset.to_node_ptr(),
            ),
        )
    }

    #[inline]
    pub unsafe fn load_with_offset_float32_t(
        this: *mut Self,
        base: *mut Node,
        offset: TNode<WordT>,
    ) -> TNode<Float32T> {
        Self::unchecked_cast::<Float32T>(
            this,
            Self::load_machine_type_with_offset(this, MachineTypeOf_2::<Float32T>::VALUE, base, offset.to_node_ptr()),
        )
    }

    #[inline]
    pub unsafe fn load_with_offset_float64_t(
        this: *mut Self,
        base: *mut Node,
        offset: TNode<WordT>,
    ) -> TNode<Float64T> {
        Self::unchecked_cast::<Float64T>(
            this,
            Self::load_machine_type_with_offset(this, MachineTypeOf_2::<Float64T>::VALUE, base, offset.to_node_ptr()),
        )
    }

    #[inline]
    pub unsafe fn load_with_offset_int16_t(this: *mut Self, base: *mut Node, offset: TNode<WordT>) -> TNode<Int16T> {
        Self::unchecked_cast::<Int16T>(
            this,
            Self::load_machine_type_with_offset(this, MachineTypeOf_2::<Int16T>::VALUE, base, offset.to_node_ptr()),
        )
    }

    #[inline]
    pub unsafe fn load_with_offset_int32_t(this: *mut Self, base: *mut Node, offset: TNode<WordT>) -> TNode<Int32T> {
        Self::unchecked_cast::<Int32T>(
            this,
            Self::load_machine_type_with_offset(this, MachineTypeOf_2::<Int32T>::VALUE, base, offset.to_node_ptr()),
        )
    }

    #[inline]
    pub unsafe fn load_with_offset_int8_t(this: *mut Self, base: *mut Node, offset: TNode<WordT>) -> TNode<Int8T> {
        Self::unchecked_cast::<Int8T>(
            this,
            Self::load_machine_type_with_offset(this, MachineTypeOf_2::<Int8T>::VALUE, base, offset.to_node_ptr()),
        )
    }

    #[inline]
    pub unsafe fn load_with_offset_int_ptr_t(this: *mut Self, base: *mut Node, offset: TNode<WordT>) -> TNode<IntPtrT> {
        Self::unchecked_cast::<IntPtrT>(
            this,
            Self::load_machine_type_with_offset(this, MachineTypeOf_2::<IntPtrT>::VALUE, base, offset.to_node_ptr()),
        )
    }

    #[inline]
    pub unsafe fn load_with_offset_object(this: *mut Self, base: *mut Node, offset: TNode<WordT>) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::load_machine_type_with_offset(this, MachineTypeOfObject::VALUE, base, offset.to_node_ptr()),
        )
    }

    #[inline]
    pub unsafe fn load_with_offset_smi(this: *mut Self, base: *mut Node, offset: TNode<WordT>) -> TNode<Smi> {
        Self::unchecked_cast::<Smi>(
            this,
            Self::load_machine_type_with_offset(this, MachineTypeOfSmi::VALUE, base, offset.to_node_ptr()),
        )
    }

    #[inline]
    pub unsafe fn load_with_offset_uint16_t(this: *mut Self, base: *mut Node, offset: TNode<WordT>) -> TNode<Uint16T> {
        Self::unchecked_cast::<Uint16T>(
            this,
            Self::load_machine_type_with_offset(this, MachineTypeOf_2::<Uint16T>::VALUE, base, offset.to_node_ptr()),
        )
    }

    #[inline]
    pub unsafe fn load_with_offset_uint32_t(this: *mut Self, base: *mut Node, offset: TNode<WordT>) -> TNode<Uint32T> {
        Self::unchecked_cast::<Uint32T>(
            this,
            Self::load_machine_type_with_offset(this, MachineTypeOf_2::<Uint32T>::VALUE, base, offset.to_node_ptr()),
        )
    }

    #[inline]
    pub unsafe fn load_with_offset_uint64_t(this: *mut Self, base: *mut Node, offset: TNode<WordT>) -> TNode<Uint64T> {
        Self::unchecked_cast::<Uint64T>(
            this,
            Self::load_machine_type_with_offset(this, MachineTypeOf_2::<Uint64T>::VALUE, base, offset.to_node_ptr()),
        )
    }

    #[inline]
    pub unsafe fn load_with_offset_uint8_t(this: *mut Self, base: *mut Node, offset: TNode<WordT>) -> TNode<Uint8T> {
        Self::unchecked_cast::<Uint8T>(
            this,
            Self::load_machine_type_with_offset(this, MachineTypeOf_2::<Uint8T>::VALUE, base, offset.to_node_ptr()),
        )
    }

    #[inline]
    pub unsafe fn load_with_offset_uint_ptr_t(
        this: *mut Self,
        base: *mut Node,
        offset: TNode<WordT>,
    ) -> TNode<UintPtrT> {
        Self::unchecked_cast::<UintPtrT>(
            this,
            Self::load_machine_type_with_offset(this, MachineTypeOf_2::<UintPtrT>::VALUE, base, offset.to_node_ptr()),
        )
    }

    #[inline]
    pub unsafe fn load_immutable(this: *mut Self, base: *mut Node, offset: TNode<WordT>) -> TNode<RawPtrT> {
        Self::unchecked_cast::<RawPtrT>(
            this,
            Self::load_immutable_machine_type_with_offset(
                this,
                MachineTypeOf_2::<RawPtrT>::VALUE,
                base,
                offset.to_node_ptr(),
            ),
        )
    }

    #[inline]
    pub unsafe fn atomic_load_int16_t(
        this: *mut Self,
        order: AtomicMemoryOrder,
        base: TNode<RawPtrT>,
        offset: TNode<WordT>,
    ) -> TNode<Int16T> {
        Self::unchecked_cast::<Int16T>(
            this,
            Self::atomic_load_machine_type(this, MachineTypeOf_2::<Int16T>::VALUE, order, base, offset),
        )
    }

    #[inline]
    pub unsafe fn atomic_load_int32_t(
        this: *mut Self,
        order: AtomicMemoryOrder,
        base: TNode<RawPtrT>,
        offset: TNode<WordT>,
    ) -> TNode<Int32T> {
        Self::unchecked_cast::<Int32T>(
            this,
            Self::atomic_load_machine_type(this, MachineTypeOf_2::<Int32T>::VALUE, order, base, offset),
        )
    }

    #[inline]
    pub unsafe fn atomic_load_int8_t(
        this: *mut Self,
        order: AtomicMemoryOrder,
        base: TNode<RawPtrT>,
        offset: TNode<WordT>,
    ) -> TNode<Int8T> {
        Self::unchecked_cast::<Int8T>(
            this,
            Self::atomic_load_machine_type(this, MachineTypeOf_2::<Int8T>::VALUE, order, base, offset),
        )
    }

    #[inline]
    pub unsafe fn atomic_load_uint16_t(
        this: *mut Self,
        order: AtomicMemoryOrder,
        base: TNode<RawPtrT>,
        offset: TNode<WordT>,
    ) -> TNode<Uint16T> {
        Self::unchecked_cast::<Uint16T>(
            this,
            Self::atomic_load_machine_type(this, MachineTypeOf_2::<Uint16T>::VALUE, order, base, offset),
        )
    }

    #[inline]
    pub unsafe fn atomic_load_uint32_t(
        this: *mut Self,
        order: AtomicMemoryOrder,
        base: TNode<RawPtrT>,
        offset: TNode<WordT>,
    ) -> TNode<Uint32T> {
        Self::unchecked_cast::<Uint32T>(
            this,
            Self::atomic_load_machine_type(this, MachineTypeOf_2::<Uint32T>::VALUE, order, base, offset),
        )
    }

    #[inline]
    pub unsafe fn atomic_load_uint8_t(
        this: *mut Self,
        order: AtomicMemoryOrder,
        base: TNode<RawPtrT>,
        offset: TNode<WordT>,
    ) -> TNode<Uint8T> {
        Self::unchecked_cast::<Uint8T>(
            this,
            Self::atomic_load_machine_type(this, MachineTypeOf_2::<Uint8T>::VALUE, order, base, offset),
        )
    }

    #[inline]
    pub unsafe fn unaligned_load(this: *mut Self, base: TNode<RawPtrT>, offset: TNode<IntPtrT>) -> TNode<Uint64T> {
        let mt = MachineTypeOf_2::<Uint64T>::VALUE;
        Self::unchecked_cast::<Uint64T>(
            this,
            Self::unaligned_load_machine_type(this, mt, base, TNode::<WordT>::from_t_node_int_ptr_t(offset)),
        )
    }

    pub unsafe fn atomic_add64_plain_int_ptr_t(
        p0: *mut Self,
        p1: usize,
        p2: usize,
        p3: usize,
        p4: usize,
    ) -> TNode<IntPtrT> {
        Self::atomic_add64::<IntPtrT>(
            p0,
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            rt::same_bytes(p3),
            rt::same_bytes(p4),
        )
    }

    pub unsafe fn atomic_add64_plain_uint_ptr_t(
        p0: *mut Self,
        p1: usize,
        p2: usize,
        p3: usize,
        p4: usize,
    ) -> TNode<UintPtrT> {
        Self::atomic_add64::<UintPtrT>(
            p0,
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            rt::same_bytes(p3),
            rt::same_bytes(p4),
        )
    }

    pub unsafe fn atomic_sub64_plain_int_ptr_t(
        p0: *mut Self,
        p1: usize,
        p2: usize,
        p3: usize,
        p4: usize,
    ) -> TNode<IntPtrT> {
        Self::atomic_sub64::<IntPtrT>(
            p0,
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            rt::same_bytes(p3),
            rt::same_bytes(p4),
        )
    }

    pub unsafe fn atomic_sub64_plain_uint_ptr_t(
        p0: *mut Self,
        p1: usize,
        p2: usize,
        p3: usize,
        p4: usize,
    ) -> TNode<UintPtrT> {
        Self::atomic_sub64::<UintPtrT>(
            p0,
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            rt::same_bytes(p3),
            rt::same_bytes(p4),
        )
    }

    pub unsafe fn atomic_and64_plain_int_ptr_t(
        p0: *mut Self,
        p1: usize,
        p2: usize,
        p3: usize,
        p4: usize,
    ) -> TNode<IntPtrT> {
        Self::atomic_and64::<IntPtrT>(
            p0,
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            rt::same_bytes(p3),
            rt::same_bytes(p4),
        )
    }

    pub unsafe fn atomic_and64_plain_uint_ptr_t(
        p0: *mut Self,
        p1: usize,
        p2: usize,
        p3: usize,
        p4: usize,
    ) -> TNode<UintPtrT> {
        Self::atomic_and64::<UintPtrT>(
            p0,
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            rt::same_bytes(p3),
            rt::same_bytes(p4),
        )
    }

    pub unsafe fn atomic_or64_plain_int_ptr_t(
        p0: *mut Self,
        p1: usize,
        p2: usize,
        p3: usize,
        p4: usize,
    ) -> TNode<IntPtrT> {
        Self::atomic_or64::<IntPtrT>(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn atomic_or64_plain_uint_ptr_t(
        p0: *mut Self,
        p1: usize,
        p2: usize,
        p3: usize,
        p4: usize,
    ) -> TNode<UintPtrT> {
        Self::atomic_or64::<UintPtrT>(
            p0,
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            rt::same_bytes(p3),
            rt::same_bytes(p4),
        )
    }

    pub unsafe fn atomic_xor64_plain_int_ptr_t(
        p0: *mut Self,
        p1: usize,
        p2: usize,
        p3: usize,
        p4: usize,
    ) -> TNode<IntPtrT> {
        Self::atomic_xor64::<IntPtrT>(
            p0,
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            rt::same_bytes(p3),
            rt::same_bytes(p4),
        )
    }

    pub unsafe fn atomic_xor64_plain_uint_ptr_t(
        p0: *mut Self,
        p1: usize,
        p2: usize,
        p3: usize,
        p4: usize,
    ) -> TNode<UintPtrT> {
        Self::atomic_xor64::<UintPtrT>(
            p0,
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            rt::same_bytes(p3),
            rt::same_bytes(p4),
        )
    }

    /// Calls
    #[inline]
    pub unsafe fn call_runtime_js_receiver(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<JSReceiver>,
        args_4: TNode<Name>,
        args_5: TNode<Object>,
        args_6: TNode<Smi>,
        args_7: TNode<HeapObject>,
        args_8: TNode<TaggedIndex>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin: &[
                        implicit_cast::<Object>(TNode::<Object>::from_t_node_js_receiver(args)),
                        implicit_cast::<Object>(TNode::<Object>::from_t_node_name(args_4)),
                        implicit_cast::<Object>(args_5),
                        implicit_cast::<Object>(TNode::<Object>::from_t_node_smi(args_6)),
                        implicit_cast::<Object>(TNode::<Object>::from_t_node_heap_object(args_7)),
                        implicit_cast::<Object>(TNode::<Object>::from_t_node_tagged_index(args_8)),
                    ] as *const [TNode<Object>; 6] as *const TNode<Object>,
                    __size: 6,
                },
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_object_object_object(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
        args_11: TNode<Object>,
        args_12: TNode<Object>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin: &[
                        implicit_cast::<Object>(args),
                        implicit_cast::<Object>(args_4),
                        implicit_cast::<Object>(args_5),
                        implicit_cast::<Object>(args_6),
                        implicit_cast::<Object>(args_7),
                        implicit_cast::<Object>(args_8),
                        implicit_cast::<Object>(args_9),
                        implicit_cast::<Object>(args_10),
                        implicit_cast::<Object>(args_11),
                        implicit_cast::<Object>(args_12),
                    ] as *const [TNode<Object>; 10] as *const TNode<Object>,
                    __size: 10,
                },
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_object_object_object_2(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
        args_11: TNode<Object>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin: &[
                        implicit_cast::<Object>(args),
                        implicit_cast::<Object>(args_4),
                        implicit_cast::<Object>(args_5),
                        implicit_cast::<Object>(args_6),
                        implicit_cast::<Object>(args_7),
                        implicit_cast::<Object>(args_8),
                        implicit_cast::<Object>(args_9),
                        implicit_cast::<Object>(args_10),
                        implicit_cast::<Object>(args_11),
                    ] as *const [TNode<Object>; 9] as *const TNode<Object>,
                    __size: 9,
                },
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_function_id_4(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin: &[
                        implicit_cast::<Object>(args),
                        implicit_cast::<Object>(args_4),
                        implicit_cast::<Object>(args_5),
                        implicit_cast::<Object>(args_6),
                        implicit_cast::<Object>(args_7),
                        implicit_cast::<Object>(args_8),
                        implicit_cast::<Object>(args_9),
                        implicit_cast::<Object>(args_10),
                    ] as *const [TNode<Object>; 8] as *const TNode<Object>,
                    __size: 8,
                },
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_object_object_object_3(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin: &[
                        implicit_cast::<Object>(args),
                        implicit_cast::<Object>(args_4),
                        implicit_cast::<Object>(args_5),
                        implicit_cast::<Object>(args_6),
                        implicit_cast::<Object>(args_7),
                        implicit_cast::<Object>(args_8),
                        implicit_cast::<Object>(args_9),
                    ] as *const [TNode<Object>; 7] as *const TNode<Object>,
                    __size: 7,
                },
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_object_object_function_id(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin: &[
                        implicit_cast::<Object>(args),
                        implicit_cast::<Object>(args_4),
                        implicit_cast::<Object>(args_5),
                        implicit_cast::<Object>(args_6),
                        implicit_cast::<Object>(args_7),
                        implicit_cast::<Object>(args_8),
                    ] as *const [TNode<Object>; 6] as *const TNode<Object>,
                    __size: 6,
                },
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_object_object_object_4(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin: &[
                        implicit_cast::<Object>(args),
                        implicit_cast::<Object>(args_4),
                        implicit_cast::<Object>(args_5),
                        implicit_cast::<Object>(args_6),
                        implicit_cast::<Object>(args_7),
                    ] as *const [TNode<Object>; 5] as *const TNode<Object>,
                    __size: 5,
                },
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_object_smi(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Smi>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin: &[
                        implicit_cast::<Object>(args),
                        implicit_cast::<Object>(args_4),
                        implicit_cast::<Object>(args_5),
                        implicit_cast::<Object>(args_6),
                        implicit_cast::<Object>(TNode::<Object>::from_t_node_smi(args_7)),
                    ] as *const [TNode<Object>; 5] as *const TNode<Object>,
                    __size: 5,
                },
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_object_function_id_object(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin: &[
                        implicit_cast::<Object>(args),
                        implicit_cast::<Object>(args_4),
                        implicit_cast::<Object>(args_5),
                        implicit_cast::<Object>(args_6),
                    ] as *const [TNode<Object>; 4] as *const TNode<Object>,
                    __size: 4,
                },
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_object_heap_object(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Smi>,
        args_7: TNode<HeapObject>,
        args_8: TNode<TaggedIndex>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin: &[
                        implicit_cast::<Object>(args),
                        implicit_cast::<Object>(args_4),
                        implicit_cast::<Object>(args_5),
                        implicit_cast::<Object>(TNode::<Object>::from_t_node_smi(args_6)),
                        implicit_cast::<Object>(TNode::<Object>::from_t_node_heap_object(args_7)),
                        implicit_cast::<Object>(TNode::<Object>::from_t_node_tagged_index(args_8)),
                    ] as *const [TNode<Object>; 6] as *const TNode<Object>,
                    __size: 6,
                },
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_object_object_2(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin: &[
                        implicit_cast::<Object>(args),
                        implicit_cast::<Object>(args_4),
                        implicit_cast::<Object>(args_5),
                    ] as *const [TNode<Object>; 3] as *const TNode<Object>,
                    __size: 3,
                },
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_closure_feedback_cell_array(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<ObjectBoilerplateDescription>,
        args_5: TNode<ClosureFeedbackCellArray>,
        args_6: TNode<Smi>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin: &[
                        implicit_cast::<Object>(args),
                        implicit_cast::<Object>(TNode::<Object>::from_t_node_object_boilerplate_description(args_4)),
                        implicit_cast::<Object>(TNode::<Object>::from_t_node_closure_feedback_cell_array(args_5)),
                        implicit_cast::<Object>(TNode::<Object>::from_t_node_smi(args_6)),
                    ] as *const [TNode<Object>; 4] as *const TNode<Object>,
                    __size: 4,
                },
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_object_object_smi(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Smi>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Smi>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin: &[
                        implicit_cast::<Object>(args),
                        implicit_cast::<Object>(TNode::<Object>::from_t_node_smi(args_4)),
                        implicit_cast::<Object>(args_5),
                        implicit_cast::<Object>(args_6),
                        implicit_cast::<Object>(args_7),
                        implicit_cast::<Object>(args_8),
                        implicit_cast::<Object>(TNode::<Object>::from_t_node_smi(args_9)),
                    ] as *const [TNode<Object>; 7] as *const TNode<Object>,
                    __size: 7,
                },
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_string(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<String>,
        args_5: TNode<Smi>,
        args_6: TNode<String>,
        args_7: TNode<Smi>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin: &[
                        implicit_cast::<Object>(args),
                        implicit_cast::<Object>(TNode::<Object>::from_t_node_string(args_4)),
                        implicit_cast::<Object>(TNode::<Object>::from_t_node_smi(args_5)),
                        implicit_cast::<Object>(TNode::<Object>::from_t_node_string(args_6)),
                        implicit_cast::<Object>(TNode::<Object>::from_t_node_smi(args_7)),
                    ] as *const [TNode<Object>; 5] as *const TNode<Object>,
                    __size: 5,
                },
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_tagged_index_object(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<TaggedIndex>,
        args_5: TNode<HeapObject>,
        args_6: TNode<UnionHeapNumberBigInt>,
        args_7: TNode<Object>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin: &[
                        implicit_cast::<Object>(args),
                        implicit_cast::<Object>(TNode::<Object>::from_t_node_tagged_index(args_4)),
                        implicit_cast::<Object>(TNode::<Object>::from_t_node_heap_object(args_5)),
                        implicit_cast::<Object>(TNode::<Object>::from_t_node_js_any(args_6)),
                        implicit_cast::<Object>(args_7),
                    ] as *const [TNode<Object>; 5] as *const TNode<Object>,
                    __size: 5,
                },
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_heap_object(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<TaggedIndex>,
        args_5: TNode<HeapObject>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin: &[
                        implicit_cast::<Object>(args),
                        implicit_cast::<Object>(TNode::<Object>::from_t_node_tagged_index(args_4)),
                        implicit_cast::<Object>(TNode::<Object>::from_t_node_heap_object(args_5)),
                    ] as *const [TNode<Object>; 3] as *const TNode<Object>,
                    __size: 3,
                },
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_object_tagged_index(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<UnionHeapNumberBigInt>,
        args_5: TNode<Object>,
        args_6: TNode<InterceptorInfo>,
        args_7: TNode<TaggedIndex>,
        args_8: TNode<HeapObject>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin: &[
                        implicit_cast::<Object>(args),
                        implicit_cast::<Object>(TNode::<Object>::from_t_node_js_any(args_4)),
                        implicit_cast::<Object>(args_5),
                        implicit_cast::<Object>(TNode::<Object>::from_t_node_interceptor_info(args_6)),
                        implicit_cast::<Object>(TNode::<Object>::from_t_node_tagged_index(args_7)),
                        implicit_cast::<Object>(TNode::<Object>::from_t_node_heap_object(args_8)),
                    ] as *const [TNode<Object>; 6] as *const TNode<Object>,
                    __size: 6,
                },
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_object_function_id_object_2(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<UnionHeapNumberBigInt>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin: &[
                        implicit_cast::<Object>(args),
                        implicit_cast::<Object>(TNode::<Object>::from_t_node_js_any(args_4)),
                        implicit_cast::<Object>(args_5),
                        implicit_cast::<Object>(args_6),
                    ] as *const [TNode<Object>; 4] as *const TNode<Object>,
                    __size: 4,
                },
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_object_function_id_smi(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Smi>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin: &[
                        implicit_cast::<Object>(TNode::<Object>::from_t_node_smi(args)),
                        implicit_cast::<Object>(args_4),
                        implicit_cast::<Object>(args_5),
                        implicit_cast::<Object>(args_6),
                    ] as *const [TNode<Object>; 4] as *const TNode<Object>,
                    __size: 4,
                },
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_smi(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Smi>,
        args_4: TNode<Smi>,
        args_5: TNode<Smi>,
        args_6: TNode<Smi>,
        args_7: TNode<Smi>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin: &[
                        implicit_cast::<Object>(TNode::<Object>::from_t_node_smi(args)),
                        implicit_cast::<Object>(TNode::<Object>::from_t_node_smi(args_4)),
                        implicit_cast::<Object>(TNode::<Object>::from_t_node_smi(args_5)),
                        implicit_cast::<Object>(TNode::<Object>::from_t_node_smi(args_6)),
                        implicit_cast::<Object>(TNode::<Object>::from_t_node_smi(args_7)),
                    ] as *const [TNode<Object>; 5] as *const TNode<Object>,
                    __size: 5,
                },
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_object_object_smi_2(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<String>,
        args_4: TNode<Smi>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Smi>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin: &[
                        implicit_cast::<Object>(TNode::<Object>::from_t_node_string(args)),
                        implicit_cast::<Object>(TNode::<Object>::from_t_node_smi(args_4)),
                        implicit_cast::<Object>(args_5),
                        implicit_cast::<Object>(args_6),
                        implicit_cast::<Object>(args_7),
                        implicit_cast::<Object>(args_8),
                        implicit_cast::<Object>(TNode::<Object>::from_t_node_smi(args_9)),
                    ] as *const [TNode<Object>; 7] as *const TNode<Object>,
                    __size: 7,
                },
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_js_any(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<UnionHeapNumberBigInt>,
        args_4: TNode<UnionHeapNumberBigInt>,
        args_5: TNode<Object>,
        args_6: TNode<TaggedIndex>,
        args_7: TNode<HeapObject>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin: &[
                        implicit_cast::<Object>(TNode::<Object>::from_t_node_js_any(args)),
                        implicit_cast::<Object>(TNode::<Object>::from_t_node_js_any(args_4)),
                        implicit_cast::<Object>(args_5),
                        implicit_cast::<Object>(TNode::<Object>::from_t_node_tagged_index(args_6)),
                        implicit_cast::<Object>(TNode::<Object>::from_t_node_heap_object(args_7)),
                    ] as *const [TNode<Object>; 5] as *const TNode<Object>,
                    __size: 5,
                },
            ),
        )
    }

    #[inline]
    pub unsafe fn tail_call_runtime_2(this: *mut Self, function: FunctionId, context: TNode<Object>) {
        let argc: i32 = 0;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(this, function, arity, context, initializer_list::<TNode<Object>>::new());
    }

    #[inline]
    pub unsafe fn tail_call_runtime_js_any_js_proxy(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<JSProxy>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<UnionHeapNumberBigInt>,
    ) {
        let argc: i32 = 4;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin: &[
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_js_proxy(args)),
                    implicit_cast::<Object>(args_4),
                    implicit_cast::<Object>(args_5),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_js_any(args_6)),
                ] as *const [TNode<Object>; 4] as *const TNode<Object>,
                __size: 4,
            },
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_interceptor_info(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<JSObject>,
        args_5: TNode<Object>,
        args_6: TNode<InterceptorInfo>,
    ) {
        let argc: i32 = 4;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin: &[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_js_object(args_4)),
                    implicit_cast::<Object>(args_5),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_interceptor_info(args_6)),
                ] as *const [TNode<Object>; 4] as *const TNode<Object>,
                __size: 4,
            },
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_object_object_object(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
        args_11: TNode<Object>,
        args_12: TNode<Object>,
    ) {
        let argc: i32 = 10;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin: &[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(args_4),
                    implicit_cast::<Object>(args_5),
                    implicit_cast::<Object>(args_6),
                    implicit_cast::<Object>(args_7),
                    implicit_cast::<Object>(args_8),
                    implicit_cast::<Object>(args_9),
                    implicit_cast::<Object>(args_10),
                    implicit_cast::<Object>(args_11),
                    implicit_cast::<Object>(args_12),
                ] as *const [TNode<Object>; 10] as *const TNode<Object>,
                __size: 10,
            },
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_function_id(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
        args_11: TNode<Object>,
    ) {
        let argc: i32 = 9;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin: &[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(args_4),
                    implicit_cast::<Object>(args_5),
                    implicit_cast::<Object>(args_6),
                    implicit_cast::<Object>(args_7),
                    implicit_cast::<Object>(args_8),
                    implicit_cast::<Object>(args_9),
                    implicit_cast::<Object>(args_10),
                    implicit_cast::<Object>(args_11),
                ] as *const [TNode<Object>; 9] as *const TNode<Object>,
                __size: 9,
            },
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_object_function_id_3(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
    ) {
        let argc: i32 = 8;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin: &[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(args_4),
                    implicit_cast::<Object>(args_5),
                    implicit_cast::<Object>(args_6),
                    implicit_cast::<Object>(args_7),
                    implicit_cast::<Object>(args_8),
                    implicit_cast::<Object>(args_9),
                    implicit_cast::<Object>(args_10),
                ] as *const [TNode<Object>; 8] as *const TNode<Object>,
                __size: 8,
            },
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_object_object_function_id(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
    ) {
        let argc: i32 = 7;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin: &[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(args_4),
                    implicit_cast::<Object>(args_5),
                    implicit_cast::<Object>(args_6),
                    implicit_cast::<Object>(args_7),
                    implicit_cast::<Object>(args_8),
                    implicit_cast::<Object>(args_9),
                ] as *const [TNode<Object>; 7] as *const TNode<Object>,
                __size: 7,
            },
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_object_object_object_2(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
    ) {
        let argc: i32 = 6;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin: &[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(args_4),
                    implicit_cast::<Object>(args_5),
                    implicit_cast::<Object>(args_6),
                    implicit_cast::<Object>(args_7),
                    implicit_cast::<Object>(args_8),
                ] as *const [TNode<Object>; 6] as *const TNode<Object>,
                __size: 6,
            },
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_object_object_object_3(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
    ) {
        let argc: i32 = 5;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin: &[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(args_4),
                    implicit_cast::<Object>(args_5),
                    implicit_cast::<Object>(args_6),
                    implicit_cast::<Object>(args_7),
                ] as *const [TNode<Object>; 5] as *const TNode<Object>,
                __size: 5,
            },
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_object_object_object_4(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
    ) {
        let argc: i32 = 4;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin: &[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(args_4),
                    implicit_cast::<Object>(args_5),
                    implicit_cast::<Object>(args_6),
                ] as *const [TNode<Object>; 4] as *const TNode<Object>,
                __size: 4,
            },
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_object_object(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
    ) {
        let argc: i32 = 3;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin: &[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(args_4),
                    implicit_cast::<Object>(args_5),
                ] as *const [TNode<Object>; 3] as *const TNode<Object>,
                __size: 3,
            },
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_smi(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Smi>,
    ) {
        let argc: i32 = 3;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin: &[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(args_4),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_smi(args_5)),
                ] as *const [TNode<Object>; 3] as *const TNode<Object>,
                __size: 3,
            },
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_smi_2(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<UnionHeapNumberBigInt>,
        args_6: TNode<Smi>,
    ) {
        let argc: i32 = 4;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin: &[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(args_4),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_js_any(args_5)),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_smi(args_6)),
                ] as *const [TNode<Object>; 4] as *const TNode<Object>,
                __size: 4,
            },
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_function_id_object(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
    ) {
        let argc: i32 = 2;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin: &[implicit_cast::<Object>(args), implicit_cast::<Object>(args_4)] as *const [TNode<Object>; 2]
                    as *const TNode<Object>,
                __size: 2,
            },
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_feedback_vector(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Smi>,
        args_5: TNode<FeedbackVector>,
        args_6: TNode<Object>,
        args_7: TNode<Name>,
    ) {
        let argc: i32 = 5;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin: &[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_smi(args_4)),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_feedback_vector(args_5)),
                    implicit_cast::<Object>(args_6),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_name(args_7)),
                ] as *const [TNode<Object>; 5] as *const TNode<Object>,
                __size: 5,
            },
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_object_heap_object(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<TaggedIndex>,
        args_5: TNode<HeapObject>,
        args_6: TNode<Object>,
    ) {
        let argc: i32 = 4;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin: &[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_tagged_index(args_4)),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_heap_object(args_5)),
                    implicit_cast::<Object>(args_6),
                ] as *const [TNode<Object>; 4] as *const TNode<Object>,
                __size: 4,
            },
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_heap_object_object(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<TaggedIndex>,
        args_5: TNode<HeapObject>,
        args_6: TNode<UnionHeapNumberBigInt>,
        args_7: TNode<Name>,
    ) {
        let argc: i32 = 5;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin: &[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_tagged_index(args_4)),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_heap_object(args_5)),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_js_any(args_6)),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_name(args_7)),
                ] as *const [TNode<Object>; 5] as *const TNode<Object>,
                __size: 5,
            },
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_js_any_object(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<UnionHeapNumberBigInt>,
        args_5: TNode<Object>,
        args_6: TNode<InterceptorInfo>,
        args_7: TNode<TaggedIndex>,
        args_8: TNode<HeapObject>,
    ) {
        let argc: i32 = 6;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin: &[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_js_any(args_4)),
                    implicit_cast::<Object>(args_5),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_interceptor_info(args_6)),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_tagged_index(args_7)),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_heap_object(args_8)),
                ] as *const [TNode<Object>; 6] as *const TNode<Object>,
                __size: 6,
            },
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_object_object_js_any(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<UnionHeapNumberBigInt>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
    ) {
        let argc: i32 = 4;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin: &[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_js_any(args_4)),
                    implicit_cast::<Object>(args_5),
                    implicit_cast::<Object>(args_6),
                ] as *const [TNode<Object>; 4] as *const TNode<Object>,
                __size: 4,
            },
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_object_js_any(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<UnionHeapNumberBigInt>,
        args_5: TNode<Object>,
    ) {
        let argc: i32 = 3;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin: &[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_js_any(args_4)),
                    implicit_cast::<Object>(args_5),
                ] as *const [TNode<Object>; 3] as *const TNode<Object>,
                __size: 3,
            },
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_object_function_id_2(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
    ) {
        let argc: i32 = 1;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin: &[implicit_cast::<Object>(args)] as *const [TNode<Object>; 1] as *const TNode<Object>,
                __size: 1,
            },
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_accessor_info(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<UnionHeapNumberBigInt>,
        args_4: TNode<HeapObject>,
        args_5: TNode<AccessorInfo>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
    ) {
        let argc: i32 = 5;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin: &[
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_js_any(args)),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_heap_object(args_4)),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_accessor_info(args_5)),
                    implicit_cast::<Object>(args_6),
                    implicit_cast::<Object>(args_7),
                ] as *const [TNode<Object>; 5] as *const TNode<Object>,
                __size: 5,
            },
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_object_js_any_object(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<UnionHeapNumberBigInt>,
        args_4: TNode<Object>,
        args_5: TNode<UnionHeapNumberBigInt>,
        args_6: TNode<Object>,
    ) {
        let argc: i32 = 4;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin: &[
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_js_any(args)),
                    implicit_cast::<Object>(args_4),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_js_any(args_5)),
                    implicit_cast::<Object>(args_6),
                ] as *const [TNode<Object>; 4] as *const TNode<Object>,
                __size: 4,
            },
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_heap_object_js_any(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<UnionHeapNumberBigInt>,
        args_4: TNode<Smi>,
        args_5: TNode<HeapObject>,
        args_6: TNode<JSObject>,
        args_7: TNode<Object>,
    ) {
        let argc: i32 = 5;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin: &[
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_js_any(args)),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_smi(args_4)),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_heap_object(args_5)),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_js_object(args_6)),
                    implicit_cast::<Object>(args_7),
                ] as *const [TNode<Object>; 5] as *const TNode<Object>,
                __size: 5,
            },
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_object_js_any_js_any(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<UnionHeapNumberBigInt>,
        args_4: TNode<UnionHeapNumberBigInt>,
        args_5: TNode<Object>,
        args_6: TNode<TaggedIndex>,
        args_7: TNode<HeapObject>,
    ) {
        let argc: i32 = 5;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin: &[
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_js_any(args)),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_js_any(args_4)),
                    implicit_cast::<Object>(args_5),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_tagged_index(args_6)),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_heap_object(args_7)),
                ] as *const [TNode<Object>; 5] as *const TNode<Object>,
                __size: 5,
            },
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_int32_t(
        this: *mut Self,
        function: FunctionId,
        arity: TNode<Int32T>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_5: TNode<HeapObject>,
    ) {
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin: &[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_heap_object(args_5)),
                ] as *const [TNode<Object>; 2] as *const TNode<Object>,
                __size: 2,
            },
        );
    }

    ///
    /// If context passed to call_builtin is nullptr, it won't be passed to the
    /// builtin.
    ///
    #[inline]
    pub unsafe fn call_builtin_object_object_object(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
        args_11: TNode<Object>,
        args_12: TNode<Object>,
    ) -> TNode<Object> {
        let mut old_sp = TNode::<RawPtrT>::new();
        let maybe_needs_switch =
            BuiltinLookup::is_wasm_builtin_id(Self::builtin(this)) && !BuiltinLookup::is_wasm_builtin_id(id);
        if maybe_needs_switch {
            old_sp = Self::switch_to_the_central_stack_if_needed(this);
        }
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole::<Code>(this, callable.code());
        let call = Self::call_stub_object_object_object(
            this,
            &callable.descriptor(),
            target,
            context,
            args,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
            args_11,
            args_12,
        );
        if maybe_needs_switch {
            Self::switch_from_the_central_stack(this, old_sp);
        }
        call
    }

    #[inline]
    pub unsafe fn call_builtin_object_object_object_2(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
        args_11: TNode<Object>,
    ) -> TNode<Object> {
        let mut old_sp = TNode::<RawPtrT>::new();
        let maybe_needs_switch =
            BuiltinLookup::is_wasm_builtin_id(Self::builtin(this)) && !BuiltinLookup::is_wasm_builtin_id(id);
        if maybe_needs_switch {
            old_sp = Self::switch_to_the_central_stack_if_needed(this);
        }
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole::<Code>(this, callable.code());
        let call = Self::call_stub_object_object_call_interface_descriptor(
            this,
            &callable.descriptor(),
            target,
            context,
            args,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
            args_11,
        );
        if maybe_needs_switch {
            Self::switch_from_the_central_stack(this, old_sp);
        }
        call
    }

    #[inline]
    pub unsafe fn call_builtin_object_object_builtin(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
    ) -> TNode<Object> {
        let mut old_sp = TNode::<RawPtrT>::new();
        let maybe_needs_switch =
            BuiltinLookup::is_wasm_builtin_id(Self::builtin(this)) && !BuiltinLookup::is_wasm_builtin_id(id);
        if maybe_needs_switch {
            old_sp = Self::switch_to_the_central_stack_if_needed(this);
        }
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole::<Code>(this, callable.code());
        let call = Self::call_stub_object_call_interface_descriptor(
            this,
            &callable.descriptor(),
            target,
            context,
            args,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
        );
        if maybe_needs_switch {
            Self::switch_from_the_central_stack(this, old_sp);
        }
        call
    }

    #[inline]
    pub unsafe fn call_builtin_object_builtin(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
    ) -> TNode<Object> {
        let mut old_sp = TNode::<RawPtrT>::new();
        let maybe_needs_switch =
            BuiltinLookup::is_wasm_builtin_id(Self::builtin(this)) && !BuiltinLookup::is_wasm_builtin_id(id);
        if maybe_needs_switch {
            old_sp = Self::switch_to_the_central_stack_if_needed(this);
        }
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole::<Code>(this, callable.code());
        let call = Self::call_stub_object_code(
            this,
            &callable.descriptor(),
            target,
            context,
            args,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        );
        if maybe_needs_switch {
            Self::switch_from_the_central_stack(this, old_sp);
        }
        call
    }

    #[inline]
    pub unsafe fn call_builtin_2(this: *mut Self, id: Builtin, context: TNode<Object>) -> TNode<Object> {
        let mut old_sp = TNode::<RawPtrT>::new();
        let maybe_needs_switch =
            BuiltinLookup::is_wasm_builtin_id(Self::builtin(this)) && !BuiltinLookup::is_wasm_builtin_id(id);
        if maybe_needs_switch {
            old_sp = Self::switch_to_the_central_stack_if_needed(this);
        }
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole::<Code>(this, callable.code());
        let call = Self::call_stub_2(this, &callable.descriptor(), target, context);
        if maybe_needs_switch {
            Self::switch_from_the_central_stack(this, old_sp);
        }
        call
    }

    #[inline]
    pub unsafe fn call_builtin_void(this: *mut Self, id: Builtin, context: TNode<Object>) {
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole::<Code>(this, callable.code());
        Self::call_stub_r_2(
            this,
            StubCallMode::CallCodeObject,
            &callable.descriptor(),
            TNode::<Object>::from_t_node_code(target),
            context,
        );
    }

    #[inline]
    pub unsafe fn call_builtin_void_object_object_object(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
        args_11: TNode<Object>,
        args_12: TNode<Object>,
    ) {
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole::<Code>(this, callable.code());
        Self::call_stub_r_object_object_object(
            this,
            StubCallMode::CallCodeObject,
            &callable.descriptor(),
            TNode::<Object>::from_t_node_code(target),
            context,
            args,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
            args_11,
            args_12,
        );
    }

    #[inline]
    pub unsafe fn call_builtin_void_object_object_object_2(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
        args_11: TNode<Object>,
    ) {
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole::<Code>(this, callable.code());
        Self::call_stub_r_object_object_stub_call_mode(
            this,
            StubCallMode::CallCodeObject,
            &callable.descriptor(),
            TNode::<Object>::from_t_node_code(target),
            context,
            args,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
            args_11,
        );
    }

    #[inline]
    pub unsafe fn call_builtin_void_object_object_builtin(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
    ) {
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole::<Code>(this, callable.code());
        Self::call_stub_r_object_stub_call_mode(
            this,
            StubCallMode::CallCodeObject,
            &callable.descriptor(),
            TNode::<Object>::from_t_node_code(target),
            context,
            args,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
        );
    }

    #[inline]
    pub unsafe fn call_builtin_void_object_object_object_3(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
    ) {
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole::<Code>(this, callable.code());
        Self::call_stub_r_object_call_interface_descriptor(
            this,
            StubCallMode::CallCodeObject,
            &callable.descriptor(),
            TNode::<Object>::from_t_node_code(target),
            context,
            args,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        );
    }

    #[inline]
    pub unsafe fn call_builtin_void_object_object_object_4(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
    ) {
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole::<Code>(this, callable.code());
        Self::call_stub_r_t_node_object::<Object, Object, Object, Object>(
            this,
            StubCallMode::CallCodeObject,
            &callable.descriptor(),
            TNode::<Object>::from_t_node_code(target),
            context,
            args,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        );
    }

    #[inline]
    pub unsafe fn call_builtin_void_object_object_object_5(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
    ) {
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole::<Code>(this, callable.code());
        Self::call_stub_r_t_node_t_node::<Object, Object, Object, Object, Object>(
            this,
            StubCallMode::CallCodeObject,
            &callable.descriptor(),
            TNode::<Object>::from_t_node_code(target),
            context,
            args,
            args_4,
            args_5,
            args_6,
            args_7,
        );
    }

    #[inline]
    pub unsafe fn call_builtin_void_object_builtin(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
    ) {
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole::<Code>(this, callable.code());
        Self::call_stub_r_stub_call_mode::<Object, Object, Object, Object>(
            this,
            StubCallMode::CallCodeObject,
            &callable.descriptor(),
            TNode::<Object>::from_t_node_code(target),
            context,
            args,
            args_4,
            args_5,
            args_6,
        );
    }

    #[inline]
    pub unsafe fn call_builtin_void_object_object(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
    ) {
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole::<Code>(this, callable.code());
        Self::call_stub_r_call_interface_descriptor::<Object, Object, Object>(
            this,
            StubCallMode::CallCodeObject,
            &callable.descriptor(),
            TNode::<Object>::from_t_node_code(target),
            context,
            args,
            args_4,
            args_5,
        );
    }

    #[inline]
    pub unsafe fn call_builtin_void_builtin(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
    ) {
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole::<Code>(this, callable.code());
        Self::call_stub_r::<Object, Object>(
            this,
            StubCallMode::CallCodeObject,
            &callable.descriptor(),
            TNode::<Object>::from_t_node_code(target),
            context,
            args,
            args_4,
        );
    }

    #[inline]
    pub unsafe fn call_builtin_void_object(this: *mut Self, id: Builtin, context: TNode<Object>, args: TNode<Object>) {
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole::<Code>(this, callable.code());
        Self::call_stub_r_object::<Object>(
            this,
            StubCallMode::CallCodeObject,
            &callable.descriptor(),
            TNode::<Object>::from_t_node_code(target),
            context,
            args,
        );
    }

    #[inline]
    pub unsafe fn tail_call_builtin_2(this: *mut Self, id: Builtin, context: TNode<Object>) {
        // Tail calling from a wasm builtin to a non-wasm builtin is not supported
        // because of stack switching. Use a call instead so that we switch to the
        // central stack and back if needed.
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole::<Code>(this, callable.code());
        Self::tail_call_stub_2(this, &callable.descriptor(), target, context);
    }

    #[inline]
    pub unsafe fn tail_call_builtin_object_object_object(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
        args_11: TNode<Object>,
        args_12: TNode<Object>,
    ) {
        // Tail calling from a wasm builtin to a non-wasm builtin is not supported
        // because of stack switching. Use a call instead so that we switch to the
        // central stack and back if needed.
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole::<Code>(this, callable.code());
        Self::tail_call_stub_object_object_object(
            this,
            &callable.descriptor(),
            target,
            context,
            args,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
            args_11,
            args_12,
        );
    }

    #[inline]
    pub unsafe fn tail_call_builtin_object_object_object_2(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
        args_11: TNode<Object>,
    ) {
        // Tail calling from a wasm builtin to a non-wasm builtin is not supported
        // because of stack switching. Use a call instead so that we switch to the
        // central stack and back if needed.
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole::<Code>(this, callable.code());
        Self::tail_call_stub_object_object_call_interface_descriptor(
            this,
            &callable.descriptor(),
            target,
            context,
            args,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
            args_11,
        );
    }

    #[inline]
    pub unsafe fn tail_call_builtin_object_object_builtin(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
    ) {
        // Tail calling from a wasm builtin to a non-wasm builtin is not supported
        // because of stack switching. Use a call instead so that we switch to the
        // central stack and back if needed.
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole::<Code>(this, callable.code());
        Self::tail_call_stub_object_call_interface_descriptor(
            this,
            &callable.descriptor(),
            target,
            context,
            args,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
        );
    }

    #[inline]
    pub unsafe fn tail_call_builtin_object_builtin(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
    ) {
        // Tail calling from a wasm builtin to a non-wasm builtin is not supported
        // because of stack switching. Use a call instead so that we switch to the
        // central stack and back if needed.
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole::<Code>(this, callable.code());
        Self::tail_call_stub_object_code(
            this,
            &callable.descriptor(),
            target,
            context,
            args,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        );
    }

    //
    // If context passed to call_stub is nullptr, it won't be passed to the stub.
    //

    #[inline]
    pub unsafe fn call_stub_object_object_object(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
        args_11: TNode<Object>,
        args_12: TNode<Object>,
        args_13: TNode<Object>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_stub_r_object_object_object(
                this,
                StubCallMode::CallCodeObject,
                descriptor,
                TNode::<Object>::from_t_node_code(target),
                context,
                args,
                args_5,
                args_6,
                args_7,
                args_8,
                args_9,
                args_10,
                args_11,
                args_12,
                args_13,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_stub_object_object_call_interface_descriptor(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
        args_11: TNode<Object>,
        args_12: TNode<Object>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_stub_r_object_object_stub_call_mode(
                this,
                StubCallMode::CallCodeObject,
                descriptor,
                TNode::<Object>::from_t_node_code(target),
                context,
                args,
                args_5,
                args_6,
                args_7,
                args_8,
                args_9,
                args_10,
                args_11,
                args_12,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_stub_object_call_interface_descriptor(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
        args_11: TNode<Object>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_stub_r_object_stub_call_mode(
                this,
                StubCallMode::CallCodeObject,
                descriptor,
                TNode::<Object>::from_t_node_code(target),
                context,
                args,
                args_5,
                args_6,
                args_7,
                args_8,
                args_9,
                args_10,
                args_11,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_stub_object_code(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_stub_r_object_call_interface_descriptor(
                this,
                StubCallMode::CallCodeObject,
                descriptor,
                TNode::<Object>::from_t_node_code(target),
                context,
                args,
                args_5,
                args_6,
                args_7,
                args_8,
                args_9,
                args_10,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_stub_2(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Code>,
        context: TNode<Object>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_stub_r_2(
                this,
                StubCallMode::CallCodeObject,
                descriptor,
                TNode::<Object>::from_t_node_code(target),
                context,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_builtin_pointer_object_object_object(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Smi>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
        args_11: TNode<Object>,
        args_12: TNode<Object>,
        args_13: TNode<Object>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_stub_r_object_object_object(
                this,
                StubCallMode::CallBuiltinPointer,
                descriptor,
                TNode::<Object>::from_t_node_smi(target),
                context,
                args,
                args_5,
                args_6,
                args_7,
                args_8,
                args_9,
                args_10,
                args_11,
                args_12,
                args_13,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_builtin_pointer_object_object_object_2(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Smi>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
        args_11: TNode<Object>,
        args_12: TNode<Object>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_stub_r_object_object_stub_call_mode(
                this,
                StubCallMode::CallBuiltinPointer,
                descriptor,
                TNode::<Object>::from_t_node_smi(target),
                context,
                args,
                args_5,
                args_6,
                args_7,
                args_8,
                args_9,
                args_10,
                args_11,
                args_12,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_builtin_pointer_object_object_object_3(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Smi>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
        args_11: TNode<Object>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_stub_r_object_stub_call_mode(
                this,
                StubCallMode::CallBuiltinPointer,
                descriptor,
                TNode::<Object>::from_t_node_smi(target),
                context,
                args,
                args_5,
                args_6,
                args_7,
                args_8,
                args_9,
                args_10,
                args_11,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_builtin_pointer_object_object_call_interface_descriptor(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Smi>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_stub_r_object_call_interface_descriptor(
                this,
                StubCallMode::CallBuiltinPointer,
                descriptor,
                TNode::<Object>::from_t_node_smi(target),
                context,
                args,
                args_5,
                args_6,
                args_7,
                args_8,
                args_9,
                args_10,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_builtin_pointer_object_object_smi(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Smi>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_stub_r_t_node_object::<Object, Object, Object, Object>(
                this,
                StubCallMode::CallBuiltinPointer,
                descriptor,
                TNode::<Object>::from_t_node_smi(target),
                context,
                args,
                args_5,
                args_6,
                args_7,
                args_8,
                args_9,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_builtin_pointer_object_call_interface_descriptor(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Smi>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_stub_r_t_node_t_node::<Object, Object, Object, Object, Object>(
                this,
                StubCallMode::CallBuiltinPointer,
                descriptor,
                TNode::<Object>::from_t_node_smi(target),
                context,
                args,
                args_5,
                args_6,
                args_7,
                args_8,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_builtin_pointer_object_smi(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Smi>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_stub_r_stub_call_mode::<Object, Object, Object, Object>(
                this,
                StubCallMode::CallBuiltinPointer,
                descriptor,
                TNode::<Object>::from_t_node_smi(target),
                context,
                args,
                args_5,
                args_6,
                args_7,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_builtin_pointer_call_interface_descriptor(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Smi>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_stub_r_call_interface_descriptor::<Object, Object, Object>(
                this,
                StubCallMode::CallBuiltinPointer,
                descriptor,
                TNode::<Object>::from_t_node_smi(target),
                context,
                args,
                args_5,
                args_6,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_builtin_pointer_smi(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Smi>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_5: TNode<Object>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_stub_r::<Object, Object>(
                this,
                StubCallMode::CallBuiltinPointer,
                descriptor,
                TNode::<Object>::from_t_node_smi(target),
                context,
                args,
                args_5,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_builtin_pointer_object(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Smi>,
        context: TNode<Object>,
        args: TNode<Object>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_stub_r_object::<Object>(
                this,
                StubCallMode::CallBuiltinPointer,
                descriptor,
                TNode::<Object>::from_t_node_smi(target),
                context,
                args,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_builtin_pointer(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Smi>,
        context: TNode<Object>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_stub_r_2(
                this,
                StubCallMode::CallBuiltinPointer,
                descriptor,
                TNode::<Object>::from_t_node_smi(target),
                context,
            ),
        )
    }

    #[inline]
    pub unsafe fn tail_call_stub_2(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Code>,
        context: TNode<Object>,
    ) {
        Self::tail_call_stub_impl(this, descriptor, target, context, initializer_list::<*mut Node>::new());
    }

    #[inline]
    pub unsafe fn tail_call_stub_object_object_object(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
        args_11: TNode<Object>,
        args_12: TNode<Object>,
        args_13: TNode<Object>,
    ) {
        Self::tail_call_stub_impl(
            this,
            descriptor,
            target,
            context,
            initializer_list::<*mut Node> {
                __begin: &[
                    args.to_node_ptr(),
                    args_5.to_node_ptr(),
                    args_6.to_node_ptr(),
                    args_7.to_node_ptr(),
                    args_8.to_node_ptr(),
                    args_9.to_node_ptr(),
                    args_10.to_node_ptr(),
                    args_11.to_node_ptr(),
                    args_12.to_node_ptr(),
                    args_13.to_node_ptr(),
                ] as *const [*mut Node; 10] as *const *mut Node,
                __size: 10,
            },
        );
    }

    #[inline]
    pub unsafe fn tail_call_stub_object_object_call_interface_descriptor(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
        args_11: TNode<Object>,
        args_12: TNode<Object>,
    ) {
        Self::tail_call_stub_impl(
            this,
            descriptor,
            target,
            context,
            initializer_list::<*mut Node> {
                __begin: &[
                    args.to_node_ptr(),
                    args_5.to_node_ptr(),
                    args_6.to_node_ptr(),
                    args_7.to_node_ptr(),
                    args_8.to_node_ptr(),
                    args_9.to_node_ptr(),
                    args_10.to_node_ptr(),
                    args_11.to_node_ptr(),
                    args_12.to_node_ptr(),
                ] as *const [*mut Node; 9] as *const *mut Node,
                __size: 9,
            },
        );
    }

    #[inline]
    pub unsafe fn tail_call_stub_object_call_interface_descriptor(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
        args_11: TNode<Object>,
    ) {
        Self::tail_call_stub_impl(
            this,
            descriptor,
            target,
            context,
            initializer_list::<*mut Node> {
                __begin: &[
                    args.to_node_ptr(),
                    args_5.to_node_ptr(),
                    args_6.to_node_ptr(),
                    args_7.to_node_ptr(),
                    args_8.to_node_ptr(),
                    args_9.to_node_ptr(),
                    args_10.to_node_ptr(),
                    args_11.to_node_ptr(),
                ] as *const [*mut Node; 8] as *const *mut Node,
                __size: 8,
            },
        );
    }

    #[inline]
    pub unsafe fn tail_call_stub_object_code(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
    ) {
        Self::tail_call_stub_impl(
            this,
            descriptor,
            target,
            context,
            initializer_list::<*mut Node> {
                __begin: &[
                    args.to_node_ptr(),
                    args_5.to_node_ptr(),
                    args_6.to_node_ptr(),
                    args_7.to_node_ptr(),
                    args_8.to_node_ptr(),
                    args_9.to_node_ptr(),
                    args_10.to_node_ptr(),
                ] as *const [*mut Node; 7] as *const *mut Node,
                __size: 7,
            },
        );
    }

    #[inline]
    pub unsafe fn tail_call_builtin_then_bytecode_dispatch_object(
        this: *mut Self,
        builtin: Builtin,
        context: *mut Node,
        args: TNode<UnionHeapNumberBigInt>,
        args_4: TNode<Word32T>,
        args_5: TNode<ReadOnly<Undefined>>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
    ) {
        let callable = Builtins::CallableFor(Self::isolate(this), builtin);
        let target = Self::heap_constant_no_hole::<Code>(this, callable.code());
        Self::tail_call_stub_then_bytecode_dispatch_impl(
            this,
            &callable.descriptor(),
            target.to_node_ptr(),
            context,
            initializer_list::<*mut Node> {
                __begin: &[
                    args.to_node_ptr(),
                    args_4.to_node_ptr(),
                    args_5.to_node_ptr(),
                    args_6.to_node_ptr(),
                    args_7.to_node_ptr(),
                    args_8.to_node_ptr(),
                ] as *const [*mut Node; 6] as *const *mut Node,
                __size: 6,
            },
        );
    }

    #[inline]
    pub unsafe fn tail_call_builtin_then_bytecode_dispatch_word32_t(
        this: *mut Self,
        builtin: Builtin,
        context: *mut Node,
        args: TNode<UnionHeapNumberBigInt>,
        args_4: TNode<Word32T>,
    ) {
        let callable = Builtins::CallableFor(Self::isolate(this), builtin);
        let target = Self::heap_constant_no_hole::<Code>(this, callable.code());
        Self::tail_call_stub_then_bytecode_dispatch_impl(
            this,
            &callable.descriptor(),
            target.to_node_ptr(),
            context,
            initializer_list::<*mut Node> {
                __begin: &[args.to_node_ptr(), args_4.to_node_ptr()] as *const [*mut Node; 2] as *const *mut Node,
                __size: 2,
            },
        );
    }

    /// A specialized version of call_builtin for builtins with JS linkage.
    /// This for example takes care of computing and supplying the argument count.
    #[inline]
    pub unsafe fn call_js_builtin(
        this: *mut Self,
        builtin: Builtin,
        context: TNode<Context>,
        function: TNode<Object>,
        new_target: optional<TNode<Object>>,
        receiver: TNode<Object>,
        args: TNode<Object>,
    ) -> TNode<Object> {
        // The receiver is also passed on the stack so needs to be included.
        // Unimplemented. Add code for switching to the central stack here if
        // needed. See {call_builtin} for example.
        let callable = Builtins::CallableFor(Self::isolate(this), builtin);
        let argc = js_parameter_count(1);
        let arity = Self::int32_constant(this, argc);
        let dispatch_handle = Self::unchecked_cast_t_node::<Uint32T, JSDispatchHandleT>(
            this,
            Self::uint32_constant(
                this,
                *StrongAlias::<JSDispatchHandleAliasTag, u32>::value_const(INVALID_DISPATCH_HANDLE_STATIC.p()),
            ),
        );
        let target = Self::heap_constant_no_hole::<Code>(this, callable.code());
        <CodeAssemblerCheckedNode<Object, false>>::to_object_t_node(&mut Self::cast(
            this,
            Self::call_js_stub_impl(
                this,
                &callable.descriptor(),
                TNode::<Object>::from_t_node_code(target),
                TNode::<Object>::from_t_node_context(context),
                function,
                new_target,
                arity,
                optional::<TNode<JSDispatchHandleT>>::from_v_ref(dispatch_handle),
                initializer_list::<*mut Node> {
                    __begin: &[receiver.to_node_ptr(), args.to_node_ptr()] as *const [*mut Node; 2] as *const *mut Node,
                    __size: 2,
                },
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    /// LINT.IfChange
    /// Call the given JavaScript callable through one of the JS Call builtins.
    #[inline]
    pub unsafe fn call_js_js_any(
        this: *mut Self,
        builtin: Builtin,
        context: TNode<Context>,
        function: TNode<Object>,
        receiver: TNode<UnionHeapNumberBigInt>,
    ) -> TNode<UnionHeapNumberBigInt> {
        // Unimplemented. Add code for switching to the central stack here if
        // needed. See {call_builtin} for example.
        let callable = Builtins::CallableFor(Self::isolate(this), builtin);
        let argc = js_parameter_count(0);
        let arity = Self::int32_constant(this, argc);
        let target = Self::heap_constant_no_hole::<Code>(this, callable.code());
        <CodeAssemblerCheckedNode<Object, false>>::to_js_any_t_node(&mut Self::cast(
            this,
            Self::call_js_stub_impl(
                this,
                &callable.descriptor(),
                TNode::<Object>::from_t_node_code(target),
                TNode::<Object>::from_t_node_context(context),
                function,
                optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
                arity,
                optional::<TNode<JSDispatchHandleT>>::from_nullopt_t(NULLOPT),
                initializer_list::<*mut Node> {
                    __begin: &[receiver.to_node_ptr()] as *const [*mut Node; 1] as *const *mut Node,
                    __size: 1,
                },
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    // LINT.ThenChange(/src/codegen/turboshaft-builtins-assembler-inl.h)

    /// Construct the given JavaScript callable through a JS Construct builtin.
    #[inline]
    pub unsafe fn construct_js_js_any(
        this: *mut Self,
        builtin: Builtin,
        context: TNode<Context>,
        function: TNode<Object>,
        new_target: TNode<UnionHeapNumberBigInt>,
    ) -> TNode<UnionHeapNumberBigInt> {
        // Consider creating a Builtins::IsAnyConstruct if we ever expect other
        // Construct builtins here.
        let callable = Builtins::CallableFor(Self::isolate(this), builtin);
        let argc = js_parameter_count(0);
        let arity = Self::int32_constant(this, argc);
        let receiver = <CodeAssemblerCheckedNode<Object, true>>::to_js_any_t_node(&mut Self::cast_t_node::<Object>(
            this,
            Self::load_root(this, RootIndex::UndefinedValue),
            rt::EMPTY.as_ptr(),
        ));
        let target = Self::heap_constant_no_hole::<Code>(this, callable.code());
        <CodeAssemblerCheckedNode<Object, false>>::to_js_any_t_node(&mut Self::cast(
            this,
            Self::call_js_stub_impl(
                this,
                &callable.descriptor(),
                TNode::<Object>::from_t_node_code(target),
                TNode::<Object>::from_t_node_context(context),
                function,
                optional::<TNode<Object>>::from_v_6::<TNode<UnionHeapNumberBigInt>, UnionHeapNumberBigInt>(new_target),
                arity,
                optional::<TNode<JSDispatchHandleT>>::from_nullopt_t(NULLOPT),
                initializer_list::<*mut Node> {
                    __begin: &[receiver.to_node_ptr()] as *const [*mut Node; 1] as *const *mut Node,
                    __size: 1,
                },
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn construct_js_builtin(
        this: *mut Self,
        builtin: Builtin,
        context: TNode<Context>,
        function: TNode<Object>,
        new_target: TNode<UnionHeapNumberBigInt>,
        args: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
    ) -> TNode<UnionHeapNumberBigInt> {
        // Consider creating a Builtins::IsAnyConstruct if we ever expect other
        // Construct builtins here.
        let callable = Builtins::CallableFor(Self::isolate(this), builtin);
        let argc = js_parameter_count(3);
        let arity = Self::int32_constant(this, argc);
        let receiver = <CodeAssemblerCheckedNode<Object, true>>::to_js_any_t_node(&mut Self::cast_t_node::<Object>(
            this,
            Self::load_root(this, RootIndex::UndefinedValue),
            rt::EMPTY.as_ptr(),
        ));
        let target = Self::heap_constant_no_hole::<Code>(this, callable.code());
        <CodeAssemblerCheckedNode<Object, false>>::to_js_any_t_node(&mut Self::cast(
            this,
            Self::call_js_stub_impl(
                this,
                &callable.descriptor(),
                TNode::<Object>::from_t_node_code(target),
                TNode::<Object>::from_t_node_context(context),
                function,
                optional::<TNode<Object>>::from_v_6::<TNode<UnionHeapNumberBigInt>, UnionHeapNumberBigInt>(new_target),
                arity,
                optional::<TNode<JSDispatchHandleT>>::from_nullopt_t(NULLOPT),
                initializer_list::<*mut Node> {
                    __begin: &[receiver.to_node_ptr(), args.to_node_ptr(), args_6.to_node_ptr(), args_7.to_node_ptr()]
                        as *const [*mut Node; 4] as *const *mut Node,
                    __size: 4,
                },
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn construct_js_context(
        this: *mut Self,
        builtin: Builtin,
        context: TNode<Context>,
        function: TNode<Object>,
        new_target: TNode<UnionHeapNumberBigInt>,
        args: TNode<Object>,
        args_6: TNode<Object>,
    ) -> TNode<UnionHeapNumberBigInt> {
        // Consider creating a Builtins::IsAnyConstruct if we ever expect other
        // Construct builtins here.
        let callable = Builtins::CallableFor(Self::isolate(this), builtin);
        let argc = js_parameter_count(2);
        let arity = Self::int32_constant(this, argc);
        let receiver = <CodeAssemblerCheckedNode<Object, true>>::to_js_any_t_node(&mut Self::cast_t_node::<Object>(
            this,
            Self::load_root(this, RootIndex::UndefinedValue),
            rt::EMPTY.as_ptr(),
        ));
        let target = Self::heap_constant_no_hole::<Code>(this, callable.code());
        <CodeAssemblerCheckedNode<Object, false>>::to_js_any_t_node(&mut Self::cast(
            this,
            Self::call_js_stub_impl(
                this,
                &callable.descriptor(),
                TNode::<Object>::from_t_node_code(target),
                TNode::<Object>::from_t_node_context(context),
                function,
                optional::<TNode<Object>>::from_v_6::<TNode<UnionHeapNumberBigInt>, UnionHeapNumberBigInt>(new_target),
                arity,
                optional::<TNode<JSDispatchHandleT>>::from_nullopt_t(NULLOPT),
                initializer_list::<*mut Node> {
                    __begin: &[receiver.to_node_ptr(), args.to_node_ptr(), args_6.to_node_ptr()]
                        as *const [*mut Node; 3] as *const *mut Node,
                    __size: 3,
                },
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn construct_js_object(
        this: *mut Self,
        builtin: Builtin,
        context: TNode<Context>,
        function: TNode<Object>,
        new_target: TNode<UnionHeapNumberBigInt>,
        args: TNode<Object>,
    ) -> TNode<UnionHeapNumberBigInt> {
        // Consider creating a Builtins::IsAnyConstruct if we ever expect other
        // Construct builtins here.
        let callable = Builtins::CallableFor(Self::isolate(this), builtin);
        let argc = js_parameter_count(1);
        let arity = Self::int32_constant(this, argc);
        let receiver = <CodeAssemblerCheckedNode<Object, true>>::to_js_any_t_node(&mut Self::cast_t_node::<Object>(
            this,
            Self::load_root(this, RootIndex::UndefinedValue),
            rt::EMPTY.as_ptr(),
        ));
        let target = Self::heap_constant_no_hole::<Code>(this, callable.code());
        <CodeAssemblerCheckedNode<Object, false>>::to_js_any_t_node(&mut Self::cast(
            this,
            Self::call_js_stub_impl(
                this,
                &callable.descriptor(),
                TNode::<Object>::from_t_node_code(target),
                TNode::<Object>::from_t_node_context(context),
                function,
                optional::<TNode<Object>>::from_v_6::<TNode<UnionHeapNumberBigInt>, UnionHeapNumberBigInt>(new_target),
                arity,
                optional::<TNode<JSDispatchHandleT>>::from_nullopt_t(NULLOPT),
                initializer_list::<*mut Node> {
                    __begin: &[receiver.to_node_ptr(), args.to_node_ptr()] as *const [*mut Node; 2] as *const *mut Node,
                    __size: 2,
                },
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    /// Call to a C function.
    #[inline]
    pub unsafe fn call_c_function_2(
        this: *mut Self,
        function: *mut Node,
        return_type: optional<MachineType>,
    ) -> *mut Node {
        Self::call_c_function_with_args(this, function, return_type, InitializerListMachineType::new())
    }

    /// Call to a C function without a function discriptor on AIX.
    #[inline]
    pub unsafe fn call_c_function_without_function_descriptor_machine_type(
        this: *mut Self,
        function: *mut Node,
        return_type: MachineType,
        cargs: PairMachineTypeString,
        cargs_4: PairMachineTypeInt32T,
        cargs_5: PairMachineTypeRawPtrT,
        cargs_6: PairMachineTypeRawPtrT,
        cargs_7: PairMachineTypeRawPtrT,
        cargs_8: PairMachineTypeInt32T,
        cargs_9: PairMachineTypeInt32T,
        cargs_10: PairMachineTypeExternalReference,
        cargs_11: PairMachineTypeIrRegExpData,
    ) -> *mut Node {
        Self::call_c_function_without_function_descriptor(
            this,
            function,
            return_type,
            InitializerListMachineType {
                __begin: &[
                    pair::<MachineType, *mut Node>::from_pair_t_node::<String>(cargs),
                    pair::<MachineType, *mut Node>::from_pair_t_node::<Int32T>(cargs_4),
                    pair::<MachineType, *mut Node>::from_pair_t_node::<RawPtrT>(cargs_5),
                    pair::<MachineType, *mut Node>::from_pair_t_node::<RawPtrT>(cargs_6),
                    pair::<MachineType, *mut Node>::from_pair_t_node::<RawPtrT>(cargs_7),
                    pair::<MachineType, *mut Node>::from_pair_t_node::<Int32T>(cargs_8),
                    pair::<MachineType, *mut Node>::from_pair_t_node::<Int32T>(cargs_9),
                    pair::<MachineType, *mut Node>::from_pair_t_node::<ExternalReference>(cargs_10),
                    pair::<MachineType, *mut Node>::from_pair_t_node::<IrRegExpData>(cargs_11),
                ] as *const [pair<MachineType, *mut Node>; 9]
                    as *const pair<MachineType, *mut Node>,
                __size: 9,
            },
        )
    }

    /// Call to a C function, while saving/restoring caller registers.
    #[inline]
    pub unsafe fn call_c_function_with_caller_saved_registers_machine_type_node(
        this: *mut Self,
        function: *mut Node,
        return_type: MachineType,
        mode: SaveFPRegsMode,
        cargs: PairMachineTypeIntPtrT,
        cargs_5: PairMachineTypeIntPtrT,
    ) -> *mut Node {
        Self::call_c_function_with_caller_saved_registers(
            this,
            function,
            return_type,
            mode,
            InitializerListMachineType {
                __begin: &[
                    pair::<MachineType, *mut Node>::from_pair_t_node::<IntPtrT>(cargs),
                    pair::<MachineType, *mut Node>::from_pair_t_node::<IntPtrT>(cargs_5),
                ] as *const [pair<MachineType, *mut Node>; 2]
                    as *const pair<MachineType, *mut Node>,
                __size: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn call_stub_r_2(
        this: *mut Self,
        call_mode: StubCallMode,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Object>,
        context: TNode<Object>,
    ) -> *mut Node {
        Self::call_stub_r_impl(this, call_mode, descriptor, target, context, initializer_list::<*mut Node>::new())
    }

    #[inline]
    pub unsafe fn call_stub_r_object_object_object(
        this: *mut Self,
        call_mode: StubCallMode,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Object>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
        args_11: TNode<Object>,
        args_12: TNode<Object>,
        args_13: TNode<Object>,
        args_14: TNode<Object>,
    ) -> *mut Node {
        Self::call_stub_r_impl(
            this,
            call_mode,
            descriptor,
            target,
            context,
            initializer_list::<*mut Node> {
                __begin: &[
                    args.to_node_ptr(),
                    args_6.to_node_ptr(),
                    args_7.to_node_ptr(),
                    args_8.to_node_ptr(),
                    args_9.to_node_ptr(),
                    args_10.to_node_ptr(),
                    args_11.to_node_ptr(),
                    args_12.to_node_ptr(),
                    args_13.to_node_ptr(),
                    args_14.to_node_ptr(),
                ] as *const [*mut Node; 10] as *const *mut Node,
                __size: 10,
            },
        )
    }

    #[inline]
    pub unsafe fn call_stub_r_object_object_stub_call_mode(
        this: *mut Self,
        call_mode: StubCallMode,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Object>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
        args_11: TNode<Object>,
        args_12: TNode<Object>,
        args_13: TNode<Object>,
    ) -> *mut Node {
        Self::call_stub_r_impl(
            this,
            call_mode,
            descriptor,
            target,
            context,
            initializer_list::<*mut Node> {
                __begin: &[
                    args.to_node_ptr(),
                    args_6.to_node_ptr(),
                    args_7.to_node_ptr(),
                    args_8.to_node_ptr(),
                    args_9.to_node_ptr(),
                    args_10.to_node_ptr(),
                    args_11.to_node_ptr(),
                    args_12.to_node_ptr(),
                    args_13.to_node_ptr(),
                ] as *const [*mut Node; 9] as *const *mut Node,
                __size: 9,
            },
        )
    }

    #[inline]
    pub unsafe fn call_stub_r_object_stub_call_mode(
        this: *mut Self,
        call_mode: StubCallMode,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Object>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
        args_11: TNode<Object>,
        args_12: TNode<Object>,
    ) -> *mut Node {
        Self::call_stub_r_impl(
            this,
            call_mode,
            descriptor,
            target,
            context,
            initializer_list::<*mut Node> {
                __begin: &[
                    args.to_node_ptr(),
                    args_6.to_node_ptr(),
                    args_7.to_node_ptr(),
                    args_8.to_node_ptr(),
                    args_9.to_node_ptr(),
                    args_10.to_node_ptr(),
                    args_11.to_node_ptr(),
                    args_12.to_node_ptr(),
                ] as *const [*mut Node; 8] as *const *mut Node,
                __size: 8,
            },
        )
    }

    #[inline]
    pub unsafe fn call_stub_r_object_call_interface_descriptor(
        this: *mut Self,
        call_mode: StubCallMode,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Object>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
        args_11: TNode<Object>,
    ) -> *mut Node {
        Self::call_stub_r_impl(
            this,
            call_mode,
            descriptor,
            target,
            context,
            initializer_list::<*mut Node> {
                __begin: &[
                    args.to_node_ptr(),
                    args_6.to_node_ptr(),
                    args_7.to_node_ptr(),
                    args_8.to_node_ptr(),
                    args_9.to_node_ptr(),
                    args_10.to_node_ptr(),
                    args_11.to_node_ptr(),
                ] as *const [*mut Node; 7] as *const *mut Node,
                __size: 7,
            },
        )
    }
}

impl TypedCodeAssemblerVariable<Object> {
    #[inline]
    pub unsafe fn assign_object(this: *mut Self, variable: *const Self) {
        CodeAssemblerVariable::bind(this as *mut CodeAssemblerVariable, Self::value(variable).to_node_ptr());
    }
}
