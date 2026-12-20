// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/code-assembler.h

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__utility::pair::{
    pair, pair_MachineType_0b8e, pair_MachineType_TNode_Int32T, pair_MachineType_TNode_IntPtrT,
    pair_MachineType_TNode_IrRegExpData, pair_MachineType_TNode_RawPtrT, pair_MachineType_TNode_String_,
};
use crate::lib::initializer_list::{initializer_list, initializer_list_pair_MachineType_Node_ptr};
use crate::lib::sstream::{ostringstream, stringstream};
use crate::lib::string::basic_string;
use crate::opaque::JSDispatchHandleAliasTag;
use crate::src::base::macros::{Use, implicit_cast};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::CallInterfaceDescriptor;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{
    Float16RawBitsT, Float32T, Float64T, Int16T, Int32T, Int8T, IntPtrT, JSDispatchHandleT, MachineTypeOf_HeapObject,
    MachineTypeOf_Object, MachineTypeOf_Smi, RawPtrT, Simd128T, TNode, TNode_1747, TNode_2846, TNode_3794, TNode_4ac6,
    TNode_5144, TNode_71d7, TNode_7ba5, TNode_82bf, TNode_915d, TNode_JSObjectOrUndefined, TNode_Number,
    TNode_Union_AccessCheckInfo_Undefined, TNode_Union_ArrayList_Undefined, TNode_Union_ByteArray_FixedArray,
    TNode_Union_ByteArray_Smi, TNode_Union_Cell_Smi, TNode_Union_Cell_Undefined, TNode_Union_Code_Smi,
    TNode_Union_CoverageInfo_Undefined, TNode_Union_CppGCManagedBase_Smi, TNode_Union_DescriptorArray_WasmStruct,
    TNode_Union_FeedbackVector_Undefined, TNode_Union_FixedArray_Smi, TNode_Union_FixedArray_Undefined,
    TNode_Union_FixedDoubleArray_Undefined, TNode_Union_HeapNumber_Smi, TNode_Union_InterceptorInfo_Undefined,
    TNode_Union_JSArrayBuffer_Undefined, TNode_Union_JSFunction_Smi, TNode_Union_JSFunction_Undefined,
    TNode_Union_JSObject_TheHole, TNode_Union_JSPromise_Undefined, TNode_Union_JSProxy_Null,
    TNode_Union_JSReceiver_Undefined, TNode_Union_LoadHandler_Smi, TNode_Union_Map_WeakArrayList,
    TNode_Union_Name_Undefined, TNode_Union_Null_JSReceiver, TNode_Union_Null_WasmCustomMapWrapper,
    TNode_Union_PromiseReaction_Smi, TNode_Union_ScopeInfo_Undefined, TNode_Union_Script_SharedFunctionInfo,
    TNode_Union_Script_Undefined, TNode_Union_SharedFunctionInfo_Smi, TNode_Union_Smi_TheHole,
    TNode_Union_Smi_TrustedFixedArray, TNode_Union_Smi_Undefined, TNode_Union_Smi_WeakArrayList,
    TNode_Union_SourceTextModule_TheHole, TNode_Union_StackTraceInfo_TheHole, TNode_Union_String__Undefined,
    TNode_Union_TheHole_JSMessageObject, TNode_Union_Undefined_WeakArrayList, TNode_Union_Undefined_WeakCell,
    TNode_a011, TNode_b1e8, Uint16T, Uint32T, Uint64T, Uint8T, UintPtrT, Word32T, WordT, internal_MachineTypeOf_f5527,
};
use crate::src::common::globals::{
    JSParameterCount, KeyedAccessStoreMode, LanguageMode, SaveFPRegsMode, StubCallMode, kInvalidDispatchHandle_,
    op_shl_KeyedAccessStoreMode, stub_call_mode,
};
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerVariable, CodeAssembler_CheckedNode, CodeAssembler_CheckedNode_Object_0_1,
    CodeAssembler_CheckedNode_Object_1_1, CodeAssembler_CheckedNode_RegExpData_1_1,
    CodeAssembler_CheckedNode_TrustedObject_1_1, CodeAssembler_CheckedNode_Union_Smi_TrustedFixedArray_1_1,
    CodeAssembler_MessageWithSourceLocation, TypedCodeAssemblerVariable,
};
use crate::src::compiler::node::Node;
use crate::src::flags::flags::FlagValues;
use crate::src::ic::handler_configuration::StoreHandler;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::arguments::JSArgumentsObject;
use crate::src::objects::bytecode_array::{BytecodeArray, BytecodeWrapper};
use crate::src::objects::code::{Code, CodeWrapper};
use crate::src::objects::contexts::{Context, NativeContext, ScriptContextTable};
use crate::src::objects::data_handler::DataHandler;
use crate::src::objects::debug_objects::StackTraceInfo;
use crate::src::objects::descriptor_array::EnumCache;
use crate::src::objects::dictionary::SimpleNameDictionary;
use crate::src::objects::elements_kind::{ElementsKind, op_shl};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::{ClosureFeedbackCellArray, FeedbackVector};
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
use crate::src::objects::js_generator::{JSAsyncFunctionObject, JSAsyncGeneratorObject, JSGeneratorObject};
use crate::src::objects::js_list_format::JSListFormat;
use crate::src::objects::js_objects::{
    JSAsyncFromSyncIterator, JSDate, JSGlobalObject, JSObject, JSPrimitiveWrapper, JSReceiver,
};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::js_regexp::{AtomRegExpData, IrRegExpData, JSRegExp, RegExpData, RegExpDataWrapper};
use crate::src::objects::js_weak_refs::JSFinalizationRegistry;
use crate::src::objects::literal_objects::{
    ArrayBoilerplateDescription, ObjectBoilerplateDescription, RegExpBoilerplateDescription,
};
use crate::src::objects::managed::CppGCManagedBase;
use crate::src::objects::map::Map;
use crate::src::objects::megadom_handler::MegaDomHandler;
use crate::src::objects::microtask::Microtask;
use crate::src::objects::module::{JSModuleNamespace, Module};
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::number_string_cache::{DoubleStringCache, SmiStringCache};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Boolean, Oddball, Undefined};
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashSet, OrderedNameDictionary};
use crate::src::objects::promise::PromiseCapability;
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::{PreparseData, SharedFunctionInfo};
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::string::{ExternalString, InternalizedString, String_};
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::tagged_index::TaggedIndex;
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::turbofan_types::TurbofanType;
use crate::src::objects::union::{
    HeapObjectReference, JSAny, JSAnyNotSmi, JSAnyOrSharedFunctionInfo, MaybeObject, Union_14b6,
    Union_BigInt_Boolean_1197, Union_BigInt_Boolean_1e8b, Union_BigInt_Boolean_2f6e, Union_BigInt_Boolean_3a09,
    Union_BigInt_Boolean_b33f, Union_BigInt_HeapNumber_Smi_Undefined, Union_BreakPoint_FixedArray_Undefined,
    Union_FeedbackMetadata_05fe, Union_FixedArrayBase_1c39, Union_FixedArray_8262, Union_FixedArray_Smi_Undefined,
    Union_Foreign_Smi_Undefined, Union_InterceptorInfo_Smi_Undefined, Union_JSBoundFunction_6bb5,
    Union_JSBoundFunction_d7f0, Union_JSFunction_a7c9, Union_JSPromise_98dd, Union_JSReceiver_Map_Tuple2_TheHole,
    Union_JSReceiver_Symbol_Undefined, Union_ScopeInfo_Smi_String_, Union_Smi_HeapNumber_912c,
    Union_Smi_HeapNumber_bc61, internal_Union_e13b5,
};
use crate::src::roots::roots::root_index;
use crate::src::runtime::runtime::Runtime_FunctionId;
use crate::src::wasm::wasm_builtin_list::BuiltinLookup;
use crate::src::wasm::wasm_objects::{
    WasmCustomMap, WasmExportedFunctionData, WasmFuncRef, WasmInternalFunction, WasmModuleObject, WasmStackObject,
};
use crate::src::zone::zone::Zone;
use rt::offset_of;

impl CodeAssembler_CheckedNode<FixedArrayBase, true> {
    #[inline]
    pub unsafe fn to_TNode_OrderedNameDictionary_OrderedNameDictionary(
        this: *mut Self,
    ) -> TNode<OrderedNameDictionary> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<OrderedNameDictionary>::UncheckedCast((*this).node_)
    }
}

impl CodeAssembler_CheckedNode<HeapObject, true> {
    #[inline]
    pub unsafe fn to_TNode_JSSet_JSSet(this: *mut Self) -> TNode<JSSet> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<JSSet>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Oddball_Oddball(this: *mut Self) -> TNode<Oddball> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<Oddball>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_StoreHandler_StoreHandler(this: *mut Self) -> TNode<StoreHandler> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<StoreHandler>::UncheckedCast((*this).node_)
    }
}

impl CodeAssembler_CheckedNode<JSReceiver, true> {
    #[inline]
    pub unsafe fn to_TNode_JSBoundFunction_JSBoundFunction(this: *mut Self) -> TNode<JSBoundFunction> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<JSBoundFunction>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_JSFunctionWithPrototype_JSFunctionWithPrototype(
        this: *mut Self,
    ) -> TNode<JSFunctionWithPrototype> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<JSFunctionWithPrototype>::UncheckedCast((*this).node_)
    }
}

