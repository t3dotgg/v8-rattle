// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/code-assembler.h

use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::sstream::{ostringstream, stringstream};
use crate::lib::string::string;
use crate::lib::utility::pair;
use crate::src::base::macros::{Use, implicit_cast, use_};
use crate::src::base::strong_alias::JSDispatchHandle;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::CallInterfaceDescriptor;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{
    Float16RawBitsT, Float32T, Float64T, Int16T, Int32T, Int8T, IntPtrT, JSDispatchHandleT, MachineTypeOf,
    MachineTypeOfHeapObject, MachineTypeOfObject, MachineTypeOfSmi, RawPtrT, Simd128T, TNode, TNodeBigInt,
    TNodeFixedArrayBase, TNodeJSReceiverTuple2, Uint16T, Uint32T, Uint64T, Uint8T, UintPtrT, Word32T, WordT,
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
    CodeAssembler, CodeAssemblerCheckedNode, CodeAssemblerCheckedNodeSmi, CodeAssemblerVariable,
    MessageWithSourceLocation, TypedCodeAssemblerVariable,
};
use crate::src::compiler::node::Node;
use crate::src::flags::flags::FlagValues;
use crate::src::ic::handler_configuration::{LoadHandler, StoreHandler};
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::api_callbacks::{AccessCheckInfo, AccessorInfo, InterceptorInfo};
use crate::src::objects::arguments::JSArgumentsObject;
use crate::src::objects::bytecode_array::{BytecodeArray, BytecodeWrapper};
use crate::src::objects::cell::Cell;
use crate::src::objects::code::{Code, CodeWrapper};
use crate::src::objects::contexts::{Context, ContextField, NativeContext, ScriptContextTable};
use crate::src::objects::data_handler::DataHandler;
use crate::src::objects::debug_objects::{BreakPoint, CoverageInfo, StackTraceInfo};
use crate::src::objects::descriptor_array::{DescriptorArray, EnumCache};
use crate::src::objects::dictionary::SimpleNameDictionary;
use crate::src::objects::elements_kind::{ElementsKind, print_elements_kind};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::{ClosureFeedbackCellArray, FeedbackMetadata, FeedbackSlotKind, FeedbackVector};
use crate::src::objects::fixed_array::{
    ArrayList, FixedArray, TrustedFixedArray, WeakArrayList, WeakFixedArray, WeakHomomorphicFixedArray,
};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::{ByteArray, FixedDoubleArray};
use crate::src::objects::foreign::Foreign;
use crate::src::objects::hash_table::{EphemeronHashTable, ObjectHashTable};
use crate::src::objects::heap_number::{HeapNumber, UninitializedHeapNumber};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::TheHole;
use crate::src::objects::js_array::{JSArray, JSArrayIterator};
use crate::src::objects::js_array_buffer::JSArrayBuffer;
use crate::src::objects::js_collection::{
    JSMap, JSMapIterator, JSSet, JSSetIterator, JSWeakCollection, JSWeakMap, JSWeakSet,
};
use crate::src::objects::js_function::{JSBoundFunction, JSFunction, JSFunctionWithPrototype, JSWrappedFunction};
use crate::src::objects::js_generator::{
    AsyncGeneratorRequest, JSAsyncFunctionObject, JSAsyncGeneratorObject, JSGeneratorObject, ResumeMode,
};
use crate::src::objects::js_list_format::JSListFormat;
use crate::src::objects::js_objects::{
    JSAsyncFromSyncIterator, JSDate, JSGlobalObject, JSMessageObject, JSObject, JSPrimitiveWrapper, JSReceiver,
};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::js_proxy::{AccessKind, JSProxy};
use crate::src::objects::js_regexp::{
    AtomRegExpData, IrRegExpData, JSRegExp, JSRegExpFlag, RegExpData, RegExpDataType, RegExpDataWrapper,
};
use crate::src::objects::js_weak_refs::{JSFinalizationRegistry, WeakCell};
use crate::src::objects::literal_objects::{
    ArrayBoilerplateDescription, ObjectBoilerplateDescription, PrototypeSharedClosureInfo, RegExpBoilerplateDescription,
};
use crate::src::objects::managed::CppGCManagedBase;
use crate::src::objects::map::Map;
use crate::src::objects::megadom_handler::MegaDomHandler;
use crate::src::objects::microtask::{AsyncResumeTaskKind, Microtask};
use crate::src::objects::module::{JSModuleNamespace, Module};
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::number_string_cache::{DoubleStringCache, SmiStringCache};
use crate::src::objects::objects::{Object, OnNonExistent};
use crate::src::objects::oddball::{Boolean, Null, Oddball, Undefined};
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashSet, OrderedNameDictionary};
use crate::src::objects::promise::{PromiseCapability, PromiseReaction};
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::{PreparseData, SharedFunctionInfo};
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::string::{ExternalString, InternalizedString, String};
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::tagged_index::TaggedIndex;
use crate::src::objects::templates::{FunctionTemplateInfo, FunctionTemplateRareData, ObjectTemplateInfo};
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::turbofan_types::TurbofanType;
use crate::src::objects::union::{
    HeapObjectReference, JSAny, JSAnyNotSmi, JSAnyOrSharedFunctionInfo, JSObjectOrUndefined, MaybeObject, Number,
    Union, Union3, UnionHeapNumberFixedArray, UnionHeapNumberFunctionTemplateInfo, UnionJSObject,
    UnionJSProxyUndefined, UnionJSReceiverSmi, UnionJSReceiverSourceTextModule, UnionJSReceiverString,
    UnionStringArrayList, UnionStringTheHole,
};
use crate::src::roots::roots::RootIndex;
use crate::src::runtime::runtime::FunctionId;
use crate::src::wasm::wasm_builtin_list::BuiltinLookup;
use crate::src::wasm::wasm_objects::{
    WasmCustomMap, WasmCustomMapWrapper, WasmExportedFunctionData, WasmFuncRef, WasmImportData, WasmInternalFunction,
    WasmModuleObject, WasmStackObject, WasmStruct, WasmTrustedInstanceData,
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
    pub unsafe fn to_access_check_info_union_t_node(this: *mut Self) -> TNode<Union<AccessCheckInfo, Undefined>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_array_list_union_t_node(this: *mut Self) -> TNode<Union<ArrayList, Undefined>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_async_generator_request_union_t_node(
        this: *mut Self,
    ) -> TNode<Union<AsyncGeneratorRequest, Undefined>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_bigint_union_t_node(this: *mut Self) -> TNode<UnionHeapNumberFixedArray> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_bigint_union_t_node_2(this: *mut Self) -> TNode<UnionHeapNumberFunctionTemplateInfo> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_bigint_union_t_node_3(this: *mut Self) -> TNode<UnionJSReceiverSmi> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_bigint_union_t_node_4(this: *mut Self) -> TNode<UnionJSReceiverSourceTextModule> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_bigint_union_t_node_5(this: *mut Self) -> TNode<UnionJSReceiverString> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_bigint_union_t_node_6(this: *mut Self) -> TNodeBigInt {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeBigInt::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_break_point_union_t_node(this: *mut Self) -> TNode<Union3<BreakPoint, FixedArray, Undefined>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_byte_array_union_t_node(this: *mut Self) -> TNode<Union<ByteArray, FixedArray>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_byte_array_union_t_node_2(this: *mut Self) -> TNode<Union<ByteArray, Smi>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_cell_union_t_node(this: *mut Self) -> TNode<Union<Cell, Smi>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_cell_union_t_node_2(this: *mut Self) -> TNode<Union<Cell, Undefined>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_closure_feedback_cell_array_union_t_node(
        this: *mut Self,
    ) -> TNode<Union3<ClosureFeedbackCellArray, FeedbackVector, Undefined>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_code_union_t_node(this: *mut Self) -> TNode<Union<Code, Smi>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_coverage_info_union_t_node(this: *mut Self) -> TNode<Union<CoverageInfo, Undefined>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_cpp_gc_managed_base_union_t_node(this: *mut Self) -> TNode<Union<CppGCManagedBase, Smi>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_descriptor_array_union_t_node(this: *mut Self) -> TNode<Union<DescriptorArray, WasmStruct>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_feedback_metadata_union_t_node(
        this: *mut Self,
    ) -> TNode<Union3<FeedbackMetadata, ScopeInfo, TheHole>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_fixed_array_union_t_node(
        this: *mut Self,
    ) -> TNode<Union3<FixedArray, SharedFunctionInfo, Undefined>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_fixed_array_union_t_node_2(this: *mut Self) -> TNode<Union3<FixedArray, Smi, Undefined>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_fixed_array_union_t_node_3(this: *mut Self) -> TNode<Union<FixedArray, Smi>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_fixed_array_union_t_node_4(this: *mut Self) -> TNode<Union<FixedArray, Undefined>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_fixed_array_base_union_t_node(this: *mut Self) -> TNodeFixedArrayBase {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeFixedArrayBase::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_fixed_double_array_union_t_node(this: *mut Self) -> TNode<Union<FixedDoubleArray, Undefined>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_foreign_union_t_node(this: *mut Self) -> TNode<Union3<Foreign, Smi, Undefined>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_function_template_info_union_t_node(
        this: *mut Self,
    ) -> TNode<Union<FunctionTemplateInfo, Undefined>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_function_template_rare_data_union_t_node(
        this: *mut Self,
    ) -> TNode<Union<FunctionTemplateRareData, Undefined>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_heap_number_union_t_node(this: *mut Self) -> TNode<Union<HeapNumber, Smi>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_interceptor_info_union_t_node(this: *mut Self) -> TNode<Union3<InterceptorInfo, Smi, Undefined>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_interceptor_info_union_t_node_2(this: *mut Self) -> TNode<Union<InterceptorInfo, Undefined>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_array_buffer_union_t_node(this: *mut Self) -> TNode<Union<JSArrayBuffer, Undefined>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_bound_function_union_t_node(this: *mut Self) -> TNode<UnionJSObject> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_bound_function_union_t_node_2(this: *mut Self) -> TNode<UnionJSProxyUndefined> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_finalization_registry_union_t_node(
        this: *mut Self,
    ) -> TNode<Union<JSFinalizationRegistry, Undefined>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_function_union_t_node(
        this: *mut Self,
    ) -> TNode<Union3<JSFunction, JSGeneratorObject, SharedFunctionInfo>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_function_union_t_node_2(this: *mut Self) -> TNode<Union<JSFunction, Smi>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_function_union_t_node_3(this: *mut Self) -> TNode<Union<JSFunction, Undefined>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_module_namespace_union_t_node(this: *mut Self) -> TNode<Union<JSModuleNamespace, Undefined>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_object_union_t_node(this: *mut Self) -> TNode<Union<JSObject, TheHole>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_object_or_undefined_t_node(this: *mut Self) -> TNode<JSObjectOrUndefined> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_promise_union_t_node(
        this: *mut Self,
    ) -> TNode<Union3<JSPromise, PromiseCapability, Undefined>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_promise_union_t_node_2(this: *mut Self) -> TNode<Union<JSPromise, Undefined>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_proxy_union_t_node(this: *mut Self) -> TNode<Union<JSProxy, Null>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_receiver_union_t_node(this: *mut Self) -> TNode<Union3<JSReceiver, Symbol, Undefined>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_receiver_union_t_node_2(this: *mut Self) -> TNode<Union<JSReceiver, Undefined>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_load_handler_union_t_node(this: *mut Self) -> TNode<Union<LoadHandler, Smi>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_map_union_t_node(this: *mut Self) -> TNode<Union<Map, WeakArrayList>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_name_union_t_node(this: *mut Self) -> TNode<Union<Name, Undefined>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_null_union_t_node(this: *mut Self) -> TNode<Union<Null, WasmCustomMapWrapper>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_object_template_info_union_t_node(this: *mut Self) -> TNode<Union<ObjectTemplateInfo, Undefined>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_promise_reaction_union_t_node(this: *mut Self) -> TNode<Union<PromiseReaction, Smi>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_prototype_shared_closure_info_union_t_node(
        this: *mut Self,
    ) -> TNode<Union<PrototypeSharedClosureInfo, Undefined>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_scope_info_union_t_node(this: *mut Self) -> TNode<Union3<ScopeInfo, Smi, String>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_scope_info_union_t_node_2(this: *mut Self) -> TNode<Union<ScopeInfo, Undefined>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_script_union_t_node(this: *mut Self) -> TNode<Union<Script, SharedFunctionInfo>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_script_union_t_node_2(this: *mut Self) -> TNode<Union<Script, Undefined>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_shared_function_info_union_t_node(this: *mut Self) -> TNode<Union<SharedFunctionInfo, Smi>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_shared_function_info_union_t_node_2(
        this: *mut Self,
    ) -> TNode<Union<SharedFunctionInfo, Undefined>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_smi_union_t_node(this: *mut Self) -> TNode<Union<Smi, TheHole>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_smi_union_t_node_2(this: *mut Self) -> TNode<Union<Smi, Undefined>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_smi_union_t_node_3(this: *mut Self) -> TNode<Union<Smi, WeakArrayList>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_source_text_module_union_t_node(this: *mut Self) -> TNode<Union<SourceTextModule, TheHole>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_stack_trace_info_union_t_node(this: *mut Self) -> TNode<Union<StackTraceInfo, TheHole>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_string_union_t_node(this: *mut Self) -> TNode<Union<String, Undefined>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_undefined_union_t_node(this: *mut Self) -> TNode<Union<Undefined, WeakArrayList>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_undefined_union_t_node_2(this: *mut Self) -> TNode<Union<Undefined, WeakCell>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_weak_array_list_union_t_node(this: *mut Self) -> TNode<Union<WeakArrayList, WeakFixedArray>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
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

impl CodeAssemblerCheckedNode<Object, false, true> {
    #[inline]
    pub unsafe fn to_smi_union_t_node(this: *mut Self) -> TNode<Union<Smi, TrustedFixedArray>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_wasm_import_data_union_t_node(
        this: *mut Self,
    ) -> TNode<Union<WasmImportData, WasmTrustedInstanceData>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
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
    pub unsafe fn to_heap_number_union_t_node(this: *mut Self) -> TNode<Union<HeapNumber, UninitializedHeapNumber>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_receiver_union_t_node(this: *mut Self) -> TNodeJSReceiverTuple2 {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNodeJSReceiverTuple2::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_null_union_t_node(this: *mut Self) -> TNode<Union<Null, JSReceiver>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_smi_union_t_node(this: *mut Self) -> TNode<UnionStringArrayList> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_js_any_or_shared_function_info_t_node(this: *mut Self) -> TNode<JSAnyOrSharedFunctionInfo> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_smi_union_t_node_2(this: *mut Self) -> TNode<UnionStringTheHole> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_the_hole_union_t_node(this: *mut Self) -> TNode<Union<TheHole, JSMessageObject>> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }
}

impl CodeAssemblerCheckedNode<Object, true, true> {
    #[inline]
    pub unsafe fn to_trusted_object_t_node(this: *mut Self) -> TNode<TrustedObject> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }
}

impl CodeAssemblerCheckedNode<RegExpData, true, true> {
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

impl CodeAssemblerCheckedNode<TrustedObject, true, true> {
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

impl CodeAssemblerCheckedNode<JSAny, true> {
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

impl CodeAssemblerCheckedNode<MaybeObject, true> {
    #[inline]
    pub unsafe fn to_mega_dom_handler_t_node(this: *mut Self) -> TNode<MegaDomHandler> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast((*this).node)
    }

    #[inline]
    pub unsafe fn to_heap_object_reference_t_node(this: *mut Self) -> TNode<HeapObjectReference> {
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
        CodeAssemblerCheckedNode::<RegExpData, true, true>::to_atom_regexp_data_t_node(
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
        CodeAssemblerCheckedNode::<Object, true, true>::to_bytecode_array_t_node(&mut Self::trusted_cast_impl_t_node::<
            Object,
        >(this, value, location))
    }

    #[inline]
    pub unsafe fn trusted_cast_ir_regexp_data(
        this: *mut Self,
        value: TNode<RegExpData>,
        legitimation: *const i8,
        location: *const i8,
    ) -> TNode<IrRegExpData> {
        CodeAssemblerCheckedNode::<RegExpData, true, true>::to_ir_regexp_data_t_node(
            &mut Self::trusted_cast_impl_t_node::<RegExpData>(this, value, location),
        )
    }

    #[inline]
    pub unsafe fn trusted_cast_regexp_data(
        this: *mut Self,
        value: TNode<TrustedObject>,
        legitimation: *const i8,
        location: *const i8,
    ) -> TNode<RegExpData> {
        CodeAssemblerCheckedNode::<TrustedObject, true, true>::to_regexp_data_t_node(
            &mut Self::trusted_cast_impl_t_node::<TrustedObject>(this, value, location),
        )
    }

    #[inline]
    pub unsafe fn trusted_cast_trusted_fixed_array(
        this: *mut Self,
        value: TNode<Union<Smi, TrustedFixedArray>>,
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
        CodeAssemblerCheckedNode::<Object, true, true>::to_trusted_object_t_node(&mut Self::trusted_cast_impl_t_node::<
            Object,
        >(this, value, location))
    }

    #[inline]
    pub unsafe fn trusted_cast_wasm_exported_function_data(
        this: *mut Self,
        value: TNode<TrustedObject>,
        legitimation: *const i8,
        location: *const i8,
    ) -> TNode<WasmExportedFunctionData> {
        CodeAssemblerCheckedNode::<TrustedObject, true, true>::to_wasm_exported_function_data_t_node(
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
        CodeAssemblerCheckedNode::<TrustedObject, true, true>::to_wasm_internal_function_t_node(
            &mut Self::trusted_cast_impl_t_node::<TrustedObject>(this, value, location),
        )
    }

    #[inline]
    pub unsafe fn trusted_cast_node_bytecode_array(
        this: *mut Self,
        value: *mut Node,
        legitimation: *const i8,
        location: *const i8,
    ) -> TNode<BytecodeArray> {
        CodeAssemblerCheckedNode::<Object, false, true>::to_bytecode_array_t_node(&mut Self::trusted_cast_impl(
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
        CodeAssemblerCheckedNode::<Object, false, true>::to_code_t_node(&mut Self::trusted_cast_impl(
            this, value, location,
        ))
    }

    #[inline]
    pub unsafe fn trusted_cast_node_smi(
        this: *mut Self,
        value: *mut Node,
        legitimation: *const i8,
        location: *const i8,
    ) -> TNode<Smi> {
        CodeAssemblerCheckedNode::<Object, false, true>::to_smi_t_node(&mut Self::trusted_cast_impl(
            this, value, location,
        ))
    }

    #[inline]
    pub unsafe fn trusted_cast_node_trusted_fixed_array(
        this: *mut Self,
        value: *mut Node,
        legitimation: *const i8,
        location: *const i8,
    ) -> TNode<TrustedFixedArray> {
        CodeAssemblerCheckedNode::<Object, false, true>::to_trusted_fixed_array_t_node(&mut Self::trusted_cast_impl(
            this, value, location,
        ))
    }

    #[inline]
    pub unsafe fn trusted_cast_node_smi_union(
        this: *mut Self,
        value: *mut Node,
        legitimation: *const i8,
        location: *const i8,
    ) -> TNode<Union<Smi, TrustedFixedArray>> {
        CodeAssemblerCheckedNode::<Object, false, true>::to_smi_union_t_node(&mut Self::trusted_cast_impl(
            this, value, location,
        ))
    }

    #[inline]
    pub unsafe fn trusted_cast_node_wasm_import_data(
        this: *mut Self,
        value: *mut Node,
        legitimation: *const i8,
        location: *const i8,
    ) -> TNode<Union<WasmImportData, WasmTrustedInstanceData>> {
        CodeAssemblerCheckedNode::<Object, false, true>::to_wasm_import_data_union_t_node(&mut Self::trusted_cast_impl(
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
        CodeAssemblerCheckedNode::<Object, false, true>::to_wasm_internal_function_t_node(&mut Self::trusted_cast_impl(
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
        rt::object!(message = stringstream::construct());
        ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
            rt::temp!(t, string);
            stringstream::str(t.p(), message);
            string::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, string);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    stringstream::str(t.p(), message);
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
        rt::object!(message = stringstream::construct());
        ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
            rt::temp!(t, string);
            stringstream::str(t.p(), message);
            string::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, string);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    stringstream::str(t.p(), message);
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
        rt::object!(message = stringstream::construct());
        ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
            rt::temp!(t, string);
            stringstream::str(t.p(), message);
            string::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, string);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    stringstream::str(t.p(), message);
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
        rt::object!(message = stringstream::construct());
        ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
            rt::temp!(t, string);
            stringstream::str(t.p(), message);
            string::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, string);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    stringstream::str(t.p(), message);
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
        rt::object!(message = stringstream::construct());
        ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
            rt::temp!(t, string);
            stringstream::str(t.p(), message);
            string::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, string);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    stringstream::str(t.p(), message);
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
        rt::object!(message = stringstream::construct());
        ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
            rt::temp!(t, string);
            stringstream::str(t.p(), message);
            string::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, string);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    stringstream::str(t.p(), message);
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
        rt::object!(message = stringstream::construct());
        ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
            rt::temp!(t, string);
            stringstream::str(t.p(), message);
            string::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, string);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    stringstream::str(t.p(), message);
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
        rt::object!(message = stringstream::construct());
        ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
            rt::temp!(t, string);
            stringstream::str(t.p(), message);
            string::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, string);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    stringstream::str(t.p(), message);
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
        rt::object!(message = stringstream::construct());
        ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
            rt::temp!(t, string);
            stringstream::str(t.p(), message);
            string::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, string);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    stringstream::str(t.p(), message);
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
        rt::object!(message = stringstream::construct());
        ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
            rt::temp!(t, string);
            stringstream::str(t.p(), message);
            string::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, string);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    stringstream::str(t.p(), message);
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
        rt::object!(message = stringstream::construct());
        ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
            rt::temp!(t, string);
            stringstream::str(t.p(), message);
            string::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, string);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    stringstream::str(t.p(), message);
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
        rt::object!(message = stringstream::construct());
        ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
            rt::temp!(t, string);
            stringstream::str(t.p(), message);
            string::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, string);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    stringstream::str(t.p(), message);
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
        rt::object!(message = stringstream::construct());
        ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
            rt::temp!(t, string);
            stringstream::str(t.p(), message);
            string::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, string);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    stringstream::str(t.p(), message);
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
        rt::object!(message = stringstream::construct());
        ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
            rt::temp!(t, string);
            stringstream::str(t.p(), message);
            string::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, string);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    stringstream::str(t.p(), message);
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
        rt::object!(message = stringstream::construct());
        ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
            rt::temp!(t, string);
            stringstream::str(t.p(), message);
            string::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, string);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    stringstream::str(t.p(), message);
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
        rt::object!(message = stringstream::construct());
        ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
            rt::temp!(t, string);
            stringstream::str(t.p(), message);
            string::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, string);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    stringstream::str(t.p(), message);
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
        rt::object!(message = stringstream::construct());
        ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
            rt::temp!(t, string);
            stringstream::str(t.p(), message);
            string::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, string);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    stringstream::str(t.p(), message);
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
        rt::object!(message = stringstream::construct());
        ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
            rt::temp!(t, string);
            stringstream::str(t.p(), message);
            string::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, string);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    stringstream::str(t.p(), message);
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
        rt::object!(message = stringstream::construct());
        ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
            rt::temp!(t, string);
            stringstream::str(t.p(), message);
            string::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, string);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    stringstream::str(t.p(), message);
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
        rt::object!(message = stringstream::construct());
        ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
            rt::temp!(t, string);
            stringstream::str(t.p(), message);
            string::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, string);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    stringstream::str(t.p(), message);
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
        rt::object!(message = stringstream::construct());
        ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
            rt::temp!(t, string);
            stringstream::str(t.p(), message);
            string::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, string);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    stringstream::str(t.p(), message);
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
        rt::object!(message = stringstream::construct());
        ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
            rt::temp!(t, string);
            stringstream::str(t.p(), message);
            string::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, string);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    stringstream::str(t.p(), message);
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
        rt::object!(message = stringstream::construct());
        ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
            rt::temp!(t, string);
            stringstream::str(t.p(), message);
            string::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, string);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    stringstream::str(t.p(), message);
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
        rt::object!(message = stringstream::construct());
        ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
            rt::temp!(t, string);
            stringstream::str(t.p(), message);
            string::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, string);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    stringstream::str(t.p(), message);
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
        rt::object!(message = stringstream::construct());
        ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
            rt::temp!(t, string);
            stringstream::str(t.p(), message);
            string::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, string);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    stringstream::str(t.p(), message);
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
        rt::object!(message = stringstream::construct());
        ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
            rt::temp!(t, string);
            stringstream::str(t.p(), message);
            string::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, string);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    stringstream::str(t.p(), message);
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
        rt::object!(message = stringstream::construct());
        ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
            rt::temp!(t, string);
            stringstream::str(t.p(), message);
            string::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, string);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    stringstream::str(t.p(), message);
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
        rt::object!(message = stringstream::construct());
        ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
            rt::temp!(t, string);
            stringstream::str(t.p(), message);
            string::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, string);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    stringstream::str(t.p(), message);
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
        rt::object!(message = stringstream::construct());
        ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
            rt::temp!(t, string);
            stringstream::str(t.p(), message);
            string::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, string);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    stringstream::str(t.p(), message);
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
        rt::object!(message = stringstream::construct());
        ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
            rt::temp!(t, string);
            stringstream::str(t.p(), message);
            string::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, string);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    stringstream::str(t.p(), message);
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
        rt::object!(message = stringstream::construct());
        ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
            rt::temp!(t, string);
            stringstream::str(t.p(), message);
            string::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, string);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    stringstream::str(t.p(), message);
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
        rt::object!(message = stringstream::construct());
        ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
            rt::temp!(t, string);
            stringstream::str(t.p(), message);
            string::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, string);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    stringstream::str(t.p(), message);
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
        rt::object!(message = stringstream::construct());
        ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
            rt::temp!(t, string);
            stringstream::str(t.p(), message);
            string::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, string);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    stringstream::str(t.p(), message);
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
        rt::object!(message = stringstream::construct());
        ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
            rt::temp!(t, string);
            stringstream::str(t.p(), message);
            string::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, string);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    stringstream::str(t.p(), message);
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
        rt::object!(message = stringstream::construct());
        ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
            rt::temp!(t, string);
            stringstream::str(t.p(), message);
            string::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, string);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    stringstream::str(t.p(), message);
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
        rt::object!(message = stringstream::construct());
        ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
            rt::temp!(t, string);
            stringstream::str(t.p(), message);
            string::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, string);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    stringstream::str(t.p(), message);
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
        rt::object!(message = stringstream::construct());
        ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
            rt::temp!(t, string);
            stringstream::str(t.p(), message);
            string::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, string);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    stringstream::str(t.p(), message);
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
    ) -> TNode<Union<FeedbackVector, Undefined>> {
        rt::object!(message = stringstream::construct());
        ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
            rt::temp!(t, string);
            stringstream::str(t.p(), message);
            string::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, string);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    stringstream::str(t.p(), message);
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
    pub unsafe fn parameter_js_any_not_smi(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<JSAnyNotSmi> {
        rt::object!(message = stringstream::construct());
        ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
            rt::temp!(t, string);
            stringstream::str(t.p(), message);
            string::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, string);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    stringstream::str(t.p(), message);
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
    pub unsafe fn parameter_js_any(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<JSAny> {
        rt::object!(message = stringstream::construct());
        ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
            rt::temp!(t, string);
            stringstream::str(t.p(), message);
            string::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, string);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    stringstream::str(t.p(), message);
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
    pub unsafe fn parameter_number(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<Number> {
        rt::object!(message = stringstream::construct());
        ostream::shl_i32(
            print_str(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::shl_usize(
                print_str(
                    print_str(
                        print_str(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
            rt::temp!(t, string);
            stringstream::str(t.p(), message);
            string::size(t.live()).wrapping_add(1)
        };
        let message_dup = Zone::allocate_array_2::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t, string);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    stringstream::str(t.p(), message);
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
        rt::object!(s = ostringstream::construct());
        use_!(Use::new::<ostream>(print_str(s as *mut ostream, message.message)));
        if message.loc.to_bool() {
            {
                rt::temp!(t, string);
                print_string(print_str(s as *mut ostream, c" - ".as_ptr()), {
                    SourceLocation::to_string(t.p(), &raw const message.loc);
                    t.live()
                });
            }
        }
        {
            rt::temp!(t, string);
            ostringstream::str_move(t.p(), s);
            Self::emit_comment(this, t.live());
        }
    }

    #[inline]
    pub unsafe fn comment_i8(
        this: *mut Self,
        message: MessageWithSourceLocation,
        args: *const [i8; 18],
        args_2: *const [i8; 5],
        args_3: *const [i8; 18],
    ) {
        if !FlagValues::CODE_COMMENTS.to_bool() {
            return;
        }
        rt::object!(s = ostringstream::construct());
        {
            let unused_tmp_array_for_use_macro: [Use; 4] = [
                Use::new::<ostream>(print_str(s as *mut ostream, message.message)),
                Use::new::<ostream>(print_str(s as *mut ostream, args as *const i8)),
                Use::new::<ostream>(print_str(s as *mut ostream, args_2 as *const i8)),
                Use::new::<ostream>(print_str(s as *mut ostream, args_3 as *const i8)),
            ];
        }
        if message.loc.to_bool() {
            {
                rt::temp!(t, string);
                print_string(print_str(s as *mut ostream, c" - ".as_ptr()), {
                    SourceLocation::to_string(t.p(), &raw const message.loc);
                    t.live()
                });
            }
        }
        {
            rt::temp!(t, string);
            ostringstream::str_move(t.p(), s);
            Self::emit_comment(this, t.live());
        }
    }

    #[inline]
    pub unsafe fn comment_elements_kind(
        this: *mut Self,
        message: MessageWithSourceLocation,
        args: *mut ElementsKind,
        args_2: *const [i8; 5],
        args_3: *mut ElementsKind,
    ) {
        if !FlagValues::CODE_COMMENTS.to_bool() {
            return;
        }
        rt::object!(s = ostringstream::construct());
        {
            let unused_tmp_array_for_use_macro: [Use; 4] = [
                Use::new::<ostream>(print_str(s as *mut ostream, message.message)),
                Use::new::<ostream>(print_elements_kind(s as *mut ostream, *args)),
                Use::new::<ostream>(print_str(s as *mut ostream, args_2 as *const i8)),
                Use::new::<ostream>(print_elements_kind(s as *mut ostream, *args_3)),
            ];
        }
        if message.loc.to_bool() {
            {
                rt::temp!(t, string);
                print_string(print_str(s as *mut ostream, c" - ".as_ptr()), {
                    SourceLocation::to_string(t.p(), &raw const message.loc);
                    t.live()
                });
            }
        }
        {
            rt::temp!(t, string);
            ostringstream::str_move(t.p(), s);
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
        rt::object!(s = ostringstream::construct());
        use_!(
            Use::new::<ostream>(print_str(s as *mut ostream, message.message)),
            Use::new::<ostream>(print_keyed_access_store_mode(s as *mut ostream, *args))
        );
        if message.loc.to_bool() {
            {
                rt::temp!(t, string);
                print_string(print_str(s as *mut ostream, c" - ".as_ptr()), {
                    SourceLocation::to_string(t.p(), &raw const message.loc);
                    t.live()
                });
            }
        }
        {
            rt::temp!(t, string);
            ostringstream::str_move(t.p(), s);
            Self::emit_comment(this, t.live());
        }
    }

    #[inline]
    pub unsafe fn load_heap_object(this: *mut Self, base: *mut Node) -> TNode<HeapObject> {
        Self::unchecked_cast::<HeapObject>(this, Self::load_machine_type(this, MachineTypeOfHeapObject::VALUE, base))
    }

    #[inline]
    pub unsafe fn load_int32_t(this: *mut Self, base: *mut Node) -> TNode<Int32T> {
        Self::unchecked_cast::<Int32T>(this, Self::load_machine_type(this, MachineTypeOf::<Int32T>::VALUE, base))
    }

    #[inline]
    pub unsafe fn load_int_ptr_t(this: *mut Self, base: *mut Node) -> TNode<IntPtrT> {
        Self::unchecked_cast::<IntPtrT>(this, Self::load_machine_type(this, MachineTypeOf::<IntPtrT>::VALUE, base))
    }

    #[inline]
    pub unsafe fn load_object(this: *mut Self, base: *mut Node) -> TNode<Object> {
        Self::unchecked_cast::<Object>(this, Self::load_machine_type(this, MachineTypeOfObject::VALUE, base))
    }

    #[inline]
    pub unsafe fn load_simd128_t(this: *mut Self, base: *mut Node) -> TNode<Simd128T> {
        Self::unchecked_cast::<Simd128T>(this, Self::load_machine_type(this, MachineTypeOf::<Simd128T>::VALUE, base))
    }

    #[inline]
    pub unsafe fn load_uint16_t(this: *mut Self, base: *mut Node) -> TNode<Uint16T> {
        Self::unchecked_cast::<Uint16T>(this, Self::load_machine_type(this, MachineTypeOf::<Uint16T>::VALUE, base))
    }

    #[inline]
    pub unsafe fn load_uint32_t(this: *mut Self, base: *mut Node) -> TNode<Uint32T> {
        Self::unchecked_cast::<Uint32T>(this, Self::load_machine_type(this, MachineTypeOf::<Uint32T>::VALUE, base))
    }

    #[inline]
    pub unsafe fn load_uint64_t(this: *mut Self, base: *mut Node) -> TNode<Uint64T> {
        Self::unchecked_cast::<Uint64T>(this, Self::load_machine_type(this, MachineTypeOf::<Uint64T>::VALUE, base))
    }

    #[inline]
    pub unsafe fn load_uint8_t(this: *mut Self, base: *mut Node) -> TNode<Uint8T> {
        Self::unchecked_cast::<Uint8T>(this, Self::load_machine_type(this, MachineTypeOf::<Uint8T>::VALUE, base))
    }

    #[inline]
    pub unsafe fn load_uint_ptr_t(this: *mut Self, base: *mut Node) -> TNode<UintPtrT> {
        Self::unchecked_cast::<UintPtrT>(this, Self::load_machine_type(this, MachineTypeOf::<UintPtrT>::VALUE, base))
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
                MachineTypeOf::<Float16RawBitsT>::VALUE,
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
            Self::load_machine_type_with_offset(this, MachineTypeOf::<Float32T>::VALUE, base, offset.to_node_ptr()),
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
            Self::load_machine_type_with_offset(this, MachineTypeOf::<Float64T>::VALUE, base, offset.to_node_ptr()),
        )
    }

    #[inline]
    pub unsafe fn load_with_offset_int16_t(this: *mut Self, base: *mut Node, offset: TNode<WordT>) -> TNode<Int16T> {
        Self::unchecked_cast::<Int16T>(
            this,
            Self::load_machine_type_with_offset(this, MachineTypeOf::<Int16T>::VALUE, base, offset.to_node_ptr()),
        )
    }

    #[inline]
    pub unsafe fn load_with_offset_int32_t(this: *mut Self, base: *mut Node, offset: TNode<WordT>) -> TNode<Int32T> {
        Self::unchecked_cast::<Int32T>(
            this,
            Self::load_machine_type_with_offset(this, MachineTypeOf::<Int32T>::VALUE, base, offset.to_node_ptr()),
        )
    }

    #[inline]
    pub unsafe fn load_with_offset_int8_t(this: *mut Self, base: *mut Node, offset: TNode<WordT>) -> TNode<Int8T> {
        Self::unchecked_cast::<Int8T>(
            this,
            Self::load_machine_type_with_offset(this, MachineTypeOf::<Int8T>::VALUE, base, offset.to_node_ptr()),
        )
    }

    #[inline]
    pub unsafe fn load_with_offset_int_ptr_t(this: *mut Self, base: *mut Node, offset: TNode<WordT>) -> TNode<IntPtrT> {
        Self::unchecked_cast::<IntPtrT>(
            this,
            Self::load_machine_type_with_offset(this, MachineTypeOf::<IntPtrT>::VALUE, base, offset.to_node_ptr()),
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
            Self::load_machine_type_with_offset(this, MachineTypeOf::<Uint16T>::VALUE, base, offset.to_node_ptr()),
        )
    }

    #[inline]
    pub unsafe fn load_with_offset_uint32_t(this: *mut Self, base: *mut Node, offset: TNode<WordT>) -> TNode<Uint32T> {
        Self::unchecked_cast::<Uint32T>(
            this,
            Self::load_machine_type_with_offset(this, MachineTypeOf::<Uint32T>::VALUE, base, offset.to_node_ptr()),
        )
    }

    #[inline]
    pub unsafe fn load_with_offset_uint64_t(this: *mut Self, base: *mut Node, offset: TNode<WordT>) -> TNode<Uint64T> {
        Self::unchecked_cast::<Uint64T>(
            this,
            Self::load_machine_type_with_offset(this, MachineTypeOf::<Uint64T>::VALUE, base, offset.to_node_ptr()),
        )
    }

    #[inline]
    pub unsafe fn load_with_offset_uint8_t(this: *mut Self, base: *mut Node, offset: TNode<WordT>) -> TNode<Uint8T> {
        Self::unchecked_cast::<Uint8T>(
            this,
            Self::load_machine_type_with_offset(this, MachineTypeOf::<Uint8T>::VALUE, base, offset.to_node_ptr()),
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
            Self::load_machine_type_with_offset(this, MachineTypeOf::<UintPtrT>::VALUE, base, offset.to_node_ptr()),
        )
    }

    #[inline]
    pub unsafe fn load_immutable(this: *mut Self, base: *mut Node, offset: TNode<WordT>) -> TNode<RawPtrT> {
        Self::unchecked_cast::<RawPtrT>(
            this,
            Self::load_immutable_machine_type_with_offset(
                this,
                MachineTypeOf::<RawPtrT>::VALUE,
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
            Self::atomic_load_machine_type(this, MachineTypeOf::<Int16T>::VALUE, order, base, offset),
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
            Self::atomic_load_machine_type(this, MachineTypeOf::<Int32T>::VALUE, order, base, offset),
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
            Self::atomic_load_machine_type(this, MachineTypeOf::<Int8T>::VALUE, order, base, offset),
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
            Self::atomic_load_machine_type(this, MachineTypeOf::<Uint16T>::VALUE, order, base, offset),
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
            Self::atomic_load_machine_type(this, MachineTypeOf::<Uint32T>::VALUE, order, base, offset),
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
            Self::atomic_load_machine_type(this, MachineTypeOf::<Uint8T>::VALUE, order, base, offset),
        )
    }

    #[inline]
    pub unsafe fn unaligned_load(this: *mut Self, base: TNode<RawPtrT>, offset: TNode<IntPtrT>) -> TNode<Uint64T> {
        let mt = MachineTypeOf::<Uint64T>::VALUE;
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
        args_2: TNode<Name>,
        args_3: TNode<Object>,
        args_4: TNode<Smi>,
        args_5: TNode<HeapObject>,
        args_6: TNode<TaggedIndex>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::of(&[
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_js_receiver(args)),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_name(args_2)),
                    implicit_cast::<Object>(args_3),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_smi(args_4)),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_heap_object(args_5)),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_tagged_index(args_6)),
                ]),
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_object_object_object(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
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
                initializer_list::of(&[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(args_2),
                    implicit_cast::<Object>(args_3),
                    implicit_cast::<Object>(args_4),
                    implicit_cast::<Object>(args_5),
                    implicit_cast::<Object>(args_6),
                    implicit_cast::<Object>(args_7),
                    implicit_cast::<Object>(args_8),
                    implicit_cast::<Object>(args_9),
                    implicit_cast::<Object>(args_10),
                ]),
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_object_object_object_2(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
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
                initializer_list::of(&[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(args_2),
                    implicit_cast::<Object>(args_3),
                    implicit_cast::<Object>(args_4),
                    implicit_cast::<Object>(args_5),
                    implicit_cast::<Object>(args_6),
                    implicit_cast::<Object>(args_7),
                    implicit_cast::<Object>(args_8),
                    implicit_cast::<Object>(args_9),
                ]),
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_function_id_4(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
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
                initializer_list::of(&[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(args_2),
                    implicit_cast::<Object>(args_3),
                    implicit_cast::<Object>(args_4),
                    implicit_cast::<Object>(args_5),
                    implicit_cast::<Object>(args_6),
                    implicit_cast::<Object>(args_7),
                    implicit_cast::<Object>(args_8),
                ]),
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_object_object_object_3(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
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
                initializer_list::of(&[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(args_2),
                    implicit_cast::<Object>(args_3),
                    implicit_cast::<Object>(args_4),
                    implicit_cast::<Object>(args_5),
                    implicit_cast::<Object>(args_6),
                    implicit_cast::<Object>(args_7),
                ]),
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_object_object_function_id(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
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
                initializer_list::of(&[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(args_2),
                    implicit_cast::<Object>(args_3),
                    implicit_cast::<Object>(args_4),
                    implicit_cast::<Object>(args_5),
                    implicit_cast::<Object>(args_6),
                ]),
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_object_object_object_4(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::of(&[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(args_2),
                    implicit_cast::<Object>(args_3),
                    implicit_cast::<Object>(args_4),
                    implicit_cast::<Object>(args_5),
                ]),
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_object_smi(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Smi>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::of(&[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(args_2),
                    implicit_cast::<Object>(args_3),
                    implicit_cast::<Object>(args_4),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_smi(args_5)),
                ]),
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_object_function_id_object(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::of(&[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(args_2),
                    implicit_cast::<Object>(args_3),
                    implicit_cast::<Object>(args_4),
                ]),
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_object_heap_object(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Smi>,
        args_5: TNode<HeapObject>,
        args_6: TNode<TaggedIndex>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::of(&[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(args_2),
                    implicit_cast::<Object>(args_3),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_smi(args_4)),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_heap_object(args_5)),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_tagged_index(args_6)),
                ]),
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_object_object_2(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::of(&[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(args_2),
                    implicit_cast::<Object>(args_3),
                ]),
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_closure_feedback_cell_array(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<ObjectBoilerplateDescription>,
        args_3: TNode<ClosureFeedbackCellArray>,
        args_4: TNode<Smi>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::of(&[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_object_boilerplate_description(args_2)),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_closure_feedback_cell_array(args_3)),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_smi(args_4)),
                ]),
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_object_object_smi(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Smi>,
        args_3: TNode<Object>,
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
                initializer_list::of(&[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_smi(args_2)),
                    implicit_cast::<Object>(args_3),
                    implicit_cast::<Object>(args_4),
                    implicit_cast::<Object>(args_5),
                    implicit_cast::<Object>(args_6),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_smi(args_7)),
                ]),
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_string(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<String>,
        args_3: TNode<Smi>,
        args_4: TNode<String>,
        args_5: TNode<Smi>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::of(&[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_string(args_2)),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_smi(args_3)),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_string(args_4)),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_smi(args_5)),
                ]),
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_tagged_index_object(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<TaggedIndex>,
        args_3: TNode<HeapObject>,
        args_4: TNode<JSAny>,
        args_5: TNode<Object>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::of(&[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_tagged_index(args_2)),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_heap_object(args_3)),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_js_any(args_4)),
                    implicit_cast::<Object>(args_5),
                ]),
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_heap_object(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<TaggedIndex>,
        args_3: TNode<HeapObject>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::of(&[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_tagged_index(args_2)),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_heap_object(args_3)),
                ]),
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_object_tagged_index(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<JSAny>,
        args_3: TNode<Object>,
        args_4: TNode<InterceptorInfo>,
        args_5: TNode<TaggedIndex>,
        args_6: TNode<HeapObject>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::of(&[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_js_any(args_2)),
                    implicit_cast::<Object>(args_3),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_interceptor_info(args_4)),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_tagged_index(args_5)),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_heap_object(args_6)),
                ]),
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_object_function_id_object_2(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<JSAny>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::of(&[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_js_any(args_2)),
                    implicit_cast::<Object>(args_3),
                    implicit_cast::<Object>(args_4),
                ]),
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_object_function_id_smi(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Smi>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::of(&[
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_smi(args)),
                    implicit_cast::<Object>(args_2),
                    implicit_cast::<Object>(args_3),
                    implicit_cast::<Object>(args_4),
                ]),
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_smi(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Smi>,
        args_2: TNode<Smi>,
        args_3: TNode<Smi>,
        args_4: TNode<Smi>,
        args_5: TNode<Smi>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::of(&[
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_smi(args)),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_smi(args_2)),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_smi(args_3)),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_smi(args_4)),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_smi(args_5)),
                ]),
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_object_object_smi_2(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<String>,
        args_2: TNode<Smi>,
        args_3: TNode<Object>,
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
                initializer_list::of(&[
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_string(args)),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_smi(args_2)),
                    implicit_cast::<Object>(args_3),
                    implicit_cast::<Object>(args_4),
                    implicit_cast::<Object>(args_5),
                    implicit_cast::<Object>(args_6),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_smi(args_7)),
                ]),
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_js_any(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<JSAny>,
        args_2: TNode<JSAny>,
        args_3: TNode<Object>,
        args_4: TNode<TaggedIndex>,
        args_5: TNode<HeapObject>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::of(&[
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_js_any(args)),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_js_any(args_2)),
                    implicit_cast::<Object>(args_3),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_tagged_index(args_4)),
                    implicit_cast::<Object>(TNode::<Object>::from_t_node_heap_object(args_5)),
                ]),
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
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<JSAny>,
    ) {
        let argc: i32 = 4;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast::<Object>(TNode::<Object>::from_t_node_js_proxy(args)),
                implicit_cast::<Object>(args_2),
                implicit_cast::<Object>(args_3),
                implicit_cast::<Object>(TNode::<Object>::from_t_node_js_any(args_4)),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_interceptor_info(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<JSObject>,
        args_3: TNode<Object>,
        args_4: TNode<InterceptorInfo>,
    ) {
        let argc: i32 = 4;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast::<Object>(args),
                implicit_cast::<Object>(TNode::<Object>::from_t_node_js_object(args_2)),
                implicit_cast::<Object>(args_3),
                implicit_cast::<Object>(TNode::<Object>::from_t_node_interceptor_info(args_4)),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_object_object_object(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
    ) {
        let argc: i32 = 10;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast::<Object>(args),
                implicit_cast::<Object>(args_2),
                implicit_cast::<Object>(args_3),
                implicit_cast::<Object>(args_4),
                implicit_cast::<Object>(args_5),
                implicit_cast::<Object>(args_6),
                implicit_cast::<Object>(args_7),
                implicit_cast::<Object>(args_8),
                implicit_cast::<Object>(args_9),
                implicit_cast::<Object>(args_10),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_function_id(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
    ) {
        let argc: i32 = 9;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast::<Object>(args),
                implicit_cast::<Object>(args_2),
                implicit_cast::<Object>(args_3),
                implicit_cast::<Object>(args_4),
                implicit_cast::<Object>(args_5),
                implicit_cast::<Object>(args_6),
                implicit_cast::<Object>(args_7),
                implicit_cast::<Object>(args_8),
                implicit_cast::<Object>(args_9),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_object_function_id_3(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
    ) {
        let argc: i32 = 8;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast::<Object>(args),
                implicit_cast::<Object>(args_2),
                implicit_cast::<Object>(args_3),
                implicit_cast::<Object>(args_4),
                implicit_cast::<Object>(args_5),
                implicit_cast::<Object>(args_6),
                implicit_cast::<Object>(args_7),
                implicit_cast::<Object>(args_8),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_object_object_function_id(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
    ) {
        let argc: i32 = 7;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast::<Object>(args),
                implicit_cast::<Object>(args_2),
                implicit_cast::<Object>(args_3),
                implicit_cast::<Object>(args_4),
                implicit_cast::<Object>(args_5),
                implicit_cast::<Object>(args_6),
                implicit_cast::<Object>(args_7),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_object_object_object_2(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
    ) {
        let argc: i32 = 6;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast::<Object>(args),
                implicit_cast::<Object>(args_2),
                implicit_cast::<Object>(args_3),
                implicit_cast::<Object>(args_4),
                implicit_cast::<Object>(args_5),
                implicit_cast::<Object>(args_6),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_object_object_object_3(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
    ) {
        let argc: i32 = 5;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast::<Object>(args),
                implicit_cast::<Object>(args_2),
                implicit_cast::<Object>(args_3),
                implicit_cast::<Object>(args_4),
                implicit_cast::<Object>(args_5),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_object_object_object_4(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
    ) {
        let argc: i32 = 4;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast::<Object>(args),
                implicit_cast::<Object>(args_2),
                implicit_cast::<Object>(args_3),
                implicit_cast::<Object>(args_4),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_object_object_2(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
    ) {
        let argc: i32 = 3;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast::<Object>(args),
                implicit_cast::<Object>(args_2),
                implicit_cast::<Object>(args_3),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_smi(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Smi>,
    ) {
        let argc: i32 = 3;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast::<Object>(args),
                implicit_cast::<Object>(args_2),
                implicit_cast::<Object>(TNode::<Object>::from_t_node_smi(args_3)),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_smi_2(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<JSAny>,
        args_4: TNode<Smi>,
    ) {
        let argc: i32 = 4;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast::<Object>(args),
                implicit_cast::<Object>(args_2),
                implicit_cast::<Object>(TNode::<Object>::from_t_node_js_any(args_3)),
                implicit_cast::<Object>(TNode::<Object>::from_t_node_smi(args_4)),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_function_id_object(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
    ) {
        let argc: i32 = 2;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::of(&[implicit_cast::<Object>(args), implicit_cast::<Object>(args_2)]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_feedback_vector(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Smi>,
        args_3: TNode<FeedbackVector>,
        args_4: TNode<Object>,
        args_5: TNode<Name>,
    ) {
        let argc: i32 = 5;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast::<Object>(args),
                implicit_cast::<Object>(TNode::<Object>::from_t_node_smi(args_2)),
                implicit_cast::<Object>(TNode::<Object>::from_t_node_feedback_vector(args_3)),
                implicit_cast::<Object>(args_4),
                implicit_cast::<Object>(TNode::<Object>::from_t_node_name(args_5)),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_object_heap_object(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<TaggedIndex>,
        args_3: TNode<HeapObject>,
        args_4: TNode<Object>,
    ) {
        let argc: i32 = 4;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast::<Object>(args),
                implicit_cast::<Object>(TNode::<Object>::from_t_node_tagged_index(args_2)),
                implicit_cast::<Object>(TNode::<Object>::from_t_node_heap_object(args_3)),
                implicit_cast::<Object>(args_4),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_heap_object_object(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<TaggedIndex>,
        args_3: TNode<HeapObject>,
        args_4: TNode<JSAny>,
        args_5: TNode<Name>,
    ) {
        let argc: i32 = 5;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast::<Object>(args),
                implicit_cast::<Object>(TNode::<Object>::from_t_node_tagged_index(args_2)),
                implicit_cast::<Object>(TNode::<Object>::from_t_node_heap_object(args_3)),
                implicit_cast::<Object>(TNode::<Object>::from_t_node_js_any(args_4)),
                implicit_cast::<Object>(TNode::<Object>::from_t_node_name(args_5)),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_js_any_object(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<JSAny>,
        args_3: TNode<Object>,
        args_4: TNode<InterceptorInfo>,
        args_5: TNode<TaggedIndex>,
        args_6: TNode<HeapObject>,
    ) {
        let argc: i32 = 6;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast::<Object>(args),
                implicit_cast::<Object>(TNode::<Object>::from_t_node_js_any(args_2)),
                implicit_cast::<Object>(args_3),
                implicit_cast::<Object>(TNode::<Object>::from_t_node_interceptor_info(args_4)),
                implicit_cast::<Object>(TNode::<Object>::from_t_node_tagged_index(args_5)),
                implicit_cast::<Object>(TNode::<Object>::from_t_node_heap_object(args_6)),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_object_object_js_any(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<JSAny>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
    ) {
        let argc: i32 = 4;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast::<Object>(args),
                implicit_cast::<Object>(TNode::<Object>::from_t_node_js_any(args_2)),
                implicit_cast::<Object>(args_3),
                implicit_cast::<Object>(args_4),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_object_js_any(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<JSAny>,
        args_3: TNode<Object>,
    ) {
        let argc: i32 = 3;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast::<Object>(args),
                implicit_cast::<Object>(TNode::<Object>::from_t_node_js_any(args_2)),
                implicit_cast::<Object>(args_3),
            ]),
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
            initializer_list::of(&[implicit_cast::<Object>(args)]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_accessor_info(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<JSAny>,
        args_2: TNode<HeapObject>,
        args_3: TNode<AccessorInfo>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
    ) {
        let argc: i32 = 5;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast::<Object>(TNode::<Object>::from_t_node_js_any(args)),
                implicit_cast::<Object>(TNode::<Object>::from_t_node_heap_object(args_2)),
                implicit_cast::<Object>(TNode::<Object>::from_t_node_accessor_info(args_3)),
                implicit_cast::<Object>(args_4),
                implicit_cast::<Object>(args_5),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_object_js_any_object(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<JSAny>,
        args_2: TNode<Object>,
        args_3: TNode<JSAny>,
        args_4: TNode<Object>,
    ) {
        let argc: i32 = 4;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast::<Object>(TNode::<Object>::from_t_node_js_any(args)),
                implicit_cast::<Object>(args_2),
                implicit_cast::<Object>(TNode::<Object>::from_t_node_js_any(args_3)),
                implicit_cast::<Object>(args_4),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_heap_object_js_any(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<JSAny>,
        args_2: TNode<Smi>,
        args_3: TNode<HeapObject>,
        args_4: TNode<JSObject>,
        args_5: TNode<Object>,
    ) {
        let argc: i32 = 5;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast::<Object>(TNode::<Object>::from_t_node_js_any(args)),
                implicit_cast::<Object>(TNode::<Object>::from_t_node_smi(args_2)),
                implicit_cast::<Object>(TNode::<Object>::from_t_node_heap_object(args_3)),
                implicit_cast::<Object>(TNode::<Object>::from_t_node_js_object(args_4)),
                implicit_cast::<Object>(args_5),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_object_js_any_js_any(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<JSAny>,
        args_2: TNode<JSAny>,
        args_3: TNode<Object>,
        args_4: TNode<TaggedIndex>,
        args_5: TNode<HeapObject>,
    ) {
        let argc: i32 = 5;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast::<Object>(TNode::<Object>::from_t_node_js_any(args)),
                implicit_cast::<Object>(TNode::<Object>::from_t_node_js_any(args_2)),
                implicit_cast::<Object>(args_3),
                implicit_cast::<Object>(TNode::<Object>::from_t_node_tagged_index(args_4)),
                implicit_cast::<Object>(TNode::<Object>::from_t_node_heap_object(args_5)),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_int32_t(
        this: *mut Self,
        function: FunctionId,
        arity: TNode<Int32T>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<HeapObject>,
    ) {
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast::<Object>(args),
                implicit_cast::<Object>(TNode::<Object>::from_t_node_heap_object(args_2)),
            ]),
        );
    }

    ///
    /// If context passed to call_builtin is nullptr, it won't be passed to the
    /// builtin.
    #[inline]
    pub unsafe fn call_builtin_object_object_object(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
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
        let call = Self::call_stub_object_object_object(
            this,
            &callable.descriptor(),
            target,
            context,
            args,
            args_2,
            args_3,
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
    pub unsafe fn call_builtin_object_object_object_2(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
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
        let call = Self::call_stub_object_object_call_interface_descriptor(
            this,
            &callable.descriptor(),
            target,
            context,
            args,
            args_2,
            args_3,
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
    pub unsafe fn call_builtin_object_object_builtin(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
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
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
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
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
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
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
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
        args_2: TNode<Object>,
        args_3: TNode<Object>,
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
        Self::call_stub_r_object_object_object(
            this,
            StubCallMode::CallCodeObject,
            &callable.descriptor(),
            TNode::<Object>::from_t_node_code(target),
            context,
            args,
            args_2,
            args_3,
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
    pub unsafe fn call_builtin_void_object_object_object_2(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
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
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        );
    }

    #[inline]
    pub unsafe fn call_builtin_void_object_object_builtin(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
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
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        );
    }

    #[inline]
    pub unsafe fn call_builtin_void_object_object_object_3(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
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
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        );
    }

    #[inline]
    pub unsafe fn call_builtin_void_object_object_object_4(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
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
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
    }

    #[inline]
    pub unsafe fn call_builtin_void_object_object_object_5(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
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
            args_2,
            args_3,
            args_4,
            args_5,
        );
    }

    #[inline]
    pub unsafe fn call_builtin_void_object_builtin(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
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
            args_2,
            args_3,
            args_4,
        );
    }

    #[inline]
    pub unsafe fn call_builtin_void_object_object(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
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
            args_2,
            args_3,
        );
    }

    #[inline]
    pub unsafe fn call_builtin_void_builtin(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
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
            args_2,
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
        args_2: TNode<Object>,
        args_3: TNode<Object>,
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
        Self::tail_call_stub_object_object_object(
            this,
            &callable.descriptor(),
            target,
            context,
            args,
            args_2,
            args_3,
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
    pub unsafe fn tail_call_builtin_object_object_object_2(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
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
        Self::tail_call_stub_object_object_call_interface_descriptor(
            this,
            &callable.descriptor(),
            target,
            context,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        );
    }

    #[inline]
    pub unsafe fn tail_call_builtin_object_object_builtin(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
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
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        );
    }

    #[inline]
    pub unsafe fn tail_call_builtin_object_builtin(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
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
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        );
    }

    //
    // If context passed to call_stub is nullptr, it won't be passed to the stub.

    #[inline]
    pub unsafe fn call_stub_object_object_object(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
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
            Self::call_stub_r_object_object_object(
                this,
                StubCallMode::CallCodeObject,
                descriptor,
                TNode::<Object>::from_t_node_code(target),
                context,
                args,
                args_2,
                args_3,
                args_4,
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
    pub unsafe fn call_stub_object_object_call_interface_descriptor(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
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
                args_2,
                args_3,
                args_4,
                args_5,
                args_6,
                args_7,
                args_8,
                args_9,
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
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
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
                args_2,
                args_3,
                args_4,
                args_5,
                args_6,
                args_7,
                args_8,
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
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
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
                args_2,
                args_3,
                args_4,
                args_5,
                args_6,
                args_7,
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
        args_2: TNode<Object>,
        args_3: TNode<Object>,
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
            Self::call_stub_r_object_object_object(
                this,
                StubCallMode::CallBuiltinPointer,
                descriptor,
                TNode::<Object>::from_t_node_smi(target),
                context,
                args,
                args_2,
                args_3,
                args_4,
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
    pub unsafe fn call_builtin_pointer_object_object_object_2(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Smi>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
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
                args_2,
                args_3,
                args_4,
                args_5,
                args_6,
                args_7,
                args_8,
                args_9,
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
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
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
                args_2,
                args_3,
                args_4,
                args_5,
                args_6,
                args_7,
                args_8,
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
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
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
                args_2,
                args_3,
                args_4,
                args_5,
                args_6,
                args_7,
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
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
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
                args_2,
                args_3,
                args_4,
                args_5,
                args_6,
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
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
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
                args_2,
                args_3,
                args_4,
                args_5,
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
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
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
                args_2,
                args_3,
                args_4,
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
        args_2: TNode<Object>,
        args_3: TNode<Object>,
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
                args_2,
                args_3,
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
        args_2: TNode<Object>,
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
                args_2,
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
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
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
            initializer_list::of(&[
                args.to_node_ptr(),
                args_2.to_node_ptr(),
                args_3.to_node_ptr(),
                args_4.to_node_ptr(),
                args_5.to_node_ptr(),
                args_6.to_node_ptr(),
                args_7.to_node_ptr(),
                args_8.to_node_ptr(),
                args_9.to_node_ptr(),
                args_10.to_node_ptr(),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_stub_object_object_call_interface_descriptor(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
    ) {
        Self::tail_call_stub_impl(
            this,
            descriptor,
            target,
            context,
            initializer_list::of(&[
                args.to_node_ptr(),
                args_2.to_node_ptr(),
                args_3.to_node_ptr(),
                args_4.to_node_ptr(),
                args_5.to_node_ptr(),
                args_6.to_node_ptr(),
                args_7.to_node_ptr(),
                args_8.to_node_ptr(),
                args_9.to_node_ptr(),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_stub_object_call_interface_descriptor(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
    ) {
        Self::tail_call_stub_impl(
            this,
            descriptor,
            target,
            context,
            initializer_list::of(&[
                args.to_node_ptr(),
                args_2.to_node_ptr(),
                args_3.to_node_ptr(),
                args_4.to_node_ptr(),
                args_5.to_node_ptr(),
                args_6.to_node_ptr(),
                args_7.to_node_ptr(),
                args_8.to_node_ptr(),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_stub_object_code(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
    ) {
        Self::tail_call_stub_impl(
            this,
            descriptor,
            target,
            context,
            initializer_list::of(&[
                args.to_node_ptr(),
                args_2.to_node_ptr(),
                args_3.to_node_ptr(),
                args_4.to_node_ptr(),
                args_5.to_node_ptr(),
                args_6.to_node_ptr(),
                args_7.to_node_ptr(),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_builtin_then_bytecode_dispatch_object(
        this: *mut Self,
        builtin: Builtin,
        context: *mut Node,
        args: TNode<JSAny>,
        args_2: TNode<Word32T>,
        args_3: TNode<ReadOnly<Undefined>>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
    ) {
        let callable = Builtins::CallableFor(Self::isolate(this), builtin);
        let target = Self::heap_constant_no_hole::<Code>(this, callable.code());
        Self::tail_call_stub_then_bytecode_dispatch_impl(
            this,
            &callable.descriptor(),
            target.to_node_ptr(),
            context,
            initializer_list::of(&[
                args.to_node_ptr(),
                args_2.to_node_ptr(),
                args_3.to_node_ptr(),
                args_4.to_node_ptr(),
                args_5.to_node_ptr(),
                args_6.to_node_ptr(),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_builtin_then_bytecode_dispatch_word32_t(
        this: *mut Self,
        builtin: Builtin,
        context: *mut Node,
        args: TNode<JSAny>,
        args_2: TNode<Word32T>,
    ) {
        let callable = Builtins::CallableFor(Self::isolate(this), builtin);
        let target = Self::heap_constant_no_hole::<Code>(this, callable.code());
        Self::tail_call_stub_then_bytecode_dispatch_impl(
            this,
            &callable.descriptor(),
            target.to_node_ptr(),
            context,
            initializer_list::of(&[args.to_node_ptr(), args_2.to_node_ptr()]),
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
            Self::uint32_constant(this, *JSDispatchHandle::value(INVALID_DISPATCH_HANDLE_STATIC.p())),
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
                initializer_list::of(&[receiver.to_node_ptr(), args.to_node_ptr()]),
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
        receiver: TNode<JSAny>,
    ) -> TNode<JSAny> {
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
                initializer_list::of(&[receiver.to_node_ptr()]),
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
        new_target: TNode<JSAny>,
    ) -> TNode<JSAny> {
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
                optional::<TNode<Object>>::from_v_3::<TNode<JSAny>, JSAny>(new_target),
                arity,
                optional::<TNode<JSDispatchHandleT>>::from_nullopt_t(NULLOPT),
                initializer_list::of(&[receiver.to_node_ptr()]),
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
        new_target: TNode<JSAny>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
    ) -> TNode<JSAny> {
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
                optional::<TNode<Object>>::from_v_3::<TNode<JSAny>, JSAny>(new_target),
                arity,
                optional::<TNode<JSDispatchHandleT>>::from_nullopt_t(NULLOPT),
                initializer_list::of(&[
                    receiver.to_node_ptr(),
                    args.to_node_ptr(),
                    args_2.to_node_ptr(),
                    args_3.to_node_ptr(),
                ]),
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
        new_target: TNode<JSAny>,
        args: TNode<Object>,
        args_2: TNode<Object>,
    ) -> TNode<JSAny> {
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
                optional::<TNode<Object>>::from_v_3::<TNode<JSAny>, JSAny>(new_target),
                arity,
                optional::<TNode<JSDispatchHandleT>>::from_nullopt_t(NULLOPT),
                initializer_list::of(&[receiver.to_node_ptr(), args.to_node_ptr(), args_2.to_node_ptr()]),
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
        new_target: TNode<JSAny>,
        args: TNode<Object>,
    ) -> TNode<JSAny> {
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
                optional::<TNode<Object>>::from_v_3::<TNode<JSAny>, JSAny>(new_target),
                arity,
                optional::<TNode<JSDispatchHandleT>>::from_nullopt_t(NULLOPT),
                initializer_list::of(&[receiver.to_node_ptr(), args.to_node_ptr()]),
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
        Self::call_c_function_with_args(
            this,
            function,
            return_type,
            initializer_list::<pair<MachineType, *mut Node>>::new(),
        )
    }

    /// Call to a C function without a function discriptor on AIX.
    #[inline]
    pub unsafe fn call_c_function_without_function_descriptor_machine_type(
        this: *mut Self,
        function: *mut Node,
        return_type: MachineType,
        cargs: pair<MachineType, TNode<String>>,
        cargs_2: pair<MachineType, TNode<Int32T>>,
        cargs_3: pair<MachineType, TNode<RawPtrT>>,
        cargs_4: pair<MachineType, TNode<RawPtrT>>,
        cargs_5: pair<MachineType, TNode<RawPtrT>>,
        cargs_6: pair<MachineType, TNode<Int32T>>,
        cargs_7: pair<MachineType, TNode<Int32T>>,
        cargs_8: pair<MachineType, TNode<ExternalReference>>,
        cargs_9: pair<MachineType, TNode<IrRegExpData>>,
    ) -> *mut Node {
        Self::call_c_function_without_function_descriptor(
            this,
            function,
            return_type,
            initializer_list::of(&[
                pair::<MachineType, *mut Node>::from_pair_copy::<String>(cargs),
                pair::<MachineType, *mut Node>::from_pair_copy::<Int32T>(cargs_2),
                pair::<MachineType, *mut Node>::from_pair_copy::<RawPtrT>(cargs_3),
                pair::<MachineType, *mut Node>::from_pair_copy::<RawPtrT>(cargs_4),
                pair::<MachineType, *mut Node>::from_pair_copy::<RawPtrT>(cargs_5),
                pair::<MachineType, *mut Node>::from_pair_copy::<Int32T>(cargs_6),
                pair::<MachineType, *mut Node>::from_pair_copy::<Int32T>(cargs_7),
                pair::<MachineType, *mut Node>::from_pair_copy::<ExternalReference>(cargs_8),
                pair::<MachineType, *mut Node>::from_pair_copy::<IrRegExpData>(cargs_9),
            ]),
        )
    }

    /// Call to a C function, while saving/restoring caller registers.
    #[inline]
    pub unsafe fn call_c_function_with_caller_saved_registers_machine_type_node(
        this: *mut Self,
        function: *mut Node,
        return_type: MachineType,
        mode: SaveFPRegsMode,
        cargs: pair<MachineType, TNode<IntPtrT>>,
        cargs_2: pair<MachineType, TNode<IntPtrT>>,
    ) -> *mut Node {
        Self::call_c_function_with_caller_saved_registers(
            this,
            function,
            return_type,
            mode,
            initializer_list::of(&[
                pair::<MachineType, *mut Node>::from_pair_copy::<IntPtrT>(cargs),
                pair::<MachineType, *mut Node>::from_pair_copy::<IntPtrT>(cargs_2),
            ]),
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
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
    ) -> *mut Node {
        Self::call_stub_r_impl(
            this,
            call_mode,
            descriptor,
            target,
            context,
            initializer_list::of(&[
                args.to_node_ptr(),
                args_2.to_node_ptr(),
                args_3.to_node_ptr(),
                args_4.to_node_ptr(),
                args_5.to_node_ptr(),
                args_6.to_node_ptr(),
                args_7.to_node_ptr(),
                args_8.to_node_ptr(),
                args_9.to_node_ptr(),
                args_10.to_node_ptr(),
            ]),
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
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
    ) -> *mut Node {
        Self::call_stub_r_impl(
            this,
            call_mode,
            descriptor,
            target,
            context,
            initializer_list::of(&[
                args.to_node_ptr(),
                args_2.to_node_ptr(),
                args_3.to_node_ptr(),
                args_4.to_node_ptr(),
                args_5.to_node_ptr(),
                args_6.to_node_ptr(),
                args_7.to_node_ptr(),
                args_8.to_node_ptr(),
                args_9.to_node_ptr(),
            ]),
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
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
    ) -> *mut Node {
        Self::call_stub_r_impl(
            this,
            call_mode,
            descriptor,
            target,
            context,
            initializer_list::of(&[
                args.to_node_ptr(),
                args_2.to_node_ptr(),
                args_3.to_node_ptr(),
                args_4.to_node_ptr(),
                args_5.to_node_ptr(),
                args_6.to_node_ptr(),
                args_7.to_node_ptr(),
                args_8.to_node_ptr(),
            ]),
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
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
    ) -> *mut Node {
        Self::call_stub_r_impl(
            this,
            call_mode,
            descriptor,
            target,
            context,
            initializer_list::of(&[
                args.to_node_ptr(),
                args_2.to_node_ptr(),
                args_3.to_node_ptr(),
                args_4.to_node_ptr(),
                args_5.to_node_ptr(),
                args_6.to_node_ptr(),
                args_7.to_node_ptr(),
            ]),
        )
    }
}

impl TypedCodeAssemblerVariable<Object> {
    #[inline]
    pub unsafe fn assign_object(this: *mut Self, variable: *const Self) {
        CodeAssemblerVariable::bind(this as *mut CodeAssemblerVariable, Self::value(variable).to_node_ptr());
    }
}