impl CodeAssembler_CheckedNode<Object, false> {
    #[inline]
    pub unsafe fn to_TNode_ArrayBoilerplateDescription_ArrayBoilerplateDescription(
        this: *mut Self,
    ) -> TNode<ArrayBoilerplateDescription> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<ArrayBoilerplateDescription>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_BytecodeWrapper_BytecodeWrapper(this: *mut Self) -> TNode<BytecodeWrapper> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<BytecodeWrapper>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_CppGCManagedBase_CppGCManagedBase(this: *mut Self) -> TNode<CppGCManagedBase> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<CppGCManagedBase>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_EnumCache_EnumCache(this: *mut Self) -> TNode<EnumCache> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<EnumCache>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_FeedbackCell_FeedbackCell(this: *mut Self) -> TNode<FeedbackCell> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<FeedbackCell>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Foreign_Foreign(this: *mut Self) -> TNode<Foreign> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<Foreign>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_InternalizedString_InternalizedString(this: *mut Self) -> TNode<InternalizedString> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<InternalizedString>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_JSFinalizationRegistry_JSFinalizationRegistry(
        this: *mut Self,
    ) -> TNode<JSFinalizationRegistry> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<JSFinalizationRegistry>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_JSWeakCollection_JSWeakCollection(this: *mut Self) -> TNode<JSWeakCollection> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<JSWeakCollection>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Module_Module(this: *mut Self) -> TNode<Module> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<Module>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_ObjectHashTable_ObjectHashTable(this: *mut Self) -> TNode<ObjectHashTable> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<ObjectHashTable>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_PreparseData_PreparseData(this: *mut Self) -> TNode<PreparseData> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<PreparseData>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_PromiseCapability_PromiseCapability(this: *mut Self) -> TNode<PromiseCapability> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<PromiseCapability>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_RegExpDataWrapper_RegExpDataWrapper(this: *mut Self) -> TNode<RegExpDataWrapper> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<RegExpDataWrapper>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Script_Script(this: *mut Self) -> TNode<Script> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<Script>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_StackTraceInfo_StackTraceInfo(this: *mut Self) -> TNode<StackTraceInfo> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<StackTraceInfo>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_TaggedIndex_TaggedIndex(this: *mut Self) -> TNode<TaggedIndex> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<TaggedIndex>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_TurbofanType_TurbofanType(this: *mut Self) -> TNode<TurbofanType> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<TurbofanType>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Union_AccessCheckInfo_Undefined_Union_AccessCheckInfo_Undefined(
        this: *mut Self,
    ) -> TNode_Union_AccessCheckInfo_Undefined {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_Union_AccessCheckInfo_Undefined::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Union_ArrayList_Undefined_Union_ArrayList_Undefined(
        this: *mut Self,
    ) -> TNode_Union_ArrayList_Undefined {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_Union_ArrayList_Undefined::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_1747_0aca(this: *mut Self) -> TNode_1747 {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_1747::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_78c1_2512(this: *mut Self) -> TNode<Union_BigInt_Boolean_3a09> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<Union_BigInt_Boolean_3a09>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_3a06_b19c(this: *mut Self) -> TNode<Union_BigInt_Boolean_2f6e> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<Union_BigInt_Boolean_2f6e>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_9d0c_42e2(this: *mut Self) -> TNode<Union_BigInt_Boolean_b33f> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<Union_BigInt_Boolean_b33f>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_7b04_00e3(this: *mut Self) -> TNode<Union_BigInt_Boolean_1e8b> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<Union_BigInt_Boolean_1e8b>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_9250_3f77(this: *mut Self) -> TNode<Union_BigInt_Boolean_1197> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<Union_BigInt_Boolean_1197>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_3537_86e7(this: *mut Self) -> TNode<Union_BigInt_HeapNumber_Smi_Undefined> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<Union_BigInt_HeapNumber_Smi_Undefined>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_0bb9_139f(this: *mut Self) -> TNode<Union_BreakPoint_FixedArray_Undefined> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<Union_BreakPoint_FixedArray_Undefined>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Union_ByteArray_FixedArray_Union_ByteArray_FixedArray(
        this: *mut Self,
    ) -> TNode_Union_ByteArray_FixedArray {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_Union_ByteArray_FixedArray::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Union_ByteArray_Smi_Union_ByteArray_Smi(this: *mut Self) -> TNode_Union_ByteArray_Smi {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_Union_ByteArray_Smi::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Union_Cell_Smi_Union_Cell_Smi(this: *mut Self) -> TNode_Union_Cell_Smi {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_Union_Cell_Smi::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Union_Cell_Undefined_Union_Cell_Undefined(this: *mut Self) -> TNode_Union_Cell_Undefined {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_Union_Cell_Undefined::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_4989_464e(this: *mut Self) -> TNode<Union_14b6> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<Union_14b6>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Union_Code_Smi_Union_Code_Smi(this: *mut Self) -> TNode_Union_Code_Smi {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_Union_Code_Smi::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Union_CoverageInfo_Undefined_Union_CoverageInfo_Undefined(
        this: *mut Self,
    ) -> TNode_Union_CoverageInfo_Undefined {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_Union_CoverageInfo_Undefined::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Union_CppGCManagedBase_Smi_Union_CppGCManagedBase_Smi(
        this: *mut Self,
    ) -> TNode_Union_CppGCManagedBase_Smi {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_Union_CppGCManagedBase_Smi::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Union_DescriptorArray_WasmStruct_Union_DescriptorArray_WasmStruct(
        this: *mut Self,
    ) -> TNode_Union_DescriptorArray_WasmStruct {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_Union_DescriptorArray_WasmStruct::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_3a19_1ac1(this: *mut Self) -> TNode<Union_FeedbackMetadata_05fe> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<Union_FeedbackMetadata_05fe>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_231a_194d(this: *mut Self) -> TNode<Union_FixedArray_8262> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<Union_FixedArray_8262>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Union_FixedArray_Smi_Undefined_Union_FixedArray_Smi_Undefined(
        this: *mut Self,
    ) -> TNode<Union_FixedArray_Smi_Undefined> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<Union_FixedArray_Smi_Undefined>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Union_FixedArray_Smi_Union_FixedArray_Smi(this: *mut Self) -> TNode_Union_FixedArray_Smi {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_Union_FixedArray_Smi::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Union_FixedArray_Undefined_Union_FixedArray_Undefined(
        this: *mut Self,
    ) -> TNode_Union_FixedArray_Undefined {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_Union_FixedArray_Undefined::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_f673_9bb6(this: *mut Self) -> TNode<Union_FixedArrayBase_1c39> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<Union_FixedArrayBase_1c39>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Union_FixedDoubleArray_Undefined_Union_FixedDoubleArray_Undefined(
        this: *mut Self,
    ) -> TNode_Union_FixedDoubleArray_Undefined {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_Union_FixedDoubleArray_Undefined::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Union_Foreign_Smi_Undefined_Union_Foreign_Smi_Undefined(
        this: *mut Self,
    ) -> TNode<Union_Foreign_Smi_Undefined> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<Union_Foreign_Smi_Undefined>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_3794_cf1c(this: *mut Self) -> TNode_3794 {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_3794::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_82bf_1dd2(this: *mut Self) -> TNode_82bf {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_82bf::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Union_HeapNumber_Smi_Union_HeapNumber_Smi(this: *mut Self) -> TNode_Union_HeapNumber_Smi {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_Union_HeapNumber_Smi::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_9acf_ad14(this: *mut Self) -> TNode<Union_InterceptorInfo_Smi_Undefined> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<Union_InterceptorInfo_Smi_Undefined>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Union_InterceptorInfo_Undefined_Union_InterceptorInfo_Undefined(
        this: *mut Self,
    ) -> TNode_Union_InterceptorInfo_Undefined {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_Union_InterceptorInfo_Undefined::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Union_JSArrayBuffer_Undefined_Union_JSArrayBuffer_Undefined(
        this: *mut Self,
    ) -> TNode_Union_JSArrayBuffer_Undefined {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_Union_JSArrayBuffer_Undefined::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_edde_b4ed(this: *mut Self) -> TNode<Union_JSBoundFunction_6bb5> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<Union_JSBoundFunction_6bb5>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_86fa_3e92(this: *mut Self) -> TNode<Union_JSBoundFunction_d7f0> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<Union_JSBoundFunction_d7f0>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_a011_0984(this: *mut Self) -> TNode_a011 {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_a011::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_7419_8855(this: *mut Self) -> TNode<Union_JSFunction_a7c9> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<Union_JSFunction_a7c9>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Union_JSFunction_Smi_Union_JSFunction_Smi(this: *mut Self) -> TNode_Union_JSFunction_Smi {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_Union_JSFunction_Smi::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Union_JSFunction_Undefined_Union_JSFunction_Undefined(
        this: *mut Self,
    ) -> TNode_Union_JSFunction_Undefined {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_Union_JSFunction_Undefined::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_2846_8e4e(this: *mut Self) -> TNode_2846 {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_2846::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Union_JSObject_TheHole_Union_JSObject_TheHole(
        this: *mut Self,
    ) -> TNode_Union_JSObject_TheHole {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_Union_JSObject_TheHole::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_JSObjectOrUndefined_JSObjectOrUndefined(this: *mut Self) -> TNode_JSObjectOrUndefined {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_JSObjectOrUndefined::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_d8df_1320(this: *mut Self) -> TNode<Union_JSPromise_98dd> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<Union_JSPromise_98dd>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Union_JSPromise_Undefined_Union_JSPromise_Undefined(
        this: *mut Self,
    ) -> TNode_Union_JSPromise_Undefined {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_Union_JSPromise_Undefined::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Union_JSProxy_Null_Union_JSProxy_Null(this: *mut Self) -> TNode_Union_JSProxy_Null {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_Union_JSProxy_Null::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_809c_8f8d(this: *mut Self) -> TNode<Union_JSReceiver_Symbol_Undefined> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<Union_JSReceiver_Symbol_Undefined>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Union_JSReceiver_Undefined_Union_JSReceiver_Undefined(
        this: *mut Self,
    ) -> TNode_Union_JSReceiver_Undefined {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_Union_JSReceiver_Undefined::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Union_LoadHandler_Smi_Union_LoadHandler_Smi(this: *mut Self) -> TNode_Union_LoadHandler_Smi {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_Union_LoadHandler_Smi::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Union_Map_WeakArrayList_Union_Map_WeakArrayList(
        this: *mut Self,
    ) -> TNode_Union_Map_WeakArrayList {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_Union_Map_WeakArrayList::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Union_Name_Undefined_Union_Name_Undefined(this: *mut Self) -> TNode_Union_Name_Undefined {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_Union_Name_Undefined::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Union_Null_WasmCustomMapWrapper_Union_Null_WasmCustomMapWrapper(
        this: *mut Self,
    ) -> TNode_Union_Null_WasmCustomMapWrapper {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_Union_Null_WasmCustomMapWrapper::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_915d_c58a(this: *mut Self) -> TNode_915d {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_915d::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Union_PromiseReaction_Smi_Union_PromiseReaction_Smi(
        this: *mut Self,
    ) -> TNode_Union_PromiseReaction_Smi {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_Union_PromiseReaction_Smi::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_5144_9a46(this: *mut Self) -> TNode_5144 {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_5144::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Union_ScopeInfo_Smi_String__Union_ScopeInfo_Smi_String_(
        this: *mut Self,
    ) -> TNode<Union_ScopeInfo_Smi_String_> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<Union_ScopeInfo_Smi_String_>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Union_ScopeInfo_Undefined_Union_ScopeInfo_Undefined(
        this: *mut Self,
    ) -> TNode_Union_ScopeInfo_Undefined {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_Union_ScopeInfo_Undefined::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Union_Script_SharedFunctionInfo_Union_Script_SharedFunctionInfo(
        this: *mut Self,
    ) -> TNode_Union_Script_SharedFunctionInfo {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_Union_Script_SharedFunctionInfo::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Union_Script_Undefined_Union_Script_Undefined(
        this: *mut Self,
    ) -> TNode_Union_Script_Undefined {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_Union_Script_Undefined::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Union_SharedFunctionInfo_Smi_Union_SharedFunctionInfo_Smi(
        this: *mut Self,
    ) -> TNode_Union_SharedFunctionInfo_Smi {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_Union_SharedFunctionInfo_Smi::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_4ac6_54fe(this: *mut Self) -> TNode_4ac6 {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_4ac6::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Union_Smi_TheHole_Union_Smi_TheHole(this: *mut Self) -> TNode_Union_Smi_TheHole {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_Union_Smi_TheHole::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Union_Smi_Undefined_Union_Smi_Undefined(this: *mut Self) -> TNode_Union_Smi_Undefined {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_Union_Smi_Undefined::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Union_Smi_WeakArrayList_Union_Smi_WeakArrayList(
        this: *mut Self,
    ) -> TNode_Union_Smi_WeakArrayList {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_Union_Smi_WeakArrayList::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Union_SourceTextModule_TheHole_Union_SourceTextModule_TheHole(
        this: *mut Self,
    ) -> TNode_Union_SourceTextModule_TheHole {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_Union_SourceTextModule_TheHole::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Union_StackTraceInfo_TheHole_Union_StackTraceInfo_TheHole(
        this: *mut Self,
    ) -> TNode_Union_StackTraceInfo_TheHole {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_Union_StackTraceInfo_TheHole::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Union_String__Undefined_Union_String__Undefined(
        this: *mut Self,
    ) -> TNode_Union_String__Undefined {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_Union_String__Undefined::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Union_Undefined_WeakArrayList_Union_Undefined_WeakArrayList(
        this: *mut Self,
    ) -> TNode_Union_Undefined_WeakArrayList {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_Union_Undefined_WeakArrayList::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Union_Undefined_WeakCell_Union_Undefined_WeakCell(
        this: *mut Self,
    ) -> TNode_Union_Undefined_WeakCell {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_Union_Undefined_WeakCell::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_b1e8_5dfc(this: *mut Self) -> TNode_b1e8 {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_b1e8::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_WasmCustomMap_WasmCustomMap(this: *mut Self) -> TNode<WasmCustomMap> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<WasmCustomMap>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_WasmFuncRef_WasmFuncRef(this: *mut Self) -> TNode<WasmFuncRef> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<WasmFuncRef>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_WasmModuleObject_WasmModuleObject(this: *mut Self) -> TNode<WasmModuleObject> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<WasmModuleObject>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_WasmStackObject_WasmStackObject(this: *mut Self) -> TNode<WasmStackObject> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<WasmStackObject>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_WeakArrayList_WeakArrayList(this: *mut Self) -> TNode<WeakArrayList> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<WeakArrayList>::UncheckedCast((*this).node_)
    }
}

impl CodeAssembler_CheckedNode_Object_0_1 {
    #[inline]
    pub unsafe fn to_TNode_Union_Smi_TrustedFixedArray_Union_Smi_TrustedFixedArray(
        this: *mut Self,
    ) -> TNode_Union_Smi_TrustedFixedArray {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_Union_Smi_TrustedFixedArray::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_71d7_4ef8(this: *mut Self) -> TNode_71d7 {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_71d7::UncheckedCast((*this).node_)
    }
}

impl CodeAssembler_CheckedNode<Object, true> {
    #[inline]
    pub unsafe fn to_TNode_AccessorInfo_AccessorInfo(this: *mut Self) -> TNode<AccessorInfo> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<AccessorInfo>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_CodeWrapper_CodeWrapper(this: *mut Self) -> TNode<CodeWrapper> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<CodeWrapper>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_DoubleStringCache_DoubleStringCache(this: *mut Self) -> TNode<DoubleStringCache> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<DoubleStringCache>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_JSArgumentsObject_JSArgumentsObject(this: *mut Self) -> TNode<JSArgumentsObject> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<JSArgumentsObject>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_JSArrayIterator_JSArrayIterator(this: *mut Self) -> TNode<JSArrayIterator> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<JSArrayIterator>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_JSAsyncFromSyncIterator_JSAsyncFromSyncIterator(
        this: *mut Self,
    ) -> TNode<JSAsyncFromSyncIterator> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<JSAsyncFromSyncIterator>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_JSDate_JSDate(this: *mut Self) -> TNode<JSDate> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<JSDate>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_JSGlobalObject_JSGlobalObject(this: *mut Self) -> TNode<JSGlobalObject> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<JSGlobalObject>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_JSListFormat_JSListFormat(this: *mut Self) -> TNode<JSListFormat> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<JSListFormat>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_JSSetIterator_JSSetIterator(this: *mut Self) -> TNode<JSSetIterator> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<JSSetIterator>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_RegExpBoilerplateDescription_RegExpBoilerplateDescription(
        this: *mut Self,
    ) -> TNode<RegExpBoilerplateDescription> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<RegExpBoilerplateDescription>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_ScriptContextTable_ScriptContextTable(this: *mut Self) -> TNode<ScriptContextTable> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<ScriptContextTable>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_SimpleNameDictionary_SimpleNameDictionary(this: *mut Self) -> TNode<SimpleNameDictionary> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<SimpleNameDictionary>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_SmiStringCache_SmiStringCache(this: *mut Self) -> TNode<SmiStringCache> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<SmiStringCache>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_SourceTextModule_SourceTextModule(this: *mut Self) -> TNode<SourceTextModule> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<SourceTextModule>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_7ba5_7cb7(this: *mut Self) -> TNode_7ba5 {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_7ba5::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_616a_c320(this: *mut Self) -> TNode<Union_JSReceiver_Map_Tuple2_TheHole> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<Union_JSReceiver_Map_Tuple2_TheHole>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Union_Null_JSReceiver_Union_Null_JSReceiver(this: *mut Self) -> TNode_Union_Null_JSReceiver {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_Union_Null_JSReceiver::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_5217_bbf2(this: *mut Self) -> TNode<Union_Smi_HeapNumber_bc61> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<Union_Smi_HeapNumber_bc61>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_JSAnyOrSharedFunctionInfo_JSAnyOrSharedFunctionInfo(
        this: *mut Self,
    ) -> TNode<JSAnyOrSharedFunctionInfo> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<JSAnyOrSharedFunctionInfo>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_e828_f7a4(this: *mut Self) -> TNode<Union_Smi_HeapNumber_912c> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<Union_Smi_HeapNumber_912c>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_Union_TheHole_JSMessageObject_Union_TheHole_JSMessageObject(
        this: *mut Self,
    ) -> TNode_Union_TheHole_JSMessageObject {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_Union_TheHole_JSMessageObject::UncheckedCast((*this).node_)
    }
}

impl CodeAssembler_CheckedNode_Object_1_1 {
    #[inline]
    pub unsafe fn to_TNode_TrustedObject_TrustedObject(this: *mut Self) -> TNode<TrustedObject> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<TrustedObject>::UncheckedCast((*this).node_)
    }
}

impl CodeAssembler_CheckedNode_RegExpData_1_1 {
    #[inline]
    pub unsafe fn to_TNode_AtomRegExpData_AtomRegExpData(this: *mut Self) -> TNode<AtomRegExpData> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<AtomRegExpData>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_IrRegExpData_IrRegExpData(this: *mut Self) -> TNode<IrRegExpData> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<IrRegExpData>::UncheckedCast((*this).node_)
    }
}

impl CodeAssembler_CheckedNode<String_, true> {
    #[inline]
    pub unsafe fn to_TNode_ExternalString_ExternalString(this: *mut Self) -> TNode<ExternalString> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<ExternalString>::UncheckedCast((*this).node_)
    }
}

impl CodeAssembler_CheckedNode_TrustedObject_1_1 {
    #[inline]
    pub unsafe fn to_TNode_RegExpData_RegExpData(this: *mut Self) -> TNode<RegExpData> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<RegExpData>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_WasmExportedFunctionData_WasmExportedFunctionData(
        this: *mut Self,
    ) -> TNode<WasmExportedFunctionData> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<WasmExportedFunctionData>::UncheckedCast((*this).node_)
    }
}

impl CodeAssembler_CheckedNode<JSAny, true> {
    #[inline]
    pub unsafe fn to_TNode_JSMap_JSMap(this: *mut Self) -> TNode<JSMap> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<JSMap>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_JSModuleNamespace_JSModuleNamespace(this: *mut Self) -> TNode<JSModuleNamespace> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<JSModuleNamespace>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_JSWeakMap_JSWeakMap(this: *mut Self) -> TNode<JSWeakMap> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<JSWeakMap>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_JSWeakSet_JSWeakSet(this: *mut Self) -> TNode<JSWeakSet> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<JSWeakSet>::UncheckedCast((*this).node_)
    }
}

impl CodeAssembler_CheckedNode<MaybeObject, true> {
    #[inline]
    pub unsafe fn to_TNode_MegaDomHandler_MegaDomHandler(this: *mut Self) -> TNode<MegaDomHandler> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<MegaDomHandler>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_HeapObjectReference_HeapObjectReference(this: *mut Self) -> TNode<HeapObjectReference> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<HeapObjectReference>::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_WeakHomomorphicFixedArray_WeakHomomorphicFixedArray(
        this: *mut Self,
    ) -> TNode<WeakHomomorphicFixedArray> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<WeakHomomorphicFixedArray>::UncheckedCast((*this).node_)
    }
}

impl CodeAssembler {
    /// Since TrustedCasts are inherently unsafe the "legitimation" shall document
    /// the reasoning behind its safe use.
    #[inline]
    pub unsafe fn TrustedCast_AtomRegExpData_RegExpData(
        this: *mut Self,
        value: TNode<RegExpData>,
        legitimation: *const i8,
        location: *const i8,
    ) -> TNode<AtomRegExpData> {
        CodeAssembler_CheckedNode_RegExpData_1_1::to_TNode_AtomRegExpData_AtomRegExpData(
            &mut Self::TrustedCastImpl_T::<RegExpData>(this, value, location),
        )
    }

    #[inline]
    pub unsafe fn TrustedCast_BytecodeArray_Object(
        this: *mut Self,
        value: TNode<Object>,
        legitimation: *const i8,
        location: *const i8,
    ) -> TNode<BytecodeArray> {
        CodeAssembler_CheckedNode_Object_1_1::to_TNode_BytecodeArray(&mut Self::TrustedCastImpl_T::<Object>(
            this, value, location,
        ))
    }

    #[inline]
    pub unsafe fn TrustedCast_IrRegExpData_RegExpData(
        this: *mut Self,
        value: TNode<RegExpData>,
        legitimation: *const i8,
        location: *const i8,
    ) -> TNode<IrRegExpData> {
        CodeAssembler_CheckedNode_RegExpData_1_1::to_TNode_IrRegExpData_IrRegExpData(&mut Self::TrustedCastImpl_T::<
            RegExpData,
        >(
            this, value, location
        ))
    }

    #[inline]
    pub unsafe fn TrustedCast_RegExpData_TrustedObject(
        this: *mut Self,
        value: TNode<TrustedObject>,
        legitimation: *const i8,
        location: *const i8,
    ) -> TNode<RegExpData> {
        CodeAssembler_CheckedNode_TrustedObject_1_1::to_TNode_RegExpData_RegExpData(&mut Self::TrustedCastImpl_T::<
            TrustedObject,
        >(
            this, value, location
        ))
    }

    #[inline]
    pub unsafe fn TrustedCast_f9a2(
        this: *mut Self,
        value: TNode_Union_Smi_TrustedFixedArray,
        legitimation: *const i8,
        location: *const i8,
    ) -> TNode<TrustedFixedArray> {
        CodeAssembler_CheckedNode_Union_Smi_TrustedFixedArray_1_1::to_TNode_TrustedFixedArray(
            &mut Self::TrustedCastImpl_T::<internal_Union_e13b5<Smi, TrustedFixedArray>>(this, value, location),
        )
    }

    #[inline]
    pub unsafe fn TrustedCast_TrustedObject_Object(
        this: *mut Self,
        value: TNode<Object>,
        legitimation: *const i8,
        location: *const i8,
    ) -> TNode<TrustedObject> {
        CodeAssembler_CheckedNode_Object_1_1::to_TNode_TrustedObject_TrustedObject(
            &mut Self::TrustedCastImpl_T::<Object>(this, value, location),
        )
    }

    #[inline]
    pub unsafe fn TrustedCast_c871(
        this: *mut Self,
        value: TNode<TrustedObject>,
        legitimation: *const i8,
        location: *const i8,
    ) -> TNode<WasmExportedFunctionData> {
        CodeAssembler_CheckedNode_TrustedObject_1_1::to_TNode_WasmExportedFunctionData_WasmExportedFunctionData(
            &mut Self::TrustedCastImpl_T::<TrustedObject>(this, value, location),
        )
    }

    #[inline]
    pub unsafe fn TrustedCast_0d16(
        this: *mut Self,
        value: TNode<TrustedObject>,
        legitimation: *const i8,
        location: *const i8,
    ) -> TNode<WasmInternalFunction> {
        CodeAssembler_CheckedNode_TrustedObject_1_1::to_TNode_WasmInternalFunction(&mut Self::TrustedCastImpl_T::<
            TrustedObject,
        >(this, value, location))
    }

    #[inline]
    pub unsafe fn TrustedCast_BytecodeArray(
        this: *mut Self,
        value: *mut Node,
        legitimation: *const i8,
        location: *const i8,
    ) -> TNode<BytecodeArray> {
        CodeAssembler_CheckedNode_Object_0_1::to_TNode_BytecodeArray(&mut Self::TrustedCastImpl(this, value, location))
    }

    #[inline]
    pub unsafe fn TrustedCast_Code(
        this: *mut Self,
        value: *mut Node,
        legitimation: *const i8,
        location: *const i8,
    ) -> TNode<Code> {
        CodeAssembler_CheckedNode_Object_0_1::to_TNode_Code(&mut Self::TrustedCastImpl(this, value, location))
    }

    #[inline]
    pub unsafe fn TrustedCast_Smi(
        this: *mut Self,
        value: *mut Node,
        legitimation: *const i8,
        location: *const i8,
    ) -> TNode<Smi> {
        CodeAssembler_CheckedNode_Object_0_1::to_TNode_Smi(&mut Self::TrustedCastImpl(this, value, location))
    }

    #[inline]
    pub unsafe fn TrustedCast_TrustedFixedArray(
        this: *mut Self,
        value: *mut Node,
        legitimation: *const i8,
        location: *const i8,
    ) -> TNode<TrustedFixedArray> {
        CodeAssembler_CheckedNode_Object_0_1::to_TNode_TrustedFixedArray(&mut Self::TrustedCastImpl(
            this, value, location,
        ))
    }

    #[inline]
    pub unsafe fn TrustedCast_Union_Smi_TrustedFixedArray(
        this: *mut Self,
        value: *mut Node,
        legitimation: *const i8,
        location: *const i8,
    ) -> TNode_Union_Smi_TrustedFixedArray {
        CodeAssembler_CheckedNode_Object_0_1::to_TNode_Union_Smi_TrustedFixedArray_Union_Smi_TrustedFixedArray(
            &mut Self::TrustedCastImpl(this, value, location),
        )
    }

    #[inline]
    pub unsafe fn TrustedCast_6bc7(
        this: *mut Self,
        value: *mut Node,
        legitimation: *const i8,
        location: *const i8,
    ) -> TNode_71d7 {
        CodeAssembler_CheckedNode_Object_0_1::to_TNode_71d7_4ef8(&mut Self::TrustedCastImpl(this, value, location))
    }

    #[inline]
    pub unsafe fn TrustedCast_WasmInternalFunction(
        this: *mut Self,
        value: *mut Node,
        legitimation: *const i8,
        location: *const i8,
    ) -> TNode<WasmInternalFunction> {
        CodeAssembler_CheckedNode_Object_0_1::to_TNode_WasmInternalFunction(&mut Self::TrustedCastImpl(
            this, value, location,
        ))
    }

    #[inline]
    pub unsafe fn SmiConstant_LanguageMode(this: *mut Self, value: LanguageMode) -> TNode<Smi> {
        Self::SmiConstant(this, value as i32)
    }

    #[inline]
    pub unsafe fn Parameter_AllocationSite(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<AllocationSite> {
        rt::local!(message, stringstream);
        stringstream::ctor(message);
        let _message = rt::guard(message);
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.FileName(),
                    ),
                    c":".as_ptr(),
                ),
                loc.Line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t_1, basic_string<i8>);
            stringstream::str__const(t_1.p(), message);
            <basic_string<i8>>::__Cr_size_const_a6eef(t_1.live()).wrapping_add(1)
        };
        let message_dup = Zone::internal_AllocateArray_usize_115_61ec7::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    stringstream::str__const(t_2.p(), message);
                    t_2.live()
                })),
            );
        }
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_AllocationSite(&mut Self::Cast(
            this,
            Self::UntypedParameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn Parameter_ArrayBoilerplateDescription(
        this: *mut Self,
        value: i32,
        loc: SourceLocation,
    ) -> TNode<ArrayBoilerplateDescription> {
        rt::local!(message, stringstream);
        stringstream::ctor(message);
        let _message = rt::guard(message);
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.FileName(),
                    ),
                    c":".as_ptr(),
                ),
                loc.Line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t_1, basic_string<i8>);
            stringstream::str__const(t_1.p(), message);
            <basic_string<i8>>::__Cr_size_const_a6eef(t_1.live()).wrapping_add(1)
        };
        let message_dup = Zone::internal_AllocateArray_usize_115_61ec7::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    stringstream::str__const(t_2.p(), message);
                    t_2.live()
                })),
            );
        }
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_ArrayBoilerplateDescription_ArrayBoilerplateDescription(
            &mut Self::Cast(this, Self::UntypedParameter(this, value), message_dup),
        )
    }

    #[inline]
    pub unsafe fn Parameter_Boolean(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<Boolean> {
        rt::local!(message, stringstream);
        stringstream::ctor(message);
        let _message = rt::guard(message);
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.FileName(),
                    ),
                    c":".as_ptr(),
                ),
                loc.Line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t_1, basic_string<i8>);
            stringstream::str__const(t_1.p(), message);
            <basic_string<i8>>::__Cr_size_const_a6eef(t_1.live()).wrapping_add(1)
        };
        let message_dup = Zone::internal_AllocateArray_usize_115_61ec7::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    stringstream::str__const(t_2.p(), message);
                    t_2.live()
                })),
            );
        }
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_Boolean(&mut Self::Cast(
            this,
            Self::UntypedParameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn Parameter_BytecodeArray(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<BytecodeArray> {
        rt::local!(message, stringstream);
        stringstream::ctor(message);
        let _message = rt::guard(message);
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.FileName(),
                    ),
                    c":".as_ptr(),
                ),
                loc.Line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t_1, basic_string<i8>);
            stringstream::str__const(t_1.p(), message);
            <basic_string<i8>>::__Cr_size_const_a6eef(t_1.live()).wrapping_add(1)
        };
        let message_dup = Zone::internal_AllocateArray_usize_115_61ec7::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    stringstream::str__const(t_2.p(), message);
                    t_2.live()
                })),
            );
        }
        Self::TrustedCast_BytecodeArray(
            this,
            Self::UntypedParameter(this, value),
            c"TODO: Should we check parameters?".as_ptr(),
            message_dup,
        )
    }

    #[inline]
    pub unsafe fn Parameter_DataHandler(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<DataHandler> {
        rt::local!(message, stringstream);
        stringstream::ctor(message);
        let _message = rt::guard(message);
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.FileName(),
                    ),
                    c":".as_ptr(),
                ),
                loc.Line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t_1, basic_string<i8>);
            stringstream::str__const(t_1.p(), message);
            <basic_string<i8>>::__Cr_size_const_a6eef(t_1.live()).wrapping_add(1)
        };
        let message_dup = Zone::internal_AllocateArray_usize_115_61ec7::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    stringstream::str__const(t_2.p(), message);
                    t_2.live()
                })),
            );
        }
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_DataHandler(&mut Self::Cast(
            this,
            Self::UntypedParameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn Parameter_EphemeronHashTable(
        this: *mut Self,
        value: i32,
        loc: SourceLocation,
    ) -> TNode<EphemeronHashTable> {
        rt::local!(message, stringstream);
        stringstream::ctor(message);
        let _message = rt::guard(message);
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.FileName(),
                    ),
                    c":".as_ptr(),
                ),
                loc.Line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t_1, basic_string<i8>);
            stringstream::str__const(t_1.p(), message);
            <basic_string<i8>>::__Cr_size_const_a6eef(t_1.live()).wrapping_add(1)
        };
        let message_dup = Zone::internal_AllocateArray_usize_115_61ec7::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    stringstream::str__const(t_2.p(), message);
                    t_2.live()
                })),
            );
        }
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_EphemeronHashTable(&mut Self::Cast(
            this,
            Self::UntypedParameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn Parameter_FeedbackCell(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<FeedbackCell> {
        rt::local!(message, stringstream);
        stringstream::ctor(message);
        let _message = rt::guard(message);
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.FileName(),
                    ),
                    c":".as_ptr(),
                ),
                loc.Line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t_1, basic_string<i8>);
            stringstream::str__const(t_1.p(), message);
            <basic_string<i8>>::__Cr_size_const_a6eef(t_1.live()).wrapping_add(1)
        };
        let message_dup = Zone::internal_AllocateArray_usize_115_61ec7::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    stringstream::str__const(t_2.p(), message);
                    t_2.live()
                })),
            );
        }
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_FeedbackCell_FeedbackCell(&mut Self::Cast(
            this,
            Self::UntypedParameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn Parameter_FeedbackVector(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<FeedbackVector> {
        rt::local!(message, stringstream);
        stringstream::ctor(message);
        let _message = rt::guard(message);
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.FileName(),
                    ),
                    c":".as_ptr(),
                ),
                loc.Line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t_1, basic_string<i8>);
            stringstream::str__const(t_1.p(), message);
            <basic_string<i8>>::__Cr_size_const_a6eef(t_1.live()).wrapping_add(1)
        };
        let message_dup = Zone::internal_AllocateArray_usize_115_61ec7::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    stringstream::str__const(t_2.p(), message);
                    t_2.live()
                })),
            );
        }
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_FeedbackVector(&mut Self::Cast(
            this,
            Self::UntypedParameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn Parameter_FixedArray(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<FixedArray> {
        rt::local!(message, stringstream);
        stringstream::ctor(message);
        let _message = rt::guard(message);
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.FileName(),
                    ),
                    c":".as_ptr(),
                ),
                loc.Line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t_1, basic_string<i8>);
            stringstream::str__const(t_1.p(), message);
            <basic_string<i8>>::__Cr_size_const_a6eef(t_1.live()).wrapping_add(1)
        };
        let message_dup = Zone::internal_AllocateArray_usize_115_61ec7::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    stringstream::str__const(t_2.p(), message);
                    t_2.live()
                })),
            );
        }
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_FixedArray(&mut Self::Cast(
            this,
            Self::UntypedParameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn Parameter_FixedArrayBase(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<FixedArrayBase> {
        rt::local!(message, stringstream);
        stringstream::ctor(message);
        let _message = rt::guard(message);
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.FileName(),
                    ),
                    c":".as_ptr(),
                ),
                loc.Line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t_1, basic_string<i8>);
            stringstream::str__const(t_1.p(), message);
            <basic_string<i8>>::__Cr_size_const_a6eef(t_1.live()).wrapping_add(1)
        };
        let message_dup = Zone::internal_AllocateArray_usize_115_61ec7::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    stringstream::str__const(t_2.p(), message);
                    t_2.live()
                })),
            );
        }
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_FixedArrayBase(&mut Self::Cast(
            this,
            Self::UntypedParameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn Parameter_HeapObject(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<HeapObject> {
        rt::local!(message, stringstream);
        stringstream::ctor(message);
        let _message = rt::guard(message);
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.FileName(),
                    ),
                    c":".as_ptr(),
                ),
                loc.Line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t_1, basic_string<i8>);
            stringstream::str__const(t_1.p(), message);
            <basic_string<i8>>::__Cr_size_const_a6eef(t_1.live()).wrapping_add(1)
        };
        let message_dup = Zone::internal_AllocateArray_usize_115_61ec7::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    stringstream::str__const(t_2.p(), message);
                    t_2.live()
                })),
            );
        }
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_HeapObject(&mut Self::Cast(
            this,
            Self::UntypedParameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn Parameter_JSArray(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<JSArray> {
        rt::local!(message, stringstream);
        stringstream::ctor(message);
        let _message = rt::guard(message);
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.FileName(),
                    ),
                    c":".as_ptr(),
                ),
                loc.Line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t_1, basic_string<i8>);
            stringstream::str__const(t_1.p(), message);
            <basic_string<i8>>::__Cr_size_const_a6eef(t_1.live()).wrapping_add(1)
        };
        let message_dup = Zone::internal_AllocateArray_usize_115_61ec7::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    stringstream::str__const(t_2.p(), message);
                    t_2.live()
                })),
            );
        }
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_JSArray(&mut Self::Cast(
            this,
            Self::UntypedParameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn Parameter_JSAsyncFunctionObject(
        this: *mut Self,
        value: i32,
        loc: SourceLocation,
    ) -> TNode<JSAsyncFunctionObject> {
        rt::local!(message, stringstream);
        stringstream::ctor(message);
        let _message = rt::guard(message);
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.FileName(),
                    ),
                    c":".as_ptr(),
                ),
                loc.Line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t_1, basic_string<i8>);
            stringstream::str__const(t_1.p(), message);
            <basic_string<i8>>::__Cr_size_const_a6eef(t_1.live()).wrapping_add(1)
        };
        let message_dup = Zone::internal_AllocateArray_usize_115_61ec7::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    stringstream::str__const(t_2.p(), message);
                    t_2.live()
                })),
            );
        }
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_JSAsyncFunctionObject(&mut Self::Cast(
            this,
            Self::UntypedParameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn Parameter_JSAsyncGeneratorObject(
        this: *mut Self,
        value: i32,
        loc: SourceLocation,
    ) -> TNode<JSAsyncGeneratorObject> {
        rt::local!(message, stringstream);
        stringstream::ctor(message);
        let _message = rt::guard(message);
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.FileName(),
                    ),
                    c":".as_ptr(),
                ),
                loc.Line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t_1, basic_string<i8>);
            stringstream::str__const(t_1.p(), message);
            <basic_string<i8>>::__Cr_size_const_a6eef(t_1.live()).wrapping_add(1)
        };
        let message_dup = Zone::internal_AllocateArray_usize_115_61ec7::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    stringstream::str__const(t_2.p(), message);
                    t_2.live()
                })),
            );
        }
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_JSAsyncGeneratorObject(&mut Self::Cast(
            this,
            Self::UntypedParameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn Parameter_JSFunction(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<JSFunction> {
        rt::local!(message, stringstream);
        stringstream::ctor(message);
        let _message = rt::guard(message);
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.FileName(),
                    ),
                    c":".as_ptr(),
                ),
                loc.Line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t_1, basic_string<i8>);
            stringstream::str__const(t_1.p(), message);
            <basic_string<i8>>::__Cr_size_const_a6eef(t_1.live()).wrapping_add(1)
        };
        let message_dup = Zone::internal_AllocateArray_usize_115_61ec7::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    stringstream::str__const(t_2.p(), message);
                    t_2.live()
                })),
            );
        }
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_JSFunction(&mut Self::Cast(
            this,
            Self::UntypedParameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn Parameter_JSGeneratorObject(
        this: *mut Self,
        value: i32,
        loc: SourceLocation,
    ) -> TNode<JSGeneratorObject> {
        rt::local!(message, stringstream);
        stringstream::ctor(message);
        let _message = rt::guard(message);
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.FileName(),
                    ),
                    c":".as_ptr(),
                ),
                loc.Line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t_1, basic_string<i8>);
            stringstream::str__const(t_1.p(), message);
            <basic_string<i8>>::__Cr_size_const_a6eef(t_1.live()).wrapping_add(1)
        };
        let message_dup = Zone::internal_AllocateArray_usize_115_61ec7::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    stringstream::str__const(t_2.p(), message);
                    t_2.live()
                })),
            );
        }
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_JSGeneratorObject(&mut Self::Cast(
            this,
            Self::UntypedParameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn Parameter_JSMapIterator(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<JSMapIterator> {
        rt::local!(message, stringstream);
        stringstream::ctor(message);
        let _message = rt::guard(message);
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.FileName(),
                    ),
                    c":".as_ptr(),
                ),
                loc.Line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t_1, basic_string<i8>);
            stringstream::str__const(t_1.p(), message);
            <basic_string<i8>>::__Cr_size_const_a6eef(t_1.live()).wrapping_add(1)
        };
        let message_dup = Zone::internal_AllocateArray_usize_115_61ec7::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    stringstream::str__const(t_2.p(), message);
                    t_2.live()
                })),
            );
        }
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_JSMapIterator(&mut Self::Cast(
            this,
            Self::UntypedParameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn Parameter_JSObject(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<JSObject> {
        rt::local!(message, stringstream);
        stringstream::ctor(message);
        let _message = rt::guard(message);
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.FileName(),
                    ),
                    c":".as_ptr(),
                ),
                loc.Line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t_1, basic_string<i8>);
            stringstream::str__const(t_1.p(), message);
            <basic_string<i8>>::__Cr_size_const_a6eef(t_1.live()).wrapping_add(1)
        };
        let message_dup = Zone::internal_AllocateArray_usize_115_61ec7::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    stringstream::str__const(t_2.p(), message);
                    t_2.live()
                })),
            );
        }
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_JSObject(&mut Self::Cast(
            this,
            Self::UntypedParameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn Parameter_JSPrimitiveWrapper(
        this: *mut Self,
        value: i32,
        loc: SourceLocation,
    ) -> TNode<JSPrimitiveWrapper> {
        rt::local!(message, stringstream);
        stringstream::ctor(message);
        let _message = rt::guard(message);
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.FileName(),
                    ),
                    c":".as_ptr(),
                ),
                loc.Line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t_1, basic_string<i8>);
            stringstream::str__const(t_1.p(), message);
            <basic_string<i8>>::__Cr_size_const_a6eef(t_1.live()).wrapping_add(1)
        };
        let message_dup = Zone::internal_AllocateArray_usize_115_61ec7::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    stringstream::str__const(t_2.p(), message);
                    t_2.live()
                })),
            );
        }
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_JSPrimitiveWrapper(&mut Self::Cast(
            this,
            Self::UntypedParameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn Parameter_JSPromise(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<JSPromise> {
        rt::local!(message, stringstream);
        stringstream::ctor(message);
        let _message = rt::guard(message);
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.FileName(),
                    ),
                    c":".as_ptr(),
                ),
                loc.Line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t_1, basic_string<i8>);
            stringstream::str__const(t_1.p(), message);
            <basic_string<i8>>::__Cr_size_const_a6eef(t_1.live()).wrapping_add(1)
        };
        let message_dup = Zone::internal_AllocateArray_usize_115_61ec7::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    stringstream::str__const(t_2.p(), message);
                    t_2.live()
                })),
            );
        }
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_JSPromise(&mut Self::Cast(
            this,
            Self::UntypedParameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn Parameter_JSProxy(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<JSProxy> {
        rt::local!(message, stringstream);
        stringstream::ctor(message);
        let _message = rt::guard(message);
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.FileName(),
                    ),
                    c":".as_ptr(),
                ),
                loc.Line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t_1, basic_string<i8>);
            stringstream::str__const(t_1.p(), message);
            <basic_string<i8>>::__Cr_size_const_a6eef(t_1.live()).wrapping_add(1)
        };
        let message_dup = Zone::internal_AllocateArray_usize_115_61ec7::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    stringstream::str__const(t_2.p(), message);
                    t_2.live()
                })),
            );
        }
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_JSProxy(&mut Self::Cast(
            this,
            Self::UntypedParameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn Parameter_JSReceiver(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<JSReceiver> {
        rt::local!(message, stringstream);
        stringstream::ctor(message);
        let _message = rt::guard(message);
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.FileName(),
                    ),
                    c":".as_ptr(),
                ),
                loc.Line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t_1, basic_string<i8>);
            stringstream::str__const(t_1.p(), message);
            <basic_string<i8>>::__Cr_size_const_a6eef(t_1.live()).wrapping_add(1)
        };
        let message_dup = Zone::internal_AllocateArray_usize_115_61ec7::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    stringstream::str__const(t_2.p(), message);
                    t_2.live()
                })),
            );
        }
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_JSReceiver(&mut Self::Cast(
            this,
            Self::UntypedParameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn Parameter_JSRegExp(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<JSRegExp> {
        rt::local!(message, stringstream);
        stringstream::ctor(message);
        let _message = rt::guard(message);
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.FileName(),
                    ),
                    c":".as_ptr(),
                ),
                loc.Line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t_1, basic_string<i8>);
            stringstream::str__const(t_1.p(), message);
            <basic_string<i8>>::__Cr_size_const_a6eef(t_1.live()).wrapping_add(1)
        };
        let message_dup = Zone::internal_AllocateArray_usize_115_61ec7::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    stringstream::str__const(t_2.p(), message);
                    t_2.live()
                })),
            );
        }
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_JSRegExp(&mut Self::Cast(
            this,
            Self::UntypedParameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn Parameter_JSWeakCollection(
        this: *mut Self,
        value: i32,
        loc: SourceLocation,
    ) -> TNode<JSWeakCollection> {
        rt::local!(message, stringstream);
        stringstream::ctor(message);
        let _message = rt::guard(message);
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.FileName(),
                    ),
                    c":".as_ptr(),
                ),
                loc.Line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t_1, basic_string<i8>);
            stringstream::str__const(t_1.p(), message);
            <basic_string<i8>>::__Cr_size_const_a6eef(t_1.live()).wrapping_add(1)
        };
        let message_dup = Zone::internal_AllocateArray_usize_115_61ec7::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    stringstream::str__const(t_2.p(), message);
                    t_2.live()
                })),
            );
        }
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_JSWeakCollection_JSWeakCollection(&mut Self::Cast(
            this,
            Self::UntypedParameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn Parameter_JSWrappedFunction(
        this: *mut Self,
        value: i32,
        loc: SourceLocation,
    ) -> TNode<JSWrappedFunction> {
        rt::local!(message, stringstream);
        stringstream::ctor(message);
        let _message = rt::guard(message);
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.FileName(),
                    ),
                    c":".as_ptr(),
                ),
                loc.Line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t_1, basic_string<i8>);
            stringstream::str__const(t_1.p(), message);
            <basic_string<i8>>::__Cr_size_const_a6eef(t_1.live()).wrapping_add(1)
        };
        let message_dup = Zone::internal_AllocateArray_usize_115_61ec7::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    stringstream::str__const(t_2.p(), message);
                    t_2.live()
                })),
            );
        }
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_JSWrappedFunction(&mut Self::Cast(
            this,
            Self::UntypedParameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn Parameter_Map(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<Map> {
        rt::local!(message, stringstream);
        stringstream::ctor(message);
        let _message = rt::guard(message);
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.FileName(),
                    ),
                    c":".as_ptr(),
                ),
                loc.Line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t_1, basic_string<i8>);
            stringstream::str__const(t_1.p(), message);
            <basic_string<i8>>::__Cr_size_const_a6eef(t_1.live()).wrapping_add(1)
        };
        let message_dup = Zone::internal_AllocateArray_usize_115_61ec7::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    stringstream::str__const(t_2.p(), message);
                    t_2.live()
                })),
            );
        }
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_Map(&mut Self::Cast(
            this,
            Self::UntypedParameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn Parameter_Microtask(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<Microtask> {
        rt::local!(message, stringstream);
        stringstream::ctor(message);
        let _message = rt::guard(message);
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.FileName(),
                    ),
                    c":".as_ptr(),
                ),
                loc.Line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t_1, basic_string<i8>);
            stringstream::str__const(t_1.p(), message);
            <basic_string<i8>>::__Cr_size_const_a6eef(t_1.live()).wrapping_add(1)
        };
        let message_dup = Zone::internal_AllocateArray_usize_115_61ec7::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    stringstream::str__const(t_2.p(), message);
                    t_2.live()
                })),
            );
        }
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_Microtask(&mut Self::Cast(
            this,
            Self::UntypedParameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn Parameter_Name(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<Name> {
        rt::local!(message, stringstream);
        stringstream::ctor(message);
        let _message = rt::guard(message);
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.FileName(),
                    ),
                    c":".as_ptr(),
                ),
                loc.Line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t_1, basic_string<i8>);
            stringstream::str__const(t_1.p(), message);
            <basic_string<i8>>::__Cr_size_const_a6eef(t_1.live()).wrapping_add(1)
        };
        let message_dup = Zone::internal_AllocateArray_usize_115_61ec7::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    stringstream::str__const(t_2.p(), message);
                    t_2.live()
                })),
            );
        }
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_Name(&mut Self::Cast(
            this,
            Self::UntypedParameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn Parameter_NativeContext(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<NativeContext> {
        rt::local!(message, stringstream);
        stringstream::ctor(message);
        let _message = rt::guard(message);
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.FileName(),
                    ),
                    c":".as_ptr(),
                ),
                loc.Line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t_1, basic_string<i8>);
            stringstream::str__const(t_1.p(), message);
            <basic_string<i8>>::__Cr_size_const_a6eef(t_1.live()).wrapping_add(1)
        };
        let message_dup = Zone::internal_AllocateArray_usize_115_61ec7::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    stringstream::str__const(t_2.p(), message);
                    t_2.live()
                })),
            );
        }
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_NativeContext(&mut Self::Cast(
            this,
            Self::UntypedParameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn Parameter_Object(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<Object> {
        rt::local!(message, stringstream);
        stringstream::ctor(message);
        let _message = rt::guard(message);
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.FileName(),
                    ),
                    c":".as_ptr(),
                ),
                loc.Line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t_1, basic_string<i8>);
            stringstream::str__const(t_1.p(), message);
            <basic_string<i8>>::__Cr_size_const_a6eef(t_1.live()).wrapping_add(1)
        };
        let message_dup = Zone::internal_AllocateArray_usize_115_61ec7::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    stringstream::str__const(t_2.p(), message);
                    t_2.live()
                })),
            );
        }
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_Object(&mut Self::Cast(
            this,
            Self::UntypedParameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn Parameter_ObjectBoilerplateDescription(
        this: *mut Self,
        value: i32,
        loc: SourceLocation,
    ) -> TNode<ObjectBoilerplateDescription> {
        rt::local!(message, stringstream);
        stringstream::ctor(message);
        let _message = rt::guard(message);
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.FileName(),
                    ),
                    c":".as_ptr(),
                ),
                loc.Line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t_1, basic_string<i8>);
            stringstream::str__const(t_1.p(), message);
            <basic_string<i8>>::__Cr_size_const_a6eef(t_1.live()).wrapping_add(1)
        };
        let message_dup = Zone::internal_AllocateArray_usize_115_61ec7::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    stringstream::str__const(t_2.p(), message);
                    t_2.live()
                })),
            );
        }
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_ObjectBoilerplateDescription(&mut Self::Cast(
            this,
            Self::UntypedParameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn Parameter_OrderedHashMap(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<OrderedHashMap> {
        rt::local!(message, stringstream);
        stringstream::ctor(message);
        let _message = rt::guard(message);
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.FileName(),
                    ),
                    c":".as_ptr(),
                ),
                loc.Line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t_1, basic_string<i8>);
            stringstream::str__const(t_1.p(), message);
            <basic_string<i8>>::__Cr_size_const_a6eef(t_1.live()).wrapping_add(1)
        };
        let message_dup = Zone::internal_AllocateArray_usize_115_61ec7::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    stringstream::str__const(t_2.p(), message);
                    t_2.live()
                })),
            );
        }
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_OrderedHashMap(&mut Self::Cast(
            this,
            Self::UntypedParameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn Parameter_OrderedHashSet(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<OrderedHashSet> {
        rt::local!(message, stringstream);
        stringstream::ctor(message);
        let _message = rt::guard(message);
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.FileName(),
                    ),
                    c":".as_ptr(),
                ),
                loc.Line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t_1, basic_string<i8>);
            stringstream::str__const(t_1.p(), message);
            <basic_string<i8>>::__Cr_size_const_a6eef(t_1.live()).wrapping_add(1)
        };
        let message_dup = Zone::internal_AllocateArray_usize_115_61ec7::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    stringstream::str__const(t_2.p(), message);
                    t_2.live()
                })),
            );
        }
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_OrderedHashSet(&mut Self::Cast(
            this,
            Self::UntypedParameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn Parameter_RegExpMatchInfo(
        this: *mut Self,
        value: i32,
        loc: SourceLocation,
    ) -> TNode<RegExpMatchInfo> {
        rt::local!(message, stringstream);
        stringstream::ctor(message);
        let _message = rt::guard(message);
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.FileName(),
                    ),
                    c":".as_ptr(),
                ),
                loc.Line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t_1, basic_string<i8>);
            stringstream::str__const(t_1.p(), message);
            <basic_string<i8>>::__Cr_size_const_a6eef(t_1.live()).wrapping_add(1)
        };
        let message_dup = Zone::internal_AllocateArray_usize_115_61ec7::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    stringstream::str__const(t_2.p(), message);
                    t_2.live()
                })),
            );
        }
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_RegExpMatchInfo(&mut Self::Cast(
            this,
            Self::UntypedParameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn Parameter_SharedFunctionInfo(
        this: *mut Self,
        value: i32,
        loc: SourceLocation,
    ) -> TNode<SharedFunctionInfo> {
        rt::local!(message, stringstream);
        stringstream::ctor(message);
        let _message = rt::guard(message);
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.FileName(),
                    ),
                    c":".as_ptr(),
                ),
                loc.Line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t_1, basic_string<i8>);
            stringstream::str__const(t_1.p(), message);
            <basic_string<i8>>::__Cr_size_const_a6eef(t_1.live()).wrapping_add(1)
        };
        let message_dup = Zone::internal_AllocateArray_usize_115_61ec7::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    stringstream::str__const(t_2.p(), message);
                    t_2.live()
                })),
            );
        }
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_SharedFunctionInfo(&mut Self::Cast(
            this,
            Self::UntypedParameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn Parameter_Smi(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<Smi> {
        rt::local!(message, stringstream);
        stringstream::ctor(message);
        let _message = rt::guard(message);
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.FileName(),
                    ),
                    c":".as_ptr(),
                ),
                loc.Line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t_1, basic_string<i8>);
            stringstream::str__const(t_1.p(), message);
            <basic_string<i8>>::__Cr_size_const_a6eef(t_1.live()).wrapping_add(1)
        };
        let message_dup = Zone::internal_AllocateArray_usize_115_61ec7::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    stringstream::str__const(t_2.p(), message);
                    t_2.live()
                })),
            );
        }
        Self::TrustedCast_Smi(
            this,
            Self::UntypedParameter(this, value),
            c"TODO: Should we check parameters?".as_ptr(),
            message_dup,
        )
    }

    #[inline]
    pub unsafe fn Parameter_String_(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<String_> {
        rt::local!(message, stringstream);
        stringstream::ctor(message);
        let _message = rt::guard(message);
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.FileName(),
                    ),
                    c":".as_ptr(),
                ),
                loc.Line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t_1, basic_string<i8>);
            stringstream::str__const(t_1.p(), message);
            <basic_string<i8>>::__Cr_size_const_a6eef(t_1.live()).wrapping_add(1)
        };
        let message_dup = Zone::internal_AllocateArray_usize_115_61ec7::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    stringstream::str__const(t_2.p(), message);
                    t_2.live()
                })),
            );
        }
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_String_(&mut Self::Cast(
            this,
            Self::UntypedParameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn Parameter_Symbol(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<Symbol> {
        rt::local!(message, stringstream);
        stringstream::ctor(message);
        let _message = rt::guard(message);
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.FileName(),
                    ),
                    c":".as_ptr(),
                ),
                loc.Line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t_1, basic_string<i8>);
            stringstream::str__const(t_1.p(), message);
            <basic_string<i8>>::__Cr_size_const_a6eef(t_1.live()).wrapping_add(1)
        };
        let message_dup = Zone::internal_AllocateArray_usize_115_61ec7::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    stringstream::str__const(t_2.p(), message);
                    t_2.live()
                })),
            );
        }
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_Symbol(&mut Self::Cast(
            this,
            Self::UntypedParameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn Parameter_TaggedIndex(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<TaggedIndex> {
        rt::local!(message, stringstream);
        stringstream::ctor(message);
        let _message = rt::guard(message);
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.FileName(),
                    ),
                    c":".as_ptr(),
                ),
                loc.Line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t_1, basic_string<i8>);
            stringstream::str__const(t_1.p(), message);
            <basic_string<i8>>::__Cr_size_const_a6eef(t_1.live()).wrapping_add(1)
        };
        let message_dup = Zone::internal_AllocateArray_usize_115_61ec7::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    stringstream::str__const(t_2.p(), message);
                    t_2.live()
                })),
            );
        }
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_TaggedIndex_TaggedIndex(&mut Self::Cast(
            this,
            Self::UntypedParameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn Parameter_Union_FeedbackVector_Undefined(
        this: *mut Self,
        value: i32,
        loc: SourceLocation,
    ) -> TNode_Union_FeedbackVector_Undefined {
        rt::local!(message, stringstream);
        stringstream::ctor(message);
        let _message = rt::guard(message);
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.FileName(),
                    ),
                    c":".as_ptr(),
                ),
                loc.Line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t_1, basic_string<i8>);
            stringstream::str__const(t_1.p(), message);
            <basic_string<i8>>::__Cr_size_const_a6eef(t_1.live()).wrapping_add(1)
        };
        let message_dup = Zone::internal_AllocateArray_usize_115_61ec7::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    stringstream::str__const(t_2.p(), message);
                    t_2.live()
                })),
            );
        }
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_Union_FeedbackVector_Undefined(&mut Self::Cast(
            this,
            Self::UntypedParameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn Parameter_JSAnyNotSmi(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<JSAnyNotSmi> {
        rt::local!(message, stringstream);
        stringstream::ctor(message);
        let _message = rt::guard(message);
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.FileName(),
                    ),
                    c":".as_ptr(),
                ),
                loc.Line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t_1, basic_string<i8>);
            stringstream::str__const(t_1.p(), message);
            <basic_string<i8>>::__Cr_size_const_a6eef(t_1.live()).wrapping_add(1)
        };
        let message_dup = Zone::internal_AllocateArray_usize_115_61ec7::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    stringstream::str__const(t_2.p(), message);
                    t_2.live()
                })),
            );
        }
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_JSAnyNotSmi(&mut Self::Cast(
            this,
            Self::UntypedParameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<JSAny> {
        rt::local!(message, stringstream);
        stringstream::ctor(message);
        let _message = rt::guard(message);
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.FileName(),
                    ),
                    c":".as_ptr(),
                ),
                loc.Line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t_1, basic_string<i8>);
            stringstream::str__const(t_1.p(), message);
            <basic_string<i8>>::__Cr_size_const_a6eef(t_1.live()).wrapping_add(1)
        };
        let message_dup = Zone::internal_AllocateArray_usize_115_61ec7::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    stringstream::str__const(t_2.p(), message);
                    t_2.live()
                })),
            );
        }
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_JSAny(&mut Self::Cast(
            this,
            Self::UntypedParameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn Parameter_Number(this: *mut Self, value: i32, loc: SourceLocation) -> TNode_Number {
        rt::local!(message, stringstream);
        stringstream::ctor(message);
        let _message = rt::guard(message);
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.FileName(),
                    ),
                    c":".as_ptr(),
                ),
                loc.Line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t_1, basic_string<i8>);
            stringstream::str__const(t_1.p(), message);
            <basic_string<i8>>::__Cr_size_const_a6eef(t_1.live()).wrapping_add(1)
        };
        let message_dup = Zone::internal_AllocateArray_usize_115_61ec7::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    stringstream::str__const(t_2.p(), message);
                    t_2.live()
                })),
            );
        }
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_Number(&mut Self::Cast(
            this,
            Self::UntypedParameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn Comment(this: *mut Self, message: CodeAssembler_MessageWithSourceLocation) {
        if !FlagValues::code_comments.to_bool() {
            return;
        }
        rt::local!(s, ostringstream);
        ostringstream::ctor(s);
        let _s = rt::guard(s);
        {
            let unused_tmp_array_for_use_macro: [Use; 1] =
                [Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(s as *mut ostream, message.message))];
        }
        if message.loc.to_bool() {
            {
                rt::temp!(t_1, basic_string<i8>);
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(s as *mut ostream, c" - ".as_ptr()),
                    {
                        SourceLocation::ToString(t_1.p(), &raw const message.loc);
                        t_1.live()
                    },
                );
            }
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            ostringstream::str_(t_2.p(), s);
            Self::EmitComment(this, t_2.live());
        }
    }

    #[inline]
    pub unsafe fn Comment_i8_array_ref_c23a(
        this: *mut Self,
        message: CodeAssembler_MessageWithSourceLocation,
        args: *const [i8; 18],
        args_3: *const [i8; 5],
        args_4: *const [i8; 18],
    ) {
        if !FlagValues::code_comments.to_bool() {
            return;
        }
        rt::local!(s, ostringstream);
        ostringstream::ctor(s);
        let _s = rt::guard(s);
        {
            let unused_tmp_array_for_use_macro: [Use; 4] = [
                Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(s as *mut ostream, message.message)),
                Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(s as *mut ostream, args as *const i8)),
                Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(s as *mut ostream, args_3 as *const i8)),
                Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(s as *mut ostream, args_4 as *const i8)),
            ];
        }
        if message.loc.to_bool() {
            {
                rt::temp!(t_1, basic_string<i8>);
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(s as *mut ostream, c" - ".as_ptr()),
                    {
                        SourceLocation::ToString(t_1.p(), &raw const message.loc);
                        t_1.live()
                    },
                );
            }
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            ostringstream::str_(t_2.p(), s);
            Self::EmitComment(this, t_2.live());
        }
    }

    #[inline]
    pub unsafe fn Comment_ElementsKind_ref_629a(
        this: *mut Self,
        message: CodeAssembler_MessageWithSourceLocation,
        args: *mut ElementsKind,
        args_3: *const [i8; 5],
        args_4: *mut ElementsKind,
    ) {
        if !FlagValues::code_comments.to_bool() {
            return;
        }
        rt::local!(s, ostringstream);
        ostringstream::ctor(s);
        let _s = rt::guard(s);
        {
            let unused_tmp_array_for_use_macro: [Use; 4] = [
                Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(s as *mut ostream, message.message)),
                Use::new::<ostream>(op_shl(s as *mut ostream, *args)),
                Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(s as *mut ostream, args_3 as *const i8)),
                Use::new::<ostream>(op_shl(s as *mut ostream, *args_4)),
            ];
        }
        if message.loc.to_bool() {
            {
                rt::temp!(t_1, basic_string<i8>);
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(s as *mut ostream, c" - ".as_ptr()),
                    {
                        SourceLocation::ToString(t_1.p(), &raw const message.loc);
                        t_1.live()
                    },
                );
            }
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            ostringstream::str_(t_2.p(), s);
            Self::EmitComment(this, t_2.live());
        }
    }

    #[inline]
    pub unsafe fn Comment_KeyedAccessStoreMode_ref(
        this: *mut Self,
        message: CodeAssembler_MessageWithSourceLocation,
        args: *mut KeyedAccessStoreMode,
    ) {
        if !FlagValues::code_comments.to_bool() {
            return;
        }
        rt::local!(s, ostringstream);
        ostringstream::ctor(s);
        let _s = rt::guard(s);
        {
            let unused_tmp_array_for_use_macro: [Use; 2] = [
                Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(s as *mut ostream, message.message)),
                Use::new::<ostream>(op_shl_KeyedAccessStoreMode(s as *mut ostream, *args)),
            ];
        }
        if message.loc.to_bool() {
            {
                rt::temp!(t_1, basic_string<i8>);
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(s as *mut ostream, c" - ".as_ptr()),
                    {
                        SourceLocation::ToString(t_1.p(), &raw const message.loc);
                        t_1.live()
                    },
                );
            }
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            ostringstream::str_(t_2.p(), s);
            Self::EmitComment(this, t_2.live());
        }
    }

    #[inline]
    pub unsafe fn Load_HeapObject(this: *mut Self, base: *mut Node) -> TNode<HeapObject> {
        Self::UncheckedCast_Node_ptr::<HeapObject>(this, Self::Load(this, MachineTypeOf_HeapObject::value, base))
    }

    #[inline]
    pub unsafe fn Load_Int32T(this: *mut Self, base: *mut Node) -> TNode<Int32T> {
        Self::UncheckedCast_Node_ptr::<Int32T>(
            this,
            Self::Load(this, internal_MachineTypeOf_f5527::<Int32T>::internal_value_eaeb3, base),
        )
    }

    #[inline]
    pub unsafe fn Load_IntPtrT(this: *mut Self, base: *mut Node) -> TNode<IntPtrT> {
        Self::UncheckedCast_Node_ptr::<IntPtrT>(
            this,
            Self::Load(this, internal_MachineTypeOf_f5527::<IntPtrT>::internal_value_35bf8, base),
        )
    }

    #[inline]
    pub unsafe fn Load_Object(this: *mut Self, base: *mut Node) -> TNode<Object> {
        Self::UncheckedCast_Node_ptr::<Object>(this, Self::Load(this, MachineTypeOf_Object::value, base))
    }

    #[inline]
    pub unsafe fn Load_Simd128T(this: *mut Self, base: *mut Node) -> TNode<Simd128T> {
        Self::UncheckedCast_Node_ptr::<Simd128T>(
            this,
            Self::Load(this, internal_MachineTypeOf_f5527::<Simd128T>::internal_value_7164b, base),
        )
    }

    #[inline]
    pub unsafe fn Load_Uint16T(this: *mut Self, base: *mut Node) -> TNode<Uint16T> {
        Self::UncheckedCast_Node_ptr::<Uint16T>(
            this,
            Self::Load(this, internal_MachineTypeOf_f5527::<Uint16T>::internal_value_9610e, base),
        )
    }

    #[inline]
    pub unsafe fn Load_Uint32T(this: *mut Self, base: *mut Node) -> TNode<Uint32T> {
        Self::UncheckedCast_Node_ptr::<Uint32T>(
            this,
            Self::Load(this, internal_MachineTypeOf_f5527::<Uint32T>::internal_value_c38d9, base),
        )
    }

    #[inline]
    pub unsafe fn Load_Uint64T(this: *mut Self, base: *mut Node) -> TNode<Uint64T> {
        Self::UncheckedCast_Node_ptr::<Uint64T>(
            this,
            Self::Load(this, internal_MachineTypeOf_f5527::<Uint64T>::internal_value_e6629, base),
        )
    }

    #[inline]
    pub unsafe fn Load_Uint8T(this: *mut Self, base: *mut Node) -> TNode<Uint8T> {
        Self::UncheckedCast_Node_ptr::<Uint8T>(
            this,
            Self::Load(this, internal_MachineTypeOf_f5527::<Uint8T>::internal_value_fa665, base),
        )
    }

    #[inline]
    pub unsafe fn Load_UintPtrT(this: *mut Self, base: *mut Node) -> TNode<UintPtrT> {
        Self::UncheckedCast_Node_ptr::<UintPtrT>(
            this,
            Self::Load(this, internal_MachineTypeOf_f5527::<UintPtrT>::internal_value_bae5b, base),
        )
    }

    #[inline]
    pub unsafe fn Load_Float16RawBitsT(
        this: *mut Self,
        base: *mut Node,
        offset: TNode<WordT>,
    ) -> TNode<Float16RawBitsT> {
        Self::UncheckedCast_Node_ptr::<Float16RawBitsT>(
            this,
            Self::Load_MachineType_Node_ptr_Node_ptr(
                this,
                internal_MachineTypeOf_f5527::<Float16RawBitsT>::internal_value_1ed81,
                base,
                offset.to_Node_ptr(),
            ),
        )
    }

    #[inline]
    pub unsafe fn Load_Float32T(this: *mut Self, base: *mut Node, offset: TNode<WordT>) -> TNode<Float32T> {
        Self::UncheckedCast_Node_ptr::<Float32T>(
            this,
            Self::Load_MachineType_Node_ptr_Node_ptr(
                this,
                internal_MachineTypeOf_f5527::<Float32T>::internal_value_61762,
                base,
                offset.to_Node_ptr(),
            ),
        )
    }

    #[inline]
    pub unsafe fn Load_Float64T(this: *mut Self, base: *mut Node, offset: TNode<WordT>) -> TNode<Float64T> {
        Self::UncheckedCast_Node_ptr::<Float64T>(
            this,
            Self::Load_MachineType_Node_ptr_Node_ptr(
                this,
                internal_MachineTypeOf_f5527::<Float64T>::internal_value_cc3df,
                base,
                offset.to_Node_ptr(),
            ),
        )
    }

    #[inline]
    pub unsafe fn Load_Int16T(this: *mut Self, base: *mut Node, offset: TNode<WordT>) -> TNode<Int16T> {
        Self::UncheckedCast_Node_ptr::<Int16T>(
            this,
            Self::Load_MachineType_Node_ptr_Node_ptr(
                this,
                internal_MachineTypeOf_f5527::<Int16T>::internal_value_caa5e,
                base,
                offset.to_Node_ptr(),
            ),
        )
    }

    #[inline]
    pub unsafe fn Load_Int32T_TNode_WordT(this: *mut Self, base: *mut Node, offset: TNode<WordT>) -> TNode<Int32T> {
        Self::UncheckedCast_Node_ptr::<Int32T>(
            this,
            Self::Load_MachineType_Node_ptr_Node_ptr(
                this,
                internal_MachineTypeOf_f5527::<Int32T>::internal_value_eaeb3,
                base,
                offset.to_Node_ptr(),
            ),
        )
    }

    #[inline]
    pub unsafe fn Load_Int8T(this: *mut Self, base: *mut Node, offset: TNode<WordT>) -> TNode<Int8T> {
        Self::UncheckedCast_Node_ptr::<Int8T>(
            this,
            Self::Load_MachineType_Node_ptr_Node_ptr(
                this,
                internal_MachineTypeOf_f5527::<Int8T>::internal_value_9b75a,
                base,
                offset.to_Node_ptr(),
            ),
        )
    }

    #[inline]
    pub unsafe fn Load_IntPtrT_TNode_WordT(this: *mut Self, base: *mut Node, offset: TNode<WordT>) -> TNode<IntPtrT> {
        Self::UncheckedCast_Node_ptr::<IntPtrT>(
            this,
            Self::Load_MachineType_Node_ptr_Node_ptr(
                this,
                internal_MachineTypeOf_f5527::<IntPtrT>::internal_value_35bf8,
                base,
                offset.to_Node_ptr(),
            ),
        )
    }

    #[inline]
    pub unsafe fn Load_Object_TNode_WordT(this: *mut Self, base: *mut Node, offset: TNode<WordT>) -> TNode<Object> {
        Self::UncheckedCast_Node_ptr::<Object>(
            this,
            Self::Load_MachineType_Node_ptr_Node_ptr(this, MachineTypeOf_Object::value, base, offset.to_Node_ptr()),
        )
    }

    #[inline]
    pub unsafe fn Load_Smi(this: *mut Self, base: *mut Node, offset: TNode<WordT>) -> TNode<Smi> {
        Self::UncheckedCast_Node_ptr::<Smi>(
            this,
            Self::Load_MachineType_Node_ptr_Node_ptr(this, MachineTypeOf_Smi::value, base, offset.to_Node_ptr()),
        )
    }

    #[inline]
    pub unsafe fn Load_Uint16T_TNode_WordT(this: *mut Self, base: *mut Node, offset: TNode<WordT>) -> TNode<Uint16T> {
        Self::UncheckedCast_Node_ptr::<Uint16T>(
            this,
            Self::Load_MachineType_Node_ptr_Node_ptr(
                this,
                internal_MachineTypeOf_f5527::<Uint16T>::internal_value_9610e,
                base,
                offset.to_Node_ptr(),
            ),
        )
    }

    #[inline]
    pub unsafe fn Load_Uint32T_TNode_WordT(this: *mut Self, base: *mut Node, offset: TNode<WordT>) -> TNode<Uint32T> {
        Self::UncheckedCast_Node_ptr::<Uint32T>(
            this,
            Self::Load_MachineType_Node_ptr_Node_ptr(
                this,
                internal_MachineTypeOf_f5527::<Uint32T>::internal_value_c38d9,
                base,
                offset.to_Node_ptr(),
            ),
        )
    }

    #[inline]
    pub unsafe fn Load_Uint64T_TNode_WordT(this: *mut Self, base: *mut Node, offset: TNode<WordT>) -> TNode<Uint64T> {
        Self::UncheckedCast_Node_ptr::<Uint64T>(
            this,
            Self::Load_MachineType_Node_ptr_Node_ptr(
                this,
                internal_MachineTypeOf_f5527::<Uint64T>::internal_value_e6629,
                base,
                offset.to_Node_ptr(),
            ),
        )
    }

    #[inline]
    pub unsafe fn Load_Uint8T_TNode_WordT(this: *mut Self, base: *mut Node, offset: TNode<WordT>) -> TNode<Uint8T> {
        Self::UncheckedCast_Node_ptr::<Uint8T>(
            this,
            Self::Load_MachineType_Node_ptr_Node_ptr(
                this,
                internal_MachineTypeOf_f5527::<Uint8T>::internal_value_fa665,
                base,
                offset.to_Node_ptr(),
            ),
        )
    }

    #[inline]
    pub unsafe fn Load_UintPtrT_TNode_WordT(this: *mut Self, base: *mut Node, offset: TNode<WordT>) -> TNode<UintPtrT> {
        Self::UncheckedCast_Node_ptr::<UintPtrT>(
            this,
            Self::Load_MachineType_Node_ptr_Node_ptr(
                this,
                internal_MachineTypeOf_f5527::<UintPtrT>::internal_value_bae5b,
                base,
                offset.to_Node_ptr(),
            ),
        )
    }

    #[inline]
    pub unsafe fn LoadImmutable_RawPtrT(this: *mut Self, base: *mut Node, offset: TNode<WordT>) -> TNode<RawPtrT> {
        Self::UncheckedCast_Node_ptr::<RawPtrT>(
            this,
            Self::LoadImmutable_Node_ptr(
                this,
                internal_MachineTypeOf_f5527::<RawPtrT>::internal_value_6e3e8,
                base,
                offset.to_Node_ptr(),
            ),
        )
    }

    #[inline]
    pub unsafe fn AtomicLoad_Int16T(
        this: *mut Self,
        order: AtomicMemoryOrder,
        base: TNode<RawPtrT>,
        offset: TNode<WordT>,
    ) -> TNode<Int16T> {
        Self::UncheckedCast_Node_ptr::<Int16T>(
            this,
            Self::AtomicLoad(this, internal_MachineTypeOf_f5527::<Int16T>::internal_value_caa5e, order, base, offset),
        )
    }

    #[inline]
    pub unsafe fn AtomicLoad_Int32T(
        this: *mut Self,
        order: AtomicMemoryOrder,
        base: TNode<RawPtrT>,
        offset: TNode<WordT>,
    ) -> TNode<Int32T> {
        Self::UncheckedCast_Node_ptr::<Int32T>(
            this,
            Self::AtomicLoad(this, internal_MachineTypeOf_f5527::<Int32T>::internal_value_eaeb3, order, base, offset),
        )
    }

    #[inline]
    pub unsafe fn AtomicLoad_Int8T(
        this: *mut Self,
        order: AtomicMemoryOrder,
        base: TNode<RawPtrT>,
        offset: TNode<WordT>,
    ) -> TNode<Int8T> {
        Self::UncheckedCast_Node_ptr::<Int8T>(
            this,
            Self::AtomicLoad(this, internal_MachineTypeOf_f5527::<Int8T>::internal_value_9b75a, order, base, offset),
        )
    }

    #[inline]
    pub unsafe fn AtomicLoad_Uint16T(
        this: *mut Self,
        order: AtomicMemoryOrder,
        base: TNode<RawPtrT>,
        offset: TNode<WordT>,
    ) -> TNode<Uint16T> {
        Self::UncheckedCast_Node_ptr::<Uint16T>(
            this,
            Self::AtomicLoad(this, internal_MachineTypeOf_f5527::<Uint16T>::internal_value_9610e, order, base, offset),
        )
    }

    #[inline]
    pub unsafe fn AtomicLoad_Uint32T(
        this: *mut Self,
        order: AtomicMemoryOrder,
        base: TNode<RawPtrT>,
        offset: TNode<WordT>,
    ) -> TNode<Uint32T> {
        Self::UncheckedCast_Node_ptr::<Uint32T>(
            this,
            Self::AtomicLoad(this, internal_MachineTypeOf_f5527::<Uint32T>::internal_value_c38d9, order, base, offset),
        )
    }

    #[inline]
    pub unsafe fn AtomicLoad_Uint8T(
        this: *mut Self,
        order: AtomicMemoryOrder,
        base: TNode<RawPtrT>,
        offset: TNode<WordT>,
    ) -> TNode<Uint8T> {
        Self::UncheckedCast_Node_ptr::<Uint8T>(
            this,
            Self::AtomicLoad(this, internal_MachineTypeOf_f5527::<Uint8T>::internal_value_fa665, order, base, offset),
        )
    }

    #[inline]
    pub unsafe fn UnalignedLoad_Uint64T(
        this: *mut Self,
        base: TNode<RawPtrT>,
        offset: TNode<IntPtrT>,
    ) -> TNode<Uint64T> {
        let mt = internal_MachineTypeOf_f5527::<Uint64T>::internal_value_e6629;
        Self::UncheckedCast_Node_ptr::<Uint64T>(
            this,
            Self::UnalignedLoad(this, mt, base, TNode::<WordT>::new_T::<IntPtrT>(offset)),
        )
    }

    pub unsafe fn AtomicAdd64_IntPtrT_plain(
        p0: *mut Self,
        p1: usize,
        p2: usize,
        p3: usize,
        p4: usize,
    ) -> TNode<IntPtrT> {
        Self::AtomicAdd64::<IntPtrT>(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn AtomicAdd64_UintPtrT_plain(
        p0: *mut Self,
        p1: usize,
        p2: usize,
        p3: usize,
        p4: usize,
    ) -> TNode<UintPtrT> {
        Self::AtomicAdd64::<UintPtrT>(
            p0,
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            rt::same_bytes(p3),
            rt::same_bytes(p4),
        )
    }

    pub unsafe fn AtomicSub64_IntPtrT_plain(
        p0: *mut Self,
        p1: usize,
        p2: usize,
        p3: usize,
        p4: usize,
    ) -> TNode<IntPtrT> {
        Self::AtomicSub64::<IntPtrT>(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn AtomicSub64_UintPtrT_plain(
        p0: *mut Self,
        p1: usize,
        p2: usize,
        p3: usize,
        p4: usize,
    ) -> TNode<UintPtrT> {
        Self::AtomicSub64::<UintPtrT>(
            p0,
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            rt::same_bytes(p3),
            rt::same_bytes(p4),
        )
    }

    pub unsafe fn AtomicAnd64_IntPtrT_plain(
        p0: *mut Self,
        p1: usize,
        p2: usize,
        p3: usize,
        p4: usize,
    ) -> TNode<IntPtrT> {
        Self::AtomicAnd64::<IntPtrT>(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn AtomicAnd64_UintPtrT_plain(
        p0: *mut Self,
        p1: usize,
        p2: usize,
        p3: usize,
        p4: usize,
    ) -> TNode<UintPtrT> {
        Self::AtomicAnd64::<UintPtrT>(
            p0,
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            rt::same_bytes(p3),
            rt::same_bytes(p4),
        )
    }

    pub unsafe fn AtomicOr64_IntPtrT_plain(
        p0: *mut Self,
        p1: usize,
        p2: usize,
        p3: usize,
        p4: usize,
    ) -> TNode<IntPtrT> {
        Self::AtomicOr64::<IntPtrT>(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn AtomicOr64_UintPtrT_plain(
        p0: *mut Self,
        p1: usize,
        p2: usize,
        p3: usize,
        p4: usize,
    ) -> TNode<UintPtrT> {
        Self::AtomicOr64::<UintPtrT>(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn AtomicXor64_IntPtrT_plain(
        p0: *mut Self,
        p1: usize,
        p2: usize,
        p3: usize,
        p4: usize,
    ) -> TNode<IntPtrT> {
        Self::AtomicXor64::<IntPtrT>(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn AtomicXor64_UintPtrT_plain(
        p0: *mut Self,
        p1: usize,
        p2: usize,
        p3: usize,
        p4: usize,
    ) -> TNode<UintPtrT> {
        Self::AtomicXor64::<UintPtrT>(
            p0,
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            rt::same_bytes(p3),
            rt::same_bytes(p4),
        )
    }

    /// Calls
    #[inline]
    pub unsafe fn CallRuntime_Object_d691(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<JSReceiver>,
        args_4: TNode<Name>,
        args_5: TNode<Object>,
        args_6: TNode<Smi>,
        args_7: TNode<HeapObject>,
        args_8: TNode<TaggedIndex>,
    ) -> TNode<Object> {
        Self::UncheckedCast_Node_ptr::<Object>(
            this,
            Self::CallRuntimeImpl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin_: &[
                        implicit_cast::<Object>(TNode::<Object>::new_T::<JSReceiver>(args)),
                        implicit_cast::<Object>(TNode::<Object>::new_T::<Name>(args_4)),
                        implicit_cast::<Object>(args_5),
                        implicit_cast::<Object>(TNode::<Object>::new_T::<Smi>(args_6)),
                        implicit_cast::<Object>(TNode::<Object>::new_T::<HeapObject>(args_7)),
                        implicit_cast::<Object>(TNode::<Object>::new_T::<TaggedIndex>(args_8)),
                    ] as *const [TNode<Object>; 6] as *const TNode<Object>,
                    __size_: 6,
                },
            ),
        )
    }

    #[inline]
    pub unsafe fn CallRuntime_Object_ccbf(
        this: *mut Self,
        function: Runtime_FunctionId,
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
        Self::UncheckedCast_Node_ptr::<Object>(
            this,
            Self::CallRuntimeImpl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin_: &[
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
                    __size_: 10,
                },
            ),
        )
    }

    #[inline]
    pub unsafe fn CallRuntime_Object_0e56(
        this: *mut Self,
        function: Runtime_FunctionId,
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
        Self::UncheckedCast_Node_ptr::<Object>(
            this,
            Self::CallRuntimeImpl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin_: &[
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
                    __size_: 9,
                },
            ),
        )
    }

    #[inline]
    pub unsafe fn CallRuntime_Object_3013(
        this: *mut Self,
        function: Runtime_FunctionId,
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
        Self::UncheckedCast_Node_ptr::<Object>(
            this,
            Self::CallRuntimeImpl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin_: &[
                        implicit_cast::<Object>(args),
                        implicit_cast::<Object>(args_4),
                        implicit_cast::<Object>(args_5),
                        implicit_cast::<Object>(args_6),
                        implicit_cast::<Object>(args_7),
                        implicit_cast::<Object>(args_8),
                        implicit_cast::<Object>(args_9),
                        implicit_cast::<Object>(args_10),
                    ] as *const [TNode<Object>; 8] as *const TNode<Object>,
                    __size_: 8,
                },
            ),
        )
    }

    #[inline]
    pub unsafe fn CallRuntime_Object_6899(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
    ) -> TNode<Object> {
        Self::UncheckedCast_Node_ptr::<Object>(
            this,
            Self::CallRuntimeImpl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin_: &[
                        implicit_cast::<Object>(args),
                        implicit_cast::<Object>(args_4),
                        implicit_cast::<Object>(args_5),
                        implicit_cast::<Object>(args_6),
                        implicit_cast::<Object>(args_7),
                        implicit_cast::<Object>(args_8),
                        implicit_cast::<Object>(args_9),
                    ] as *const [TNode<Object>; 7] as *const TNode<Object>,
                    __size_: 7,
                },
            ),
        )
    }

    #[inline]
    pub unsafe fn CallRuntime_Object_048a(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
    ) -> TNode<Object> {
        Self::UncheckedCast_Node_ptr::<Object>(
            this,
            Self::CallRuntimeImpl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin_: &[
                        implicit_cast::<Object>(args),
                        implicit_cast::<Object>(args_4),
                        implicit_cast::<Object>(args_5),
                        implicit_cast::<Object>(args_6),
                        implicit_cast::<Object>(args_7),
                        implicit_cast::<Object>(args_8),
                    ] as *const [TNode<Object>; 6] as *const TNode<Object>,
                    __size_: 6,
                },
            ),
        )
    }

    #[inline]
    pub unsafe fn CallRuntime_Object_c143(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
    ) -> TNode<Object> {
        Self::UncheckedCast_Node_ptr::<Object>(
            this,
            Self::CallRuntimeImpl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin_: &[
                        implicit_cast::<Object>(args),
                        implicit_cast::<Object>(args_4),
                        implicit_cast::<Object>(args_5),
                        implicit_cast::<Object>(args_6),
                        implicit_cast::<Object>(args_7),
                    ] as *const [TNode<Object>; 5] as *const TNode<Object>,
                    __size_: 5,
                },
            ),
        )
    }

    #[inline]
    pub unsafe fn CallRuntime_Object_9c2a(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Smi>,
    ) -> TNode<Object> {
        Self::UncheckedCast_Node_ptr::<Object>(
            this,
            Self::CallRuntimeImpl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin_: &[
                        implicit_cast::<Object>(args),
                        implicit_cast::<Object>(args_4),
                        implicit_cast::<Object>(args_5),
                        implicit_cast::<Object>(args_6),
                        implicit_cast::<Object>(TNode::<Object>::new_T::<Smi>(args_7)),
                    ] as *const [TNode<Object>; 5] as *const TNode<Object>,
                    __size_: 5,
                },
            ),
        )
    }

    #[inline]
    pub unsafe fn CallRuntime_Object_72aa(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
    ) -> TNode<Object> {
        Self::UncheckedCast_Node_ptr::<Object>(
            this,
            Self::CallRuntimeImpl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin_: &[
                        implicit_cast::<Object>(args),
                        implicit_cast::<Object>(args_4),
                        implicit_cast::<Object>(args_5),
                        implicit_cast::<Object>(args_6),
                    ] as *const [TNode<Object>; 4] as *const TNode<Object>,
                    __size_: 4,
                },
            ),
        )
    }

    #[inline]
    pub unsafe fn CallRuntime_Object_30b2(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Smi>,
        args_7: TNode<HeapObject>,
        args_8: TNode<TaggedIndex>,
    ) -> TNode<Object> {
        Self::UncheckedCast_Node_ptr::<Object>(
            this,
            Self::CallRuntimeImpl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin_: &[
                        implicit_cast::<Object>(args),
                        implicit_cast::<Object>(args_4),
                        implicit_cast::<Object>(args_5),
                        implicit_cast::<Object>(TNode::<Object>::new_T::<Smi>(args_6)),
                        implicit_cast::<Object>(TNode::<Object>::new_T::<HeapObject>(args_7)),
                        implicit_cast::<Object>(TNode::<Object>::new_T::<TaggedIndex>(args_8)),
                    ] as *const [TNode<Object>; 6] as *const TNode<Object>,
                    __size_: 6,
                },
            ),
        )
    }

    #[inline]
    pub unsafe fn CallRuntime_Object_599a(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
    ) -> TNode<Object> {
        Self::UncheckedCast_Node_ptr::<Object>(
            this,
            Self::CallRuntimeImpl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin_: &[
                        implicit_cast::<Object>(args),
                        implicit_cast::<Object>(args_4),
                        implicit_cast::<Object>(args_5),
                    ] as *const [TNode<Object>; 3] as *const TNode<Object>,
                    __size_: 3,
                },
            ),
        )
    }

    #[inline]
    pub unsafe fn CallRuntime_Object_547e(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<ObjectBoilerplateDescription>,
        args_5: TNode<ClosureFeedbackCellArray>,
        args_6: TNode<Smi>,
    ) -> TNode<Object> {
        Self::UncheckedCast_Node_ptr::<Object>(
            this,
            Self::CallRuntimeImpl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin_: &[
                        implicit_cast::<Object>(args),
                        implicit_cast::<Object>(TNode::<Object>::new_T::<ObjectBoilerplateDescription>(args_4)),
                        implicit_cast::<Object>(TNode::<Object>::new_T::<ClosureFeedbackCellArray>(args_5)),
                        implicit_cast::<Object>(TNode::<Object>::new_T::<Smi>(args_6)),
                    ] as *const [TNode<Object>; 4] as *const TNode<Object>,
                    __size_: 4,
                },
            ),
        )
    }

    #[inline]
    pub unsafe fn CallRuntime_Object_5242(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Smi>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Smi>,
    ) -> TNode<Object> {
        Self::UncheckedCast_Node_ptr::<Object>(
            this,
            Self::CallRuntimeImpl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin_: &[
                        implicit_cast::<Object>(args),
                        implicit_cast::<Object>(TNode::<Object>::new_T::<Smi>(args_4)),
                        implicit_cast::<Object>(args_5),
                        implicit_cast::<Object>(args_6),
                        implicit_cast::<Object>(args_7),
                        implicit_cast::<Object>(args_8),
                        implicit_cast::<Object>(TNode::<Object>::new_T::<Smi>(args_9)),
                    ] as *const [TNode<Object>; 7] as *const TNode<Object>,
                    __size_: 7,
                },
            ),
        )
    }

    #[inline]
    pub unsafe fn CallRuntime_Object_c7cd(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<String_>,
        args_5: TNode<Smi>,
        args_6: TNode<String_>,
        args_7: TNode<Smi>,
    ) -> TNode<Object> {
        Self::UncheckedCast_Node_ptr::<Object>(
            this,
            Self::CallRuntimeImpl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin_: &[
                        implicit_cast::<Object>(args),
                        implicit_cast::<Object>(TNode::<Object>::new_T::<String_>(args_4)),
                        implicit_cast::<Object>(TNode::<Object>::new_T::<Smi>(args_5)),
                        implicit_cast::<Object>(TNode::<Object>::new_T::<String_>(args_6)),
                        implicit_cast::<Object>(TNode::<Object>::new_T::<Smi>(args_7)),
                    ] as *const [TNode<Object>; 5] as *const TNode<Object>,
                    __size_: 5,
                },
            ),
        )
    }

    #[inline]
    pub unsafe fn CallRuntime_Object_e569(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<TaggedIndex>,
        args_5: TNode<HeapObject>,
        args_6: TNode<JSAny>,
        args_7: TNode<Object>,
    ) -> TNode<Object> {
        Self::UncheckedCast_Node_ptr::<Object>(
            this,
            Self::CallRuntimeImpl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin_: &[
                        implicit_cast::<Object>(args),
                        implicit_cast::<Object>(TNode::<Object>::new_T::<TaggedIndex>(args_4)),
                        implicit_cast::<Object>(TNode::<Object>::new_T::<HeapObject>(args_5)),
                        implicit_cast::<Object>(TNode::<Object>::new_T::<JSAny>(args_6)),
                        implicit_cast::<Object>(args_7),
                    ] as *const [TNode<Object>; 5] as *const TNode<Object>,
                    __size_: 5,
                },
            ),
        )
    }

    #[inline]
    pub unsafe fn CallRuntime_Object_309d(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<TaggedIndex>,
        args_5: TNode<HeapObject>,
    ) -> TNode<Object> {
        Self::UncheckedCast_Node_ptr::<Object>(
            this,
            Self::CallRuntimeImpl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin_: &[
                        implicit_cast::<Object>(args),
                        implicit_cast::<Object>(TNode::<Object>::new_T::<TaggedIndex>(args_4)),
                        implicit_cast::<Object>(TNode::<Object>::new_T::<HeapObject>(args_5)),
                    ] as *const [TNode<Object>; 3] as *const TNode<Object>,
                    __size_: 3,
                },
            ),
        )
    }

    #[inline]
    pub unsafe fn CallRuntime_Object_7893(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<JSAny>,
        args_5: TNode<Object>,
        args_6: TNode<InterceptorInfo>,
        args_7: TNode<TaggedIndex>,
        args_8: TNode<HeapObject>,
    ) -> TNode<Object> {
        Self::UncheckedCast_Node_ptr::<Object>(
            this,
            Self::CallRuntimeImpl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin_: &[
                        implicit_cast::<Object>(args),
                        implicit_cast::<Object>(TNode::<Object>::new_T::<JSAny>(args_4)),
                        implicit_cast::<Object>(args_5),
                        implicit_cast::<Object>(TNode::<Object>::new_T::<InterceptorInfo>(args_6)),
                        implicit_cast::<Object>(TNode::<Object>::new_T::<TaggedIndex>(args_7)),
                        implicit_cast::<Object>(TNode::<Object>::new_T::<HeapObject>(args_8)),
                    ] as *const [TNode<Object>; 6] as *const TNode<Object>,
                    __size_: 6,
                },
            ),
        )
    }

    #[inline]
    pub unsafe fn CallRuntime_Object_3e90(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<JSAny>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
    ) -> TNode<Object> {
        Self::UncheckedCast_Node_ptr::<Object>(
            this,
            Self::CallRuntimeImpl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin_: &[
                        implicit_cast::<Object>(args),
                        implicit_cast::<Object>(TNode::<Object>::new_T::<JSAny>(args_4)),
                        implicit_cast::<Object>(args_5),
                        implicit_cast::<Object>(args_6),
                    ] as *const [TNode<Object>; 4] as *const TNode<Object>,
                    __size_: 4,
                },
            ),
        )
    }

    #[inline]
    pub unsafe fn CallRuntime_Object_TNode_Smi_2355(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<Smi>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
    ) -> TNode<Object> {
        Self::UncheckedCast_Node_ptr::<Object>(
            this,
            Self::CallRuntimeImpl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin_: &[
                        implicit_cast::<Object>(TNode::<Object>::new_T::<Smi>(args)),
                        implicit_cast::<Object>(args_4),
                        implicit_cast::<Object>(args_5),
                        implicit_cast::<Object>(args_6),
                    ] as *const [TNode<Object>; 4] as *const TNode<Object>,
                    __size_: 4,
                },
            ),
        )
    }

    #[inline]
    pub unsafe fn CallRuntime_Object_TNode_Smi_a06f(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<Smi>,
        args_4: TNode<Smi>,
        args_5: TNode<Smi>,
        args_6: TNode<Smi>,
        args_7: TNode<Smi>,
    ) -> TNode<Object> {
        Self::UncheckedCast_Node_ptr::<Object>(
            this,
            Self::CallRuntimeImpl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin_: &[
                        implicit_cast::<Object>(TNode::<Object>::new_T::<Smi>(args)),
                        implicit_cast::<Object>(TNode::<Object>::new_T::<Smi>(args_4)),
                        implicit_cast::<Object>(TNode::<Object>::new_T::<Smi>(args_5)),
                        implicit_cast::<Object>(TNode::<Object>::new_T::<Smi>(args_6)),
                        implicit_cast::<Object>(TNode::<Object>::new_T::<Smi>(args_7)),
                    ] as *const [TNode<Object>; 5] as *const TNode<Object>,
                    __size_: 5,
                },
            ),
        )
    }

    #[inline]
    pub unsafe fn CallRuntime_Object_81d2(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<String_>,
        args_4: TNode<Smi>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Smi>,
    ) -> TNode<Object> {
        Self::UncheckedCast_Node_ptr::<Object>(
            this,
            Self::CallRuntimeImpl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin_: &[
                        implicit_cast::<Object>(TNode::<Object>::new_T::<String_>(args)),
                        implicit_cast::<Object>(TNode::<Object>::new_T::<Smi>(args_4)),
                        implicit_cast::<Object>(args_5),
                        implicit_cast::<Object>(args_6),
                        implicit_cast::<Object>(args_7),
                        implicit_cast::<Object>(args_8),
                        implicit_cast::<Object>(TNode::<Object>::new_T::<Smi>(args_9)),
                    ] as *const [TNode<Object>; 7] as *const TNode<Object>,
                    __size_: 7,
                },
            ),
        )
    }

    #[inline]
    pub unsafe fn CallRuntime_Object_bf34(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<JSAny>,
        args_4: TNode<JSAny>,
        args_5: TNode<Object>,
        args_6: TNode<TaggedIndex>,
        args_7: TNode<HeapObject>,
    ) -> TNode<Object> {
        Self::UncheckedCast_Node_ptr::<Object>(
            this,
            Self::CallRuntimeImpl(
                this,
                function,
                context,
                initializer_list::<TNode<Object>> {
                    __begin_: &[
                        implicit_cast::<Object>(TNode::<Object>::new_T::<JSAny>(args)),
                        implicit_cast::<Object>(TNode::<Object>::new_T::<JSAny>(args_4)),
                        implicit_cast::<Object>(args_5),
                        implicit_cast::<Object>(TNode::<Object>::new_T::<TaggedIndex>(args_6)),
                        implicit_cast::<Object>(TNode::<Object>::new_T::<HeapObject>(args_7)),
                    ] as *const [TNode<Object>; 5] as *const TNode<Object>,
                    __size_: 5,
                },
            ),
        )
    }

    #[inline]
    pub unsafe fn TailCallRuntime(this: *mut Self, function: Runtime_FunctionId, context: TNode<Object>) {
        let argc: i32 = 0;
        let arity = Self::Int32Constant(this, argc);
        Self::TailCallRuntimeImpl(this, function, arity, context, initializer_list::<TNode<Object>>::new());
    }

    #[inline]
    pub unsafe fn TailCallRuntime_TNode_JSProxy_732c(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<JSProxy>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<JSAny>,
    ) {
        let argc: i32 = 4;
        let arity = Self::Int32Constant(this, argc);
        Self::TailCallRuntimeImpl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin_: &[
                    implicit_cast::<Object>(TNode::<Object>::new_T::<JSProxy>(args)),
                    implicit_cast::<Object>(args_4),
                    implicit_cast::<Object>(args_5),
                    implicit_cast::<Object>(TNode::<Object>::new_T::<JSAny>(args_6)),
                ] as *const [TNode<Object>; 4] as *const TNode<Object>,
                __size_: 4,
            },
        );
    }

    #[inline]
    pub unsafe fn TailCallRuntime_TNode_Object_dbb0(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<JSObject>,
        args_5: TNode<Object>,
        args_6: TNode<InterceptorInfo>,
    ) {
        let argc: i32 = 4;
        let arity = Self::Int32Constant(this, argc);
        Self::TailCallRuntimeImpl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin_: &[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(TNode::<Object>::new_T::<JSObject>(args_4)),
                    implicit_cast::<Object>(args_5),
                    implicit_cast::<Object>(TNode::<Object>::new_T::<InterceptorInfo>(args_6)),
                ] as *const [TNode<Object>; 4] as *const TNode<Object>,
                __size_: 4,
            },
        );
    }

    #[inline]
    pub unsafe fn TailCallRuntime_TNode_Object_d4bd(
        this: *mut Self,
        function: Runtime_FunctionId,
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
        let arity = Self::Int32Constant(this, argc);
        Self::TailCallRuntimeImpl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin_: &[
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
                __size_: 10,
            },
        );
    }

    #[inline]
    pub unsafe fn TailCallRuntime_TNode_Object_71f7(
        this: *mut Self,
        function: Runtime_FunctionId,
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
        let arity = Self::Int32Constant(this, argc);
        Self::TailCallRuntimeImpl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin_: &[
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
                __size_: 9,
            },
        );
    }

    #[inline]
    pub unsafe fn TailCallRuntime_TNode_Object_c139(
        this: *mut Self,
        function: Runtime_FunctionId,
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
        let arity = Self::Int32Constant(this, argc);
        Self::TailCallRuntimeImpl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin_: &[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(args_4),
                    implicit_cast::<Object>(args_5),
                    implicit_cast::<Object>(args_6),
                    implicit_cast::<Object>(args_7),
                    implicit_cast::<Object>(args_8),
                    implicit_cast::<Object>(args_9),
                    implicit_cast::<Object>(args_10),
                ] as *const [TNode<Object>; 8] as *const TNode<Object>,
                __size_: 8,
            },
        );
    }

    #[inline]
    pub unsafe fn TailCallRuntime_TNode_Object_5d33(
        this: *mut Self,
        function: Runtime_FunctionId,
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
        let arity = Self::Int32Constant(this, argc);
        Self::TailCallRuntimeImpl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin_: &[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(args_4),
                    implicit_cast::<Object>(args_5),
                    implicit_cast::<Object>(args_6),
                    implicit_cast::<Object>(args_7),
                    implicit_cast::<Object>(args_8),
                    implicit_cast::<Object>(args_9),
                ] as *const [TNode<Object>; 7] as *const TNode<Object>,
                __size_: 7,
            },
        );
    }

    #[inline]
    pub unsafe fn TailCallRuntime_TNode_Object_1f21(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
    ) {
        let argc: i32 = 6;
        let arity = Self::Int32Constant(this, argc);
        Self::TailCallRuntimeImpl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin_: &[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(args_4),
                    implicit_cast::<Object>(args_5),
                    implicit_cast::<Object>(args_6),
                    implicit_cast::<Object>(args_7),
                    implicit_cast::<Object>(args_8),
                ] as *const [TNode<Object>; 6] as *const TNode<Object>,
                __size_: 6,
            },
        );
    }

    #[inline]
    pub unsafe fn TailCallRuntime_TNode_Object_712f(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
    ) {
        let argc: i32 = 5;
        let arity = Self::Int32Constant(this, argc);
        Self::TailCallRuntimeImpl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin_: &[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(args_4),
                    implicit_cast::<Object>(args_5),
                    implicit_cast::<Object>(args_6),
                    implicit_cast::<Object>(args_7),
                ] as *const [TNode<Object>; 5] as *const TNode<Object>,
                __size_: 5,
            },
        );
    }

    #[inline]
    pub unsafe fn TailCallRuntime_TNode_Object_e9dd(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
    ) {
        let argc: i32 = 4;
        let arity = Self::Int32Constant(this, argc);
        Self::TailCallRuntimeImpl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin_: &[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(args_4),
                    implicit_cast::<Object>(args_5),
                    implicit_cast::<Object>(args_6),
                ] as *const [TNode<Object>; 4] as *const TNode<Object>,
                __size_: 4,
            },
        );
    }

    #[inline]
    pub unsafe fn TailCallRuntime_TNode_Object_39b1(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
    ) {
        let argc: i32 = 3;
        let arity = Self::Int32Constant(this, argc);
        Self::TailCallRuntimeImpl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin_: &[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(args_4),
                    implicit_cast::<Object>(args_5),
                ] as *const [TNode<Object>; 3] as *const TNode<Object>,
                __size_: 3,
            },
        );
    }

    #[inline]
    pub unsafe fn TailCallRuntime_TNode_Object_2a83(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Smi>,
    ) {
        let argc: i32 = 3;
        let arity = Self::Int32Constant(this, argc);
        Self::TailCallRuntimeImpl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin_: &[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(args_4),
                    implicit_cast::<Object>(TNode::<Object>::new_T::<Smi>(args_5)),
                ] as *const [TNode<Object>; 3] as *const TNode<Object>,
                __size_: 3,
            },
        );
    }

    #[inline]
    pub unsafe fn TailCallRuntime_TNode_Object_5b99(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<JSAny>,
        args_6: TNode<Smi>,
    ) {
        let argc: i32 = 4;
        let arity = Self::Int32Constant(this, argc);
        Self::TailCallRuntimeImpl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin_: &[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(args_4),
                    implicit_cast::<Object>(TNode::<Object>::new_T::<JSAny>(args_5)),
                    implicit_cast::<Object>(TNode::<Object>::new_T::<Smi>(args_6)),
                ] as *const [TNode<Object>; 4] as *const TNode<Object>,
                __size_: 4,
            },
        );
    }

    #[inline]
    pub unsafe fn TailCallRuntime_TNode_Object_TNode_Object(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
    ) {
        let argc: i32 = 2;
        let arity = Self::Int32Constant(this, argc);
        Self::TailCallRuntimeImpl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin_: &[implicit_cast::<Object>(args), implicit_cast::<Object>(args_4)] as *const [TNode<Object>; 2]
                    as *const TNode<Object>,
                __size_: 2,
            },
        );
    }

    #[inline]
    pub unsafe fn TailCallRuntime_TNode_Object_1983(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Smi>,
        args_5: TNode<FeedbackVector>,
        args_6: TNode<Object>,
        args_7: TNode<Name>,
    ) {
        let argc: i32 = 5;
        let arity = Self::Int32Constant(this, argc);
        Self::TailCallRuntimeImpl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin_: &[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(TNode::<Object>::new_T::<Smi>(args_4)),
                    implicit_cast::<Object>(TNode::<Object>::new_T::<FeedbackVector>(args_5)),
                    implicit_cast::<Object>(args_6),
                    implicit_cast::<Object>(TNode::<Object>::new_T::<Name>(args_7)),
                ] as *const [TNode<Object>; 5] as *const TNode<Object>,
                __size_: 5,
            },
        );
    }

    #[inline]
    pub unsafe fn TailCallRuntime_TNode_Object_33ce(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<TaggedIndex>,
        args_5: TNode<HeapObject>,
        args_6: TNode<Object>,
    ) {
        let argc: i32 = 4;
        let arity = Self::Int32Constant(this, argc);
        Self::TailCallRuntimeImpl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin_: &[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(TNode::<Object>::new_T::<TaggedIndex>(args_4)),
                    implicit_cast::<Object>(TNode::<Object>::new_T::<HeapObject>(args_5)),
                    implicit_cast::<Object>(args_6),
                ] as *const [TNode<Object>; 4] as *const TNode<Object>,
                __size_: 4,
            },
        );
    }

    #[inline]
    pub unsafe fn TailCallRuntime_TNode_Object_e35a(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<TaggedIndex>,
        args_5: TNode<HeapObject>,
        args_6: TNode<JSAny>,
        args_7: TNode<Name>,
    ) {
        let argc: i32 = 5;
        let arity = Self::Int32Constant(this, argc);
        Self::TailCallRuntimeImpl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin_: &[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(TNode::<Object>::new_T::<TaggedIndex>(args_4)),
                    implicit_cast::<Object>(TNode::<Object>::new_T::<HeapObject>(args_5)),
                    implicit_cast::<Object>(TNode::<Object>::new_T::<JSAny>(args_6)),
                    implicit_cast::<Object>(TNode::<Object>::new_T::<Name>(args_7)),
                ] as *const [TNode<Object>; 5] as *const TNode<Object>,
                __size_: 5,
            },
        );
    }

    #[inline]
    pub unsafe fn TailCallRuntime_TNode_Object_ca67(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<JSAny>,
        args_5: TNode<Object>,
        args_6: TNode<InterceptorInfo>,
        args_7: TNode<TaggedIndex>,
        args_8: TNode<HeapObject>,
    ) {
        let argc: i32 = 6;
        let arity = Self::Int32Constant(this, argc);
        Self::TailCallRuntimeImpl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin_: &[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(TNode::<Object>::new_T::<JSAny>(args_4)),
                    implicit_cast::<Object>(args_5),
                    implicit_cast::<Object>(TNode::<Object>::new_T::<InterceptorInfo>(args_6)),
                    implicit_cast::<Object>(TNode::<Object>::new_T::<TaggedIndex>(args_7)),
                    implicit_cast::<Object>(TNode::<Object>::new_T::<HeapObject>(args_8)),
                ] as *const [TNode<Object>; 6] as *const TNode<Object>,
                __size_: 6,
            },
        );
    }

    #[inline]
    pub unsafe fn TailCallRuntime_TNode_Object_c08c(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<JSAny>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
    ) {
        let argc: i32 = 4;
        let arity = Self::Int32Constant(this, argc);
        Self::TailCallRuntimeImpl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin_: &[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(TNode::<Object>::new_T::<JSAny>(args_4)),
                    implicit_cast::<Object>(args_5),
                    implicit_cast::<Object>(args_6),
                ] as *const [TNode<Object>; 4] as *const TNode<Object>,
                __size_: 4,
            },
        );
    }

    #[inline]
    pub unsafe fn TailCallRuntime_TNode_Object_0f5e(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<JSAny>,
        args_5: TNode<Object>,
    ) {
        let argc: i32 = 3;
        let arity = Self::Int32Constant(this, argc);
        Self::TailCallRuntimeImpl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin_: &[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(TNode::<Object>::new_T::<JSAny>(args_4)),
                    implicit_cast::<Object>(args_5),
                ] as *const [TNode<Object>; 3] as *const TNode<Object>,
                __size_: 3,
            },
        );
    }

    #[inline]
    pub unsafe fn TailCallRuntime_TNode_Object_FunctionId_TNode_Object_TNode_Object_1417(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
    ) {
        let argc: i32 = 1;
        let arity = Self::Int32Constant(this, argc);
        Self::TailCallRuntimeImpl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin_: &[implicit_cast::<Object>(args)] as *const [TNode<Object>; 1] as *const TNode<Object>,
                __size_: 1,
            },
        );
    }

    #[inline]
    pub unsafe fn TailCallRuntime_TNode_JSAny_620a(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<JSAny>,
        args_4: TNode<HeapObject>,
        args_5: TNode<AccessorInfo>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
    ) {
        let argc: i32 = 5;
        let arity = Self::Int32Constant(this, argc);
        Self::TailCallRuntimeImpl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin_: &[
                    implicit_cast::<Object>(TNode::<Object>::new_T::<JSAny>(args)),
                    implicit_cast::<Object>(TNode::<Object>::new_T::<HeapObject>(args_4)),
                    implicit_cast::<Object>(TNode::<Object>::new_T::<AccessorInfo>(args_5)),
                    implicit_cast::<Object>(args_6),
                    implicit_cast::<Object>(args_7),
                ] as *const [TNode<Object>; 5] as *const TNode<Object>,
                __size_: 5,
            },
        );
    }

    #[inline]
    pub unsafe fn TailCallRuntime_TNode_JSAny_27bd(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<JSAny>,
        args_4: TNode<Object>,
        args_5: TNode<JSAny>,
        args_6: TNode<Object>,
    ) {
        let argc: i32 = 4;
        let arity = Self::Int32Constant(this, argc);
        Self::TailCallRuntimeImpl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin_: &[
                    implicit_cast::<Object>(TNode::<Object>::new_T::<JSAny>(args)),
                    implicit_cast::<Object>(args_4),
                    implicit_cast::<Object>(TNode::<Object>::new_T::<JSAny>(args_5)),
                    implicit_cast::<Object>(args_6),
                ] as *const [TNode<Object>; 4] as *const TNode<Object>,
                __size_: 4,
            },
        );
    }

    #[inline]
    pub unsafe fn TailCallRuntime_TNode_JSAny_85ba(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<JSAny>,
        args_4: TNode<Smi>,
        args_5: TNode<HeapObject>,
        args_6: TNode<JSObject>,
        args_7: TNode<Object>,
    ) {
        let argc: i32 = 5;
        let arity = Self::Int32Constant(this, argc);
        Self::TailCallRuntimeImpl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin_: &[
                    implicit_cast::<Object>(TNode::<Object>::new_T::<JSAny>(args)),
                    implicit_cast::<Object>(TNode::<Object>::new_T::<Smi>(args_4)),
                    implicit_cast::<Object>(TNode::<Object>::new_T::<HeapObject>(args_5)),
                    implicit_cast::<Object>(TNode::<Object>::new_T::<JSObject>(args_6)),
                    implicit_cast::<Object>(args_7),
                ] as *const [TNode<Object>; 5] as *const TNode<Object>,
                __size_: 5,
            },
        );
    }

    #[inline]
    pub unsafe fn TailCallRuntime_TNode_JSAny_edd2(
        this: *mut Self,
        function: Runtime_FunctionId,
        context: TNode<Object>,
        args: TNode<JSAny>,
        args_4: TNode<JSAny>,
        args_5: TNode<Object>,
        args_6: TNode<TaggedIndex>,
        args_7: TNode<HeapObject>,
    ) {
        let argc: i32 = 5;
        let arity = Self::Int32Constant(this, argc);
        Self::TailCallRuntimeImpl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin_: &[
                    implicit_cast::<Object>(TNode::<Object>::new_T::<JSAny>(args)),
                    implicit_cast::<Object>(TNode::<Object>::new_T::<JSAny>(args_4)),
                    implicit_cast::<Object>(args_5),
                    implicit_cast::<Object>(TNode::<Object>::new_T::<TaggedIndex>(args_6)),
                    implicit_cast::<Object>(TNode::<Object>::new_T::<HeapObject>(args_7)),
                ] as *const [TNode<Object>; 5] as *const TNode<Object>,
                __size_: 5,
            },
        );
    }

    #[inline]
    pub unsafe fn TailCallRuntime_TNode_Object_TNode_HeapObject(
        this: *mut Self,
        function: Runtime_FunctionId,
        arity: TNode<Int32T>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_5: TNode<HeapObject>,
    ) {
        Self::TailCallRuntimeImpl(
            this,
            function,
            arity,
            context,
            initializer_list::<TNode<Object>> {
                __begin_: &[
                    implicit_cast::<Object>(args),
                    implicit_cast::<Object>(TNode::<Object>::new_T::<HeapObject>(args_5)),
                ] as *const [TNode<Object>; 2] as *const TNode<Object>,
                __size_: 2,
            },
        );
    }

    ///
    /// If context passed to CallBuiltin is nullptr, it won't be passed to the
    /// builtin.
    ///
    #[inline]
    pub unsafe fn CallBuiltin_Object_b1e6(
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
            BuiltinLookup::IsWasmBuiltinId(Self::builtin(this)) && !BuiltinLookup::IsWasmBuiltinId(id);
        if maybe_needs_switch {
            old_sp = Self::SwitchToTheCentralStackIfNeeded(this);
        }
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::HeapConstantNoHole::<Code>(this, callable.code());
        let call = Self::CallStub_Object_29bb(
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
            Self::SwitchFromTheCentralStack(this, old_sp);
        }
        call
    }

    #[inline]
    pub unsafe fn CallBuiltin_Object_a6c2(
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
            BuiltinLookup::IsWasmBuiltinId(Self::builtin(this)) && !BuiltinLookup::IsWasmBuiltinId(id);
        if maybe_needs_switch {
            old_sp = Self::SwitchToTheCentralStackIfNeeded(this);
        }
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::HeapConstantNoHole::<Code>(this, callable.code());
        let call = Self::CallStub_Object_72c1(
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
            Self::SwitchFromTheCentralStack(this, old_sp);
        }
        call
    }

    #[inline]
    pub unsafe fn CallBuiltin_Object_5a9d(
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
            BuiltinLookup::IsWasmBuiltinId(Self::builtin(this)) && !BuiltinLookup::IsWasmBuiltinId(id);
        if maybe_needs_switch {
            old_sp = Self::SwitchToTheCentralStackIfNeeded(this);
        }
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::HeapConstantNoHole::<Code>(this, callable.code());
        let call = Self::CallStub_Object_c9af(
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
            Self::SwitchFromTheCentralStack(this, old_sp);
        }
        call
    }

    #[inline]
    pub unsafe fn CallBuiltin_Object_7ed8(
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
            BuiltinLookup::IsWasmBuiltinId(Self::builtin(this)) && !BuiltinLookup::IsWasmBuiltinId(id);
        if maybe_needs_switch {
            old_sp = Self::SwitchToTheCentralStackIfNeeded(this);
        }
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::HeapConstantNoHole::<Code>(this, callable.code());
        let call = Self::CallStub_Object_33a6(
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
            Self::SwitchFromTheCentralStack(this, old_sp);
        }
        call
    }

    #[inline]
    pub unsafe fn CallBuiltin_Object(this: *mut Self, id: Builtin, context: TNode<Object>) -> TNode<Object> {
        let mut old_sp = TNode::<RawPtrT>::new();
        let maybe_needs_switch =
            BuiltinLookup::IsWasmBuiltinId(Self::builtin(this)) && !BuiltinLookup::IsWasmBuiltinId(id);
        if maybe_needs_switch {
            old_sp = Self::SwitchToTheCentralStackIfNeeded(this);
        }
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::HeapConstantNoHole::<Code>(this, callable.code());
        let call = Self::CallStub_Object(this, &callable.descriptor(), target, context);
        if maybe_needs_switch {
            Self::SwitchFromTheCentralStack(this, old_sp);
        }
        call
    }

    #[inline]
    pub unsafe fn CallBuiltinVoid(this: *mut Self, id: Builtin, context: TNode<Object>) {
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::HeapConstantNoHole::<Code>(this, callable.code());
        Self::CallStubR(
            this,
            stub_call_mode::kCallCodeObject,
            &callable.descriptor(),
            TNode::<Object>::new_T::<Code>(target),
            context,
        );
    }

    #[inline]
    pub unsafe fn CallBuiltinVoid_TNode_Object_c55b(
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
        let target = Self::HeapConstantNoHole::<Code>(this, callable.code());
        Self::CallStubR_TNode_Object_a820(
            this,
            stub_call_mode::kCallCodeObject,
            &callable.descriptor(),
            TNode::<Object>::new_T::<Code>(target),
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
    pub unsafe fn CallBuiltinVoid_TNode_Object_70f4(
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
        let target = Self::HeapConstantNoHole::<Code>(this, callable.code());
        Self::CallStubR_TNode_Object_4115(
            this,
            stub_call_mode::kCallCodeObject,
            &callable.descriptor(),
            TNode::<Object>::new_T::<Code>(target),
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
    pub unsafe fn CallBuiltinVoid_TNode_Object_a0c9(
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
        let target = Self::HeapConstantNoHole::<Code>(this, callable.code());
        Self::CallStubR_TNode_Object_90b0(
            this,
            stub_call_mode::kCallCodeObject,
            &callable.descriptor(),
            TNode::<Object>::new_T::<Code>(target),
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
    pub unsafe fn CallBuiltinVoid_TNode_Object_0802(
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
        let target = Self::HeapConstantNoHole::<Code>(this, callable.code());
        Self::CallStubR_TNode_Object_cbfc(
            this,
            stub_call_mode::kCallCodeObject,
            &callable.descriptor(),
            TNode::<Object>::new_T::<Code>(target),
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
    pub unsafe fn CallBuiltinVoid_TNode_Object_1b34(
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
        let target = Self::HeapConstantNoHole::<Code>(this, callable.code());
        Self::CallStubR_TNode_Object::<Object, Object, Object, Object>(
            this,
            stub_call_mode::kCallCodeObject,
            &callable.descriptor(),
            TNode::<Object>::new_T::<Code>(target),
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
    pub unsafe fn CallBuiltinVoid_TNode_Object_9297(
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
        let target = Self::HeapConstantNoHole::<Code>(this, callable.code());
        Self::compiler_CallStubR_StubCallMode_CallInterfaceDescriptor_ref_TNode__f50dd::<
            Object,
            Object,
            Object,
            Object,
            Object,
        >(
            this,
            stub_call_mode::kCallCodeObject,
            &callable.descriptor(),
            TNode::<Object>::new_T::<Code>(target),
            context,
            args,
            args_4,
            args_5,
            args_6,
            args_7,
        );
    }

    #[inline]
    pub unsafe fn CallBuiltinVoid_TNode_Object_4922(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
    ) {
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::HeapConstantNoHole::<Code>(this, callable.code());
        Self::compiler_CallStubR_StubCallMode_CallInterfaceDescriptor_ref_TNode__44cdd::<Object, Object, Object, Object>(
            this,
            stub_call_mode::kCallCodeObject,
            &callable.descriptor(),
            TNode::<Object>::new_T::<Code>(target),
            context,
            args,
            args_4,
            args_5,
            args_6,
        );
    }

    #[inline]
    pub unsafe fn CallBuiltinVoid_TNode_Object_5958(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
    ) {
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::HeapConstantNoHole::<Code>(this, callable.code());
        Self::compiler_CallStubR_StubCallMode_CallInterfaceDescriptor_ref_TNode__a8c6b::<Object, Object, Object>(
            this,
            stub_call_mode::kCallCodeObject,
            &callable.descriptor(),
            TNode::<Object>::new_T::<Code>(target),
            context,
            args,
            args_4,
            args_5,
        );
    }

    #[inline]
    pub unsafe fn CallBuiltinVoid_TNode_Object_TNode_Object(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_4: TNode<Object>,
    ) {
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::HeapConstantNoHole::<Code>(this, callable.code());
        Self::compiler_CallStubR_StubCallMode_CallInterfaceDescriptor_ref_TNode__75fbf::<Object, Object>(
            this,
            stub_call_mode::kCallCodeObject,
            &callable.descriptor(),
            TNode::<Object>::new_T::<Code>(target),
            context,
            args,
            args_4,
        );
    }

    #[inline]
    pub unsafe fn CallBuiltinVoid_TNode_Object(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
    ) {
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::HeapConstantNoHole::<Code>(this, callable.code());
        Self::compiler_CallStubR_StubCallMode_CallInterfaceDescriptor_ref_TNode__f329f::<Object>(
            this,
            stub_call_mode::kCallCodeObject,
            &callable.descriptor(),
            TNode::<Object>::new_T::<Code>(target),
            context,
            args,
        );
    }

    #[inline]
    pub unsafe fn TailCallBuiltin(this: *mut Self, id: Builtin, context: TNode<Object>) {
        // Tail calling from a wasm builtin to a non-wasm builtin is not supported
        // because of stack switching. Use a call instead so that we switch to the
        // central stack and back if needed.
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::HeapConstantNoHole::<Code>(this, callable.code());
        Self::TailCallStub(this, &callable.descriptor(), target, context);
    }

    #[inline]
    pub unsafe fn TailCallBuiltin_TNode_Object_2e39(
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
        let target = Self::HeapConstantNoHole::<Code>(this, callable.code());
        Self::TailCallStub_TNode_Object_772d(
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
    pub unsafe fn TailCallBuiltin_TNode_Object_ab55(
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
        let target = Self::HeapConstantNoHole::<Code>(this, callable.code());
        Self::TailCallStub_TNode_Object_79b9(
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
    pub unsafe fn TailCallBuiltin_TNode_Object_cf0c(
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
        let target = Self::HeapConstantNoHole::<Code>(this, callable.code());
        Self::TailCallStub_TNode_Object_426f(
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
    pub unsafe fn TailCallBuiltin_TNode_Object_9e6d(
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
        let target = Self::HeapConstantNoHole::<Code>(this, callable.code());
        Self::TailCallStub_TNode_Object_aba3(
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
    // If context passed to CallStub is nullptr, it won't be passed to the stub.
    //

    #[inline]
    pub unsafe fn CallStub_Object_29bb(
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
        Self::UncheckedCast_Node_ptr::<Object>(
            this,
            Self::CallStubR_TNode_Object_a820(
                this,
                stub_call_mode::kCallCodeObject,
                descriptor,
                TNode::<Object>::new_T::<Code>(target),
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
    pub unsafe fn CallStub_Object_72c1(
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
        Self::UncheckedCast_Node_ptr::<Object>(
            this,
            Self::CallStubR_TNode_Object_4115(
                this,
                stub_call_mode::kCallCodeObject,
                descriptor,
                TNode::<Object>::new_T::<Code>(target),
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
    pub unsafe fn CallStub_Object_c9af(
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
        Self::UncheckedCast_Node_ptr::<Object>(
            this,
            Self::CallStubR_TNode_Object_90b0(
                this,
                stub_call_mode::kCallCodeObject,
                descriptor,
                TNode::<Object>::new_T::<Code>(target),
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
    pub unsafe fn CallStub_Object_33a6(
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
        Self::UncheckedCast_Node_ptr::<Object>(
            this,
            Self::CallStubR_TNode_Object_cbfc(
                this,
                stub_call_mode::kCallCodeObject,
                descriptor,
                TNode::<Object>::new_T::<Code>(target),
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
    pub unsafe fn CallStub_Object(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Code>,
        context: TNode<Object>,
    ) -> TNode<Object> {
        Self::UncheckedCast_Node_ptr::<Object>(
            this,
            Self::CallStubR(
                this,
                stub_call_mode::kCallCodeObject,
                descriptor,
                TNode::<Object>::new_T::<Code>(target),
                context,
            ),
        )
    }

    #[inline]
    pub unsafe fn CallBuiltinPointer_Object_681e(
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
        Self::UncheckedCast_Node_ptr::<Object>(
            this,
            Self::CallStubR_TNode_Object_a820(
                this,
                stub_call_mode::kCallBuiltinPointer,
                descriptor,
                TNode::<Object>::new_T::<Smi>(target),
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
    pub unsafe fn CallBuiltinPointer_Object_6d90(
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
        Self::UncheckedCast_Node_ptr::<Object>(
            this,
            Self::CallStubR_TNode_Object_4115(
                this,
                stub_call_mode::kCallBuiltinPointer,
                descriptor,
                TNode::<Object>::new_T::<Smi>(target),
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
    pub unsafe fn CallBuiltinPointer_Object_ef20(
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
        Self::UncheckedCast_Node_ptr::<Object>(
            this,
            Self::CallStubR_TNode_Object_90b0(
                this,
                stub_call_mode::kCallBuiltinPointer,
                descriptor,
                TNode::<Object>::new_T::<Smi>(target),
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
    pub unsafe fn CallBuiltinPointer_Object_2bbb(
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
        Self::UncheckedCast_Node_ptr::<Object>(
            this,
            Self::CallStubR_TNode_Object_cbfc(
                this,
                stub_call_mode::kCallBuiltinPointer,
                descriptor,
                TNode::<Object>::new_T::<Smi>(target),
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
    pub unsafe fn CallBuiltinPointer_Object_28b8(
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
        Self::UncheckedCast_Node_ptr::<Object>(
            this,
            Self::CallStubR_TNode_Object::<Object, Object, Object, Object>(
                this,
                stub_call_mode::kCallBuiltinPointer,
                descriptor,
                TNode::<Object>::new_T::<Smi>(target),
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
    pub unsafe fn CallBuiltinPointer_Object_aaa4(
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
        Self::UncheckedCast_Node_ptr::<Object>(
            this,
            Self::compiler_CallStubR_StubCallMode_CallInterfaceDescriptor_ref_TNode__f50dd::<
                Object,
                Object,
                Object,
                Object,
                Object,
            >(
                this,
                stub_call_mode::kCallBuiltinPointer,
                descriptor,
                TNode::<Object>::new_T::<Smi>(target),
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
    pub unsafe fn CallBuiltinPointer_Object_376d(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Smi>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
    ) -> TNode<Object> {
        Self::UncheckedCast_Node_ptr::<Object>(
            this,
            Self::compiler_CallStubR_StubCallMode_CallInterfaceDescriptor_ref_TNode__44cdd::<
                Object,
                Object,
                Object,
                Object,
            >(
                this,
                stub_call_mode::kCallBuiltinPointer,
                descriptor,
                TNode::<Object>::new_T::<Smi>(target),
                context,
                args,
                args_5,
                args_6,
                args_7,
            ),
        )
    }

    #[inline]
    pub unsafe fn CallBuiltinPointer_Object_1e38(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Smi>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
    ) -> TNode<Object> {
        Self::UncheckedCast_Node_ptr::<Object>(
            this,
            Self::compiler_CallStubR_StubCallMode_CallInterfaceDescriptor_ref_TNode__a8c6b::<Object, Object, Object>(
                this,
                stub_call_mode::kCallBuiltinPointer,
                descriptor,
                TNode::<Object>::new_T::<Smi>(target),
                context,
                args,
                args_5,
                args_6,
            ),
        )
    }

    #[inline]
    pub unsafe fn CallBuiltinPointer_Object_TNode_Object_TNode_Object(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Smi>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_5: TNode<Object>,
    ) -> TNode<Object> {
        Self::UncheckedCast_Node_ptr::<Object>(
            this,
            Self::compiler_CallStubR_StubCallMode_CallInterfaceDescriptor_ref_TNode__75fbf::<Object, Object>(
                this,
                stub_call_mode::kCallBuiltinPointer,
                descriptor,
                TNode::<Object>::new_T::<Smi>(target),
                context,
                args,
                args_5,
            ),
        )
    }

    #[inline]
    pub unsafe fn CallBuiltinPointer_Object_TNode_Object(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Smi>,
        context: TNode<Object>,
        args: TNode<Object>,
    ) -> TNode<Object> {
        Self::UncheckedCast_Node_ptr::<Object>(
            this,
            Self::compiler_CallStubR_StubCallMode_CallInterfaceDescriptor_ref_TNode__f329f::<Object>(
                this,
                stub_call_mode::kCallBuiltinPointer,
                descriptor,
                TNode::<Object>::new_T::<Smi>(target),
                context,
                args,
            ),
        )
    }

    #[inline]
    pub unsafe fn CallBuiltinPointer_Object(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Smi>,
        context: TNode<Object>,
    ) -> TNode<Object> {
        Self::UncheckedCast_Node_ptr::<Object>(
            this,
            Self::CallStubR(
                this,
                stub_call_mode::kCallBuiltinPointer,
                descriptor,
                TNode::<Object>::new_T::<Smi>(target),
                context,
            ),
        )
    }

    #[inline]
    pub unsafe fn TailCallStub(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Code>,
        context: TNode<Object>,
    ) {
        Self::TailCallStubImpl(this, descriptor, target, context, initializer_list::<*mut Node>::new());
    }

    #[inline]
    pub unsafe fn TailCallStub_TNode_Object_772d(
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
        Self::TailCallStubImpl(
            this,
            descriptor,
            target,
            context,
            initializer_list::<*mut Node> {
                __begin_: &[
                    args.to_Node_ptr(),
                    args_5.to_Node_ptr(),
                    args_6.to_Node_ptr(),
                    args_7.to_Node_ptr(),
                    args_8.to_Node_ptr(),
                    args_9.to_Node_ptr(),
                    args_10.to_Node_ptr(),
                    args_11.to_Node_ptr(),
                    args_12.to_Node_ptr(),
                    args_13.to_Node_ptr(),
                ] as *const [*mut Node; 10] as *const *mut Node,
                __size_: 10,
            },
        );
    }

    #[inline]
    pub unsafe fn TailCallStub_TNode_Object_79b9(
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
        Self::TailCallStubImpl(
            this,
            descriptor,
            target,
            context,
            initializer_list::<*mut Node> {
                __begin_: &[
                    args.to_Node_ptr(),
                    args_5.to_Node_ptr(),
                    args_6.to_Node_ptr(),
                    args_7.to_Node_ptr(),
                    args_8.to_Node_ptr(),
                    args_9.to_Node_ptr(),
                    args_10.to_Node_ptr(),
                    args_11.to_Node_ptr(),
                    args_12.to_Node_ptr(),
                ] as *const [*mut Node; 9] as *const *mut Node,
                __size_: 9,
            },
        );
    }

    #[inline]
    pub unsafe fn TailCallStub_TNode_Object_426f(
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
        Self::TailCallStubImpl(
            this,
            descriptor,
            target,
            context,
            initializer_list::<*mut Node> {
                __begin_: &[
                    args.to_Node_ptr(),
                    args_5.to_Node_ptr(),
                    args_6.to_Node_ptr(),
                    args_7.to_Node_ptr(),
                    args_8.to_Node_ptr(),
                    args_9.to_Node_ptr(),
                    args_10.to_Node_ptr(),
                    args_11.to_Node_ptr(),
                ] as *const [*mut Node; 8] as *const *mut Node,
                __size_: 8,
            },
        );
    }

    #[inline]
    pub unsafe fn TailCallStub_TNode_Object_aba3(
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
        Self::TailCallStubImpl(
            this,
            descriptor,
            target,
            context,
            initializer_list::<*mut Node> {
                __begin_: &[
                    args.to_Node_ptr(),
                    args_5.to_Node_ptr(),
                    args_6.to_Node_ptr(),
                    args_7.to_Node_ptr(),
                    args_8.to_Node_ptr(),
                    args_9.to_Node_ptr(),
                    args_10.to_Node_ptr(),
                ] as *const [*mut Node; 7] as *const *mut Node,
                __size_: 7,
            },
        );
    }

    #[inline]
    pub unsafe fn TailCallBuiltinThenBytecodeDispatch_TNode_JSAny_2d84(
        this: *mut Self,
        builtin: Builtin,
        context: *mut Node,
        args: TNode<JSAny>,
        args_4: TNode<Word32T>,
        args_5: TNode<ReadOnly<Undefined>>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
    ) {
        let callable = Builtins::CallableFor(Self::isolate(this), builtin);
        let target = Self::HeapConstantNoHole::<Code>(this, callable.code());
        Self::TailCallStubThenBytecodeDispatchImpl(
            this,
            &callable.descriptor(),
            target.to_Node_ptr(),
            context,
            initializer_list::<*mut Node> {
                __begin_: &[
                    args.to_Node_ptr(),
                    args_4.to_Node_ptr(),
                    args_5.to_Node_ptr(),
                    args_6.to_Node_ptr(),
                    args_7.to_Node_ptr(),
                    args_8.to_Node_ptr(),
                ] as *const [*mut Node; 6] as *const *mut Node,
                __size_: 6,
            },
        );
    }

    #[inline]
    pub unsafe fn TailCallBuiltinThenBytecodeDispatch_TNode_JSAny_TNode_Word32T(
        this: *mut Self,
        builtin: Builtin,
        context: *mut Node,
        args: TNode<JSAny>,
        args_4: TNode<Word32T>,
    ) {
        let callable = Builtins::CallableFor(Self::isolate(this), builtin);
        let target = Self::HeapConstantNoHole::<Code>(this, callable.code());
        Self::TailCallStubThenBytecodeDispatchImpl(
            this,
            &callable.descriptor(),
            target.to_Node_ptr(),
            context,
            initializer_list::<*mut Node> {
                __begin_: &[args.to_Node_ptr(), args_4.to_Node_ptr()] as *const [*mut Node; 2] as *const *mut Node,
                __size_: 2,
            },
        );
    }

    /// A specialized version of CallBuiltin for builtins with JS linkage.
    /// This for example takes care of computing and supplying the argument count.
    #[inline]
    pub unsafe fn CallJSBuiltin_TNode_Object(
        this: *mut Self,
        builtin: Builtin,
        context: TNode<Context>,
        function: TNode<Object>,
        new_target: __Cr_optional_15d95<TNode<Object>>,
        receiver: TNode<Object>,
        args: TNode<Object>,
    ) -> TNode<Object> {
        // The receiver is also passed on the stack so needs to be included.
        // Unimplemented. Add code for switching to the central stack here if
        // needed. See {CallBuiltin} for example.
        let callable = Builtins::CallableFor(Self::isolate(this), builtin);
        let argc = JSParameterCount(1);
        let arity = Self::Int32Constant(this, argc);
        let dispatch_handle = Self::UncheckedCast::<Uint32T, JSDispatchHandleT>(
            this,
            Self::Uint32Constant(
                this,
                *StrongAlias::<JSDispatchHandleAliasTag, u32>::value_const(kInvalidDispatchHandle_.p()),
            ),
        );
        let target = Self::HeapConstantNoHole::<Code>(this, callable.code());
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_Object(&mut Self::Cast(
            this,
            Self::CallJSStubImpl(
                this,
                &callable.descriptor(),
                TNode::<Object>::new_T::<Code>(target),
                TNode::<Object>::new_T::<Context>(context),
                function,
                new_target,
                arity,
                __Cr_optional_15d95::<TNode<JSDispatchHandleT>>::__Cr_new_T_389_124fd(dispatch_handle),
                initializer_list::<*mut Node> {
                    __begin_: &[receiver.to_Node_ptr(), args.to_Node_ptr()] as *const [*mut Node; 2]
                        as *const *mut Node,
                    __size_: 2,
                },
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    /// LINT.IfChange
    /// Call the given JavaScript callable through one of the JS Call builtins.
    #[inline]
    pub unsafe fn CallJS(
        this: *mut Self,
        builtin: Builtin,
        context: TNode<Context>,
        function: TNode<Object>,
        receiver: TNode<JSAny>,
    ) -> TNode<JSAny> {
        // Unimplemented. Add code for switching to the central stack here if
        // needed. See {CallBuiltin} for example.
        let callable = Builtins::CallableFor(Self::isolate(this), builtin);
        let argc = JSParameterCount(0);
        let arity = Self::Int32Constant(this, argc);
        let target = Self::HeapConstantNoHole::<Code>(this, callable.code());
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_JSAny(&mut Self::Cast(
            this,
            Self::CallJSStubImpl(
                this,
                &callable.descriptor(),
                TNode::<Object>::new_T::<Code>(target),
                TNode::<Object>::new_T::<Context>(context),
                function,
                __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt),
                arity,
                __Cr_optional_15d95::<TNode<JSDispatchHandleT>>::__Cr_new_nullopt_t_7c9c5(nullopt),
                initializer_list::<*mut Node> {
                    __begin_: &[receiver.to_Node_ptr()] as *const [*mut Node; 1] as *const *mut Node,
                    __size_: 1,
                },
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    // LINT.ThenChange(/src/codegen/turboshaft-builtins-assembler-inl.h)

    /// Construct the given JavaScript callable through a JS Construct builtin.
    #[inline]
    pub unsafe fn ConstructJS(
        this: *mut Self,
        builtin: Builtin,
        context: TNode<Context>,
        function: TNode<Object>,
        new_target: TNode<JSAny>,
    ) -> TNode<JSAny> {
        // Consider creating a Builtins::IsAnyConstruct if we ever expect other
        // Construct builtins here.
        let callable = Builtins::CallableFor(Self::isolate(this), builtin);
        let argc = JSParameterCount(0);
        let arity = Self::Int32Constant(this, argc);
        let receiver = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAny(&mut Self::Cast_T::<Object>(
            this,
            Self::LoadRoot(this, root_index::kUndefinedValue),
            rt::EMPTY.as_ptr(),
        ));
        let target = Self::HeapConstantNoHole::<Code>(this, callable.code());
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_JSAny(&mut Self::Cast(
            this,
            Self::CallJSStubImpl(
                this,
                &callable.descriptor(),
                TNode::<Object>::new_T::<Code>(target),
                TNode::<Object>::new_T::<Context>(context),
                function,
                __Cr_optional_15d95::<TNode<Object>>::__Cr_new_T_389_224b1::<JSAny>(new_target),
                arity,
                __Cr_optional_15d95::<TNode<JSDispatchHandleT>>::__Cr_new_nullopt_t_7c9c5(nullopt),
                initializer_list::<*mut Node> {
                    __begin_: &[receiver.to_Node_ptr()] as *const [*mut Node; 1] as *const *mut Node,
                    __size_: 1,
                },
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn ConstructJS_TNode_Object_491d(
        this: *mut Self,
        builtin: Builtin,
        context: TNode<Context>,
        function: TNode<Object>,
        new_target: TNode<JSAny>,
        args: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
    ) -> TNode<JSAny> {
        // Consider creating a Builtins::IsAnyConstruct if we ever expect other
        // Construct builtins here.
        let callable = Builtins::CallableFor(Self::isolate(this), builtin);
        let argc = JSParameterCount(3);
        let arity = Self::Int32Constant(this, argc);
        let receiver = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAny(&mut Self::Cast_T::<Object>(
            this,
            Self::LoadRoot(this, root_index::kUndefinedValue),
            rt::EMPTY.as_ptr(),
        ));
        let target = Self::HeapConstantNoHole::<Code>(this, callable.code());
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_JSAny(&mut Self::Cast(
            this,
            Self::CallJSStubImpl(
                this,
                &callable.descriptor(),
                TNode::<Object>::new_T::<Code>(target),
                TNode::<Object>::new_T::<Context>(context),
                function,
                __Cr_optional_15d95::<TNode<Object>>::__Cr_new_T_389_224b1::<JSAny>(new_target),
                arity,
                __Cr_optional_15d95::<TNode<JSDispatchHandleT>>::__Cr_new_nullopt_t_7c9c5(nullopt),
                initializer_list::<*mut Node> {
                    __begin_: &[receiver.to_Node_ptr(), args.to_Node_ptr(), args_6.to_Node_ptr(), args_7.to_Node_ptr()]
                        as *const [*mut Node; 4] as *const *mut Node,
                    __size_: 4,
                },
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn ConstructJS_TNode_Object_TNode_Object(
        this: *mut Self,
        builtin: Builtin,
        context: TNode<Context>,
        function: TNode<Object>,
        new_target: TNode<JSAny>,
        args: TNode<Object>,
        args_6: TNode<Object>,
    ) -> TNode<JSAny> {
        // Consider creating a Builtins::IsAnyConstruct if we ever expect other
        // Construct builtins here.
        let callable = Builtins::CallableFor(Self::isolate(this), builtin);
        let argc = JSParameterCount(2);
        let arity = Self::Int32Constant(this, argc);
        let receiver = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAny(&mut Self::Cast_T::<Object>(
            this,
            Self::LoadRoot(this, root_index::kUndefinedValue),
            rt::EMPTY.as_ptr(),
        ));
        let target = Self::HeapConstantNoHole::<Code>(this, callable.code());
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_JSAny(&mut Self::Cast(
            this,
            Self::CallJSStubImpl(
                this,
                &callable.descriptor(),
                TNode::<Object>::new_T::<Code>(target),
                TNode::<Object>::new_T::<Context>(context),
                function,
                __Cr_optional_15d95::<TNode<Object>>::__Cr_new_T_389_224b1::<JSAny>(new_target),
                arity,
                __Cr_optional_15d95::<TNode<JSDispatchHandleT>>::__Cr_new_nullopt_t_7c9c5(nullopt),
                initializer_list::<*mut Node> {
                    __begin_: &[receiver.to_Node_ptr(), args.to_Node_ptr(), args_6.to_Node_ptr()]
                        as *const [*mut Node; 3] as *const *mut Node,
                    __size_: 3,
                },
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn ConstructJS_TNode_Object(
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
        let argc = JSParameterCount(1);
        let arity = Self::Int32Constant(this, argc);
        let receiver = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAny(&mut Self::Cast_T::<Object>(
            this,
            Self::LoadRoot(this, root_index::kUndefinedValue),
            rt::EMPTY.as_ptr(),
        ));
        let target = Self::HeapConstantNoHole::<Code>(this, callable.code());
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_JSAny(&mut Self::Cast(
            this,
            Self::CallJSStubImpl(
                this,
                &callable.descriptor(),
                TNode::<Object>::new_T::<Code>(target),
                TNode::<Object>::new_T::<Context>(context),
                function,
                __Cr_optional_15d95::<TNode<Object>>::__Cr_new_T_389_224b1::<JSAny>(new_target),
                arity,
                __Cr_optional_15d95::<TNode<JSDispatchHandleT>>::__Cr_new_nullopt_t_7c9c5(nullopt),
                initializer_list::<*mut Node> {
                    __begin_: &[receiver.to_Node_ptr(), args.to_Node_ptr()] as *const [*mut Node; 2]
                        as *const *mut Node,
                    __size_: 2,
                },
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    /// Call to a C function.
    #[inline]
    pub unsafe fn CallCFunction(
        this: *mut Self,
        function: *mut Node,
        return_type: __Cr_optional_15d95<MachineType>,
    ) -> *mut Node {
        Self::CallCFunction_initializer_list_pair_MachineType_Node_ptr(
            this,
            function,
            return_type,
            initializer_list_pair_MachineType_Node_ptr::new(),
        )
    }

    /// Call to a C function without a function discriptor on AIX.
    #[inline]
    pub unsafe fn CallCFunctionWithoutFunctionDescriptor_bbd1(
        this: *mut Self,
        function: *mut Node,
        return_type: MachineType,
        cargs: pair_MachineType_TNode_String_,
        cargs_4: pair_MachineType_TNode_Int32T,
        cargs_5: pair_MachineType_TNode_RawPtrT,
        cargs_6: pair_MachineType_TNode_RawPtrT,
        cargs_7: pair_MachineType_TNode_RawPtrT,
        cargs_8: pair_MachineType_TNode_Int32T,
        cargs_9: pair_MachineType_TNode_Int32T,
        cargs_10: pair_MachineType_0b8e,
        cargs_11: pair_MachineType_TNode_IrRegExpData,
    ) -> *mut Node {
        Self::CallCFunctionWithoutFunctionDescriptor(
            this,
            function,
            return_type,
            initializer_list_pair_MachineType_Node_ptr {
                __begin_: &[
                    pair::<MachineType, *mut Node>::__Cr_new_T_177_11f2f::<String_>(cargs),
                    pair::<MachineType, *mut Node>::__Cr_new_T_177_11f2f::<Int32T>(cargs_4),
                    pair::<MachineType, *mut Node>::__Cr_new_T_177_11f2f::<RawPtrT>(cargs_5),
                    pair::<MachineType, *mut Node>::__Cr_new_T_177_11f2f::<RawPtrT>(cargs_6),
                    pair::<MachineType, *mut Node>::__Cr_new_T_177_11f2f::<RawPtrT>(cargs_7),
                    pair::<MachineType, *mut Node>::__Cr_new_T_177_11f2f::<Int32T>(cargs_8),
                    pair::<MachineType, *mut Node>::__Cr_new_T_177_11f2f::<Int32T>(cargs_9),
                    pair::<MachineType, *mut Node>::__Cr_new_T_177_11f2f::<ExternalReference>(cargs_10),
                    pair::<MachineType, *mut Node>::__Cr_new_T_177_11f2f::<IrRegExpData>(cargs_11),
                ] as *const [pair<MachineType, *mut Node>; 9]
                    as *const pair<MachineType, *mut Node>,
                __size_: 9,
            },
        )
    }

    /// Call to a C function, while saving/restoring caller registers.
    #[inline]
    pub unsafe fn CallCFunctionWithCallerSavedRegisters_06aa(
        this: *mut Self,
        function: *mut Node,
        return_type: MachineType,
        mode: SaveFPRegsMode,
        cargs: pair_MachineType_TNode_IntPtrT,
        cargs_5: pair_MachineType_TNode_IntPtrT,
    ) -> *mut Node {
        Self::CallCFunctionWithCallerSavedRegisters(
            this,
            function,
            return_type,
            mode,
            initializer_list_pair_MachineType_Node_ptr {
                __begin_: &[
                    pair::<MachineType, *mut Node>::__Cr_new_T_177_11f2f::<IntPtrT>(cargs),
                    pair::<MachineType, *mut Node>::__Cr_new_T_177_11f2f::<IntPtrT>(cargs_5),
                ] as *const [pair<MachineType, *mut Node>; 2]
                    as *const pair<MachineType, *mut Node>,
                __size_: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn CallStubR(
        this: *mut Self,
        call_mode: StubCallMode,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Object>,
        context: TNode<Object>,
    ) -> *mut Node {
        Self::CallStubRImpl(this, call_mode, descriptor, target, context, initializer_list::<*mut Node>::new())
    }

    #[inline]
    pub unsafe fn CallStubR_TNode_Object_a820(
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
        Self::CallStubRImpl(
            this,
            call_mode,
            descriptor,
            target,
            context,
            initializer_list::<*mut Node> {
                __begin_: &[
                    args.to_Node_ptr(),
                    args_6.to_Node_ptr(),
                    args_7.to_Node_ptr(),
                    args_8.to_Node_ptr(),
                    args_9.to_Node_ptr(),
                    args_10.to_Node_ptr(),
                    args_11.to_Node_ptr(),
                    args_12.to_Node_ptr(),
                    args_13.to_Node_ptr(),
                    args_14.to_Node_ptr(),
                ] as *const [*mut Node; 10] as *const *mut Node,
                __size_: 10,
            },
        )
    }

    #[inline]
    pub unsafe fn CallStubR_TNode_Object_4115(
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
        Self::CallStubRImpl(
            this,
            call_mode,
            descriptor,
            target,
            context,
            initializer_list::<*mut Node> {
                __begin_: &[
                    args.to_Node_ptr(),
                    args_6.to_Node_ptr(),
                    args_7.to_Node_ptr(),
                    args_8.to_Node_ptr(),
                    args_9.to_Node_ptr(),
                    args_10.to_Node_ptr(),
                    args_11.to_Node_ptr(),
                    args_12.to_Node_ptr(),
                    args_13.to_Node_ptr(),
                ] as *const [*mut Node; 9] as *const *mut Node,
                __size_: 9,
            },
        )
    }

    #[inline]
    pub unsafe fn CallStubR_TNode_Object_90b0(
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
        Self::CallStubRImpl(
            this,
            call_mode,
            descriptor,
            target,
            context,
            initializer_list::<*mut Node> {
                __begin_: &[
                    args.to_Node_ptr(),
                    args_6.to_Node_ptr(),
                    args_7.to_Node_ptr(),
                    args_8.to_Node_ptr(),
                    args_9.to_Node_ptr(),
                    args_10.to_Node_ptr(),
                    args_11.to_Node_ptr(),
                    args_12.to_Node_ptr(),
                ] as *const [*mut Node; 8] as *const *mut Node,
                __size_: 8,
            },
        )
    }

    #[inline]
    pub unsafe fn CallStubR_TNode_Object_cbfc(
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
        Self::CallStubRImpl(
            this,
            call_mode,
            descriptor,
            target,
            context,
            initializer_list::<*mut Node> {
                __begin_: &[
                    args.to_Node_ptr(),
                    args_6.to_Node_ptr(),
                    args_7.to_Node_ptr(),
                    args_8.to_Node_ptr(),
                    args_9.to_Node_ptr(),
                    args_10.to_Node_ptr(),
                    args_11.to_Node_ptr(),
                ] as *const [*mut Node; 7] as *const *mut Node,
                __size_: 7,
            },
        )
    }
}

impl TypedCodeAssemblerVariable<Object> {
    #[inline]
    pub unsafe fn op_assign_TypedCodeAssemblerVariable_Object_ref(this: *mut Self, variable: *const Self) {
        CodeAssemblerVariable::Bind(this as *mut CodeAssemblerVariable, Self::value(variable).to_Node_ptr());
    }
}
