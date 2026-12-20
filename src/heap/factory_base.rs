// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/factory-base-inl.h, src/heap/factory-base.cc, src/heap/factory-base.h

use crate::builtin_definitions::builtin;
use crate::include::v8_callbacks::ModuleImportPhase;
use crate::include::v8_internal::kNullAddress;
use crate::include::v8_maybe::kNullMaybe;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__math::traits::isnan_f64;
use crate::lib::string_view::string_view;
use crate::src::ast::ast::FunctionLiteral;
use crate::src::base::functional::function_ref::base_FunctionRef_fn_1cb19;
use crate::src::base::logging::{FatalNoSecurityImpact, V8_Fatal};
use crate::src::base::macros::bit_cast_usize_f64;
use crate::src::base::strings::kUC16Size;
use crate::src::base::strong_alias::{AdaptArguments, JSDispatchHandle};
use crate::src::base::synchronization_point_support::SynchronizationPointSupport;
use crate::src::base::vector::{OneByteVector, OneByteVector_usize, Vector_const_u16, Vector_const_u8, Vector_i8};
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    AllocationAlignment, AllocationHint, AllocationType, JSParameterCount, RelaxedStoreTag, ScriptEventType,
    WasmCodePointer, allocation_type, garbage_collection_reason, kAcquireLoad, kDontAdapt, kMaxRegularHeapObjectSize,
    kNullJSDispatchHandle, kPreallocatedNumberStringTableSize, kRelaxedStore, kReleaseStore, kTaggedAligned,
};
use crate::src::copies::base::logging::CmpGEImpl_u32_i32;
use crate::src::copies::lib::__optional::optional::{
    optional_08e4, optional_DisallowSandboxAccess, optional_JSDispatchHandle,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::{
    DirectHandle_0855, DirectHandle_1ba2, DirectHandle_851e, DirectHandle_8f68, DirectHandle_AccessCheckInfo,
    DirectHandle_AccessorPair, DirectHandle_AliasedArgumentsEntry, DirectHandle_ArrayBoilerplateDescription,
    DirectHandle_ArrayList, DirectHandle_BreakPoint, DirectHandle_BreakPointInfo, DirectHandle_ByteArray,
    DirectHandle_BytecodeWrapper, DirectHandle_CallSiteInfo, DirectHandle_CallableTask, DirectHandle_CallbackTask,
    DirectHandle_Cell, DirectHandle_ClassBoilerplate, DirectHandle_ClassPositions,
    DirectHandle_ClosureFeedbackCellArray, DirectHandle_Code, DirectHandle_CodeWrapper, DirectHandle_Context,
    DirectHandle_DebugScriptScopeInfo, DirectHandle_DeoptimizationFrameTranslation,
    DirectHandle_DeoptimizationLiteralArray, DirectHandle_EnumCache, DirectHandle_ErrorStackData,
    DirectHandle_FeedbackCell, DirectHandle_FixedArray, DirectHandle_FixedArrayBase,
    DirectHandle_ForInEnumeratorHolder, DirectHandle_Foreign, DirectHandle_FunctionTemplateRareData,
    DirectHandle_HeapObject, DirectHandle_InternalizedString, DirectHandle_JSAny, DirectHandle_JSFunction,
    DirectHandle_JSPromise, DirectHandle_JSReceiver, DirectHandle_Map, DirectHandle_ModuleRequest,
    DirectHandle_NativeContext, DirectHandle_Number, DirectHandle_Object, DirectHandle_ObjectBoilerplateDescription,
    DirectHandle_PreparseData, DirectHandle_PromiseCapability, DirectHandle_PromiseResolveThenableJobTask,
    DirectHandle_PropertyDescriptorObject, DirectHandle_PrototypeInfo, DirectHandle_PrototypeSharedClosureInfo,
    DirectHandle_RegExpBoilerplateDescription, DirectHandle_RegExpData, DirectHandle_RegExpDataWrapper,
    DirectHandle_Script, DirectHandle_SeqOneByteString, DirectHandle_SeqTwoByteString, DirectHandle_SharedFunctionInfo,
    DirectHandle_SharedFunctionInfoWrapper, DirectHandle_SloppyArgumentsElements, DirectHandle_SourceTextModuleInfo,
    DirectHandle_SourceTextModuleInfoEntry, DirectHandle_StackFrameInfo, DirectHandle_StackTraceInfo,
    DirectHandle_String_, DirectHandle_TemplateObjectDescription, DirectHandle_TrustedByteArray,
    DirectHandle_TrustedFixedArray, DirectHandle_Tuple2, DirectHandle_UncompiledDataWithPreparseData,
    DirectHandle_Union_SharedFunctionInfo_Script, DirectHandle_Union_Smi_JSFunction,
    DirectHandle_Union_String__Undefined, DirectHandle_WasmExceptionTag, DirectHandle_WasmFuncRef,
    DirectHandle_WasmInternalFunction, DirectHandle_acfd, DirectHandle_f31b, Handle_AccessorInfo, Handle_AccessorPair,
    Handle_ArgumentsMarker, Handle_ArrayBoilerplateDescription, Handle_ArrayList, Handle_BasicBlockCountersMarker,
    Handle_Boolean, Handle_ByteArray, Handle_BytecodeArray, Handle_Cell, Handle_ClassPositions,
    Handle_ClosureFeedbackCellArray, Handle_Code, Handle_ContextCell, Handle_CoverageInfo, Handle_DescriptorArray,
    Handle_DoubleStringCache, Handle_EnumCache, Handle_ExceptionHole, Handle_False, Handle_FeedbackCell,
    Handle_FeedbackMetadata, Handle_FixedArray, Handle_FixedArrayBase, Handle_FreshlyAllocatedBigInt,
    Handle_FunctionTemplateInfo, Handle_HashSeedWrapper, Handle_HashTableHole, Handle_HeapNumber, Handle_HeapObject,
    Handle_InstructionStream, Handle_InterceptorInfo, Handle_InternalizedString, Handle_Map, Handle_NameDictionary,
    Handle_Null, Handle_Number, Handle_NumberDictionary, Handle_Object, Handle_ObjectBoilerplateDescription,
    Handle_OptimizedOut, Handle_OrderedHashMap, Handle_OrderedHashSet, Handle_OrderedNameDictionary,
    Handle_PreparseData, Handle_PromiseHole, Handle_PropertyArray, Handle_PropertyCell, Handle_PropertyCellHole,
    Handle_ProtectedFixedArray, Handle_ProtectedWeakFixedArray, Handle_RegisteredSymbolTable, Handle_ScopeInfo,
    Handle_Script, Handle_SelfReferenceMarker, Handle_SeqOneByteString, Handle_SeqTwoByteString,
    Handle_SharedFunctionInfo, Handle_Smi, Handle_SmiStringCache, Handle_StaleRegister, Handle_String_,
    Handle_SwissNameDictionary, Handle_Symbol, Handle_TdzHole, Handle_TemplateObjectDescription,
    Handle_TerminationException, Handle_TheHole, Handle_True, Handle_TrustedByteArray, Handle_TrustedFixedArray,
    Handle_TrustedWeakFixedArray, Handle_Undefined, Handle_UninitializedHeapNumber, Handle_UninitializedHole,
    Handle_WasmDispatchTable, Handle_WasmNull, Handle_WeakArrayList, Handle_WeakFixedArray, direct_handle_4e7b,
    direct_handle_5bee, direct_handle_AccessCheckInfo, direct_handle_AccessorPair,
    direct_handle_AccessorPair_LocalIsolate_ptr, direct_handle_AliasedArgumentsEntry,
    direct_handle_ArrayBoilerplateDescription, direct_handle_ArrayBoilerplateDescription_LocalIsolate_ptr,
    direct_handle_BreakPoint, direct_handle_BreakPointInfo, direct_handle_BytecodeWrapper,
    direct_handle_BytecodeWrapper_LocalIsolate_ptr, direct_handle_CallSiteInfo, direct_handle_CallableTask,
    direct_handle_CallbackTask, direct_handle_Cell, direct_handle_ClassBoilerplate,
    direct_handle_ClassBoilerplate_LocalIsolate_ptr, direct_handle_ClassPositions,
    direct_handle_ClassPositions_LocalIsolate_ptr, direct_handle_CodeWrapper,
    direct_handle_CodeWrapper_LocalIsolate_ptr, direct_handle_DebugScriptScopeInfo, direct_handle_EnumCache,
    direct_handle_ErrorStackData, direct_handle_FeedbackCell, direct_handle_FixedArray,
    direct_handle_FixedArray_LocalIsolate_ptr, direct_handle_ForInEnumeratorHolder,
    direct_handle_FunctionTemplateRareData, direct_handle_FunctionTemplateRareData_LocalIsolate_ptr,
    direct_handle_ModuleRequest, direct_handle_ModuleRequest_LocalIsolate_ptr, direct_handle_PromiseCapability,
    direct_handle_PromiseResolveThenableJobTask, direct_handle_PropertyDescriptorObject, direct_handle_PrototypeInfo,
    direct_handle_PrototypeSharedClosureInfo, direct_handle_RegExpBoilerplateDescription,
    direct_handle_RegExpBoilerplateDescription_LocalIsolate_ptr, direct_handle_RegExpDataWrapper,
    direct_handle_RegExpDataWrapper_LocalIsolate_ptr, direct_handle_Script, direct_handle_Script_LocalIsolate_ptr,
    direct_handle_SharedFunctionInfo, direct_handle_SharedFunctionInfoWrapper,
    direct_handle_SharedFunctionInfoWrapper_LocalIsolate_ptr, direct_handle_SharedFunctionInfo_LocalIsolate_ptr,
    direct_handle_SloppyArgumentsElements, direct_handle_SloppyArgumentsElements_LocalIsolate_ptr, direct_handle_Smi,
    direct_handle_Smi_LocalIsolate_ptr, direct_handle_SourceTextModuleInfoEntry,
    direct_handle_SourceTextModuleInfoEntry_LocalIsolate_ptr, direct_handle_StackFrameInfo,
    direct_handle_StackTraceInfo, direct_handle_TemplateObjectDescription,
    direct_handle_TemplateObjectDescription_LocalIsolate_ptr, direct_handle_Tuple2,
    direct_handle_UncompiledDataWithPreparseData, direct_handle_UncompiledDataWithPreparseData_LocalIsolate_ptr,
    direct_handle_WasmExceptionTag, direct_handle_WasmFuncRef, direct_handle_WasmInternalFunction, direct_handle_a47e,
    direct_handle_a9fb, direct_handle_b090, direct_handle_f435, handle_AccessorInfo,
    handle_AccessorInfo_LocalIsolate_ptr, handle_ArrayList, handle_ArrayList_LocalIsolate_ptr, handle_BytecodeArray,
    handle_BytecodeArray_LocalIsolate_ptr, handle_Code, handle_Code_LocalIsolate_ptr, handle_ConsString,
    handle_ConsString_LocalIsolate_ptr, handle_CoverageInfo, handle_CoverageInfo_LocalIsolate_ptr,
    handle_DescriptorArray, handle_DescriptorArray_LocalIsolate_ptr, handle_DoubleStringCache,
    handle_DoubleStringCache_LocalIsolate_ptr, handle_FeedbackMetadata, handle_FeedbackMetadata_LocalIsolate_ptr,
    handle_FixedArray, handle_FixedArray_LocalIsolate_ptr, handle_FreshlyAllocatedBigInt,
    handle_FreshlyAllocatedBigInt_LocalIsolate_ptr, handle_FunctionTemplateInfo,
    handle_FunctionTemplateInfo_LocalIsolate_ptr, handle_HeapNumber, handle_HeapNumber_LocalIsolate_ptr,
    handle_HeapObject, handle_HeapObject_LocalIsolate_ptr, handle_Object, handle_Object_LocalIsolate_ptr,
    handle_PreparseData, handle_PreparseData_LocalIsolate_ptr, handle_PropertyCell,
    handle_PropertyCell_LocalIsolate_ptr, handle_ProtectedFixedArray, handle_ProtectedFixedArray_LocalIsolate_ptr,
    handle_ProtectedWeakFixedArray, handle_ProtectedWeakFixedArray_LocalIsolate_ptr, handle_RegisteredSymbolTable,
    handle_RegisteredSymbolTable_LocalIsolate_ptr, handle_ScopeInfo, handle_ScopeInfo_LocalIsolate_ptr, handle_Script,
    handle_Script_LocalIsolate_ptr, handle_SeqOneByteString, handle_SeqOneByteString_LocalIsolate_ptr,
    handle_SeqTwoByteString, handle_SeqTwoByteString_LocalIsolate_ptr, handle_SharedFunctionInfo,
    handle_SharedFunctionInfo_LocalIsolate_ptr, handle_Smi, handle_SmiStringCache,
    handle_SmiStringCache_LocalIsolate_ptr, handle_Smi_LocalIsolate_ptr, handle_String_,
    handle_String__LocalIsolate_ptr, handle_SwissNameDictionary, handle_SwissNameDictionary_LocalIsolate_ptr,
    handle_TrustedByteArray, handle_TrustedByteArray_LocalIsolate_ptr, handle_TrustedFixedArray,
    handle_TrustedFixedArray_LocalIsolate_ptr, handle_TrustedWeakFixedArray,
    handle_TrustedWeakFixedArray_LocalIsolate_ptr, handle_UninitializedHeapNumber, handle_WasmDispatchTable,
    handle_WasmDispatchTable_LocalIsolate_ptr, handle_WeakArrayList, handle_WeakArrayList_LocalIsolate_ptr,
    handle_WeakFixedArray, handle_WeakFixedArray_LocalIsolate_ptr, indirect_handle_AccessorPair,
    indirect_handle_AccessorPair_LocalIsolate_ptr, indirect_handle_ArrayBoilerplateDescription,
    indirect_handle_ArrayBoilerplateDescription_LocalIsolate_ptr, indirect_handle_ClassPositions,
    indirect_handle_ClassPositions_LocalIsolate_ptr, indirect_handle_InternalizedString_Isolate_ptr,
    indirect_handle_InternalizedString_LocalIsolate_ptr, indirect_handle_Script,
    indirect_handle_Script_LocalIsolate_ptr, indirect_handle_SharedFunctionInfo,
    indirect_handle_SharedFunctionInfo_LocalIsolate_ptr, indirect_handle_TemplateObjectDescription,
    indirect_handle_TemplateObjectDescription_LocalIsolate_ptr,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle_HeapObject, MaybeDirectHandle_Map, MaybeDirectHandle_Object, MaybeDirectHandle_String_,
    MaybeHandle_3b26, MaybeHandle_DeoptimizationData, MaybeHandle_InstructionStream, MaybeHandle_SeqOneByteString,
    MaybeHandle_SeqTwoByteString, MaybeHandle_String_, MaybeHandle_TrustedByteArray,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_allocator::HeapAllocator;
use crate::src::heap::heap_write_barrier::WriteBarrierModeScope;
use crate::src::heap::large_page::LargePage;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::marking_progress_tracker::MarkingProgressTracker;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::numbers::conversions::{DoubleToSmiInteger, DoubleToStringView, FastI2D, FastUI2D, IntToStringView};
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::api_callbacks::AccessCheckInfo;
use crate::src::objects::arguments::{AliasedArgumentsEntry, SloppyArgumentsElements};
use crate::src::objects::bigint::{BigInt, BigIntBase};
use crate::src::objects::bytecode_array::{BytecodeArray, BytecodeWrapper};
use crate::src::objects::call_site_info::CallSiteInfo;
use crate::src::objects::casting::{
    Cast_5928, Cast_7dfa, Cast_Boolean_False_Handle, Cast_Boolean_True_Handle, Cast_ConsString_HeapObject_Tagged,
    Cast_DescriptorArray_69b7, Cast_FixedArray_HeapObject_Tagged, Cast_HeapNumber_Object_DirectHandle,
    Cast_ScopeInfo_HeapObject_Tagged, Cast_SeqOneByteString_74da, Cast_SeqOneByteString_e97b,
    Cast_SeqTwoByteString_d8cb, Cast_Smi_Object_Tagged, Cast_String__Object_Handle, Cast_String__Object_Tagged,
    Cast_ThinString_String__Tagged, Cast_WeakFixedArray_HeapObject_Tagged, Cast_c1f3, Cast_c617, Cast_d3e4, Cast_ed87,
    Cast_fa2f, TrustedCast_07e3, TrustedCast_671c, TrustedCast_7fbf, TrustedCast_8258, TrustedCast_8b9a,
    TrustedCast_BytecodeArray_HeapObject_Tagged, TrustedCast_Code_HeapObject_Tagged, TrustedCast_b4a2,
    TrustedCast_cd9e, TrustedCast_d7da,
};
use crate::src::objects::cell::Cell;
use crate::src::objects::code::{Code, CodeWrapper};
use crate::src::objects::code_kind::{
    CodeKind, CodeKindMayLackSourcePositionTable, CodeKindUsesBytecodeOffsetTable,
    CodeKindUsesBytecodeOrInterpreterData, CodeKindUsesDeoptimizationData,
};
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::debug_objects::{
    BreakPoint, BreakPointInfo, CoverageInfo, DebugScriptScopeInfo, ErrorStackData, StackFrameInfo, StackTraceInfo,
};
use crate::src::objects::descriptor_array::{DescriptorArray, EnumCache};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::FeedbackMetadata;
use crate::src::objects::fixed_array::{
    ArrayList, FixedArray, ProtectedFixedArray, ProtectedWeakFixedArray, TaggedArrayBase_FixedArray_Object,
    TaggedArrayBase_WeakFixedArray_MaybeObject, TaggedArrayBase_bd90, TrustedFixedArray, TrustedWeakFixedArray,
    WeakArrayList, WeakFixedArray,
};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::{ByteArray, FixedDoubleArray, TrustedByteArray};
use crate::src::objects::function_kind::FunctionKind;
use crate::src::objects::heap_number::{HeapNumber, UninitializedHeapNumber};
use crate::src::objects::heap_object::{
    AllocationWitness, HeapObject, IsExposedTrustedObject, IsThinString_Tagged_HeapObject_AcquireLoadTag,
};
use crate::src::objects::instance_type::{
    EXTERNAL_ONE_BYTE_STRING_TYPE, EXTERNAL_TWO_BYTE_STRING_TYPE, SEQ_ONE_BYTE_STRING_TYPE, SEQ_TWO_BYTE_STRING_TYPE,
    SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE, SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE, SHARED_SEQ_ONE_BYTE_STRING_TYPE,
    SHARED_SEQ_TWO_BYTE_STRING_TYPE,
};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_regexp::RegExpDataWrapper;
use crate::src::objects::literal_objects::{
    ArrayBoilerplateDescription, ClassBoilerplate, ObjectBoilerplateDescription, PrototypeSharedClosureInfo,
    RegExpBoilerplateDescription,
};
use crate::src::objects::map::Map;
use crate::src::objects::microtask::{CallableTask, CallbackTask};
use crate::src::objects::name::Name;
use crate::src::objects::number_string_cache::{DoubleStringCache, SmiStringCache};
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::objects::{SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::oddball_predicates::IsUndefined;
use crate::src::objects::promise::{PromiseCapability, PromiseResolveThenableJobTask};
use crate::src::objects::property_descriptor_object::PropertyDescriptorObject;
use crate::src::objects::prototype_info::PrototypeInfo;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::{
    PreparseData, SharedFunctionInfo, SharedFunctionInfoWrapper, UncompiledData, UncompiledDataWithPreparseData,
    UncompiledDataWithPreparseDataAndJob, UncompiledDataWithoutPreparseData, UncompiledDataWithoutPreparseDataWithJob,
};
use crate::src::objects::slots::MemsetTagged_CompressedObjectSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::{ModuleRequest, SourceTextModuleInfo, SourceTextModuleInfoEntry};
use crate::src::objects::string::{
    ConsString, OneByteStringKey, SeqOneByteString, SeqOneByteSubStringKey, SeqTwoByteString, SeqTwoByteSubStringKey,
    SharedStringAccessGuardIfNeeded, String_, ThinString, TwoByteStringKey,
};
use crate::src::objects::string_table::StringTable;
use crate::src::objects::struct_::{AccessorPair, ClassPositions, ForInEnumeratorHolder, Tuple2};
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::tagged::{
    Tagged_4e56, Tagged_5761, Tagged_803d, Tagged_8a87, Tagged_ByteArray, Tagged_ClosureFeedbackCellArray,
    Tagged_Context, Tagged_EnumCache, Tagged_FixedArray, Tagged_FixedArrayBase, Tagged_Foreign, Tagged_HeapObject,
    Tagged_JSAny, Tagged_JSFunction, Tagged_JSPromise, Tagged_JSReceiver, Tagged_Map, Tagged_MaybeObject,
    Tagged_NativeContext, Tagged_NumberDictionary, Tagged_Object, Tagged_ObjectBoilerplateDescription,
    Tagged_ReadOnly_Map, Tagged_RegExpData, Tagged_Script, Tagged_SharedFunctionInfo, Tagged_Smi,
    Tagged_StackTraceInfo, Tagged_String_, Tagged_Union_JSFunction_Smi, Tagged_Union_JSReceiver_Undefined,
    Tagged_Union_SharedFunctionInfo_Script, Tagged_Union_Smi_JSFunction, Tagged_Union_Smi_String__ScopeInfo,
    Tagged_Union_String__Undefined, Tagged_WasmInternalFunction, internal_Tagged_f805_8f805,
    internal_Tagged_f805_ef805,
};
use crate::src::objects::template_objects::TemplateObjectDescription;
use crate::src::objects::templates::FunctionTemplateRareData;
use crate::src::objects::trusted_object::ExposedTrustedObject;
use crate::src::roots::roots::{ReadOnlyRoots, RootsTable};
use crate::src::sandbox::external_entity_table::ExternalEntityTable_JSDispatchEntry_536870912_Space;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::js_dispatch_table::JSDispatchTable;
use crate::src::strings::string_hasher::StringHasher;
use crate::src::strings::unicode::Latin1;
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::memcopy::{CopyBytes_u8, CopyChars_u16_u8, CopyChars_u8_u8, MemCopy};
use crate::src::utils::utils::BytecodeOffset;
use crate::src::wasm::value_type::CanonicalSig;
use crate::src::wasm::wasm_objects::{WasmExceptionTag, WasmFuncRef, WasmInternalFunction};
use crate::src::zone::zone_containers::ZoneVector_SourceRange;

impl FactoryBase_Factory {
    #[inline]
    pub unsafe fn A_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::A_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn AggregateError_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::AggregateError_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn Arguments_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Arguments_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ArrayBuffer_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ArrayBuffer_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ArrayIterator_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ArrayIterator_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn Array_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Array_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn B_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::B_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn BigInt64Array_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::BigInt64Array_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn BigInt_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::BigInt_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn BigUint64Array_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::BigUint64Array_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn Boolean_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Boolean_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn C_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::C_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn CompileError_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::CompileError_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn D_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::D_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn Date_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Date_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn Deferred_Module_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Deferred_Module_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn E_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::E_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn Error_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Error_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn EvalError_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::EvalError_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn F_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::F_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn FinalizationRegistry_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::FinalizationRegistry_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn Float16Array_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Float16Array_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn Float32Array_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Float32Array_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn Float64Array_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Float64Array_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn Function_prototype_apply_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Function_prototype_apply_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn Function_prototype_call_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Function_prototype_call_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn Function_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Function_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn G_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::G_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn Generator_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Generator_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn H_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::H_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn I_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::I_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn Infinity_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Infinity_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn Int16Array_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Int16Array_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn Int32Array_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Int32Array_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn Int8Array_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Int8Array_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn Invalid_Date_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Invalid_Date_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn Iterator_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Iterator_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn J_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::J_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn K_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::K_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn L_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::L_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn LinkError_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::LinkError_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn M_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::M_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn MapIterator_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::MapIterator_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn Map_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Map_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn Module_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Module_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn NFC_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::NFC_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn NFD_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::NFD_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn NFKC_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::NFKC_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn NFKD_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::NFKD_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn N_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::N_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn NaN_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::NaN_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn Number_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Number_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn O_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::O_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn Object_prototype_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Object_prototype_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn Object_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Object_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn P_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::P_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn Promise_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Promise_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn Proxy_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Proxy_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn Q_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Q_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn R_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::R_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn RangeError_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::RangeError_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ReferenceError_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ReferenceError_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ReflectGet_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ReflectGet_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ReflectHas_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ReflectHas_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn RegExp_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::RegExp_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ResizableArrayBuffer_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ResizableArrayBuffer_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn RuntimeError_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::RuntimeError_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn S_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::S_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn Script_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Script_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn SegmentIterator_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::SegmentIterator_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn Segments_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Segments_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn SetIterator_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::SetIterator_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn Set_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Set_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ShadowRealm_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ShadowRealm_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn SharedArrayBuffer_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::SharedArrayBuffer_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn String_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::String_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn SuppressedError_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::SuppressedError_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn SuspendError_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::SuspendError_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn Symbol_iterator_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Symbol_iterator_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn Symbol_match_all_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Symbol_match_all_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn Symbol_replace_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Symbol_replace_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn Symbol_species_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Symbol_species_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn Symbol_split_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Symbol_split_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn Symbol_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Symbol_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn SyntaxError_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::SyntaxError_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn T_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::T_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn TypeError_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::TypeError_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn TypedArrayLength_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::TypedArrayLength_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn URIError_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::URIError_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn UTC_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::UTC_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn U_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::U_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn Uint16Array_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Uint16Array_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn Uint32Array_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Uint32Array_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn Uint8Array_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Uint8Array_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn Uint8ClampedArray_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Uint8ClampedArray_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn V_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::V_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn W_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::W_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn WeakMap_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::WeakMap_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn WeakRef_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::WeakRef_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn WeakSet_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::WeakSet_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn WebAssemblyException_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::WebAssemblyException_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn WebAssemblyModule_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::WebAssemblyModule_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn X_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::X_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn Y_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Y_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn Z_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Z_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn a_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::a_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn access_check_info_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::access_check_info_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn accessor_info_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::accessor_info_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn accessor_pair_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::accessor_pair_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn accounting_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::accounting_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn add_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::add_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn adoptText_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::adoptText_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn aliased_arguments_entry_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::aliased_arguments_entry_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn allocation_site_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::allocation_site_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn alphabet_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::alphabet_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn always_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::always_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ampersand_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ampersand_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn anonymous_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::anonymous_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn apply_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::apply_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn approximatelySign_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::approximatelySign_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn arguments_marker(this: *mut Self) -> Handle_ArgumentsMarker {
        Handle_ArgumentsMarker::new_ReadOnly_ArgumentsMarker(RootsTable::arguments_marker(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn arguments_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::arguments_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn arguments_to_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::arguments_to_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn array_boilerplate_description_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::array_boilerplate_description_map(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn array_buffer_wasm_memory_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::array_buffer_wasm_memory_symbol(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn array_list_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::array_list_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn array_to_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::array_to_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn as_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::as_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ascii_ack_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_ack_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ascii_bel_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_bel_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ascii_bs_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_bs_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ascii_can_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_can_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ascii_cr_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_cr_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ascii_dc1_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_dc1_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ascii_dc2_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_dc2_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ascii_dc3_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_dc3_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ascii_dc4_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_dc4_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ascii_del_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_del_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ascii_dle_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_dle_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ascii_em_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_em_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ascii_enq_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_enq_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ascii_eot_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_eot_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ascii_esc_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_esc_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ascii_etb_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_etb_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ascii_etx_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_etx_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ascii_ff_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_ff_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ascii_fs_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_fs_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ascii_gs_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_gs_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ascii_ht_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_ht_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ascii_lf_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_lf_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ascii_nak_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_nak_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ascii_nul_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_nul_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ascii_rs_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_rs_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ascii_si_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_si_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ascii_so_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_so_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ascii_soh_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_soh_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ascii_stx_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_stx_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ascii_sub_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_sub_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ascii_syn_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_syn_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ascii_us_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_us_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ascii_vt_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_vt_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn assert_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::assert_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn asterisk_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::asterisk_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn async_dispose_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::async_dispose_symbol(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn async_generator_request_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::async_generator_request_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn async_iterator_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::async_iterator_symbol(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn async_resume_task_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::async_resume_task_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn async_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::async_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn at_sign_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::at_sign_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn atom_regexp_data_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::atom_regexp_data_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn auto_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::auto_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn b_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::b_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn backslash_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::backslash_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn backtick_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::backtick_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn baseName_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::baseName_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn basic_block_counters_marker(this: *mut Self) -> Handle_BasicBlockCountersMarker {
        Handle_BasicBlockCountersMarker::new_dfad(RootsTable::basic_block_counters_marker(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn bigint_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::bigint_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn bigint_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::bigint_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn bind_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::bind_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn blank_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::blank_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn boolean_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::boolean_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn boolean_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::boolean_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn boolean_to_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::boolean_to_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn bound__string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::bound__string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn breakType_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::breakType_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn break_point_info_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::break_point_info_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn break_point_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::break_point_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn buffer_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::buffer_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn byte_array_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::byte_array_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn byte_length_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::byte_length_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn byte_offset_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::byte_offset_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn bytecode_array_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::bytecode_array_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn bytecode_wrapper_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::bytecode_wrapper_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn c_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::c_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn calendarId_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::calendarId_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn calendarName_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::calendarName_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn calendar_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::calendar_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn calendars_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::calendars_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn call_site_info_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::call_site_info_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn call_site_info_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::call_site_info_symbol(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn callable_task_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::callable_task_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn callback_task_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::callback_task_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn callee_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::callee_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn caller_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::caller_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn cardinal_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::cardinal_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn caret_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::caret_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn caseFirst_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::caseFirst_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn cause_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::cause_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ceil_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ceil_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn cell_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::cell_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn character_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::character_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn class_boilerplate_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::class_boilerplate_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn class_fields_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::class_fields_symbol(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn class_positions_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::class_positions_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn class_positions_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::class_positions_symbol(Isolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn close_brace_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::close_brace_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn close_bracket_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::close_bracket_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn close_parenthesis_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::close_parenthesis_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn closure_feedback_cell_array_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::closure_feedback_cell_array_map(Isolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn code_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::code_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn code_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::code_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn code_wrapper_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::code_wrapper_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn collation_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::collation_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn collations_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::collations_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn colon_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::colon_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn column_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::column_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn comma_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::comma_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn compactDisplay_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::compactDisplay_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn compact_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::compact_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn compare_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::compare_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn computed_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::computed_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn configurable_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::configurable_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn conjunction_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::conjunction_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn cons_one_byte_string_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::cons_one_byte_string_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn cons_two_byte_string_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::cons_two_byte_string_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn console_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::console_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn constrain_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::constrain_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn construct_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::construct_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn constructor_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::constructor_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn context_cell_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::context_cell_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn coverage_info_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::coverage_info_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn cpp_gc_managed_base_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::cpp_gc_managed_base_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn cpp_heap_external_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::cpp_heap_external_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn currencyDisplay_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::currencyDisplay_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn currencySign_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::currencySign_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn currency_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::currency_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn current_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::current_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn d_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::d_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn dateAdd_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::dateAdd_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn dateFromFields_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::dateFromFields_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn dateStyle_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::dateStyle_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn dateTimeField_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::dateTimeField_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn dateUntil_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::dateUntil_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn date_to_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::date_to_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn dayOfWeek_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::dayOfWeek_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn dayOfYear_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::dayOfYear_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn dayPeriod_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::dayPeriod_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn day_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::day_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn daysDisplay_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::daysDisplay_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn daysInMonth_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::daysInMonth_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn daysInWeek_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::daysInWeek_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn daysInYear_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::daysInYear_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn days_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::days_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn debug_info_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::debug_info_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn debug_script_scope_info_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::debug_script_scope_info_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn decimal_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::decimal_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn default_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::default_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn defer_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::defer_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn defineProperty_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::defineProperty_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn deleteProperty_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::deleteProperty_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn descriptor_array_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::descriptor_array_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn detached_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::detached_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn detached_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::detached_symbol(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn dialect_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::dialect_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn dictionary_template_info_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::dictionary_template_info_map(Isolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn digital_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::digital_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn direction_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::direction_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn disambiguation_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::disambiguation_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn disjunction_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::disjunction_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn dispose_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::dispose_symbol(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn disposed_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::disposed_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn dollar_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::dollar_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn done_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::done_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn dotAll_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::dotAll_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn dot_brand_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::dot_brand_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn dot_catch_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::dot_catch_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn dot_default_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::dot_default_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn dot_for_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::dot_for_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn dot_generator_object_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::dot_generator_object_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn dot_home_object_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::dot_home_object_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn dot_new_target_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::dot_new_target_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn dot_repl_result_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::dot_repl_result_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn dot_result_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::dot_result_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn dot_static_home_object_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::dot_static_home_object_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn dot_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::dot_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn dot_switch_tag_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::dot_switch_tag_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn dot_this_function_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::dot_this_function_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn double_quotes_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::double_quotes_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn double_string_cache_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::double_string_cache_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn e_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::e_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn eight_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::eight_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn element_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::element_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn elements_transition_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::elements_transition_symbol(Isolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn embedder_data_array_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::embedder_data_array_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn empty_array_boilerplate_description(this: *mut Self) -> Handle_ArrayBoilerplateDescription {
        Handle_ArrayBoilerplateDescription::new_b1c6(RootsTable::empty_array_boilerplate_description(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn empty_array_list(this: *mut Self) -> Handle_ArrayList {
        Handle_ArrayList::new_ReadOnly_ArrayList(RootsTable::empty_array_list(Isolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn empty_byte_array(this: *mut Self) -> Handle_ByteArray {
        Handle_ByteArray::new_ReadOnly_ByteArray(RootsTable::empty_byte_array(Isolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn empty_closure_feedback_cell_array(this: *mut Self) -> Handle_ClosureFeedbackCellArray {
        Handle_ClosureFeedbackCellArray::new_6dcd(RootsTable::empty_closure_feedback_cell_array(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn empty_descriptor_array(this: *mut Self) -> Handle_DescriptorArray {
        Handle_DescriptorArray::new_ReadOnly_DescriptorArray(RootsTable::empty_descriptor_array(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn empty_enum_cache(this: *mut Self) -> Handle_EnumCache {
        Handle_EnumCache::new_ReadOnly_EnumCache(RootsTable::empty_enum_cache(Isolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn empty_feedback_metadata(this: *mut Self) -> Handle_FeedbackMetadata {
        Handle_FeedbackMetadata::new_ReadOnly_FeedbackMetadata(RootsTable::empty_feedback_metadata(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn empty_fixed_array(this: *mut Self) -> Handle_FixedArray {
        Handle_FixedArray::new_ReadOnly_FixedArray(RootsTable::empty_fixed_array(Isolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn empty_function_scope_info(this: *mut Self) -> Handle_ScopeInfo {
        Handle_ScopeInfo::new_ReadOnly_ScopeInfo(RootsTable::empty_function_scope_info(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn empty_object_boilerplate_description(this: *mut Self) -> Handle_ObjectBoilerplateDescription {
        Handle_ObjectBoilerplateDescription::new_280c(RootsTable::empty_object_boilerplate_description(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn empty_ordered_hash_map(this: *mut Self) -> Handle_OrderedHashMap {
        Handle_OrderedHashMap::new_ReadOnly_OrderedHashMap(RootsTable::empty_ordered_hash_map(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn empty_ordered_hash_set(this: *mut Self) -> Handle_OrderedHashSet {
        Handle_OrderedHashSet::new_ReadOnly_OrderedHashSet(RootsTable::empty_ordered_hash_set(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn empty_ordered_property_dictionary(this: *mut Self) -> Handle_OrderedNameDictionary {
        Handle_OrderedNameDictionary::new_ReadOnly_OrderedNameDictionary(RootsTable::empty_ordered_property_dictionary(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn empty_property_array(this: *mut Self) -> Handle_PropertyArray {
        Handle_PropertyArray::new_ReadOnly_PropertyArray(RootsTable::empty_property_array(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn empty_property_dictionary(this: *mut Self) -> Handle_NameDictionary {
        Handle_NameDictionary::new_ReadOnly_NameDictionary(RootsTable::empty_property_dictionary(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn empty_scope_info(this: *mut Self) -> Handle_ScopeInfo {
        Handle_ScopeInfo::new_ReadOnly_ScopeInfo(RootsTable::empty_scope_info(Isolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn empty_slow_element_dictionary(this: *mut Self) -> Handle_NumberDictionary {
        Handle_NumberDictionary::new_ReadOnly_NumberDictionary(RootsTable::empty_slow_element_dictionary(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn empty_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::empty_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn empty_swiss_property_dictionary(this: *mut Self) -> Handle_SwissNameDictionary {
        Handle_SwissNameDictionary::new_ReadOnly_SwissNameDictionary(RootsTable::empty_swiss_property_dictionary(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn empty_symbol_table(this: *mut Self) -> Handle_RegisteredSymbolTable {
        Handle_RegisteredSymbolTable::new_ReadOnly_RegisteredSymbolTable(RootsTable::empty_symbol_table(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn empty_weak_array_list(this: *mut Self) -> Handle_WeakArrayList {
        Handle_WeakArrayList::new_ReadOnly_WeakArrayList(RootsTable::empty_weak_array_list(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn empty_weak_fixed_array(this: *mut Self) -> Handle_WeakFixedArray {
        Handle_WeakFixedArray::new_ReadOnly_WeakFixedArray(RootsTable::empty_weak_fixed_array(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn endRange_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::endRange_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn engineering_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::engineering_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn enum_cache_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::enum_cache_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn enumerable_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::enumerable_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ephemeron_hash_table_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::ephemeron_hash_table_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn epochMilliseconds_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::epochMilliseconds_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn epochNanoseconds_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::epochNanoseconds_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn equals_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::equals_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn eraYear_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::eraYear_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn era_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::era_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn error_end_pos_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::error_end_pos_symbol(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn error_message_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::error_message_symbol(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn error_script_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::error_script_symbol(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn error_stack_data_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::error_stack_data_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn error_stack_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::error_stack_symbol(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn error_start_pos_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::error_start_pos_symbol(Isolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn error_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::error_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn error_to_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::error_to_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn errors_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::errors_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn eval_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::eval_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn exceptZero_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::exceptZero_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn exception(this: *mut Self) -> Handle_ExceptionHole {
        Handle_ExceptionHole::new_ReadOnly_ExceptionHole(RootsTable::exception(Isolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn exception_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::exception_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn exclamation_mark_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::exclamation_mark_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn exec_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::exec_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn expand_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::expand_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn exponentInteger_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::exponentInteger_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn exponentMinusSign_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::exponentMinusSign_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn exponentSeparator_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::exponentSeparator_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn external_internalized_one_byte_string_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::external_internalized_one_byte_string_map(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn external_internalized_two_byte_string_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::external_internalized_two_byte_string_map(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn external_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::external_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn external_one_byte_string_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::external_one_byte_string_map(Isolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn external_two_byte_string_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::external_two_byte_string_map(Isolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn f_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::f_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn fallback_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::fallback_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn false_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::false_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn false_value(this: *mut Self) -> Handle_False {
        Handle_False::new_ReadOnly_False(RootsTable::false_value(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn feedback_metadata_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::feedback_metadata_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn feedback_vector_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::feedback_vector_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn fields_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::fields_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn firstDayOfWeek_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::firstDayOfWeek_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn firstDay_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::firstDay_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn first_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::first_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn five_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::five_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn fixed_array_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::fixed_array_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn fixed_cow_array_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::fixed_cow_array_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn fixed_double_array_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::fixed_double_array_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn flags_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::flags_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn floor_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::floor_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn for_in_enumerator_holder_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::for_in_enumerator_holder_map(Isolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn foreign_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::foreign_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn formatMatcher_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::formatMatcher_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn format_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::format_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn four_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::four_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn fraction_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::fraction_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn fractionalDigits_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::fractionalDigits_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn fractionalSecondDigits_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::fractionalSecondDigits_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn fractionalSecond_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::fractionalSecond_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn free_space_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::free_space_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn from_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::from_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn frozen_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::frozen_symbol(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn full_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::full_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn function_native_code_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::function_native_code_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn function_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::function_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn function_template_info_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::function_template_info_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn function_template_rare_data_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::function_template_rare_data_map(Isolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn function_to_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::function_to_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn g_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::g_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn getOffsetNanosecondsFor_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::getOffsetNanosecondsFor_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn getOwnPropertyDescriptor_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::getOwnPropertyDescriptor_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn getPossibleInstantsFor_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::getPossibleInstantsFor_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn getPrototypeOf_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::getPrototypeOf_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn getTimeZoneTransition_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::getTimeZoneTransition_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn get_space_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::get_space_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn get_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::get_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn globalThis_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::globalThis_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn global_dictionary_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::global_dictionary_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn global_property_cell_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::global_property_cell_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn global_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::global_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn global_this_binding_scope_info(this: *mut Self) -> Handle_ScopeInfo {
        Handle_ScopeInfo::new_ReadOnly_ScopeInfo(RootsTable::global_this_binding_scope_info(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn granularity_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::granularity_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn grapheme_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::grapheme_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn greater_than_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::greater_than_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn group_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::group_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn groups_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::groups_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn growable_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::growable_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn h11_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::h11_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn h12_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::h12_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn h23_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::h23_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn h24_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::h24_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn h_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::h_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn halfCeil_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::halfCeil_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn halfEven_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::halfEven_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn halfExpand_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::halfExpand_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn halfFloor_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::halfFloor_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn halfTrunc_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::halfTrunc_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn hasIndices_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::hasIndices_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn has_instance_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::has_instance_symbol(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn has_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::has_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn hash_seed(this: *mut Self) -> Handle_HashSeedWrapper {
        Handle_HashSeedWrapper::new_ReadOnly_HashSeedWrapper(RootsTable::hash_seed(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn hash_seed_wrapper_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::hash_seed_wrapper_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn hash_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::hash_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn hash_table_hole_value(this: *mut Self) -> Handle_HashTableHole {
        Handle_HashTableHole::new_ReadOnly_HashTableHole(RootsTable::hash_table_hole_value(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn hash_table_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::hash_table_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn heap_number_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::heap_number_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn hole_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::hole_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn hole_nan_value(this: *mut Self) -> Handle_HeapNumber {
        Handle_HeapNumber::new_ReadOnly_HeapNumber(RootsTable::hole_nan_value(Isolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn hour12_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::hour12_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn hourCycle_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::hourCycle_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn hourCycles_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::hourCycles_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn hour_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::hour_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn hoursDisplay_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::hoursDisplay_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn hoursInDay_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::hoursInDay_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn hours_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::hours_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn i_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::i_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn id_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::id_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ideo_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ideo_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ignoreCase_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ignoreCase_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ignorePunctuation_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ignorePunctuation_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn illegal_access_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::illegal_access_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn illegal_argument_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::illegal_argument_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn immutable_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::immutable_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn inLeapYear_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::inLeapYear_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn index_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::index_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn indices_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::indices_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn infinity_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::infinity_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn infinity_value(this: *mut Self) -> Handle_HeapNumber {
        Handle_HeapNumber::new_ReadOnly_HeapNumber(RootsTable::infinity_value(Isolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn input_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::input_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn instance_members_initializer_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::instance_members_initializer_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn instruction_stream_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::instruction_stream_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn integer_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::integer_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn interceptor_info_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::interceptor_info_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn internalized_one_byte_string_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::internalized_one_byte_string_map(Isolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn internalized_two_byte_string_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::internalized_two_byte_string_map(Isolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn interpreter_data_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::interpreter_data_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn interpreter_trampoline_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::interpreter_trampoline_symbol(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn intl_fallback_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::intl_fallback_symbol(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn invalid_prototype_validity_cell(this: *mut Self) -> Handle_Cell {
        Handle_Cell::new_ReadOnly_Cell(RootsTable::invalid_prototype_validity_cell(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ir_regexp_data_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::ir_regexp_data_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn isExtensible_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::isExtensible_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn isWordLike_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::isWordLike_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn is_concat_spreadable_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::is_concat_spreadable_symbol(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn iso8601_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::iso8601_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn isoDay_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::isoDay_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn isoHour_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::isoHour_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn isoMicrosecond_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::isoMicrosecond_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn isoMillisecond_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::isoMillisecond_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn isoMinute_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::isoMinute_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn isoMonth_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::isoMonth_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn isoNanosecond_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::isoNanosecond_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn isoSecond_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::isoSecond_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn isoYear_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::isoYear_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn iterator_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::iterator_symbol(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn j_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::j_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn jsMemoryEstimate_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::jsMemoryEstimate_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn jsMemoryRange_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::jsMemoryRange_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn k_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::k_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn kana_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::kana_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn keys_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::keys_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn l_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::l_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn languageDisplay_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::languageDisplay_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn language_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::language_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn largestUnit_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::largestUnit_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn lastIndex_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::lastIndex_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn last_chunk_handling_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::last_chunk_handling_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_80_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_80_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_81_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_81_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_82_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_82_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_83_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_83_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_84_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_84_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_85_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_85_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_86_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_86_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_87_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_87_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_88_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_88_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_89_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_89_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_8a_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_8a_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_8b_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_8b_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_8c_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_8c_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_8d_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_8d_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_8e_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_8e_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_8f_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_8f_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_90_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_90_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_91_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_91_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_92_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_92_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_93_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_93_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_94_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_94_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_95_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_95_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_96_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_96_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_97_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_97_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_98_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_98_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_99_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_99_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_9a_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_9a_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_9b_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_9b_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_9c_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_9c_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_9d_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_9d_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_9e_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_9e_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_9f_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_9f_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_a0_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_a0_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_a1_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_a1_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_a2_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_a2_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_a3_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_a3_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_a4_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_a4_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_a5_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_a5_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_a6_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_a6_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_a7_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_a7_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_a8_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_a8_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_a9_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_a9_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_aa_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_aa_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_ab_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_ab_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_ac_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_ac_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_ad_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_ad_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_ae_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_ae_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_af_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_af_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_b0_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_b0_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_b1_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_b1_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_b2_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_b2_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_b3_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_b3_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_b4_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_b4_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_b5_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_b5_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_b6_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_b6_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_b7_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_b7_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_b8_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_b8_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_b9_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_b9_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_ba_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_ba_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_bb_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_bb_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_bc_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_bc_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_bd_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_bd_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_be_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_be_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_bf_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_bf_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_c0_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_c0_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_c1_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_c1_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_c2_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_c2_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_c3_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_c3_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_c4_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_c4_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_c5_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_c5_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_c6_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_c6_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_c7_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_c7_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_c8_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_c8_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_c9_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_c9_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_ca_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_ca_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_cb_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_cb_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_cc_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_cc_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_cd_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_cd_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_ce_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_ce_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_cf_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_cf_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_d0_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_d0_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_d1_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_d1_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_d2_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_d2_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_d3_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_d3_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_d4_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_d4_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_d5_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_d5_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_d6_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_d6_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_d7_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_d7_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_d8_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_d8_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_d9_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_d9_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_da_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_da_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_db_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_db_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_dc_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_dc_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_dd_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_dd_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_de_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_de_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_df_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_df_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_e0_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_e0_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_e1_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_e1_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_e2_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_e2_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_e3_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_e3_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_e4_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_e4_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_e5_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_e5_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_e6_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_e6_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_e7_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_e7_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_e8_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_e8_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_e9_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_e9_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_ea_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_ea_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_eb_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_eb_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_ec_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_ec_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_ed_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_ed_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_ee_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_ee_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_ef_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_ef_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_f0_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_f0_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_f1_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_f1_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_f2_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_f2_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_f3_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_f3_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_f4_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_f4_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_f5_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_f5_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_f6_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_f6_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_f7_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_f7_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_f8_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_f8_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_f9_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_f9_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_fa_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_fa_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_fb_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_fb_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_fc_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_fc_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_fd_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_fd_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_fe_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_fe_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn latin1_ff_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_ff_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn length_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::length_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn lessPrecision_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::lessPrecision_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn less_than_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::less_than_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn let_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::let_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn letter_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::letter_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn line_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::line_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn linear_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::linear_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn list_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::list_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn literal_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::literal_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn load_handler1_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::load_handler1_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn load_handler2_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::load_handler2_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn load_handler3_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::load_handler3_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn load_handler4_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::load_handler4_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn load_handler5_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::load_handler5_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn localeMatcher_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::localeMatcher_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn locale_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::locale_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn long_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::long_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn loose_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::loose_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn lower_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::lower_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ltr_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ltr_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn m_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::m_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn many_closures_cell(this: *mut Self) -> Handle_FeedbackCell {
        Handle_FeedbackCell::new_ReadOnly_FeedbackCell(RootsTable::many_closures_cell(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn many_closures_cell_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::many_closures_cell_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn match_all_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::match_all_symbol(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn match_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::match_symbol(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn max_byte_length_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::max_byte_length_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn max_safe_integer(this: *mut Self) -> Handle_HeapNumber {
        Handle_HeapNumber::new_ReadOnly_HeapNumber(RootsTable::max_safe_integer(Isolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn max_uint_32(this: *mut Self) -> Handle_HeapNumber {
        Handle_HeapNumber::new_ReadOnly_HeapNumber(RootsTable::max_uint_32(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn maximumFractionDigits_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::maximumFractionDigits_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn maximumSignificantDigits_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::maximumSignificantDigits_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn medium_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::medium_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn mega_dom_handler_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::mega_dom_handler_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn mega_dom_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::mega_dom_symbol(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn megamorphic_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::megamorphic_symbol(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn mergeFields_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::mergeFields_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn message_object_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::message_object_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn message_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::message_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn meta_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::meta_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn meta_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::meta_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn microsecond_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::microsecond_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn microsecondsDisplay_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::microsecondsDisplay_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn microseconds_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::microseconds_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn millisecond_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::millisecond_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn millisecondsDisplay_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::millisecondsDisplay_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn milliseconds_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::milliseconds_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn min2_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::min2_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn minimalDays_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::minimalDays_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn minimumFractionDigits_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::minimumFractionDigits_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn minimumIntegerDigits_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::minimumIntegerDigits_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn minimumSignificantDigits_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::minimumSignificantDigits_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn minusSign_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::minusSign_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn minus_0(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::minus_0(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn minus_Infinity_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::minus_Infinity_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn minus_infinity_value(this: *mut Self) -> Handle_HeapNumber {
        Handle_HeapNumber::new_ReadOnly_HeapNumber(RootsTable::minus_infinity_value(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn minus_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::minus_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn minus_zero_value(this: *mut Self) -> Handle_HeapNumber {
        Handle_HeapNumber::new_ReadOnly_HeapNumber(RootsTable::minus_zero_value(Isolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn minute_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::minute_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn minutesDisplay_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::minutesDisplay_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn minutes_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::minutes_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn module_info_entry_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::module_info_entry_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn module_info_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::module_info_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn module_request_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::module_request_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn monthCode_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::monthCode_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn monthDayFromFields_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::monthDayFromFields_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn month_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::month_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn monthsDisplay_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::monthsDisplay_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn monthsInYear_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::monthsInYear_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn months_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::months_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn morePrecision_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::morePrecision_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn multiline_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::multiline_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn n_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::n_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn name_dictionary_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::name_dictionary_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn name_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::name_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn name_to_index_hash_table_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::name_to_index_hash_table_map(Isolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn nan_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::nan_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn nan_value(this: *mut Self) -> Handle_HeapNumber {
        Handle_HeapNumber::new_ReadOnly_HeapNumber(RootsTable::nan_value(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn nanosecond_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::nanosecond_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn nanosecondsDisplay_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::nanosecondsDisplay_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn nanoseconds_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::nanoseconds_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn narrowSymbol_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::narrowSymbol_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn narrow_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::narrow_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn native_context_index_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::native_context_index_symbol(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn native_scope_info(this: *mut Self) -> Handle_ScopeInfo {
        Handle_ScopeInfo::new_ReadOnly_ScopeInfo(RootsTable::native_scope_info(Isolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn native_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::native_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn negative_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::negative_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn never_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::never_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn next_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::next_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn nine_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::nine_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn no_closures_cell_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::no_closures_cell_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn none_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::none_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn nonextensible_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::nonextensible_symbol(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn noop_indexed_interceptor_info(this: *mut Self) -> Handle_InterceptorInfo {
        Handle_InterceptorInfo::new_ReadOnly_InterceptorInfo(RootsTable::noop_indexed_interceptor_info(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn noop_named_interceptor_info(this: *mut Self) -> Handle_InterceptorInfo {
        Handle_InterceptorInfo::new_ReadOnly_InterceptorInfo(RootsTable::noop_named_interceptor_info(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn normal_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::normal_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn not_equal_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::not_equal_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn not_mapped_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::not_mapped_symbol(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn notation_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::notation_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn null_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::null_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn null_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::null_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn null_to_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::null_to_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn null_value(this: *mut Self) -> Handle_Null {
        Handle_Null::new_ReadOnly_Null(RootsTable::null_value(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn number_dictionary_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::number_dictionary_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn number_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::number_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn number_to_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::number_to_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn numberingSystem_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::numberingSystem_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn numberingSystems_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::numberingSystems_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn numeric_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::numeric_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn o_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::o_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn object_boilerplate_description_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::object_boilerplate_description_map(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn object_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::object_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn object_template_info_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::object_template_info_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn object_to_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::object_to_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn offsetNanoseconds_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::offsetNanoseconds_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn offset_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::offset_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ok_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ok_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn on_heap_basic_block_profiler_data_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::on_heap_basic_block_profiler_data_map(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn one_closure_cell_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::one_closure_cell_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn one_pointer_filler_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::one_pointer_filler_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn one_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::one_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn open_brace_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::open_brace_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn open_bracket_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::open_bracket_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn open_parenthesis_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::open_parenthesis_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn optimized_out(this: *mut Self) -> Handle_OptimizedOut {
        Handle_OptimizedOut::new_ReadOnly_OptimizedOut(RootsTable::optimized_out(Isolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn ordered_hash_map_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::ordered_hash_map_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn ordered_hash_set_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::ordered_hash_set_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn ordered_name_dictionary_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::ordered_name_dictionary_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn ordinal_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ordinal_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn other_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::other_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn overflow_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::overflow_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ownKeys_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ownKeys_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn p_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::p_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn percentSign_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::percentSign_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn percent_sign_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::percent_sign_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn percent_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::percent_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn pipe_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::pipe_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn plainDate_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::plainDate_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn plainTime_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::plainTime_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn plusSign_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::plusSign_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn plus_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::plus_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn position_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::position_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn preallocated_number_string_table(this: *mut Self) -> Handle_FixedArray {
        Handle_FixedArray::new_ReadOnly_FixedArray(RootsTable::preallocated_number_string_table(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn preparse_data_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::preparse_data_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn preventExtensions_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::preventExtensions_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn private_constructor_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::private_constructor_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn promise_awaited_by_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::promise_awaited_by_symbol(Isolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn promise_capability_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::promise_capability_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn promise_debug_message_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::promise_debug_message_symbol(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn promise_forwarding_handler_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::promise_forwarding_handler_symbol(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn promise_fulfill_reaction_job_task_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::promise_fulfill_reaction_job_task_map(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn promise_handled_by_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::promise_handled_by_symbol(Isolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn promise_hole_value(this: *mut Self) -> Handle_PromiseHole {
        Handle_PromiseHole::new_ReadOnly_PromiseHole(RootsTable::promise_hole_value(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn promise_reaction_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::promise_reaction_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn promise_reject_reaction_job_task_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::promise_reject_reaction_job_task_map(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn promise_resolve_thenable_job_task_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::promise_resolve_thenable_job_task_map(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn promise_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::promise_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn property_array_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::property_array_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn property_cell_hole_value(this: *mut Self) -> Handle_PropertyCellHole {
        Handle_PropertyCellHole::new_ReadOnly_PropertyCellHole(RootsTable::property_cell_hole_value(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn property_descriptor_object_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::property_descriptor_object_map(Isolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn protected_fixed_array_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::protected_fixed_array_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn protected_weak_fixed_array_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::protected_weak_fixed_array_map(Isolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn proto_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::proto_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn prototype_info_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::prototype_info_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn prototype_shared_closure_info_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::prototype_shared_closure_info_map(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn prototype_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::prototype_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn proxy_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::proxy_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn q_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::q_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn quarter_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::quarter_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn query_colon_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::query_colon_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn question_mark_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::question_mark_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn r_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::r_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn raw_json_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::raw_json_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn raw_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::raw_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn read_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::read_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn regexp_boilerplate_description_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::regexp_boilerplate_description_map(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn regexp_data_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::regexp_data_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn regexp_data_wrapper_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::regexp_data_wrapper_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn regexp_match_info_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::regexp_match_info_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn regexp_result_regexp_input_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::regexp_result_regexp_input_symbol(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn regexp_result_regexp_last_index_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::regexp_result_regexp_last_index_symbol(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn regexp_to_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::regexp_to_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn region_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::region_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn registered_symbol_table_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::registered_symbol_table_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn reject_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::reject_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn relatedYear_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::relatedYear_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn relativeTo_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::relativeTo_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn replace_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::replace_symbol(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn resizable_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::resizable_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn resolve_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::resolve_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn return_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::return_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn revoke_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::revoke_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn roundingIncrement_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::roundingIncrement_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn roundingMode_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::roundingMode_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn roundingPriority_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::roundingPriority_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn rtl_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::rtl_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn s_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::s_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn scientific_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::scientific_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn scope_info_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::scope_info_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn script_context_table_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::script_context_table_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn script_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::script_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn script_or_module_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::script_or_module_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn script_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::script_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn sealed_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::sealed_symbol(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn search_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::search_symbol(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn second_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::second_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn secondsDisplay_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::secondsDisplay_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn seconds_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::seconds_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn segment_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::segment_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn self_reference_marker(this: *mut Self) -> Handle_SelfReferenceMarker {
        Handle_SelfReferenceMarker::new_ReadOnly_SelfReferenceMarker(RootsTable::self_reference_marker(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn semicolon_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::semicolon_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn sensitivity_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::sensitivity_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn sentence_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::sentence_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn sep_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::sep_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn seq_one_byte_string_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::seq_one_byte_string_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn seq_two_byte_string_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::seq_two_byte_string_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn setPrototypeOf_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::setPrototypeOf_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn set_space_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::set_space_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn set_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::set_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn seven_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::seven_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn shadow_realm_scope_info(this: *mut Self) -> Handle_ScopeInfo {
        Handle_ScopeInfo::new_ReadOnly_ScopeInfo(RootsTable::shadow_realm_scope_info(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn shared_external_one_byte_string_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::shared_external_one_byte_string_map(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn shared_external_two_byte_string_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::shared_external_two_byte_string_map(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn shared_function_info_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::shared_function_info_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn shared_function_info_wrapper_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::shared_function_info_wrapper_map(Isolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn shared_seq_one_byte_string_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::shared_seq_one_byte_string_map(Isolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn shared_seq_two_byte_string_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::shared_seq_two_byte_string_map(Isolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn shared_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::shared_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn shared_uncached_external_one_byte_string_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::shared_uncached_external_one_byte_string_map(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn shared_uncached_external_two_byte_string_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::shared_uncached_external_two_byte_string_map(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn short_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::short_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn signDisplay_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::signDisplay_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn sign_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::sign_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn simple_name_dictionary_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::simple_name_dictionary_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn simple_number_dictionary_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::simple_number_dictionary_map(Isolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn single_quote_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::single_quote_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn six_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::six_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn size_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::size_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn slash_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::slash_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn sliced_one_byte_string_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::sliced_one_byte_string_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn sliced_two_byte_string_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::sliced_two_byte_string_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn sloppy_arguments_elements_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::sloppy_arguments_elements_map(Isolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn small_ordered_hash_map_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::small_ordered_hash_map_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn small_ordered_hash_set_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::small_ordered_hash_set_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn small_ordered_name_dictionary_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::small_ordered_name_dictionary_map(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn smallestUnit_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::smallestUnit_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn smi_max_value_plus_one(this: *mut Self) -> Handle_HeapNumber {
        Handle_HeapNumber::new_ReadOnly_HeapNumber(RootsTable::smi_max_value_plus_one(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn smi_min_value(this: *mut Self) -> Handle_HeapNumber {
        Handle_HeapNumber::new_ReadOnly_HeapNumber(RootsTable::smi_min_value(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn sort_state_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::sort_state_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn sourceText_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::sourceText_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn source_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::source_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn source_text_module_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::source_text_module_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn space_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::space_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn species_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::species_symbol(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn split_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::split_symbol(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn stackTraceLimit_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::stackTraceLimit_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn stack_frame_info_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::stack_frame_info_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn stack_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::stack_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn stack_trace_info_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::stack_trace_info_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn stale_register(this: *mut Self) -> Handle_StaleRegister {
        Handle_StaleRegister::new_ReadOnly_StaleRegister(RootsTable::stale_register(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn standard_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::standard_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn startRange_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::startRange_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn static_initializer_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::static_initializer_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn sticky_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::sticky_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn store_handler0_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::store_handler0_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn store_handler1_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::store_handler1_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn store_handler2_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::store_handler2_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn store_handler3_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::store_handler3_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn strict_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::strict_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn string_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::string_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn string_to_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::string_to_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn stripIfInteger_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::stripIfInteger_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn style_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::style_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn suppressed_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::suppressed_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn swiss_name_dictionary_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::swiss_name_dictionary_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn symbol_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::symbol_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn symbol_species_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::symbol_species_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn symbol_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::symbol_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn synthetic_module_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::synthetic_module_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn t_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::t_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn target_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::target_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn tdz_hole_value(this: *mut Self) -> Handle_TdzHole {
        Handle_TdzHole::new_ReadOnly_TdzHole(RootsTable::tdz_hole_value(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn template_literal_function_literal_id_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::template_literal_function_literal_id_symbol(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn template_literal_slot_id_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::template_literal_slot_id_symbol(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn template_object_description_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::template_object_description_map(Isolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn term_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::term_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn termination_exception(this: *mut Self) -> Handle_TerminationException {
        Handle_TerminationException::new_ReadOnly_TerminationException(RootsTable::termination_exception(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn textInfo_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::textInfo_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn the_hole_value(this: *mut Self) -> Handle_TheHole {
        Handle_TheHole::new_ReadOnly_TheHole(RootsTable::the_hole_value(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn then_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::then_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn thin_one_byte_string_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::thin_one_byte_string_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn thin_two_byte_string_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::thin_two_byte_string_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn this_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::this_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn three_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::three_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn throw_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::throw_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn tilde_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::tilde_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn timeStyle_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::timeStyle_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn timeZoneId_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::timeZoneId_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn timeZoneName_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::timeZoneName_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn timeZone_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::timeZone_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn timeZones_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::timeZones_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn timed_out_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::timed_out_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn toJSON_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::toJSON_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn toString_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::toString_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn to_primitive_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::to_primitive_symbol(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn to_string_tag_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::to_string_tag_symbol(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn total_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::total_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn trailingZeroDisplay_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::trailingZeroDisplay_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn transition_array_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::transition_array_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn true_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::true_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn true_value(this: *mut Self) -> Handle_True {
        Handle_True::new_ReadOnly_True(RootsTable::true_value(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn trunc_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::trunc_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn trusted_byte_array_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::trusted_byte_array_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn trusted_fixed_array_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::trusted_fixed_array_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn trusted_foreign_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::trusted_foreign_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn trusted_weak_fixed_array_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::trusted_weak_fixed_array_map(Isolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn tuple2_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::tuple2_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn turbofan_bitset_type_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::turbofan_bitset_type_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn turbofan_heap_constant_type_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::turbofan_heap_constant_type_map(Isolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn turbofan_other_number_constant_type_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::turbofan_other_number_constant_type_map(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn turbofan_range_type_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::turbofan_range_type_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn turbofan_union_type_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::turbofan_union_type_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn turboshaft_float64range_type_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::turboshaft_float64range_type_map(Isolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn turboshaft_float64set_type_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::turboshaft_float64set_type_map(Isolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn turboshaft_word32range_type_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::turboshaft_word32range_type_map(Isolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn turboshaft_word32set_type_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::turboshaft_word32set_type_map(Isolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn turboshaft_word64range_type_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::turboshaft_word64range_type_map(Isolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn turboshaft_word64set_type_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::turboshaft_word64set_type_map(Isolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn two_digit_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::two_digit_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn two_pointer_filler_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::two_pointer_filler_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn two_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::two_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn type_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::type_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn u_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::u_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn uncached_external_internalized_one_byte_string_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::uncached_external_internalized_one_byte_string_map(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn uncached_external_internalized_two_byte_string_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::uncached_external_internalized_two_byte_string_map(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn uncached_external_one_byte_string_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::uncached_external_one_byte_string_map(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn uncached_external_two_byte_string_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::uncached_external_two_byte_string_map(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn uncompiled_data_with_preparse_data_and_job_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::uncompiled_data_with_preparse_data_and_job_map(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn uncompiled_data_with_preparse_data_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::uncompiled_data_with_preparse_data_map(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn uncompiled_data_without_preparse_data_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::uncompiled_data_without_preparse_data_map(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn uncompiled_data_without_preparse_data_with_job_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::uncompiled_data_without_preparse_data_with_job_map(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn undefined_context_cell(this: *mut Self) -> Handle_ContextCell {
        Handle_ContextCell::new_ReadOnly_ContextCell(RootsTable::undefined_context_cell(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn undefined_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::undefined_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn undefined_nan_value(this: *mut Self) -> Handle_HeapNumber {
        Handle_HeapNumber::new_ReadOnly_HeapNumber(RootsTable::undefined_nan_value(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn undefined_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::undefined_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn undefined_to_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::undefined_to_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn undefined_value(this: *mut Self) -> Handle_Undefined {
        Handle_Undefined::new_ReadOnly_Undefined(RootsTable::undefined_value(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn underscore_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::underscore_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn unicodeSets_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::unicodeSets_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn unicode_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::unicode_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn uninitialized_heap_number_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::uninitialized_heap_number_map(Isolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn uninitialized_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::uninitialized_symbol(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn uninitialized_value(this: *mut Self) -> Handle_UninitializedHole {
        Handle_UninitializedHole::new_ReadOnly_UninitializedHole(RootsTable::uninitialized_value(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn unitDisplay_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::unitDisplay_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn unit_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::unit_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn unknown_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::unknown_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn unscopables_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::unscopables_symbol(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn upper_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::upper_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn usage_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::usage_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn useGrouping_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::useGrouping_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn v_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::v_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn valueOf_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::valueOf_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn value_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::value_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn variants_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::variants_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn w_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::w_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn wasm_capi_function_data_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::wasm_capi_function_data_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn wasm_continuation_object_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::wasm_continuation_object_map(Isolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn wasm_cross_instance_call_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::wasm_cross_instance_call_symbol(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn wasm_debug_proxy_cache_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::wasm_debug_proxy_cache_symbol(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn wasm_debug_proxy_names_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::wasm_debug_proxy_names_symbol(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn wasm_dispatch_table_for_imports_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::wasm_dispatch_table_for_imports_map(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn wasm_dispatch_table_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::wasm_dispatch_table_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn wasm_exception_tag_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::wasm_exception_tag_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn wasm_exception_tag_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::wasm_exception_tag_symbol(Isolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn wasm_exception_values_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::wasm_exception_values_symbol(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn wasm_exported_function_data_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::wasm_exported_function_data_map(Isolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn wasm_fast_api_call_data_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::wasm_fast_api_call_data_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn wasm_func_ref_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::wasm_func_ref_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn wasm_import_data_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::wasm_import_data_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn wasm_internal_function_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::wasm_internal_function_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn wasm_null(this: *mut Self) -> Handle_WasmNull {
        Handle_WasmNull::new_ReadOnly_WasmNull(RootsTable::wasm_null(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn wasm_null_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::wasm_null_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn wasm_resume_data_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::wasm_resume_data_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn wasm_stack_object_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::wasm_stack_object_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn wasm_string_view_iter_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::wasm_string_view_iter_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn wasm_suspender_object_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::wasm_suspender_object_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn wasm_trusted_instance_data_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::wasm_trusted_instance_data_map(Isolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn wasm_type_info_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::wasm_type_info_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn wasm_uncatchable_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::wasm_uncatchable_symbol(Isolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn weak_array_list_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::weak_array_list_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn weak_cell_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::weak_cell_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn weak_fixed_array_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::weak_fixed_array_map(Isolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn weak_homomorphic_fixed_array_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::weak_homomorphic_fixed_array_map(Isolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn weekInfo_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::weekInfo_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn weekOfYear_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::weekOfYear_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn week_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::week_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn weekday_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::weekday_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn weekend_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::weekend_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn weeksDisplay_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::weeksDisplay_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn weeks_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::weeks_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn with_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::with_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn word_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::word_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn writable_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::writable_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn written_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::written_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn x_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::x_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn y_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::y_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn yearMonthFromFields_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::yearMonthFromFields_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn yearName_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::yearName_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn yearOfWeek_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::yearOfWeek_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn year_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::year_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn yearsDisplay_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::yearsDisplay_string(
            Isolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn years_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::years_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn z_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::z_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn zero_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::zero_string(Isolate::roots_table(
            Self::isolate(this),
        )))
    }
}

impl FactoryBase_LocalFactory {
    #[inline]
    pub unsafe fn A_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::A_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn AggregateError_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::AggregateError_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn Arguments_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Arguments_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ArrayBuffer_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ArrayBuffer_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ArrayIterator_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ArrayIterator_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn Array_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Array_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn B_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::B_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn BigInt64Array_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::BigInt64Array_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn BigInt_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::BigInt_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn BigUint64Array_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::BigUint64Array_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn Boolean_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Boolean_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn C_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::C_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn CompileError_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::CompileError_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn D_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::D_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn Date_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Date_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn Deferred_Module_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Deferred_Module_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn E_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::E_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn Error_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Error_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn EvalError_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::EvalError_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn F_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::F_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn FinalizationRegistry_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::FinalizationRegistry_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn Float16Array_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Float16Array_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn Float32Array_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Float32Array_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn Float64Array_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Float64Array_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn Function_prototype_apply_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Function_prototype_apply_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn Function_prototype_call_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Function_prototype_call_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn Function_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Function_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn G_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::G_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn Generator_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Generator_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn H_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::H_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn I_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::I_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn Infinity_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Infinity_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn Int16Array_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Int16Array_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn Int32Array_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Int32Array_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn Int8Array_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Int8Array_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn Invalid_Date_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Invalid_Date_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn Iterator_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Iterator_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn J_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::J_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn K_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::K_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn L_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::L_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn LinkError_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::LinkError_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn M_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::M_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn MapIterator_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::MapIterator_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn Map_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Map_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn Module_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Module_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn NFC_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::NFC_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn NFD_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::NFD_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn NFKC_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::NFKC_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn NFKD_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::NFKD_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn N_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::N_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn NaN_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::NaN_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn Number_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Number_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn O_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::O_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn Object_prototype_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Object_prototype_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn Object_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Object_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn P_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::P_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn Promise_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Promise_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn Proxy_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Proxy_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn Q_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Q_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn R_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::R_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn RangeError_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::RangeError_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ReferenceError_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ReferenceError_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ReflectGet_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ReflectGet_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ReflectHas_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ReflectHas_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn RegExp_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::RegExp_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ResizableArrayBuffer_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ResizableArrayBuffer_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn RuntimeError_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::RuntimeError_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn S_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::S_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn Script_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Script_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn SegmentIterator_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::SegmentIterator_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn Segments_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Segments_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn SetIterator_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::SetIterator_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn Set_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Set_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ShadowRealm_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ShadowRealm_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn SharedArrayBuffer_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::SharedArrayBuffer_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn String_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::String_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn SuppressedError_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::SuppressedError_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn SuspendError_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::SuspendError_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn Symbol_iterator_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Symbol_iterator_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn Symbol_match_all_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Symbol_match_all_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn Symbol_replace_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Symbol_replace_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn Symbol_species_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Symbol_species_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn Symbol_split_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Symbol_split_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn Symbol_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Symbol_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn SyntaxError_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::SyntaxError_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn T_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::T_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn TypeError_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::TypeError_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn TypedArrayLength_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::TypedArrayLength_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn URIError_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::URIError_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn UTC_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::UTC_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn U_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::U_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn Uint16Array_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Uint16Array_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn Uint32Array_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Uint32Array_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn Uint8Array_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Uint8Array_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn Uint8ClampedArray_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Uint8ClampedArray_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn V_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::V_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn W_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::W_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn WeakMap_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::WeakMap_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn WeakRef_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::WeakRef_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn WeakSet_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::WeakSet_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn WebAssemblyException_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::WebAssemblyException_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn WebAssemblyModule_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::WebAssemblyModule_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn X_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::X_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn Y_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Y_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn Z_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::Z_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn a_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::a_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn access_check_info_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::access_check_info_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn accessor_info_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::accessor_info_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn accessor_pair_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::accessor_pair_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn accounting_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::accounting_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn add_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::add_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn adoptText_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::adoptText_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn aliased_arguments_entry_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::aliased_arguments_entry_map(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn allocation_site_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::allocation_site_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn alphabet_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::alphabet_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn always_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::always_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ampersand_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ampersand_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn anonymous_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::anonymous_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn apply_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::apply_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn approximatelySign_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::approximatelySign_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn arguments_marker(this: *mut Self) -> Handle_ArgumentsMarker {
        Handle_ArgumentsMarker::new_ReadOnly_ArgumentsMarker(RootsTable::arguments_marker(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn arguments_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::arguments_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn arguments_to_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::arguments_to_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn array_boilerplate_description_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::array_boilerplate_description_map(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn array_buffer_wasm_memory_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::array_buffer_wasm_memory_symbol(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn array_list_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::array_list_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn array_to_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::array_to_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn as_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::as_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ascii_ack_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_ack_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_bel_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_bel_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_bs_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_bs_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_can_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_can_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_cr_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_cr_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_dc1_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_dc1_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_dc2_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_dc2_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_dc3_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_dc3_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_dc4_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_dc4_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_del_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_del_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_dle_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_dle_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_em_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_em_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_enq_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_enq_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_eot_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_eot_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_esc_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_esc_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_etb_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_etb_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_etx_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_etx_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_ff_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_ff_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_fs_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_fs_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_gs_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_gs_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_ht_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_ht_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_lf_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_lf_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_nak_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_nak_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_nul_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_nul_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_rs_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_rs_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_si_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_si_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_so_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_so_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_soh_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_soh_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_stx_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_stx_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_sub_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_sub_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_syn_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_syn_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_us_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_us_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ascii_vt_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ascii_vt_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn assert_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::assert_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn asterisk_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::asterisk_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn async_dispose_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::async_dispose_symbol(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn async_generator_request_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::async_generator_request_map(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn async_iterator_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::async_iterator_symbol(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn async_resume_task_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::async_resume_task_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn async_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::async_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn at_sign_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::at_sign_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn atom_regexp_data_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::atom_regexp_data_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn auto_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::auto_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn b_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::b_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn backslash_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::backslash_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn backtick_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::backtick_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn baseName_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::baseName_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn basic_block_counters_marker(this: *mut Self) -> Handle_BasicBlockCountersMarker {
        Handle_BasicBlockCountersMarker::new_dfad(RootsTable::basic_block_counters_marker(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn bigint_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::bigint_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn bigint_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::bigint_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn bind_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::bind_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn blank_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::blank_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn boolean_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::boolean_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn boolean_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::boolean_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn boolean_to_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::boolean_to_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn bound__string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::bound__string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn breakType_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::breakType_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn break_point_info_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::break_point_info_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn break_point_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::break_point_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn buffer_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::buffer_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn byte_array_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::byte_array_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn byte_length_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::byte_length_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn byte_offset_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::byte_offset_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn bytecode_array_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::bytecode_array_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn bytecode_wrapper_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::bytecode_wrapper_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn c_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::c_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn calendarId_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::calendarId_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn calendarName_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::calendarName_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn calendar_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::calendar_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn calendars_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::calendars_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn call_site_info_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::call_site_info_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn call_site_info_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::call_site_info_symbol(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn callable_task_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::callable_task_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn callback_task_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::callback_task_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn callee_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::callee_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn caller_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::caller_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn cardinal_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::cardinal_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn caret_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::caret_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn caseFirst_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::caseFirst_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn cause_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::cause_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ceil_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ceil_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn cell_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::cell_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn character_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::character_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn class_boilerplate_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::class_boilerplate_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn class_fields_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::class_fields_symbol(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn class_positions_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::class_positions_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn class_positions_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::class_positions_symbol(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn close_brace_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::close_brace_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn close_bracket_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::close_bracket_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn close_parenthesis_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::close_parenthesis_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn closure_feedback_cell_array_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::closure_feedback_cell_array_map(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn code_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::code_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn code_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::code_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn code_wrapper_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::code_wrapper_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn collation_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::collation_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn collations_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::collations_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn colon_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::colon_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn column_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::column_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn comma_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::comma_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn compactDisplay_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::compactDisplay_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn compact_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::compact_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn compare_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::compare_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn computed_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::computed_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn configurable_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::configurable_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn conjunction_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::conjunction_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn cons_one_byte_string_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::cons_one_byte_string_map(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn cons_two_byte_string_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::cons_two_byte_string_map(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn console_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::console_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn constrain_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::constrain_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn construct_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::construct_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn constructor_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::constructor_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn context_cell_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::context_cell_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn coverage_info_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::coverage_info_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn cpp_gc_managed_base_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::cpp_gc_managed_base_map(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn cpp_heap_external_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::cpp_heap_external_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn currencyDisplay_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::currencyDisplay_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn currencySign_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::currencySign_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn currency_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::currency_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn current_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::current_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn d_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::d_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn dateAdd_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::dateAdd_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn dateFromFields_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::dateFromFields_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn dateStyle_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::dateStyle_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn dateTimeField_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::dateTimeField_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn dateUntil_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::dateUntil_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn date_to_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::date_to_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn dayOfWeek_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::dayOfWeek_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn dayOfYear_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::dayOfYear_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn dayPeriod_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::dayPeriod_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn day_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::day_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn daysDisplay_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::daysDisplay_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn daysInMonth_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::daysInMonth_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn daysInWeek_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::daysInWeek_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn daysInYear_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::daysInYear_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn days_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::days_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn debug_info_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::debug_info_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn debug_script_scope_info_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::debug_script_scope_info_map(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn decimal_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::decimal_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn default_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::default_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn defer_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::defer_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn defineProperty_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::defineProperty_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn deleteProperty_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::deleteProperty_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn descriptor_array_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::descriptor_array_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn detached_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::detached_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn detached_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::detached_symbol(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn dialect_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::dialect_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn dictionary_template_info_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::dictionary_template_info_map(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn digital_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::digital_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn direction_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::direction_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn disambiguation_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::disambiguation_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn disjunction_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::disjunction_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn dispose_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::dispose_symbol(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn disposed_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::disposed_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn dollar_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::dollar_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn done_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::done_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn dotAll_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::dotAll_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn dot_brand_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::dot_brand_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn dot_catch_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::dot_catch_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn dot_default_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::dot_default_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn dot_for_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::dot_for_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn dot_generator_object_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::dot_generator_object_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn dot_home_object_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::dot_home_object_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn dot_new_target_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::dot_new_target_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn dot_repl_result_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::dot_repl_result_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn dot_result_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::dot_result_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn dot_static_home_object_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::dot_static_home_object_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn dot_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::dot_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn dot_switch_tag_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::dot_switch_tag_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn dot_this_function_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::dot_this_function_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn double_quotes_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::double_quotes_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn double_string_cache_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::double_string_cache_map(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn e_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::e_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn eight_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::eight_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn element_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::element_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn elements_transition_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::elements_transition_symbol(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn embedder_data_array_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::embedder_data_array_map(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn empty_array_boilerplate_description(this: *mut Self) -> Handle_ArrayBoilerplateDescription {
        Handle_ArrayBoilerplateDescription::new_b1c6(RootsTable::empty_array_boilerplate_description(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn empty_array_list(this: *mut Self) -> Handle_ArrayList {
        Handle_ArrayList::new_ReadOnly_ArrayList(RootsTable::empty_array_list(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn empty_byte_array(this: *mut Self) -> Handle_ByteArray {
        Handle_ByteArray::new_ReadOnly_ByteArray(RootsTable::empty_byte_array(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn empty_closure_feedback_cell_array(this: *mut Self) -> Handle_ClosureFeedbackCellArray {
        Handle_ClosureFeedbackCellArray::new_6dcd(RootsTable::empty_closure_feedback_cell_array(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn empty_descriptor_array(this: *mut Self) -> Handle_DescriptorArray {
        Handle_DescriptorArray::new_ReadOnly_DescriptorArray(RootsTable::empty_descriptor_array(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn empty_enum_cache(this: *mut Self) -> Handle_EnumCache {
        Handle_EnumCache::new_ReadOnly_EnumCache(RootsTable::empty_enum_cache(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn empty_feedback_metadata(this: *mut Self) -> Handle_FeedbackMetadata {
        Handle_FeedbackMetadata::new_ReadOnly_FeedbackMetadata(RootsTable::empty_feedback_metadata(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn empty_fixed_array(this: *mut Self) -> Handle_FixedArray {
        Handle_FixedArray::new_ReadOnly_FixedArray(RootsTable::empty_fixed_array(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn empty_function_scope_info(this: *mut Self) -> Handle_ScopeInfo {
        Handle_ScopeInfo::new_ReadOnly_ScopeInfo(RootsTable::empty_function_scope_info(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn empty_object_boilerplate_description(this: *mut Self) -> Handle_ObjectBoilerplateDescription {
        Handle_ObjectBoilerplateDescription::new_280c(RootsTable::empty_object_boilerplate_description(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn empty_ordered_hash_map(this: *mut Self) -> Handle_OrderedHashMap {
        Handle_OrderedHashMap::new_ReadOnly_OrderedHashMap(RootsTable::empty_ordered_hash_map(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn empty_ordered_hash_set(this: *mut Self) -> Handle_OrderedHashSet {
        Handle_OrderedHashSet::new_ReadOnly_OrderedHashSet(RootsTable::empty_ordered_hash_set(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn empty_ordered_property_dictionary(this: *mut Self) -> Handle_OrderedNameDictionary {
        Handle_OrderedNameDictionary::new_ReadOnly_OrderedNameDictionary(RootsTable::empty_ordered_property_dictionary(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn empty_property_array(this: *mut Self) -> Handle_PropertyArray {
        Handle_PropertyArray::new_ReadOnly_PropertyArray(RootsTable::empty_property_array(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn empty_property_dictionary(this: *mut Self) -> Handle_NameDictionary {
        Handle_NameDictionary::new_ReadOnly_NameDictionary(RootsTable::empty_property_dictionary(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn empty_scope_info(this: *mut Self) -> Handle_ScopeInfo {
        Handle_ScopeInfo::new_ReadOnly_ScopeInfo(RootsTable::empty_scope_info(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn empty_slow_element_dictionary(this: *mut Self) -> Handle_NumberDictionary {
        Handle_NumberDictionary::new_ReadOnly_NumberDictionary(RootsTable::empty_slow_element_dictionary(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn empty_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::empty_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn empty_swiss_property_dictionary(this: *mut Self) -> Handle_SwissNameDictionary {
        Handle_SwissNameDictionary::new_ReadOnly_SwissNameDictionary(RootsTable::empty_swiss_property_dictionary(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn empty_symbol_table(this: *mut Self) -> Handle_RegisteredSymbolTable {
        Handle_RegisteredSymbolTable::new_ReadOnly_RegisteredSymbolTable(RootsTable::empty_symbol_table(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn empty_weak_array_list(this: *mut Self) -> Handle_WeakArrayList {
        Handle_WeakArrayList::new_ReadOnly_WeakArrayList(RootsTable::empty_weak_array_list(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn empty_weak_fixed_array(this: *mut Self) -> Handle_WeakFixedArray {
        Handle_WeakFixedArray::new_ReadOnly_WeakFixedArray(RootsTable::empty_weak_fixed_array(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn endRange_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::endRange_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn engineering_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::engineering_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn enum_cache_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::enum_cache_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn enumerable_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::enumerable_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ephemeron_hash_table_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::ephemeron_hash_table_map(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn epochMilliseconds_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::epochMilliseconds_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn epochNanoseconds_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::epochNanoseconds_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn equals_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::equals_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn eraYear_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::eraYear_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn era_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::era_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn error_end_pos_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::error_end_pos_symbol(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn error_message_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::error_message_symbol(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn error_script_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::error_script_symbol(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn error_stack_data_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::error_stack_data_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn error_stack_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::error_stack_symbol(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn error_start_pos_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::error_start_pos_symbol(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn error_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::error_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn error_to_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::error_to_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn errors_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::errors_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn eval_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::eval_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn exceptZero_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::exceptZero_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn exception(this: *mut Self) -> Handle_ExceptionHole {
        Handle_ExceptionHole::new_ReadOnly_ExceptionHole(RootsTable::exception(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn exception_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::exception_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn exclamation_mark_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::exclamation_mark_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn exec_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::exec_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn expand_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::expand_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn exponentInteger_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::exponentInteger_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn exponentMinusSign_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::exponentMinusSign_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn exponentSeparator_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::exponentSeparator_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn external_internalized_one_byte_string_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::external_internalized_one_byte_string_map(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn external_internalized_two_byte_string_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::external_internalized_two_byte_string_map(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn external_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::external_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn external_one_byte_string_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::external_one_byte_string_map(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn external_two_byte_string_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::external_two_byte_string_map(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn f_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::f_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn fallback_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::fallback_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn false_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::false_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn false_value(this: *mut Self) -> Handle_False {
        Handle_False::new_ReadOnly_False(RootsTable::false_value(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn feedback_metadata_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::feedback_metadata_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn feedback_vector_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::feedback_vector_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn fields_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::fields_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn firstDayOfWeek_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::firstDayOfWeek_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn firstDay_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::firstDay_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn first_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::first_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn five_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::five_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn fixed_array_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::fixed_array_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn fixed_cow_array_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::fixed_cow_array_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn fixed_double_array_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::fixed_double_array_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn flags_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::flags_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn floor_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::floor_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn for_in_enumerator_holder_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::for_in_enumerator_holder_map(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn foreign_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::foreign_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn formatMatcher_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::formatMatcher_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn format_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::format_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn four_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::four_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn fraction_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::fraction_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn fractionalDigits_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::fractionalDigits_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn fractionalSecondDigits_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::fractionalSecondDigits_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn fractionalSecond_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::fractionalSecond_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn free_space_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::free_space_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn from_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::from_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn frozen_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::frozen_symbol(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn full_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::full_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn function_native_code_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::function_native_code_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn function_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::function_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn function_template_info_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::function_template_info_map(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn function_template_rare_data_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::function_template_rare_data_map(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn function_to_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::function_to_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn g_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::g_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn getOffsetNanosecondsFor_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::getOffsetNanosecondsFor_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn getOwnPropertyDescriptor_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::getOwnPropertyDescriptor_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn getPossibleInstantsFor_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::getPossibleInstantsFor_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn getPrototypeOf_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::getPrototypeOf_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn getTimeZoneTransition_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::getTimeZoneTransition_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn get_space_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::get_space_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn get_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::get_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn globalThis_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::globalThis_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn global_dictionary_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::global_dictionary_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn global_property_cell_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::global_property_cell_map(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn global_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::global_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn global_this_binding_scope_info(this: *mut Self) -> Handle_ScopeInfo {
        Handle_ScopeInfo::new_ReadOnly_ScopeInfo(RootsTable::global_this_binding_scope_info(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn granularity_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::granularity_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn grapheme_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::grapheme_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn greater_than_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::greater_than_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn group_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::group_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn groups_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::groups_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn growable_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::growable_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn h11_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::h11_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn h12_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::h12_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn h23_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::h23_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn h24_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::h24_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn h_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::h_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn halfCeil_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::halfCeil_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn halfEven_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::halfEven_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn halfExpand_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::halfExpand_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn halfFloor_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::halfFloor_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn halfTrunc_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::halfTrunc_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn hasIndices_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::hasIndices_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn has_instance_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::has_instance_symbol(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn has_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::has_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn hash_seed(this: *mut Self) -> Handle_HashSeedWrapper {
        Handle_HashSeedWrapper::new_ReadOnly_HashSeedWrapper(RootsTable::hash_seed(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn hash_seed_wrapper_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::hash_seed_wrapper_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn hash_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::hash_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn hash_table_hole_value(this: *mut Self) -> Handle_HashTableHole {
        Handle_HashTableHole::new_ReadOnly_HashTableHole(RootsTable::hash_table_hole_value(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn hash_table_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::hash_table_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn heap_number_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::heap_number_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn hole_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::hole_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn hole_nan_value(this: *mut Self) -> Handle_HeapNumber {
        Handle_HeapNumber::new_ReadOnly_HeapNumber(RootsTable::hole_nan_value(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn hour12_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::hour12_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn hourCycle_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::hourCycle_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn hourCycles_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::hourCycles_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn hour_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::hour_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn hoursDisplay_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::hoursDisplay_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn hoursInDay_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::hoursInDay_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn hours_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::hours_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn i_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::i_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn id_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::id_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ideo_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ideo_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ignoreCase_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ignoreCase_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ignorePunctuation_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ignorePunctuation_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn illegal_access_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::illegal_access_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn illegal_argument_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::illegal_argument_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn immutable_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::immutable_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn inLeapYear_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::inLeapYear_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn index_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::index_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn indices_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::indices_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn infinity_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::infinity_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn infinity_value(this: *mut Self) -> Handle_HeapNumber {
        Handle_HeapNumber::new_ReadOnly_HeapNumber(RootsTable::infinity_value(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn input_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::input_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn instance_members_initializer_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::instance_members_initializer_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn instruction_stream_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::instruction_stream_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn integer_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::integer_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn interceptor_info_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::interceptor_info_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn internalized_one_byte_string_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::internalized_one_byte_string_map(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn internalized_two_byte_string_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::internalized_two_byte_string_map(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn interpreter_data_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::interpreter_data_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn interpreter_trampoline_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::interpreter_trampoline_symbol(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn intl_fallback_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::intl_fallback_symbol(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn invalid_prototype_validity_cell(this: *mut Self) -> Handle_Cell {
        Handle_Cell::new_ReadOnly_Cell(RootsTable::invalid_prototype_validity_cell(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ir_regexp_data_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::ir_regexp_data_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn isExtensible_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::isExtensible_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn isWordLike_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::isWordLike_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn is_concat_spreadable_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::is_concat_spreadable_symbol(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn iso8601_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::iso8601_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn isoDay_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::isoDay_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn isoHour_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::isoHour_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn isoMicrosecond_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::isoMicrosecond_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn isoMillisecond_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::isoMillisecond_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn isoMinute_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::isoMinute_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn isoMonth_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::isoMonth_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn isoNanosecond_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::isoNanosecond_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn isoSecond_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::isoSecond_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn isoYear_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::isoYear_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn iterator_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::iterator_symbol(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn j_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::j_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn jsMemoryEstimate_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::jsMemoryEstimate_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn jsMemoryRange_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::jsMemoryRange_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn k_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::k_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn kana_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::kana_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn keys_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::keys_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn l_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::l_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn languageDisplay_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::languageDisplay_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn language_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::language_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn largestUnit_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::largestUnit_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn lastIndex_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::lastIndex_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn last_chunk_handling_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::last_chunk_handling_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_80_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_80_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_81_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_81_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_82_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_82_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_83_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_83_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_84_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_84_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_85_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_85_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_86_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_86_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_87_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_87_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_88_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_88_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_89_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_89_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_8a_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_8a_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_8b_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_8b_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_8c_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_8c_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_8d_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_8d_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_8e_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_8e_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_8f_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_8f_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_90_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_90_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_91_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_91_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_92_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_92_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_93_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_93_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_94_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_94_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_95_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_95_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_96_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_96_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_97_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_97_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_98_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_98_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_99_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_99_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_9a_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_9a_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_9b_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_9b_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_9c_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_9c_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_9d_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_9d_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_9e_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_9e_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_9f_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_9f_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_a0_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_a0_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_a1_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_a1_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_a2_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_a2_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_a3_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_a3_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_a4_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_a4_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_a5_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_a5_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_a6_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_a6_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_a7_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_a7_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_a8_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_a8_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_a9_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_a9_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_aa_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_aa_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_ab_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_ab_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_ac_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_ac_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_ad_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_ad_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_ae_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_ae_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_af_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_af_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_b0_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_b0_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_b1_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_b1_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_b2_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_b2_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_b3_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_b3_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_b4_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_b4_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_b5_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_b5_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_b6_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_b6_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_b7_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_b7_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_b8_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_b8_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_b9_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_b9_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_ba_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_ba_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_bb_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_bb_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_bc_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_bc_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_bd_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_bd_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_be_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_be_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_bf_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_bf_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_c0_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_c0_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_c1_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_c1_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_c2_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_c2_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_c3_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_c3_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_c4_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_c4_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_c5_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_c5_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_c6_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_c6_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_c7_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_c7_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_c8_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_c8_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_c9_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_c9_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_ca_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_ca_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_cb_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_cb_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_cc_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_cc_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_cd_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_cd_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_ce_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_ce_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_cf_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_cf_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_d0_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_d0_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_d1_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_d1_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_d2_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_d2_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_d3_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_d3_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_d4_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_d4_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_d5_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_d5_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_d6_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_d6_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_d7_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_d7_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_d8_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_d8_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_d9_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_d9_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_da_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_da_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_db_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_db_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_dc_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_dc_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_dd_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_dd_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_de_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_de_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_df_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_df_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_e0_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_e0_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_e1_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_e1_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_e2_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_e2_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_e3_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_e3_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_e4_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_e4_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_e5_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_e5_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_e6_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_e6_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_e7_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_e7_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_e8_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_e8_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_e9_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_e9_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_ea_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_ea_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_eb_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_eb_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_ec_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_ec_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_ed_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_ed_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_ee_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_ee_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_ef_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_ef_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_f0_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_f0_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_f1_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_f1_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_f2_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_f2_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_f3_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_f3_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_f4_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_f4_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_f5_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_f5_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_f6_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_f6_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_f7_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_f7_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_f8_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_f8_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_f9_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_f9_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_fa_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_fa_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_fb_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_fb_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_fc_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_fc_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_fd_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_fd_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_fe_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_fe_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn latin1_ff_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::latin1_ff_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn length_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::length_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn lessPrecision_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::lessPrecision_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn less_than_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::less_than_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn let_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::let_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn letter_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::letter_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn line_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::line_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn linear_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::linear_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn list_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::list_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn literal_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::literal_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn load_handler1_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::load_handler1_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn load_handler2_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::load_handler2_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn load_handler3_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::load_handler3_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn load_handler4_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::load_handler4_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn load_handler5_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::load_handler5_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn localeMatcher_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::localeMatcher_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn locale_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::locale_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn long_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::long_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn loose_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::loose_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn lower_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::lower_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ltr_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ltr_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn m_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::m_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn many_closures_cell(this: *mut Self) -> Handle_FeedbackCell {
        Handle_FeedbackCell::new_ReadOnly_FeedbackCell(RootsTable::many_closures_cell(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn many_closures_cell_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::many_closures_cell_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn match_all_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::match_all_symbol(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn match_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::match_symbol(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn max_byte_length_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::max_byte_length_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn max_safe_integer(this: *mut Self) -> Handle_HeapNumber {
        Handle_HeapNumber::new_ReadOnly_HeapNumber(RootsTable::max_safe_integer(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn max_uint_32(this: *mut Self) -> Handle_HeapNumber {
        Handle_HeapNumber::new_ReadOnly_HeapNumber(RootsTable::max_uint_32(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn maximumFractionDigits_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::maximumFractionDigits_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn maximumSignificantDigits_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::maximumSignificantDigits_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn medium_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::medium_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn mega_dom_handler_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::mega_dom_handler_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn mega_dom_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::mega_dom_symbol(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn megamorphic_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::megamorphic_symbol(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn mergeFields_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::mergeFields_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn message_object_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::message_object_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn message_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::message_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn meta_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::meta_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn meta_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::meta_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn microsecond_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::microsecond_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn microsecondsDisplay_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::microsecondsDisplay_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn microseconds_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::microseconds_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn millisecond_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::millisecond_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn millisecondsDisplay_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::millisecondsDisplay_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn milliseconds_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::milliseconds_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn min2_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::min2_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn minimalDays_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::minimalDays_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn minimumFractionDigits_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::minimumFractionDigits_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn minimumIntegerDigits_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::minimumIntegerDigits_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn minimumSignificantDigits_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::minimumSignificantDigits_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn minusSign_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::minusSign_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn minus_0(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::minus_0(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn minus_Infinity_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::minus_Infinity_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn minus_infinity_value(this: *mut Self) -> Handle_HeapNumber {
        Handle_HeapNumber::new_ReadOnly_HeapNumber(RootsTable::minus_infinity_value(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn minus_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::minus_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn minus_zero_value(this: *mut Self) -> Handle_HeapNumber {
        Handle_HeapNumber::new_ReadOnly_HeapNumber(RootsTable::minus_zero_value(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn minute_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::minute_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn minutesDisplay_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::minutesDisplay_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn minutes_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::minutes_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn module_info_entry_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::module_info_entry_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn module_info_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::module_info_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn module_request_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::module_request_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn monthCode_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::monthCode_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn monthDayFromFields_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::monthDayFromFields_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn month_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::month_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn monthsDisplay_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::monthsDisplay_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn monthsInYear_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::monthsInYear_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn months_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::months_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn morePrecision_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::morePrecision_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn multiline_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::multiline_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn n_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::n_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn name_dictionary_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::name_dictionary_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn name_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::name_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn name_to_index_hash_table_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::name_to_index_hash_table_map(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn nan_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::nan_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn nan_value(this: *mut Self) -> Handle_HeapNumber {
        Handle_HeapNumber::new_ReadOnly_HeapNumber(RootsTable::nan_value(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn nanosecond_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::nanosecond_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn nanosecondsDisplay_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::nanosecondsDisplay_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn nanoseconds_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::nanoseconds_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn narrowSymbol_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::narrowSymbol_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn narrow_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::narrow_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn native_context_index_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::native_context_index_symbol(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn native_scope_info(this: *mut Self) -> Handle_ScopeInfo {
        Handle_ScopeInfo::new_ReadOnly_ScopeInfo(RootsTable::native_scope_info(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn native_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::native_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn negative_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::negative_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn never_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::never_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn next_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::next_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn nine_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::nine_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn no_closures_cell_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::no_closures_cell_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn none_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::none_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn nonextensible_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::nonextensible_symbol(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn noop_indexed_interceptor_info(this: *mut Self) -> Handle_InterceptorInfo {
        Handle_InterceptorInfo::new_ReadOnly_InterceptorInfo(RootsTable::noop_indexed_interceptor_info(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn noop_named_interceptor_info(this: *mut Self) -> Handle_InterceptorInfo {
        Handle_InterceptorInfo::new_ReadOnly_InterceptorInfo(RootsTable::noop_named_interceptor_info(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn normal_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::normal_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn not_equal_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::not_equal_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn not_mapped_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::not_mapped_symbol(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn notation_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::notation_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn null_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::null_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn null_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::null_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn null_to_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::null_to_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn null_value(this: *mut Self) -> Handle_Null {
        Handle_Null::new_ReadOnly_Null(RootsTable::null_value(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn number_dictionary_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::number_dictionary_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn number_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::number_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn number_to_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::number_to_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn numberingSystem_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::numberingSystem_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn numberingSystems_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::numberingSystems_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn numeric_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::numeric_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn o_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::o_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn object_boilerplate_description_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::object_boilerplate_description_map(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn object_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::object_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn object_template_info_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::object_template_info_map(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn object_to_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::object_to_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn offsetNanoseconds_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::offsetNanoseconds_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn offset_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::offset_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ok_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ok_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn on_heap_basic_block_profiler_data_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::on_heap_basic_block_profiler_data_map(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn one_closure_cell_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::one_closure_cell_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn one_pointer_filler_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::one_pointer_filler_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn one_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::one_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn open_brace_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::open_brace_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn open_bracket_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::open_bracket_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn open_parenthesis_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::open_parenthesis_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn optimized_out(this: *mut Self) -> Handle_OptimizedOut {
        Handle_OptimizedOut::new_ReadOnly_OptimizedOut(RootsTable::optimized_out(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn ordered_hash_map_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::ordered_hash_map_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn ordered_hash_set_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::ordered_hash_set_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn ordered_name_dictionary_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::ordered_name_dictionary_map(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn ordinal_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ordinal_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn other_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::other_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn overflow_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::overflow_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn ownKeys_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::ownKeys_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn p_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::p_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn percentSign_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::percentSign_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn percent_sign_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::percent_sign_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn percent_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::percent_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn pipe_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::pipe_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn plainDate_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::plainDate_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn plainTime_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::plainTime_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn plusSign_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::plusSign_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn plus_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::plus_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn position_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::position_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn preallocated_number_string_table(this: *mut Self) -> Handle_FixedArray {
        Handle_FixedArray::new_ReadOnly_FixedArray(RootsTable::preallocated_number_string_table(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn preparse_data_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::preparse_data_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn preventExtensions_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::preventExtensions_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn private_constructor_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::private_constructor_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn promise_awaited_by_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::promise_awaited_by_symbol(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn promise_capability_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::promise_capability_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn promise_debug_message_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::promise_debug_message_symbol(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn promise_forwarding_handler_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::promise_forwarding_handler_symbol(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn promise_fulfill_reaction_job_task_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::promise_fulfill_reaction_job_task_map(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn promise_handled_by_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::promise_handled_by_symbol(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn promise_hole_value(this: *mut Self) -> Handle_PromiseHole {
        Handle_PromiseHole::new_ReadOnly_PromiseHole(RootsTable::promise_hole_value(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn promise_reaction_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::promise_reaction_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn promise_reject_reaction_job_task_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::promise_reject_reaction_job_task_map(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn promise_resolve_thenable_job_task_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::promise_resolve_thenable_job_task_map(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn promise_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::promise_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn property_array_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::property_array_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn property_cell_hole_value(this: *mut Self) -> Handle_PropertyCellHole {
        Handle_PropertyCellHole::new_ReadOnly_PropertyCellHole(RootsTable::property_cell_hole_value(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn property_descriptor_object_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::property_descriptor_object_map(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn protected_fixed_array_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::protected_fixed_array_map(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn protected_weak_fixed_array_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::protected_weak_fixed_array_map(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn proto_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::proto_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn prototype_info_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::prototype_info_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn prototype_shared_closure_info_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::prototype_shared_closure_info_map(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn prototype_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::prototype_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn proxy_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::proxy_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn q_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::q_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn quarter_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::quarter_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn query_colon_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::query_colon_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn question_mark_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::question_mark_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn r_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::r_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn raw_json_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::raw_json_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn raw_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::raw_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn read_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::read_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn regexp_boilerplate_description_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::regexp_boilerplate_description_map(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn regexp_data_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::regexp_data_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn regexp_data_wrapper_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::regexp_data_wrapper_map(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn regexp_match_info_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::regexp_match_info_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn regexp_result_regexp_input_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::regexp_result_regexp_input_symbol(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn regexp_result_regexp_last_index_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::regexp_result_regexp_last_index_symbol(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn regexp_to_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::regexp_to_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn region_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::region_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn registered_symbol_table_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::registered_symbol_table_map(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn reject_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::reject_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn relatedYear_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::relatedYear_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn relativeTo_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::relativeTo_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn replace_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::replace_symbol(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn resizable_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::resizable_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn resolve_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::resolve_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn return_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::return_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn revoke_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::revoke_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn roundingIncrement_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::roundingIncrement_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn roundingMode_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::roundingMode_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn roundingPriority_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::roundingPriority_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn rtl_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::rtl_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn s_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::s_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn scientific_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::scientific_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn scope_info_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::scope_info_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn script_context_table_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::script_context_table_map(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn script_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::script_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn script_or_module_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::script_or_module_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn script_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::script_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn sealed_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::sealed_symbol(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn search_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::search_symbol(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn second_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::second_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn secondsDisplay_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::secondsDisplay_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn seconds_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::seconds_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn segment_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::segment_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn self_reference_marker(this: *mut Self) -> Handle_SelfReferenceMarker {
        Handle_SelfReferenceMarker::new_ReadOnly_SelfReferenceMarker(RootsTable::self_reference_marker(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn semicolon_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::semicolon_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn sensitivity_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::sensitivity_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn sentence_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::sentence_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn sep_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::sep_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn seq_one_byte_string_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::seq_one_byte_string_map(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn seq_two_byte_string_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::seq_two_byte_string_map(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn setPrototypeOf_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::setPrototypeOf_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn set_space_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::set_space_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn set_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::set_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn seven_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::seven_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn shadow_realm_scope_info(this: *mut Self) -> Handle_ScopeInfo {
        Handle_ScopeInfo::new_ReadOnly_ScopeInfo(RootsTable::shadow_realm_scope_info(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn shared_external_one_byte_string_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::shared_external_one_byte_string_map(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn shared_external_two_byte_string_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::shared_external_two_byte_string_map(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn shared_function_info_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::shared_function_info_map(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn shared_function_info_wrapper_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::shared_function_info_wrapper_map(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn shared_seq_one_byte_string_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::shared_seq_one_byte_string_map(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn shared_seq_two_byte_string_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::shared_seq_two_byte_string_map(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn shared_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::shared_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn shared_uncached_external_one_byte_string_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::shared_uncached_external_one_byte_string_map(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn shared_uncached_external_two_byte_string_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::shared_uncached_external_two_byte_string_map(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn short_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::short_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn signDisplay_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::signDisplay_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn sign_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::sign_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn simple_name_dictionary_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::simple_name_dictionary_map(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn simple_number_dictionary_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::simple_number_dictionary_map(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn single_quote_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::single_quote_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn six_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::six_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn size_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::size_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn slash_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::slash_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn sliced_one_byte_string_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::sliced_one_byte_string_map(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn sliced_two_byte_string_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::sliced_two_byte_string_map(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn sloppy_arguments_elements_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::sloppy_arguments_elements_map(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn small_ordered_hash_map_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::small_ordered_hash_map_map(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn small_ordered_hash_set_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::small_ordered_hash_set_map(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn small_ordered_name_dictionary_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::small_ordered_name_dictionary_map(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn smallestUnit_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::smallestUnit_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn smi_max_value_plus_one(this: *mut Self) -> Handle_HeapNumber {
        Handle_HeapNumber::new_ReadOnly_HeapNumber(RootsTable::smi_max_value_plus_one(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn smi_min_value(this: *mut Self) -> Handle_HeapNumber {
        Handle_HeapNumber::new_ReadOnly_HeapNumber(RootsTable::smi_min_value(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn sort_state_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::sort_state_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn sourceText_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::sourceText_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn source_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::source_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn source_text_module_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::source_text_module_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn space_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::space_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn species_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::species_symbol(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn split_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::split_symbol(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn stackTraceLimit_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::stackTraceLimit_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn stack_frame_info_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::stack_frame_info_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn stack_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::stack_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn stack_trace_info_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::stack_trace_info_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn stale_register(this: *mut Self) -> Handle_StaleRegister {
        Handle_StaleRegister::new_ReadOnly_StaleRegister(RootsTable::stale_register(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn standard_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::standard_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn startRange_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::startRange_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn static_initializer_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::static_initializer_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn sticky_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::sticky_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn store_handler0_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::store_handler0_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn store_handler1_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::store_handler1_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn store_handler2_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::store_handler2_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn store_handler3_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::store_handler3_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn strict_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::strict_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn string_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::string_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn string_to_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::string_to_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn stripIfInteger_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::stripIfInteger_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn style_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::style_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn suppressed_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::suppressed_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn swiss_name_dictionary_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::swiss_name_dictionary_map(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn symbol_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::symbol_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn symbol_species_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::symbol_species_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn symbol_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::symbol_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn synthetic_module_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::synthetic_module_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn t_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::t_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn target_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::target_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn tdz_hole_value(this: *mut Self) -> Handle_TdzHole {
        Handle_TdzHole::new_ReadOnly_TdzHole(RootsTable::tdz_hole_value(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn template_literal_function_literal_id_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::template_literal_function_literal_id_symbol(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn template_literal_slot_id_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::template_literal_slot_id_symbol(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn template_object_description_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::template_object_description_map(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn term_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::term_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn termination_exception(this: *mut Self) -> Handle_TerminationException {
        Handle_TerminationException::new_ReadOnly_TerminationException(RootsTable::termination_exception(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn textInfo_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::textInfo_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn the_hole_value(this: *mut Self) -> Handle_TheHole {
        Handle_TheHole::new_ReadOnly_TheHole(RootsTable::the_hole_value(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn then_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::then_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn thin_one_byte_string_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::thin_one_byte_string_map(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn thin_two_byte_string_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::thin_two_byte_string_map(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn this_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::this_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn three_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::three_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn throw_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::throw_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn tilde_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::tilde_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn timeStyle_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::timeStyle_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn timeZoneId_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::timeZoneId_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn timeZoneName_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::timeZoneName_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn timeZone_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::timeZone_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn timeZones_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::timeZones_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn timed_out_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::timed_out_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn toJSON_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::toJSON_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn toString_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::toString_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn to_primitive_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::to_primitive_symbol(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn to_string_tag_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::to_string_tag_symbol(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn total_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::total_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn trailingZeroDisplay_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::trailingZeroDisplay_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn transition_array_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::transition_array_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn true_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::true_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn true_value(this: *mut Self) -> Handle_True {
        Handle_True::new_ReadOnly_True(RootsTable::true_value(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn trunc_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::trunc_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn trusted_byte_array_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::trusted_byte_array_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn trusted_fixed_array_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::trusted_fixed_array_map(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn trusted_foreign_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::trusted_foreign_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn trusted_weak_fixed_array_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::trusted_weak_fixed_array_map(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn tuple2_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::tuple2_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn turbofan_bitset_type_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::turbofan_bitset_type_map(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn turbofan_heap_constant_type_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::turbofan_heap_constant_type_map(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn turbofan_other_number_constant_type_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::turbofan_other_number_constant_type_map(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn turbofan_range_type_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::turbofan_range_type_map(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn turbofan_union_type_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::turbofan_union_type_map(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn turboshaft_float64range_type_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::turboshaft_float64range_type_map(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn turboshaft_float64set_type_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::turboshaft_float64set_type_map(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn turboshaft_word32range_type_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::turboshaft_word32range_type_map(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn turboshaft_word32set_type_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::turboshaft_word32set_type_map(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn turboshaft_word64range_type_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::turboshaft_word64range_type_map(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn turboshaft_word64set_type_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::turboshaft_word64set_type_map(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn two_digit_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::two_digit_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn two_pointer_filler_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::two_pointer_filler_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn two_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::two_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn type_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::type_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn u_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::u_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn uncached_external_internalized_one_byte_string_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::uncached_external_internalized_one_byte_string_map(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn uncached_external_internalized_two_byte_string_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::uncached_external_internalized_two_byte_string_map(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn uncached_external_one_byte_string_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::uncached_external_one_byte_string_map(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn uncached_external_two_byte_string_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::uncached_external_two_byte_string_map(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn uncompiled_data_with_preparse_data_and_job_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::uncompiled_data_with_preparse_data_and_job_map(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn uncompiled_data_with_preparse_data_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::uncompiled_data_with_preparse_data_map(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn uncompiled_data_without_preparse_data_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::uncompiled_data_without_preparse_data_map(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn uncompiled_data_without_preparse_data_with_job_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::uncompiled_data_without_preparse_data_with_job_map(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn undefined_context_cell(this: *mut Self) -> Handle_ContextCell {
        Handle_ContextCell::new_ReadOnly_ContextCell(RootsTable::undefined_context_cell(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn undefined_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::undefined_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn undefined_nan_value(this: *mut Self) -> Handle_HeapNumber {
        Handle_HeapNumber::new_ReadOnly_HeapNumber(RootsTable::undefined_nan_value(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn undefined_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::undefined_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn undefined_to_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::undefined_to_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn undefined_value(this: *mut Self) -> Handle_Undefined {
        Handle_Undefined::new_ReadOnly_Undefined(RootsTable::undefined_value(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn underscore_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::underscore_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn unicodeSets_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::unicodeSets_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn unicode_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::unicode_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn uninitialized_heap_number_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::uninitialized_heap_number_map(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn uninitialized_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::uninitialized_symbol(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn uninitialized_value(this: *mut Self) -> Handle_UninitializedHole {
        Handle_UninitializedHole::new_ReadOnly_UninitializedHole(RootsTable::uninitialized_value(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn unitDisplay_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::unitDisplay_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn unit_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::unit_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn unknown_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::unknown_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn unscopables_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::unscopables_symbol(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn upper_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::upper_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn usage_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::usage_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn useGrouping_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::useGrouping_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn v_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::v_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn valueOf_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::valueOf_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn value_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::value_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn variants_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::variants_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn w_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::w_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn wasm_capi_function_data_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::wasm_capi_function_data_map(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn wasm_continuation_object_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::wasm_continuation_object_map(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn wasm_cross_instance_call_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::wasm_cross_instance_call_symbol(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn wasm_debug_proxy_cache_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::wasm_debug_proxy_cache_symbol(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn wasm_debug_proxy_names_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::wasm_debug_proxy_names_symbol(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn wasm_dispatch_table_for_imports_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::wasm_dispatch_table_for_imports_map(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn wasm_dispatch_table_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::wasm_dispatch_table_map(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn wasm_exception_tag_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::wasm_exception_tag_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn wasm_exception_tag_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::wasm_exception_tag_symbol(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn wasm_exception_values_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::wasm_exception_values_symbol(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn wasm_exported_function_data_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::wasm_exported_function_data_map(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn wasm_fast_api_call_data_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::wasm_fast_api_call_data_map(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn wasm_func_ref_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::wasm_func_ref_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn wasm_import_data_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::wasm_import_data_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn wasm_internal_function_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::wasm_internal_function_map(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn wasm_null(this: *mut Self) -> Handle_WasmNull {
        Handle_WasmNull::new_ReadOnly_WasmNull(RootsTable::wasm_null(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn wasm_null_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::wasm_null_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn wasm_resume_data_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::wasm_resume_data_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn wasm_stack_object_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::wasm_stack_object_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn wasm_string_view_iter_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::wasm_string_view_iter_map(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn wasm_suspender_object_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::wasm_suspender_object_map(LocalIsolate::roots_table(Self::isolate(
            this,
        ))))
    }

    #[inline]
    pub unsafe fn wasm_trusted_instance_data_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::wasm_trusted_instance_data_map(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn wasm_type_info_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::wasm_type_info_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn wasm_uncatchable_symbol(this: *mut Self) -> Handle_Symbol {
        Handle_Symbol::new_ReadOnly_Symbol(RootsTable::wasm_uncatchable_symbol(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn weak_array_list_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::weak_array_list_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn weak_cell_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::weak_cell_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn weak_fixed_array_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::weak_fixed_array_map(LocalIsolate::roots_table(Self::isolate(this))))
    }

    #[inline]
    pub unsafe fn weak_homomorphic_fixed_array_map(this: *mut Self) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::weak_homomorphic_fixed_array_map(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn weekInfo_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::weekInfo_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn weekOfYear_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::weekOfYear_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn week_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::week_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn weekday_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::weekday_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn weekend_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::weekend_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn weeksDisplay_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::weeksDisplay_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn weeks_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::weeks_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn with_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::with_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn word_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::word_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn writable_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::writable_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn written_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::written_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn x_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::x_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn y_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::y_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn yearMonthFromFields_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::yearMonthFromFields_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn yearName_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::yearName_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn yearOfWeek_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::yearOfWeek_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn year_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::year_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn yearsDisplay_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::yearsDisplay_string(
            LocalIsolate::roots_table(Self::isolate(this)),
        ))
    }

    #[inline]
    pub unsafe fn years_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::years_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn z_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::z_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }

    #[inline]
    pub unsafe fn zero_string(this: *mut Self) -> Handle_InternalizedString {
        Handle_InternalizedString::new_ReadOnly_InternalizedString(RootsTable::zero_string(LocalIsolate::roots_table(
            Self::isolate(this),
        )))
    }
}

impl FactoryBase_Factory {
    #[inline]
    pub unsafe fn api_private_symbol_table(this: *mut Self) -> Handle_RegisteredSymbolTable {
        handle_RegisteredSymbolTable(
            Heap::api_private_symbol_table(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn api_symbol_table(this: *mut Self) -> Handle_RegisteredSymbolTable {
        handle_RegisteredSymbolTable(Heap::api_symbol_table(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn arguments_iterator_accessor(this: *mut Self) -> Handle_AccessorInfo {
        handle_AccessorInfo(Heap::arguments_iterator_accessor(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn array_buffer_detaching_protector(this: *mut Self) -> Handle_PropertyCell {
        handle_PropertyCell(
            Heap::array_buffer_detaching_protector(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn array_buffer_mutable_protector(this: *mut Self) -> Handle_PropertyCell {
        handle_PropertyCell(
            Heap::array_buffer_mutable_protector(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn array_from_async_array_like_on_fulfilled_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo(
            Heap::array_from_async_array_like_on_fulfilled_shared_fun(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn array_from_async_array_like_on_rejected_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo(
            Heap::array_from_async_array_like_on_rejected_shared_fun(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn array_from_async_iterable_on_fulfilled_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo(
            Heap::array_from_async_iterable_on_fulfilled_shared_fun(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn array_from_async_iterable_on_rejected_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo(
            Heap::array_from_async_iterable_on_rejected_shared_fun(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn array_iterator_protector(this: *mut Self) -> Handle_PropertyCell {
        handle_PropertyCell(Heap::array_iterator_protector(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn array_length_accessor(this: *mut Self) -> Handle_AccessorInfo {
        handle_AccessorInfo(Heap::array_length_accessor(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn array_species_protector(this: *mut Self) -> Handle_PropertyCell {
        handle_PropertyCell(Heap::array_species_protector(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn async_disposable_stack_on_fulfilled_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo(
            Heap::async_disposable_stack_on_fulfilled_shared_fun(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn async_disposable_stack_on_rejected_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo(
            Heap::async_disposable_stack_on_rejected_shared_fun(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn async_dispose_from_sync_dispose_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo(
            Heap::async_dispose_from_sync_dispose_shared_fun(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn async_from_sync_iterator_close_sync_and_rethrow_shared_fun(
        this: *mut Self,
    ) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo(
            Heap::async_from_sync_iterator_close_sync_and_rethrow_shared_fun(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn async_function_await_reject_closure_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo(
            Heap::async_function_await_reject_closure_shared_fun(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn async_function_await_resolve_closure_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo(
            Heap::async_function_await_resolve_closure_shared_fun(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn async_generator_await_reject_closure_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo(
            Heap::async_generator_await_reject_closure_shared_fun(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn async_generator_await_resolve_closure_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo(
            Heap::async_generator_await_resolve_closure_shared_fun(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn async_generator_return_closed_reject_closure_shared_fun(
        this: *mut Self,
    ) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo(
            Heap::async_generator_return_closed_reject_closure_shared_fun(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn async_generator_return_closed_resolve_closure_shared_fun(
        this: *mut Self,
    ) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo(
            Heap::async_generator_return_closed_resolve_closure_shared_fun(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn async_generator_return_resolve_closure_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo(
            Heap::async_generator_return_resolve_closure_shared_fun(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn async_generator_yield_with_await_resolve_closure_shared_fun(
        this: *mut Self,
    ) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo(
            Heap::async_generator_yield_with_await_resolve_closure_shared_fun(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn async_iterator_prototype_async_dispose_resolve_closure_shared_fun(
        this: *mut Self,
    ) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo(
            Heap::async_iterator_prototype_async_dispose_resolve_closure_shared_fun(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn async_iterator_value_unwrap_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo(
            Heap::async_iterator_value_unwrap_shared_fun(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn basic_block_profiling_data(this: *mut Self) -> Handle_ArrayList {
        handle_ArrayList(Heap::basic_block_profiling_data(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn bound_function_length_accessor(this: *mut Self) -> Handle_AccessorInfo {
        handle_AccessorInfo(
            Heap::bound_function_length_accessor(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn bound_function_name_accessor(this: *mut Self) -> Handle_AccessorInfo {
        handle_AccessorInfo(Heap::bound_function_name_accessor(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn builtins_constants_table(this: *mut Self) -> Handle_FixedArray {
        handle_FixedArray(Heap::builtins_constants_table(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn cached_bigint_divisor(this: *mut Self) -> Handle_Object {
        handle_Object(Heap::cached_bigint_divisor(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn construct_stub_create_deopt_pc_offset(this: *mut Self) -> Handle_Smi {
        handle_Smi(Heap::construct_stub_create_deopt_pc_offset(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn construct_stub_invoke_deopt_pc_offset(this: *mut Self) -> Handle_Smi {
        handle_Smi(Heap::construct_stub_invoke_deopt_pc_offset(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn current_microtask(this: *mut Self) -> Handle_HeapObject {
        handle_HeapObject(Heap::current_microtask(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn deopt_pc_offset_after_adapt_shadow_stack(this: *mut Self) -> Handle_Smi {
        handle_Smi(
            Heap::deopt_pc_offset_after_adapt_shadow_stack(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn detached_contexts(this: *mut Self) -> Handle_WeakArrayList {
        handle_WeakArrayList(Heap::detached_contexts(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn double_string_cache(this: *mut Self) -> Handle_DoubleStringCache {
        handle_DoubleStringCache(Heap::double_string_cache(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn empty_protected_fixed_array(this: *mut Self) -> Handle_ProtectedFixedArray {
        handle_ProtectedFixedArray(
            Heap::empty_protected_fixed_array(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn empty_protected_weak_fixed_array(this: *mut Self) -> Handle_ProtectedWeakFixedArray {
        handle_ProtectedWeakFixedArray(
            Heap::empty_protected_weak_fixed_array(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn empty_script(this: *mut Self) -> Handle_Script {
        handle_Script(Heap::empty_script(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn empty_trusted_byte_array(this: *mut Self) -> Handle_TrustedByteArray {
        handle_TrustedByteArray(Heap::empty_trusted_byte_array(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn empty_trusted_fixed_array(this: *mut Self) -> Handle_TrustedFixedArray {
        handle_TrustedFixedArray(
            Heap::empty_trusted_fixed_array(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn empty_trusted_weak_fixed_array(this: *mut Self) -> Handle_TrustedWeakFixedArray {
        handle_TrustedWeakFixedArray(
            Heap::empty_trusted_weak_fixed_array(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn empty_wasm_dispatch_table(this: *mut Self) -> Handle_WasmDispatchTable {
        handle_WasmDispatchTable(
            Heap::empty_wasm_dispatch_table(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn error_stack_getter_fun_template(this: *mut Self) -> Handle_FunctionTemplateInfo {
        handle_FunctionTemplateInfo(
            Heap::error_stack_getter_fun_template(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn error_stack_setter_fun_template(this: *mut Self) -> Handle_FunctionTemplateInfo {
        handle_FunctionTemplateInfo(
            Heap::error_stack_setter_fun_template(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn feedback_vectors_for_profiling_tools(this: *mut Self) -> Handle_Object {
        handle_Object(
            Heap::feedback_vectors_for_profiling_tools(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn function_length_accessor(this: *mut Self) -> Handle_AccessorInfo {
        handle_AccessorInfo(Heap::function_length_accessor(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn function_name_accessor(this: *mut Self) -> Handle_AccessorInfo {
        handle_AccessorInfo(Heap::function_name_accessor(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn function_prototype_accessor(this: *mut Self) -> Handle_AccessorInfo {
        handle_AccessorInfo(Heap::function_prototype_accessor(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn functions_marked_for_disabled_eager_inlining(this: *mut Self) -> Handle_Object {
        handle_Object(
            Heap::functions_marked_for_disabled_eager_inlining(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn functions_marked_for_manual_optimization(this: *mut Self) -> Handle_Object {
        handle_Object(
            Heap::functions_marked_for_manual_optimization(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn interpreter_entry_return_pc_offset(this: *mut Self) -> Handle_Smi {
        handle_Smi(Heap::interpreter_entry_return_pc_offset(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn is_concat_spreadable_protector(this: *mut Self) -> Handle_PropertyCell {
        handle_PropertyCell(
            Heap::is_concat_spreadable_protector(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn js_to_wasm_wrappers(this: *mut Self) -> Handle_ProtectedWeakFixedArray {
        handle_ProtectedWeakFixedArray(
            Heap::js_to_wasm_wrappers(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn last_debugging_id(this: *mut Self) -> Handle_Smi {
        handle_Smi(Heap::last_debugging_id(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn last_script_id(this: *mut Self) -> Handle_Smi {
        handle_Smi(Heap::last_script_id(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn last_stack_trace_id(this: *mut Self) -> Handle_Smi {
        handle_Smi(Heap::last_stack_trace_id(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn lazy_closure_accessor(this: *mut Self) -> Handle_AccessorInfo {
        handle_AccessorInfo(Heap::lazy_closure_accessor(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn locals_block_list_cache(this: *mut Self) -> Handle_HeapObject {
        handle_HeapObject(Heap::locals_block_list_cache(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn map_iterator_protector(this: *mut Self) -> Handle_PropertyCell {
        handle_PropertyCell(Heap::map_iterator_protector(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn materialized_objects(this: *mut Self) -> Handle_FixedArray {
        handle_FixedArray(Heap::materialized_objects(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn mega_dom_protector(this: *mut Self) -> Handle_PropertyCell {
        handle_PropertyCell(Heap::mega_dom_protector(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn message_listeners(this: *mut Self) -> Handle_ArrayList {
        handle_ArrayList(Heap::message_listeners(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn module_namespace_property_accessor(this: *mut Self) -> Handle_AccessorInfo {
        handle_AccessorInfo(
            Heap::module_namespace_property_accessor(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn next_cached_bigint_divisor(this: *mut Self) -> Handle_Object {
        handle_Object(Heap::next_cached_bigint_divisor(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn next_template_serial_number(this: *mut Self) -> Handle_Smi {
        handle_Smi(Heap::next_template_serial_number(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn no_date_time_configuration_change_protector(this: *mut Self) -> Handle_PropertyCell {
        handle_PropertyCell(
            Heap::no_date_time_configuration_change_protector(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn no_elements_protector(this: *mut Self) -> Handle_PropertyCell {
        handle_PropertyCell(Heap::no_elements_protector(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn no_profiling_protector(this: *mut Self) -> Handle_PropertyCell {
        handle_PropertyCell(Heap::no_profiling_protector(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn no_undetectable_objects_protector(this: *mut Self) -> Handle_PropertyCell {
        handle_PropertyCell(
            Heap::no_undetectable_objects_protector(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn number_string_not_regexp_like_protector(this: *mut Self) -> Handle_PropertyCell {
        handle_PropertyCell(
            Heap::number_string_not_regexp_like_protector(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn promise_all_resolve_element_closure_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo(
            Heap::promise_all_resolve_element_closure_shared_fun(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn promise_all_settled_reject_element_closure_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo(
            Heap::promise_all_settled_reject_element_closure_shared_fun(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn promise_all_settled_resolve_element_closure_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo(
            Heap::promise_all_settled_resolve_element_closure_shared_fun(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn promise_any_reject_element_closure_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo(
            Heap::promise_any_reject_element_closure_shared_fun(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn promise_capability_default_reject_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo(
            Heap::promise_capability_default_reject_shared_fun(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn promise_capability_default_resolve_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo(
            Heap::promise_capability_default_resolve_shared_fun(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn promise_catch_finally_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo(
            Heap::promise_catch_finally_shared_fun(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn promise_get_capabilities_executor_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo(
            Heap::promise_get_capabilities_executor_shared_fun(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn promise_hook_protector(this: *mut Self) -> Handle_PropertyCell {
        handle_PropertyCell(Heap::promise_hook_protector(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn promise_resolve_protector(this: *mut Self) -> Handle_PropertyCell {
        handle_PropertyCell(Heap::promise_resolve_protector(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn promise_species_protector(this: *mut Self) -> Handle_PropertyCell {
        handle_PropertyCell(Heap::promise_species_protector(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn promise_then_finally_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo(
            Heap::promise_then_finally_shared_fun(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn promise_then_protector(this: *mut Self) -> Handle_PropertyCell {
        handle_PropertyCell(Heap::promise_then_protector(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn promise_thrower_finally_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo(
            Heap::promise_thrower_finally_shared_fun(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn promise_value_thunk_finally_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo(
            Heap::promise_value_thunk_finally_shared_fun(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn proxy_revoke_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo(
            Heap::proxy_revoke_shared_fun(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn public_symbol_table(this: *mut Self) -> Handle_RegisteredSymbolTable {
        handle_RegisteredSymbolTable(Heap::public_symbol_table(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn regexp_match_global_atom_cache(this: *mut Self) -> Handle_FixedArray {
        handle_FixedArray(Heap::regexp_match_global_atom_cache(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn regexp_multiple_cache(this: *mut Self) -> Handle_FixedArray {
        handle_FixedArray(Heap::regexp_multiple_cache(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn regexp_species_protector(this: *mut Self) -> Handle_PropertyCell {
        handle_PropertyCell(Heap::regexp_species_protector(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn regexp_split_cache(this: *mut Self) -> Handle_FixedArray {
        handle_FixedArray(Heap::regexp_split_cache(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn script_list(this: *mut Self) -> Handle_WeakArrayList {
        handle_WeakArrayList(Heap::script_list(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn serialized_global_proxy_sizes(this: *mut Self) -> Handle_FixedArray {
        handle_FixedArray(Heap::serialized_global_proxy_sizes(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn serialized_objects(this: *mut Self) -> Handle_HeapObject {
        handle_HeapObject(Heap::serialized_objects(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn set_iterator_protector(this: *mut Self) -> Handle_PropertyCell {
        handle_PropertyCell(Heap::set_iterator_protector(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn shadow_realm_import_value_fulfilled_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo(
            Heap::shadow_realm_import_value_fulfilled_shared_fun(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn shared_wasm_memories(this: *mut Self) -> Handle_WeakArrayList {
        handle_WeakArrayList(Heap::shared_wasm_memories(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn smi_string_cache(this: *mut Self) -> Handle_SmiStringCache {
        handle_SmiStringCache(Heap::smi_string_cache(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn source_text_module_execute_async_module_fulfilled_sfi(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo(
            Heap::source_text_module_execute_async_module_fulfilled_sfi(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn source_text_module_execute_async_module_rejected_sfi(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo(
            Heap::source_text_module_execute_async_module_rejected_sfi(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn string_iterator_protector(this: *mut Self) -> Handle_PropertyCell {
        handle_PropertyCell(Heap::string_iterator_protector(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn string_length_accessor(this: *mut Self) -> Handle_AccessorInfo {
        handle_AccessorInfo(Heap::string_length_accessor(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn string_length_protector(this: *mut Self) -> Handle_PropertyCell {
        handle_PropertyCell(Heap::string_length_protector(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn string_split_cache(this: *mut Self) -> Handle_FixedArray {
        handle_FixedArray(Heap::string_split_cache(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn string_wrapper_to_primitive_protector(this: *mut Self) -> Handle_PropertyCell {
        handle_PropertyCell(
            Heap::string_wrapper_to_primitive_protector(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn typed_array_species_protector(this: *mut Self) -> Handle_PropertyCell {
        handle_PropertyCell(
            Heap::typed_array_species_protector(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn value_unavailable_accessor(this: *mut Self) -> Handle_AccessorInfo {
        handle_AccessorInfo(Heap::value_unavailable_accessor(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn wasm_canonical_rtts(this: *mut Self) -> Handle_WeakFixedArray {
        handle_WeakFixedArray(Heap::wasm_canonical_rtts(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn wasm_shared_canonical_rtts(this: *mut Self) -> Handle_WeakFixedArray {
        handle_WeakFixedArray(Heap::wasm_shared_canonical_rtts(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn weak_refs_keep_during_job(this: *mut Self) -> Handle_HeapObject {
        handle_HeapObject(Heap::weak_refs_keep_during_job(Isolate::heap(Self::isolate(this))), Self::isolate(this))
    }

    #[inline]
    pub unsafe fn wrapped_function_length_accessor(this: *mut Self) -> Handle_AccessorInfo {
        handle_AccessorInfo(
            Heap::wrapped_function_length_accessor(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn wrapped_function_name_accessor(this: *mut Self) -> Handle_AccessorInfo {
        handle_AccessorInfo(
            Heap::wrapped_function_name_accessor(Isolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }
}

impl FactoryBase_LocalFactory {
    #[inline]
    pub unsafe fn api_private_symbol_table(this: *mut Self) -> Handle_RegisteredSymbolTable {
        handle_RegisteredSymbolTable_LocalIsolate_ptr(
            LocalHeap::api_private_symbol_table(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn api_symbol_table(this: *mut Self) -> Handle_RegisteredSymbolTable {
        handle_RegisteredSymbolTable_LocalIsolate_ptr(
            LocalHeap::api_symbol_table(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn arguments_iterator_accessor(this: *mut Self) -> Handle_AccessorInfo {
        handle_AccessorInfo_LocalIsolate_ptr(
            LocalHeap::arguments_iterator_accessor(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn array_buffer_detaching_protector(this: *mut Self) -> Handle_PropertyCell {
        handle_PropertyCell_LocalIsolate_ptr(
            LocalHeap::array_buffer_detaching_protector(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn array_buffer_mutable_protector(this: *mut Self) -> Handle_PropertyCell {
        handle_PropertyCell_LocalIsolate_ptr(
            LocalHeap::array_buffer_mutable_protector(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn array_from_async_array_like_on_fulfilled_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo_LocalIsolate_ptr(
            LocalHeap::array_from_async_array_like_on_fulfilled_shared_fun(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn array_from_async_array_like_on_rejected_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo_LocalIsolate_ptr(
            LocalHeap::array_from_async_array_like_on_rejected_shared_fun(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn array_from_async_iterable_on_fulfilled_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo_LocalIsolate_ptr(
            LocalHeap::array_from_async_iterable_on_fulfilled_shared_fun(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn array_from_async_iterable_on_rejected_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo_LocalIsolate_ptr(
            LocalHeap::array_from_async_iterable_on_rejected_shared_fun(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn array_iterator_protector(this: *mut Self) -> Handle_PropertyCell {
        handle_PropertyCell_LocalIsolate_ptr(
            LocalHeap::array_iterator_protector(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn array_length_accessor(this: *mut Self) -> Handle_AccessorInfo {
        handle_AccessorInfo_LocalIsolate_ptr(
            LocalHeap::array_length_accessor(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn array_species_protector(this: *mut Self) -> Handle_PropertyCell {
        handle_PropertyCell_LocalIsolate_ptr(
            LocalHeap::array_species_protector(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn async_disposable_stack_on_fulfilled_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo_LocalIsolate_ptr(
            LocalHeap::async_disposable_stack_on_fulfilled_shared_fun(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn async_disposable_stack_on_rejected_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo_LocalIsolate_ptr(
            LocalHeap::async_disposable_stack_on_rejected_shared_fun(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn async_dispose_from_sync_dispose_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo_LocalIsolate_ptr(
            LocalHeap::async_dispose_from_sync_dispose_shared_fun(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn async_from_sync_iterator_close_sync_and_rethrow_shared_fun(
        this: *mut Self,
    ) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo_LocalIsolate_ptr(
            LocalHeap::async_from_sync_iterator_close_sync_and_rethrow_shared_fun(LocalIsolate::heap(Self::isolate(
                this,
            ))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn async_function_await_reject_closure_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo_LocalIsolate_ptr(
            LocalHeap::async_function_await_reject_closure_shared_fun(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn async_function_await_resolve_closure_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo_LocalIsolate_ptr(
            LocalHeap::async_function_await_resolve_closure_shared_fun(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn async_generator_await_reject_closure_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo_LocalIsolate_ptr(
            LocalHeap::async_generator_await_reject_closure_shared_fun(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn async_generator_await_resolve_closure_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo_LocalIsolate_ptr(
            LocalHeap::async_generator_await_resolve_closure_shared_fun(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn async_generator_return_closed_reject_closure_shared_fun(
        this: *mut Self,
    ) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo_LocalIsolate_ptr(
            LocalHeap::async_generator_return_closed_reject_closure_shared_fun(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn async_generator_return_closed_resolve_closure_shared_fun(
        this: *mut Self,
    ) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo_LocalIsolate_ptr(
            LocalHeap::async_generator_return_closed_resolve_closure_shared_fun(LocalIsolate::heap(Self::isolate(
                this,
            ))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn async_generator_return_resolve_closure_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo_LocalIsolate_ptr(
            LocalHeap::async_generator_return_resolve_closure_shared_fun(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn async_generator_yield_with_await_resolve_closure_shared_fun(
        this: *mut Self,
    ) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo_LocalIsolate_ptr(
            LocalHeap::async_generator_yield_with_await_resolve_closure_shared_fun(LocalIsolate::heap(Self::isolate(
                this,
            ))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn async_iterator_prototype_async_dispose_resolve_closure_shared_fun(
        this: *mut Self,
    ) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo_LocalIsolate_ptr(
            LocalHeap::async_iterator_prototype_async_dispose_resolve_closure_shared_fun(LocalIsolate::heap(
                Self::isolate(this),
            )),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn async_iterator_value_unwrap_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo_LocalIsolate_ptr(
            LocalHeap::async_iterator_value_unwrap_shared_fun(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn basic_block_profiling_data(this: *mut Self) -> Handle_ArrayList {
        handle_ArrayList_LocalIsolate_ptr(
            LocalHeap::basic_block_profiling_data(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn bound_function_length_accessor(this: *mut Self) -> Handle_AccessorInfo {
        handle_AccessorInfo_LocalIsolate_ptr(
            LocalHeap::bound_function_length_accessor(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn bound_function_name_accessor(this: *mut Self) -> Handle_AccessorInfo {
        handle_AccessorInfo_LocalIsolate_ptr(
            LocalHeap::bound_function_name_accessor(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn builtins_constants_table(this: *mut Self) -> Handle_FixedArray {
        handle_FixedArray_LocalIsolate_ptr(
            LocalHeap::builtins_constants_table(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn cached_bigint_divisor(this: *mut Self) -> Handle_Object {
        handle_Object_LocalIsolate_ptr(
            LocalHeap::cached_bigint_divisor(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn construct_stub_create_deopt_pc_offset(this: *mut Self) -> Handle_Smi {
        handle_Smi_LocalIsolate_ptr(
            LocalHeap::construct_stub_create_deopt_pc_offset(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn construct_stub_invoke_deopt_pc_offset(this: *mut Self) -> Handle_Smi {
        handle_Smi_LocalIsolate_ptr(
            LocalHeap::construct_stub_invoke_deopt_pc_offset(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn current_microtask(this: *mut Self) -> Handle_HeapObject {
        handle_HeapObject_LocalIsolate_ptr(
            LocalHeap::current_microtask(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn deopt_pc_offset_after_adapt_shadow_stack(this: *mut Self) -> Handle_Smi {
        handle_Smi_LocalIsolate_ptr(
            LocalHeap::deopt_pc_offset_after_adapt_shadow_stack(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn detached_contexts(this: *mut Self) -> Handle_WeakArrayList {
        handle_WeakArrayList_LocalIsolate_ptr(
            LocalHeap::detached_contexts(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn double_string_cache(this: *mut Self) -> Handle_DoubleStringCache {
        handle_DoubleStringCache_LocalIsolate_ptr(
            LocalHeap::double_string_cache(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn empty_protected_fixed_array(this: *mut Self) -> Handle_ProtectedFixedArray {
        handle_ProtectedFixedArray_LocalIsolate_ptr(
            LocalHeap::empty_protected_fixed_array(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn empty_protected_weak_fixed_array(this: *mut Self) -> Handle_ProtectedWeakFixedArray {
        handle_ProtectedWeakFixedArray_LocalIsolate_ptr(
            LocalHeap::empty_protected_weak_fixed_array(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn empty_script(this: *mut Self) -> Handle_Script {
        handle_Script_LocalIsolate_ptr(
            LocalHeap::empty_script(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn empty_trusted_byte_array(this: *mut Self) -> Handle_TrustedByteArray {
        handle_TrustedByteArray_LocalIsolate_ptr(
            LocalHeap::empty_trusted_byte_array(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn empty_trusted_fixed_array(this: *mut Self) -> Handle_TrustedFixedArray {
        handle_TrustedFixedArray_LocalIsolate_ptr(
            LocalHeap::empty_trusted_fixed_array(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn empty_trusted_weak_fixed_array(this: *mut Self) -> Handle_TrustedWeakFixedArray {
        handle_TrustedWeakFixedArray_LocalIsolate_ptr(
            LocalHeap::empty_trusted_weak_fixed_array(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn empty_wasm_dispatch_table(this: *mut Self) -> Handle_WasmDispatchTable {
        handle_WasmDispatchTable_LocalIsolate_ptr(
            LocalHeap::empty_wasm_dispatch_table(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn error_stack_getter_fun_template(this: *mut Self) -> Handle_FunctionTemplateInfo {
        handle_FunctionTemplateInfo_LocalIsolate_ptr(
            LocalHeap::error_stack_getter_fun_template(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn error_stack_setter_fun_template(this: *mut Self) -> Handle_FunctionTemplateInfo {
        handle_FunctionTemplateInfo_LocalIsolate_ptr(
            LocalHeap::error_stack_setter_fun_template(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn feedback_vectors_for_profiling_tools(this: *mut Self) -> Handle_Object {
        handle_Object_LocalIsolate_ptr(
            LocalHeap::feedback_vectors_for_profiling_tools(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn function_length_accessor(this: *mut Self) -> Handle_AccessorInfo {
        handle_AccessorInfo_LocalIsolate_ptr(
            LocalHeap::function_length_accessor(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn function_name_accessor(this: *mut Self) -> Handle_AccessorInfo {
        handle_AccessorInfo_LocalIsolate_ptr(
            LocalHeap::function_name_accessor(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn function_prototype_accessor(this: *mut Self) -> Handle_AccessorInfo {
        handle_AccessorInfo_LocalIsolate_ptr(
            LocalHeap::function_prototype_accessor(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn functions_marked_for_disabled_eager_inlining(this: *mut Self) -> Handle_Object {
        handle_Object_LocalIsolate_ptr(
            LocalHeap::functions_marked_for_disabled_eager_inlining(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn functions_marked_for_manual_optimization(this: *mut Self) -> Handle_Object {
        handle_Object_LocalIsolate_ptr(
            LocalHeap::functions_marked_for_manual_optimization(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn interpreter_entry_return_pc_offset(this: *mut Self) -> Handle_Smi {
        handle_Smi_LocalIsolate_ptr(
            LocalHeap::interpreter_entry_return_pc_offset(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn is_concat_spreadable_protector(this: *mut Self) -> Handle_PropertyCell {
        handle_PropertyCell_LocalIsolate_ptr(
            LocalHeap::is_concat_spreadable_protector(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn js_to_wasm_wrappers(this: *mut Self) -> Handle_ProtectedWeakFixedArray {
        handle_ProtectedWeakFixedArray_LocalIsolate_ptr(
            LocalHeap::js_to_wasm_wrappers(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn last_debugging_id(this: *mut Self) -> Handle_Smi {
        handle_Smi_LocalIsolate_ptr(
            LocalHeap::last_debugging_id(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn last_script_id(this: *mut Self) -> Handle_Smi {
        handle_Smi_LocalIsolate_ptr(
            LocalHeap::last_script_id(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn last_stack_trace_id(this: *mut Self) -> Handle_Smi {
        handle_Smi_LocalIsolate_ptr(
            LocalHeap::last_stack_trace_id(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn lazy_closure_accessor(this: *mut Self) -> Handle_AccessorInfo {
        handle_AccessorInfo_LocalIsolate_ptr(
            LocalHeap::lazy_closure_accessor(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn locals_block_list_cache(this: *mut Self) -> Handle_HeapObject {
        handle_HeapObject_LocalIsolate_ptr(
            LocalHeap::locals_block_list_cache(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn map_iterator_protector(this: *mut Self) -> Handle_PropertyCell {
        handle_PropertyCell_LocalIsolate_ptr(
            LocalHeap::map_iterator_protector(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn materialized_objects(this: *mut Self) -> Handle_FixedArray {
        handle_FixedArray_LocalIsolate_ptr(
            LocalHeap::materialized_objects(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn mega_dom_protector(this: *mut Self) -> Handle_PropertyCell {
        handle_PropertyCell_LocalIsolate_ptr(
            LocalHeap::mega_dom_protector(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn message_listeners(this: *mut Self) -> Handle_ArrayList {
        handle_ArrayList_LocalIsolate_ptr(
            LocalHeap::message_listeners(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn module_namespace_property_accessor(this: *mut Self) -> Handle_AccessorInfo {
        handle_AccessorInfo_LocalIsolate_ptr(
            LocalHeap::module_namespace_property_accessor(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn next_cached_bigint_divisor(this: *mut Self) -> Handle_Object {
        handle_Object_LocalIsolate_ptr(
            LocalHeap::next_cached_bigint_divisor(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn next_template_serial_number(this: *mut Self) -> Handle_Smi {
        handle_Smi_LocalIsolate_ptr(
            LocalHeap::next_template_serial_number(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn no_date_time_configuration_change_protector(this: *mut Self) -> Handle_PropertyCell {
        handle_PropertyCell_LocalIsolate_ptr(
            LocalHeap::no_date_time_configuration_change_protector(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn no_elements_protector(this: *mut Self) -> Handle_PropertyCell {
        handle_PropertyCell_LocalIsolate_ptr(
            LocalHeap::no_elements_protector(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn no_profiling_protector(this: *mut Self) -> Handle_PropertyCell {
        handle_PropertyCell_LocalIsolate_ptr(
            LocalHeap::no_profiling_protector(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn no_undetectable_objects_protector(this: *mut Self) -> Handle_PropertyCell {
        handle_PropertyCell_LocalIsolate_ptr(
            LocalHeap::no_undetectable_objects_protector(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn number_string_not_regexp_like_protector(this: *mut Self) -> Handle_PropertyCell {
        handle_PropertyCell_LocalIsolate_ptr(
            LocalHeap::number_string_not_regexp_like_protector(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn promise_all_resolve_element_closure_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo_LocalIsolate_ptr(
            LocalHeap::promise_all_resolve_element_closure_shared_fun(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn promise_all_settled_reject_element_closure_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo_LocalIsolate_ptr(
            LocalHeap::promise_all_settled_reject_element_closure_shared_fun(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn promise_all_settled_resolve_element_closure_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo_LocalIsolate_ptr(
            LocalHeap::promise_all_settled_resolve_element_closure_shared_fun(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn promise_any_reject_element_closure_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo_LocalIsolate_ptr(
            LocalHeap::promise_any_reject_element_closure_shared_fun(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn promise_capability_default_reject_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo_LocalIsolate_ptr(
            LocalHeap::promise_capability_default_reject_shared_fun(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn promise_capability_default_resolve_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo_LocalIsolate_ptr(
            LocalHeap::promise_capability_default_resolve_shared_fun(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn promise_catch_finally_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo_LocalIsolate_ptr(
            LocalHeap::promise_catch_finally_shared_fun(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn promise_get_capabilities_executor_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo_LocalIsolate_ptr(
            LocalHeap::promise_get_capabilities_executor_shared_fun(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn promise_hook_protector(this: *mut Self) -> Handle_PropertyCell {
        handle_PropertyCell_LocalIsolate_ptr(
            LocalHeap::promise_hook_protector(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn promise_resolve_protector(this: *mut Self) -> Handle_PropertyCell {
        handle_PropertyCell_LocalIsolate_ptr(
            LocalHeap::promise_resolve_protector(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn promise_species_protector(this: *mut Self) -> Handle_PropertyCell {
        handle_PropertyCell_LocalIsolate_ptr(
            LocalHeap::promise_species_protector(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn promise_then_finally_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo_LocalIsolate_ptr(
            LocalHeap::promise_then_finally_shared_fun(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn promise_then_protector(this: *mut Self) -> Handle_PropertyCell {
        handle_PropertyCell_LocalIsolate_ptr(
            LocalHeap::promise_then_protector(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn promise_thrower_finally_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo_LocalIsolate_ptr(
            LocalHeap::promise_thrower_finally_shared_fun(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn promise_value_thunk_finally_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo_LocalIsolate_ptr(
            LocalHeap::promise_value_thunk_finally_shared_fun(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn proxy_revoke_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo_LocalIsolate_ptr(
            LocalHeap::proxy_revoke_shared_fun(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn public_symbol_table(this: *mut Self) -> Handle_RegisteredSymbolTable {
        handle_RegisteredSymbolTable_LocalIsolate_ptr(
            LocalHeap::public_symbol_table(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn regexp_match_global_atom_cache(this: *mut Self) -> Handle_FixedArray {
        handle_FixedArray_LocalIsolate_ptr(
            LocalHeap::regexp_match_global_atom_cache(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn regexp_multiple_cache(this: *mut Self) -> Handle_FixedArray {
        handle_FixedArray_LocalIsolate_ptr(
            LocalHeap::regexp_multiple_cache(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn regexp_species_protector(this: *mut Self) -> Handle_PropertyCell {
        handle_PropertyCell_LocalIsolate_ptr(
            LocalHeap::regexp_species_protector(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn regexp_split_cache(this: *mut Self) -> Handle_FixedArray {
        handle_FixedArray_LocalIsolate_ptr(
            LocalHeap::regexp_split_cache(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn script_list(this: *mut Self) -> Handle_WeakArrayList {
        handle_WeakArrayList_LocalIsolate_ptr(
            LocalHeap::script_list(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn serialized_global_proxy_sizes(this: *mut Self) -> Handle_FixedArray {
        handle_FixedArray_LocalIsolate_ptr(
            LocalHeap::serialized_global_proxy_sizes(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn serialized_objects(this: *mut Self) -> Handle_HeapObject {
        handle_HeapObject_LocalIsolate_ptr(
            LocalHeap::serialized_objects(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn set_iterator_protector(this: *mut Self) -> Handle_PropertyCell {
        handle_PropertyCell_LocalIsolate_ptr(
            LocalHeap::set_iterator_protector(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn shadow_realm_import_value_fulfilled_shared_fun(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo_LocalIsolate_ptr(
            LocalHeap::shadow_realm_import_value_fulfilled_shared_fun(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn shared_wasm_memories(this: *mut Self) -> Handle_WeakArrayList {
        handle_WeakArrayList_LocalIsolate_ptr(
            LocalHeap::shared_wasm_memories(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn smi_string_cache(this: *mut Self) -> Handle_SmiStringCache {
        handle_SmiStringCache_LocalIsolate_ptr(
            LocalHeap::smi_string_cache(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn source_text_module_execute_async_module_fulfilled_sfi(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo_LocalIsolate_ptr(
            LocalHeap::source_text_module_execute_async_module_fulfilled_sfi(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn source_text_module_execute_async_module_rejected_sfi(this: *mut Self) -> Handle_SharedFunctionInfo {
        handle_SharedFunctionInfo_LocalIsolate_ptr(
            LocalHeap::source_text_module_execute_async_module_rejected_sfi(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn string_iterator_protector(this: *mut Self) -> Handle_PropertyCell {
        handle_PropertyCell_LocalIsolate_ptr(
            LocalHeap::string_iterator_protector(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn string_length_accessor(this: *mut Self) -> Handle_AccessorInfo {
        handle_AccessorInfo_LocalIsolate_ptr(
            LocalHeap::string_length_accessor(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn string_length_protector(this: *mut Self) -> Handle_PropertyCell {
        handle_PropertyCell_LocalIsolate_ptr(
            LocalHeap::string_length_protector(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn string_split_cache(this: *mut Self) -> Handle_FixedArray {
        handle_FixedArray_LocalIsolate_ptr(
            LocalHeap::string_split_cache(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn string_wrapper_to_primitive_protector(this: *mut Self) -> Handle_PropertyCell {
        handle_PropertyCell_LocalIsolate_ptr(
            LocalHeap::string_wrapper_to_primitive_protector(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn typed_array_species_protector(this: *mut Self) -> Handle_PropertyCell {
        handle_PropertyCell_LocalIsolate_ptr(
            LocalHeap::typed_array_species_protector(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn value_unavailable_accessor(this: *mut Self) -> Handle_AccessorInfo {
        handle_AccessorInfo_LocalIsolate_ptr(
            LocalHeap::value_unavailable_accessor(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn wasm_canonical_rtts(this: *mut Self) -> Handle_WeakFixedArray {
        handle_WeakFixedArray_LocalIsolate_ptr(
            LocalHeap::wasm_canonical_rtts(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn wasm_shared_canonical_rtts(this: *mut Self) -> Handle_WeakFixedArray {
        handle_WeakFixedArray_LocalIsolate_ptr(
            LocalHeap::wasm_shared_canonical_rtts(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn weak_refs_keep_during_job(this: *mut Self) -> Handle_HeapObject {
        handle_HeapObject_LocalIsolate_ptr(
            LocalHeap::weak_refs_keep_during_job(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn wrapped_function_length_accessor(this: *mut Self) -> Handle_AccessorInfo {
        handle_AccessorInfo_LocalIsolate_ptr(
            LocalHeap::wrapped_function_length_accessor(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }

    #[inline]
    pub unsafe fn wrapped_function_name_accessor(this: *mut Self) -> Handle_AccessorInfo {
        handle_AccessorInfo_LocalIsolate_ptr(
            LocalHeap::wrapped_function_name_accessor(LocalIsolate::heap(Self::isolate(this))),
            Self::isolate(this),
        )
    }
}

impl FactoryBase_Factory {
    #[inline]
    pub unsafe fn ToBoolean(this: *mut Self, value: bool) -> Handle_Boolean {
        if value {
            Cast_Boolean_True_Handle(Self::true_value(Self::impl_(this) as *mut Self), SourceLocation::CurrentIfDebug())
        } else {
            Cast_Boolean_False_Handle(
                Self::false_value(Self::impl_(this) as *mut Self),
                SourceLocation::CurrentIfDebug(),
            )
        }
    }
}

impl FactoryBase_LocalFactory {
    #[inline]
    pub unsafe fn ToBoolean(this: *mut Self, value: bool) -> Handle_Boolean {
        if value {
            Cast_Boolean_True_Handle(Self::true_value(Self::impl_(this) as *mut Self), SourceLocation::CurrentIfDebug())
        } else {
            Cast_Boolean_False_Handle(
                Self::false_value(Self::impl_(this) as *mut Self),
                SourceLocation::CurrentIfDebug(),
            )
        }
    }
}

pub unsafe fn UnwrapAllocationArg_bool_ref(arg: *mut bool) -> *mut bool { arg }

pub unsafe fn UnwrapAllocationArg_CanonicalSig_ptr_ref(arg: *mut *const CanonicalSig) -> *mut *const CanonicalSig {
    arg
}

pub unsafe fn UnwrapAllocationArg_i32_ref(arg: *mut i32) -> *mut i32 { arg }

pub unsafe fn UnwrapAllocationArg_i32(arg: *mut i32) -> *mut i32 { arg }

pub unsafe fn UnwrapAllocationArg_u32(arg: *mut u32) -> *mut u32 { arg }

pub unsafe fn UnwrapAllocationArg_ModuleImportPhase_ref(arg: *mut ModuleImportPhase) -> *mut ModuleImportPhase { arg }

pub unsafe fn UnwrapAllocationArg_RelaxedStoreTag_ref(arg: *mut RelaxedStoreTag) -> *mut RelaxedStoreTag { arg }

pub unsafe fn UnwrapAllocationArg_DirectHandle_ByteArray_ref(arg: DirectHandle_ByteArray) -> Tagged_ByteArray {
    arg.op_deref()
}

pub unsafe fn UnwrapAllocationArg_397a(arg: DirectHandle_ClosureFeedbackCellArray) -> Tagged_ClosureFeedbackCellArray {
    arg.op_deref()
}

pub unsafe fn UnwrapAllocationArg_DirectHandle_Context_ref(arg: DirectHandle_Context) -> Tagged_Context {
    arg.op_deref()
}

pub unsafe fn UnwrapAllocationArg_DirectHandle_FixedArray_ref(arg: DirectHandle_FixedArray) -> Tagged_FixedArray {
    arg.op_deref()
}

pub unsafe fn UnwrapAllocationArg_DirectHandle_FixedArrayBase_ref(
    arg: DirectHandle_FixedArrayBase,
) -> Tagged_FixedArrayBase {
    arg.op_deref()
}

pub unsafe fn UnwrapAllocationArg_DirectHandle_Foreign_ref(arg: DirectHandle_Foreign) -> Tagged_Foreign {
    arg.op_deref()
}

pub unsafe fn UnwrapAllocationArg_DirectHandle_JSFunction_ref(arg: DirectHandle_JSFunction) -> Tagged_JSFunction {
    arg.op_deref()
}

pub unsafe fn UnwrapAllocationArg_DirectHandle_JSPromise_ref(arg: DirectHandle_JSPromise) -> Tagged_JSPromise {
    arg.op_deref()
}

pub unsafe fn UnwrapAllocationArg_DirectHandle_JSReceiver_ref(arg: DirectHandle_JSReceiver) -> Tagged_JSReceiver {
    arg.op_deref()
}

pub unsafe fn UnwrapAllocationArg_DirectHandle_Map_ref(arg: DirectHandle_Map) -> Tagged_Map { arg.op_deref() }

pub unsafe fn UnwrapAllocationArg_DirectHandle_NativeContext_ref(
    arg: DirectHandle_NativeContext,
) -> Tagged_NativeContext {
    arg.op_deref()
}

pub unsafe fn UnwrapAllocationArg_DirectHandle_Object_ref(arg: DirectHandle_Object) -> Tagged_Object { arg.op_deref() }

pub unsafe fn UnwrapAllocationArg_91bc(
    arg: DirectHandle_ObjectBoilerplateDescription,
) -> Tagged_ObjectBoilerplateDescription {
    arg.op_deref()
}

pub unsafe fn UnwrapAllocationArg_DirectHandle_RegExpData_ref(arg: DirectHandle_RegExpData) -> Tagged_RegExpData {
    arg.op_deref()
}

pub unsafe fn UnwrapAllocationArg_DirectHandle_Script_ref(arg: DirectHandle_Script) -> Tagged_Script { arg.op_deref() }

pub unsafe fn UnwrapAllocationArg_a945(arg: DirectHandle_SharedFunctionInfo) -> Tagged_SharedFunctionInfo {
    arg.op_deref()
}

pub unsafe fn UnwrapAllocationArg_DirectHandle_StackTraceInfo_ref(
    arg: DirectHandle_StackTraceInfo,
) -> Tagged_StackTraceInfo {
    arg.op_deref()
}

pub unsafe fn UnwrapAllocationArg_DirectHandle_String__ref(arg: DirectHandle_String_) -> Tagged_String_ {
    arg.op_deref()
}

pub unsafe fn UnwrapAllocationArg_c4e7(arg: DirectHandle_1ba2) -> internal_Tagged_f805_8f805 { arg.op_deref() }

pub unsafe fn UnwrapAllocationArg_cabd(
    arg: DirectHandle_Union_SharedFunctionInfo_Script,
) -> Tagged_Union_SharedFunctionInfo_Script {
    arg.op_deref()
}

pub unsafe fn UnwrapAllocationArg_d6b3(arg: DirectHandle_f31b) -> internal_Tagged_f805_ef805 { arg.op_deref() }

pub unsafe fn UnwrapAllocationArg_DirectHandle_JSAny_ref(arg: DirectHandle_JSAny) -> Tagged_JSAny { arg.op_deref() }

pub unsafe fn UnwrapAllocationArg_b7cc(arg: DirectHandle_Union_Smi_JSFunction) -> Tagged_Union_Smi_JSFunction {
    arg.op_deref()
}

pub unsafe fn UnwrapAllocationArg_e93a(arg: DirectHandle_Union_String__Undefined) -> Tagged_Union_String__Undefined {
    arg.op_deref()
}

pub unsafe fn UnwrapAllocationArg_ce97(arg: DirectHandle_acfd) -> Tagged_8a87 { arg.op_deref() }

pub unsafe fn UnwrapAllocationArg_d757(arg: DirectHandle_WasmInternalFunction) -> Tagged_WasmInternalFunction {
    arg.op_deref()
}

pub unsafe fn UnwrapAllocationArg_ElementsKind_ref(arg: *mut ElementsKind) -> *mut ElementsKind { arg }

pub unsafe fn UnwrapAllocationArg_Handle_FixedArray(arg: Handle_FixedArray) -> Tagged_FixedArray { arg.op_deref() }

pub unsafe fn UnwrapAllocationArg_Handle_NumberDictionary(arg: Handle_NumberDictionary) -> Tagged_NumberDictionary {
    arg.op_deref()
}

pub unsafe fn UnwrapAllocationArg_Handle_Object(arg: Handle_Object) -> Tagged_Object { arg.op_deref() }

pub unsafe fn UnwrapAllocationArg_Isolate_ptr(arg: *mut *mut Isolate) -> *mut *mut Isolate { arg }

pub unsafe fn UnwrapAllocationArg_LocalIsolate_ptr(arg: *mut *mut LocalIsolate) -> *mut *mut LocalIsolate { arg }

pub unsafe fn UnwrapAllocationArg_Tagged_ReadOnly_Map(arg: *mut Tagged_ReadOnly_Map) -> *mut Tagged_ReadOnly_Map { arg }

pub unsafe fn UnwrapAllocationArg_Tagged_Smi_ref(arg: *mut Tagged_Smi) -> *mut Tagged_Smi { arg }

pub unsafe fn UnwrapAllocationArg_WasmCodePointer_ref(arg: *mut WasmCodePointer) -> *mut WasmCodePointer { arg }

impl FactoryBase_Factory {
    #[inline]
    pub unsafe fn New_AccessCheckInfo(this: *mut Self, allocation: AllocationType) -> DirectHandle_AccessCheckInfo {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<AccessCheckInfo>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut AccessCheckInfo =
            HeapObject::op_new(size_of::<AccessCheckInfo>(), &raw const witness) as *mut AccessCheckInfo;
        AccessCheckInfo::ctor(result, &raw const witness);
        direct_handle_AccessCheckInfo(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_AccessorPair(this: *mut Self, allocation: AllocationType) -> DirectHandle_AccessorPair {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<AccessorPair>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut AccessorPair =
            HeapObject::op_new(size_of::<AccessorPair>(), &raw const witness) as *mut AccessorPair;
        AccessorPair::ctor(result, &raw const witness);
        direct_handle_AccessorPair(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_AliasedArgumentsEntry_i32_ref(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut i32,
    ) -> DirectHandle_AliasedArgumentsEntry {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<AliasedArgumentsEntry>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut AliasedArgumentsEntry =
            HeapObject::op_new(size_of::<AliasedArgumentsEntry>(), &raw const witness) as *mut AliasedArgumentsEntry;
        AliasedArgumentsEntry::ctor(result, &raw const witness, *UnwrapAllocationArg_i32_ref(args));
        direct_handle_AliasedArgumentsEntry(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_800d(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut ElementsKind,
        args_3: *mut DirectHandle_FixedArrayBase,
    ) -> DirectHandle_ArrayBoilerplateDescription {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<ArrayBoilerplateDescription>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut ArrayBoilerplateDescription =
            HeapObject::op_new(size_of::<ArrayBoilerplateDescription>(), &raw const witness)
                as *mut ArrayBoilerplateDescription;
        ArrayBoilerplateDescription::ctor(
            result,
            &raw const witness,
            *UnwrapAllocationArg_ElementsKind_ref(args),
            UnwrapAllocationArg_DirectHandle_FixedArrayBase_ref(*args_3),
        );
        direct_handle_ArrayBoilerplateDescription(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_BreakPoint_9701(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut i32,
        args_3: *mut DirectHandle_String_,
    ) -> DirectHandle_BreakPoint {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<BreakPoint>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut BreakPoint =
            HeapObject::op_new(size_of::<BreakPoint>(), &raw const witness) as *mut BreakPoint;
        BreakPoint::ctor(
            result,
            &raw const witness,
            *UnwrapAllocationArg_i32_ref(args),
            UnwrapAllocationArg_DirectHandle_String__ref(*args_3),
        );
        direct_handle_BreakPoint(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_BreakPointInfo_i32_ref(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut i32,
    ) -> DirectHandle_BreakPointInfo {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<BreakPointInfo>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut BreakPointInfo =
            HeapObject::op_new(size_of::<BreakPointInfo>(), &raw const witness) as *mut BreakPointInfo;
        BreakPointInfo::ctor(result, &raw const witness, *UnwrapAllocationArg_i32_ref(args));
        direct_handle_BreakPointInfo(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_BytecodeWrapper(this: *mut Self, allocation: AllocationType) -> DirectHandle_BytecodeWrapper {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<BytecodeWrapper>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut BytecodeWrapper =
            HeapObject::op_new(size_of::<BytecodeWrapper>(), &raw const witness) as *mut BytecodeWrapper;
        BytecodeWrapper::ctor(result, &raw const witness);
        direct_handle_BytecodeWrapper(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_CallSiteInfo_30fb(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut DirectHandle_JSAny,
        args_3: *mut DirectHandle_Union_Smi_JSFunction,
        args_4: *mut DirectHandle_1ba2,
        args_5: *mut i32,
        args_6: *mut i32,
    ) -> DirectHandle_CallSiteInfo {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<CallSiteInfo>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut CallSiteInfo =
            HeapObject::op_new(size_of::<CallSiteInfo>(), &raw const witness) as *mut CallSiteInfo;
        CallSiteInfo::ctor(
            result,
            &raw const witness,
            UnwrapAllocationArg_DirectHandle_JSAny_ref(*args),
            Tagged_Union_JSFunction_Smi::new_Union_Smi_JSFunction(UnwrapAllocationArg_b7cc(*args_3)),
            UnwrapAllocationArg_c4e7(*args_4),
            *UnwrapAllocationArg_i32_ref(args_5),
            *UnwrapAllocationArg_i32_ref(args_6),
        );
        direct_handle_CallSiteInfo(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_CallableTask_8ca6(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut DirectHandle_JSReceiver,
        args_3: *mut DirectHandle_NativeContext,
        args_4: *mut Handle_Object,
    ) -> DirectHandle_CallableTask {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<CallableTask>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut CallableTask =
            HeapObject::op_new(size_of::<CallableTask>(), &raw const witness) as *mut CallableTask;
        CallableTask::ctor(
            result,
            &raw const witness,
            UnwrapAllocationArg_DirectHandle_JSReceiver_ref(*args),
            UnwrapAllocationArg_DirectHandle_NativeContext_ref(*args_3),
            UnwrapAllocationArg_Handle_Object(*args_4),
        );
        direct_handle_CallableTask(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_CallbackTask_d830(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut DirectHandle_Foreign,
        args_3: *mut DirectHandle_Object,
        args_4: *mut Handle_Object,
    ) -> DirectHandle_CallbackTask {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<CallbackTask>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut CallbackTask =
            HeapObject::op_new(size_of::<CallbackTask>(), &raw const witness) as *mut CallbackTask;
        CallbackTask::ctor(
            result,
            &raw const witness,
            UnwrapAllocationArg_DirectHandle_Foreign_ref(*args),
            UnwrapAllocationArg_DirectHandle_Object_ref(*args_3),
            UnwrapAllocationArg_Handle_Object(*args_4),
        );
        direct_handle_CallbackTask(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_Cell_Tagged_Smi_ref(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut Tagged_Smi,
    ) -> DirectHandle_Cell {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<Cell>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut Cell = HeapObject::op_new(size_of::<Cell>(), &raw const witness) as *mut Cell;
        Cell::ctor_Tagged_Smi(result, &raw const witness, *UnwrapAllocationArg_Tagged_Smi_ref(args));
        direct_handle_Cell(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_Cell(this: *mut Self, allocation: AllocationType) -> DirectHandle_Cell {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<Cell>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut Cell = HeapObject::op_new(size_of::<Cell>(), &raw const witness) as *mut Cell;
        Cell::ctor(result, &raw const witness);
        direct_handle_Cell(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_ClassBoilerplate_0003(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut i32,
        args_3: *mut Handle_Object,
        args_4: *mut Handle_NumberDictionary,
        args_5: *mut Handle_FixedArray,
        args_6: *mut Handle_Object,
        args_7: *mut Handle_NumberDictionary,
        args_8: *mut Handle_FixedArray,
    ) -> DirectHandle_ClassBoilerplate {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<ClassBoilerplate>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut ClassBoilerplate =
            HeapObject::op_new(size_of::<ClassBoilerplate>(), &raw const witness) as *mut ClassBoilerplate;
        ClassBoilerplate::ctor(
            result,
            &raw const witness,
            *UnwrapAllocationArg_i32_ref(args),
            UnwrapAllocationArg_Handle_Object(*args_3),
            Tagged_Object::new_TaggedImpl_1_usize(UnwrapAllocationArg_Handle_NumberDictionary(*args_4).base.base),
            UnwrapAllocationArg_Handle_FixedArray(*args_5),
            UnwrapAllocationArg_Handle_Object(*args_6),
            Tagged_Object::new_TaggedImpl_1_usize(UnwrapAllocationArg_Handle_NumberDictionary(*args_7).base.base),
            UnwrapAllocationArg_Handle_FixedArray(*args_8),
        );
        direct_handle_ClassBoilerplate(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_ClassPositions_i32_ref_i32_ref(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut i32,
        args_3: *mut i32,
    ) -> DirectHandle_ClassPositions {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<ClassPositions>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut ClassPositions =
            HeapObject::op_new(size_of::<ClassPositions>(), &raw const witness) as *mut ClassPositions;
        ClassPositions::ctor(
            result,
            &raw const witness,
            *UnwrapAllocationArg_i32_ref(args),
            *UnwrapAllocationArg_i32_ref(args_3),
        );
        direct_handle_ClassPositions(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_CodeWrapper(this: *mut Self, allocation: AllocationType) -> DirectHandle_CodeWrapper {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<CodeWrapper>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut CodeWrapper =
            HeapObject::op_new(size_of::<CodeWrapper>(), &raw const witness) as *mut CodeWrapper;
        CodeWrapper::ctor(result, &raw const witness);
        direct_handle_CodeWrapper(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_815f(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut DirectHandle_ByteArray,
        args_3: *mut DirectHandle_FixedArray,
    ) -> DirectHandle_DebugScriptScopeInfo {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<DebugScriptScopeInfo>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut DebugScriptScopeInfo =
            HeapObject::op_new(size_of::<DebugScriptScopeInfo>(), &raw const witness) as *mut DebugScriptScopeInfo;
        DebugScriptScopeInfo::ctor(
            result,
            &raw const witness,
            UnwrapAllocationArg_DirectHandle_ByteArray_ref(*args),
            UnwrapAllocationArg_DirectHandle_FixedArray_ref(*args_3),
        );
        direct_handle_DebugScriptScopeInfo(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_EnumCache_a3ab(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut DirectHandle_FixedArray,
        args_3: *mut DirectHandle_FixedArray,
    ) -> DirectHandle_EnumCache {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<EnumCache>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut EnumCache = HeapObject::op_new(size_of::<EnumCache>(), &raw const witness) as *mut EnumCache;
        EnumCache::ctor(
            result,
            &raw const witness,
            UnwrapAllocationArg_DirectHandle_FixedArray_ref(*args),
            UnwrapAllocationArg_DirectHandle_FixedArray_ref(*args_3),
        );
        direct_handle_EnumCache(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_ErrorStackData_d6a4(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut DirectHandle_f31b,
        args_3: *mut DirectHandle_StackTraceInfo,
    ) -> DirectHandle_ErrorStackData {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<ErrorStackData>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut ErrorStackData =
            HeapObject::op_new(size_of::<ErrorStackData>(), &raw const witness) as *mut ErrorStackData;
        ErrorStackData::ctor(
            result,
            &raw const witness,
            Tagged_4e56::new_6c76(UnwrapAllocationArg_d6b3(*args)),
            UnwrapAllocationArg_DirectHandle_StackTraceInfo_ref(*args_3),
        );
        direct_handle_ErrorStackData(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_FeedbackCell_e6af(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut Tagged_ReadOnly_Map,
        args_3: *mut DirectHandle_ClosureFeedbackCellArray,
    ) -> DirectHandle_FeedbackCell {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<FeedbackCell>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut FeedbackCell =
            HeapObject::op_new(size_of::<FeedbackCell>(), &raw const witness) as *mut FeedbackCell;
        FeedbackCell::ctor_Tagged_ClosureFeedbackCellArray(
            result,
            &raw const witness,
            *UnwrapAllocationArg_Tagged_ReadOnly_Map(args),
            UnwrapAllocationArg_397a(*args_3),
        );
        direct_handle_FeedbackCell(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_FeedbackCell_Tagged_ReadOnly_Map(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut Tagged_ReadOnly_Map,
    ) -> DirectHandle_FeedbackCell {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<FeedbackCell>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut FeedbackCell =
            HeapObject::op_new(size_of::<FeedbackCell>(), &raw const witness) as *mut FeedbackCell;
        FeedbackCell::ctor(result, &raw const witness, *UnwrapAllocationArg_Tagged_ReadOnly_Map(args));
        direct_handle_FeedbackCell(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_4b22(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut DirectHandle_Map,
        args_3: *mut DirectHandle_FixedArray,
        args_4: *mut Tagged_Smi,
        args_5: *mut Tagged_Smi,
    ) -> DirectHandle_ForInEnumeratorHolder {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<ForInEnumeratorHolder>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut ForInEnumeratorHolder =
            HeapObject::op_new(size_of::<ForInEnumeratorHolder>(), &raw const witness) as *mut ForInEnumeratorHolder;
        ForInEnumeratorHolder::ctor(
            result,
            &raw const witness,
            UnwrapAllocationArg_DirectHandle_Map_ref(*args),
            UnwrapAllocationArg_DirectHandle_FixedArray_ref(*args_3),
            *UnwrapAllocationArg_Tagged_Smi_ref(args_4),
            *UnwrapAllocationArg_Tagged_Smi_ref(args_5),
        );
        direct_handle_ForInEnumeratorHolder(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_FunctionTemplateRareData(
        this: *mut Self,
        allocation: AllocationType,
    ) -> DirectHandle_FunctionTemplateRareData {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<FunctionTemplateRareData>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut FunctionTemplateRareData =
            HeapObject::op_new(size_of::<FunctionTemplateRareData>(), &raw const witness)
                as *mut FunctionTemplateRareData;
        FunctionTemplateRareData::ctor(result, &raw const witness);
        direct_handle_FunctionTemplateRareData(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_ModuleRequest_d47a(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut DirectHandle_String_,
        args_3: *mut ModuleImportPhase,
        args_4: *mut DirectHandle_FixedArray,
        args_5: *mut i32,
    ) -> DirectHandle_ModuleRequest {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<ModuleRequest>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut ModuleRequest =
            HeapObject::op_new(size_of::<ModuleRequest>(), &raw const witness) as *mut ModuleRequest;
        ModuleRequest::ctor(
            result,
            &raw const witness,
            UnwrapAllocationArg_DirectHandle_String__ref(*args),
            *UnwrapAllocationArg_ModuleImportPhase_ref(args_3),
            UnwrapAllocationArg_DirectHandle_FixedArray_ref(*args_4),
            *UnwrapAllocationArg_i32_ref(args_5),
        );
        direct_handle_ModuleRequest(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_d6e5(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut DirectHandle_JSPromise,
        args_3: *mut DirectHandle_JSFunction,
        args_4: *mut DirectHandle_JSFunction,
    ) -> DirectHandle_PromiseCapability {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<PromiseCapability>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut PromiseCapability =
            HeapObject::op_new(size_of::<PromiseCapability>(), &raw const witness) as *mut PromiseCapability;
        PromiseCapability::ctor(
            result,
            &raw const witness,
            Tagged_Union_JSReceiver_Undefined::new_JSPromise(UnwrapAllocationArg_DirectHandle_JSPromise_ref(*args)),
            Tagged_JSAny::new_JSFunction(UnwrapAllocationArg_DirectHandle_JSFunction_ref(*args_3)),
            Tagged_JSAny::new_JSFunction(UnwrapAllocationArg_DirectHandle_JSFunction_ref(*args_4)),
        );
        direct_handle_PromiseCapability(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_55e6(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut DirectHandle_JSPromise,
        args_3: *mut DirectHandle_JSReceiver,
        args_4: *mut DirectHandle_JSReceiver,
        args_5: *mut DirectHandle_Context,
        args_6: *mut Handle_Object,
    ) -> DirectHandle_PromiseResolveThenableJobTask {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<PromiseResolveThenableJobTask>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut PromiseResolveThenableJobTask =
            HeapObject::op_new(size_of::<PromiseResolveThenableJobTask>(), &raw const witness)
                as *mut PromiseResolveThenableJobTask;
        PromiseResolveThenableJobTask::ctor(
            result,
            &raw const witness,
            UnwrapAllocationArg_DirectHandle_JSPromise_ref(*args),
            UnwrapAllocationArg_DirectHandle_JSReceiver_ref(*args_3),
            UnwrapAllocationArg_DirectHandle_JSReceiver_ref(*args_4),
            UnwrapAllocationArg_DirectHandle_Context_ref(*args_5),
            UnwrapAllocationArg_Handle_Object(*args_6),
        );
        direct_handle_PromiseResolveThenableJobTask(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_PropertyDescriptorObject(
        this: *mut Self,
        allocation: AllocationType,
    ) -> DirectHandle_PropertyDescriptorObject {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<PropertyDescriptorObject>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut PropertyDescriptorObject =
            HeapObject::op_new(size_of::<PropertyDescriptorObject>(), &raw const witness)
                as *mut PropertyDescriptorObject;
        PropertyDescriptorObject::ctor(result, &raw const witness);
        direct_handle_PropertyDescriptorObject(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_PrototypeInfo(this: *mut Self, allocation: AllocationType) -> DirectHandle_PrototypeInfo {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<PrototypeInfo>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut PrototypeInfo =
            HeapObject::op_new(size_of::<PrototypeInfo>(), &raw const witness) as *mut PrototypeInfo;
        PrototypeInfo::ctor(result, &raw const witness);
        direct_handle_PrototypeInfo(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_7b63(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut DirectHandle_ObjectBoilerplateDescription,
        args_3: *mut DirectHandle_ClosureFeedbackCellArray,
        args_4: *mut DirectHandle_Context,
    ) -> DirectHandle_PrototypeSharedClosureInfo {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<PrototypeSharedClosureInfo>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut PrototypeSharedClosureInfo =
            HeapObject::op_new(size_of::<PrototypeSharedClosureInfo>(), &raw const witness)
                as *mut PrototypeSharedClosureInfo;
        PrototypeSharedClosureInfo::ctor(
            result,
            &raw const witness,
            UnwrapAllocationArg_91bc(*args),
            UnwrapAllocationArg_397a(*args_3),
            UnwrapAllocationArg_DirectHandle_Context_ref(*args_4),
        );
        direct_handle_PrototypeSharedClosureInfo(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_b5b3(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut DirectHandle_RegExpData,
        args_3: *mut Tagged_Smi,
    ) -> DirectHandle_RegExpBoilerplateDescription {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<RegExpBoilerplateDescription>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut RegExpBoilerplateDescription =
            HeapObject::op_new(size_of::<RegExpBoilerplateDescription>(), &raw const witness)
                as *mut RegExpBoilerplateDescription;
        RegExpBoilerplateDescription::ctor(
            result,
            &raw const witness,
            UnwrapAllocationArg_DirectHandle_RegExpData_ref(*args),
            *UnwrapAllocationArg_Tagged_Smi_ref(args_3),
        );
        direct_handle_RegExpBoilerplateDescription(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_RegExpDataWrapper(this: *mut Self, allocation: AllocationType) -> DirectHandle_RegExpDataWrapper {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<RegExpDataWrapper>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut RegExpDataWrapper =
            HeapObject::op_new(size_of::<RegExpDataWrapper>(), &raw const witness) as *mut RegExpDataWrapper;
        RegExpDataWrapper::ctor(result, &raw const witness);
        direct_handle_RegExpDataWrapper(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_Script_c591(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut DirectHandle_Script,
        args_3: *mut DirectHandle_String_,
        args_4: *mut i32,
    ) -> DirectHandle_Script {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<Script>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut Script = HeapObject::op_new(size_of::<Script>(), &raw const witness) as *mut Script;
        Script::ctor_Tagged_Script(
            result,
            &raw const witness,
            UnwrapAllocationArg_DirectHandle_Script_ref(*args),
            UnwrapAllocationArg_DirectHandle_String__ref(*args_3),
            *UnwrapAllocationArg_i32_ref(args_4),
        );
        direct_handle_Script(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_Script_beed(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut DirectHandle_Union_String__Undefined,
        args_3: *mut i32,
    ) -> DirectHandle_Script {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<Script>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut Script = HeapObject::op_new(size_of::<Script>(), &raw const witness) as *mut Script;
        Script::ctor(result, &raw const witness, UnwrapAllocationArg_e93a(*args), *UnwrapAllocationArg_i32_ref(args_3));
        direct_handle_Script(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_SharedFunctionInfo_u32(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut u32,
    ) -> DirectHandle_SharedFunctionInfo {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<SharedFunctionInfo>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut SharedFunctionInfo =
            HeapObject::op_new(size_of::<SharedFunctionInfo>(), &raw const witness) as *mut SharedFunctionInfo;
        SharedFunctionInfo::ctor(result, &raw const witness, *UnwrapAllocationArg_u32(args) as i32);
        direct_handle_SharedFunctionInfo(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_b7cf(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut DirectHandle_SharedFunctionInfo,
        args_3: *mut *mut Isolate,
    ) -> DirectHandle_SharedFunctionInfo {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<SharedFunctionInfo>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut SharedFunctionInfo =
            HeapObject::op_new(size_of::<SharedFunctionInfo>(), &raw const witness) as *mut SharedFunctionInfo;
        SharedFunctionInfo::ctor_Tagged_SharedFunctionInfo(
            result,
            &raw const witness,
            UnwrapAllocationArg_a945(*args),
            IsolateForSandbox::new_Isolate(*UnwrapAllocationArg_Isolate_ptr(args_3)),
        );
        direct_handle_SharedFunctionInfo(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_8290(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut DirectHandle_Union_String__Undefined,
        args_3: *mut DirectHandle_Union_String__Undefined,
        args_4: *mut DirectHandle_Union_String__Undefined,
        args_5: *mut i32,
        args_6: *mut i32,
        args_7: *mut i32,
        args_8: *mut i32,
    ) -> DirectHandle_SourceTextModuleInfoEntry {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<SourceTextModuleInfoEntry>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut SourceTextModuleInfoEntry =
            HeapObject::op_new(size_of::<SourceTextModuleInfoEntry>(), &raw const witness)
                as *mut SourceTextModuleInfoEntry;
        SourceTextModuleInfoEntry::ctor(
            result,
            &raw const witness,
            UnwrapAllocationArg_e93a(*args),
            UnwrapAllocationArg_e93a(*args_3),
            UnwrapAllocationArg_e93a(*args_4),
            *UnwrapAllocationArg_i32_ref(args_5),
            *UnwrapAllocationArg_i32_ref(args_6),
            *UnwrapAllocationArg_i32_ref(args_7),
            *UnwrapAllocationArg_i32_ref(args_8),
        );
        direct_handle_SourceTextModuleInfoEntry(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_StackFrameInfo_40e4(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut DirectHandle_Union_SharedFunctionInfo_Script,
        args_3: *mut i32,
        args_4: *mut DirectHandle_String_,
        args_5: *mut bool,
    ) -> DirectHandle_StackFrameInfo {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<StackFrameInfo>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut StackFrameInfo =
            HeapObject::op_new(size_of::<StackFrameInfo>(), &raw const witness) as *mut StackFrameInfo;
        StackFrameInfo::ctor(
            result,
            &raw const witness,
            UnwrapAllocationArg_cabd(*args),
            *UnwrapAllocationArg_i32_ref(args_3),
            UnwrapAllocationArg_DirectHandle_String__ref(*args_4),
            *UnwrapAllocationArg_bool_ref(args_5),
        );
        direct_handle_StackFrameInfo(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_StackTraceInfo_32c8(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut i32,
        args_3: *mut DirectHandle_FixedArray,
    ) -> DirectHandle_StackTraceInfo {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<StackTraceInfo>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut StackTraceInfo =
            HeapObject::op_new(size_of::<StackTraceInfo>(), &raw const witness) as *mut StackTraceInfo;
        StackTraceInfo::ctor(
            result,
            &raw const witness,
            *UnwrapAllocationArg_i32(args),
            UnwrapAllocationArg_DirectHandle_FixedArray_ref(*args_3),
        );
        direct_handle_StackTraceInfo(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_34fd(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut DirectHandle_FixedArray,
        args_3: *mut DirectHandle_FixedArray,
    ) -> DirectHandle_TemplateObjectDescription {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<TemplateObjectDescription>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut TemplateObjectDescription =
            HeapObject::op_new(size_of::<TemplateObjectDescription>(), &raw const witness)
                as *mut TemplateObjectDescription;
        TemplateObjectDescription::ctor(
            result,
            &raw const witness,
            UnwrapAllocationArg_DirectHandle_FixedArray_ref(*args),
            UnwrapAllocationArg_DirectHandle_FixedArray_ref(*args_3),
        );
        direct_handle_TemplateObjectDescription(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_Tuple2_a731(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut DirectHandle_Object,
        args_3: *mut DirectHandle_Object,
        args_4: *mut RelaxedStoreTag,
    ) -> DirectHandle_Tuple2 {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<Tuple2>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut Tuple2 = HeapObject::op_new(size_of::<Tuple2>(), &raw const witness) as *mut Tuple2;
        Tuple2::ctor_RelaxedStoreTag(
            result,
            &raw const witness,
            UnwrapAllocationArg_DirectHandle_Object_ref(*args),
            UnwrapAllocationArg_DirectHandle_Object_ref(*args_3),
            *UnwrapAllocationArg_RelaxedStoreTag_ref(args_4),
        );
        direct_handle_Tuple2(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_Tuple2_c12e(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut DirectHandle_Object,
        args_3: *mut DirectHandle_Object,
    ) -> DirectHandle_Tuple2 {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<Tuple2>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut Tuple2 = HeapObject::op_new(size_of::<Tuple2>(), &raw const witness) as *mut Tuple2;
        Tuple2::ctor(
            result,
            &raw const witness,
            UnwrapAllocationArg_DirectHandle_Object_ref(*args),
            UnwrapAllocationArg_DirectHandle_Object_ref(*args_3),
        );
        direct_handle_Tuple2(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_WasmExceptionTag_i32_ref(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut i32,
    ) -> DirectHandle_WasmExceptionTag {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<WasmExceptionTag>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut WasmExceptionTag =
            HeapObject::op_new(size_of::<WasmExceptionTag>(), &raw const witness) as *mut WasmExceptionTag;
        WasmExceptionTag::ctor(result, &raw const witness, *UnwrapAllocationArg_i32_ref(args));
        direct_handle_WasmExceptionTag(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_WasmFuncRef_f2dd(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut DirectHandle_WasmInternalFunction,
        args_3: *mut DirectHandle_Map,
    ) -> DirectHandle_WasmFuncRef {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<WasmFuncRef>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut WasmFuncRef =
            HeapObject::op_new(size_of::<WasmFuncRef>(), &raw const witness) as *mut WasmFuncRef;
        WasmFuncRef::ctor(
            result,
            &raw const witness,
            UnwrapAllocationArg_d757(*args),
            UnwrapAllocationArg_DirectHandle_Map_ref(*args_3),
        );
        direct_handle_WasmFuncRef(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_7c59(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut *mut Isolate,
        args_3: *mut DirectHandle_acfd,
        args_4: *mut i32,
        args_5: *mut WasmCodePointer,
        args_6: *mut *const CanonicalSig,
    ) -> DirectHandle_WasmInternalFunction {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<WasmInternalFunction>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut WasmInternalFunction =
            HeapObject::op_new(size_of::<WasmInternalFunction>(), &raw const witness) as *mut WasmInternalFunction;
        WasmInternalFunction::ctor(
            result,
            &raw const witness,
            *UnwrapAllocationArg_Isolate_ptr(args),
            UnwrapAllocationArg_ce97(*args_3),
            *UnwrapAllocationArg_i32_ref(args_4),
            *UnwrapAllocationArg_WasmCodePointer_ref(args_5),
            *UnwrapAllocationArg_CanonicalSig_ptr_ref(args_6),
        );
        direct_handle_WasmInternalFunction(result, Self::isolate(this))
    }
}

impl FactoryBase_LocalFactory {
    #[inline]
    pub unsafe fn New_AccessorPair(this: *mut Self, allocation: AllocationType) -> DirectHandle_AccessorPair {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<AccessorPair>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut AccessorPair =
            HeapObject::op_new(size_of::<AccessorPair>(), &raw const witness) as *mut AccessorPair;
        AccessorPair::ctor(result, &raw const witness);
        direct_handle_AccessorPair_LocalIsolate_ptr(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_c168(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut ElementsKind,
        args_3: *mut DirectHandle_FixedArrayBase,
    ) -> DirectHandle_ArrayBoilerplateDescription {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<ArrayBoilerplateDescription>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut ArrayBoilerplateDescription =
            HeapObject::op_new(size_of::<ArrayBoilerplateDescription>(), &raw const witness)
                as *mut ArrayBoilerplateDescription;
        ArrayBoilerplateDescription::ctor(
            result,
            &raw const witness,
            *UnwrapAllocationArg_ElementsKind_ref(args),
            UnwrapAllocationArg_DirectHandle_FixedArrayBase_ref(*args_3),
        );
        direct_handle_ArrayBoilerplateDescription_LocalIsolate_ptr(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_BytecodeWrapper(this: *mut Self, allocation: AllocationType) -> DirectHandle_BytecodeWrapper {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<BytecodeWrapper>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut BytecodeWrapper =
            HeapObject::op_new(size_of::<BytecodeWrapper>(), &raw const witness) as *mut BytecodeWrapper;
        BytecodeWrapper::ctor(result, &raw const witness);
        direct_handle_BytecodeWrapper_LocalIsolate_ptr(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_ClassBoilerplate_6d0b(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut i32,
        args_3: *mut Handle_Object,
        args_4: *mut Handle_NumberDictionary,
        args_5: *mut Handle_FixedArray,
        args_6: *mut Handle_Object,
        args_7: *mut Handle_NumberDictionary,
        args_8: *mut Handle_FixedArray,
    ) -> DirectHandle_ClassBoilerplate {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<ClassBoilerplate>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut ClassBoilerplate =
            HeapObject::op_new(size_of::<ClassBoilerplate>(), &raw const witness) as *mut ClassBoilerplate;
        ClassBoilerplate::ctor(
            result,
            &raw const witness,
            *UnwrapAllocationArg_i32_ref(args),
            UnwrapAllocationArg_Handle_Object(*args_3),
            Tagged_Object::new_TaggedImpl_1_usize(UnwrapAllocationArg_Handle_NumberDictionary(*args_4).base.base),
            UnwrapAllocationArg_Handle_FixedArray(*args_5),
            UnwrapAllocationArg_Handle_Object(*args_6),
            Tagged_Object::new_TaggedImpl_1_usize(UnwrapAllocationArg_Handle_NumberDictionary(*args_7).base.base),
            UnwrapAllocationArg_Handle_FixedArray(*args_8),
        );
        direct_handle_ClassBoilerplate_LocalIsolate_ptr(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_ClassPositions_i32_ref_i32_ref(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut i32,
        args_3: *mut i32,
    ) -> DirectHandle_ClassPositions {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<ClassPositions>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut ClassPositions =
            HeapObject::op_new(size_of::<ClassPositions>(), &raw const witness) as *mut ClassPositions;
        ClassPositions::ctor(
            result,
            &raw const witness,
            *UnwrapAllocationArg_i32_ref(args),
            *UnwrapAllocationArg_i32_ref(args_3),
        );
        direct_handle_ClassPositions_LocalIsolate_ptr(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_CodeWrapper(this: *mut Self, allocation: AllocationType) -> DirectHandle_CodeWrapper {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<CodeWrapper>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut CodeWrapper =
            HeapObject::op_new(size_of::<CodeWrapper>(), &raw const witness) as *mut CodeWrapper;
        CodeWrapper::ctor(result, &raw const witness);
        direct_handle_CodeWrapper_LocalIsolate_ptr(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_FunctionTemplateRareData(
        this: *mut Self,
        allocation: AllocationType,
    ) -> DirectHandle_FunctionTemplateRareData {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<FunctionTemplateRareData>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut FunctionTemplateRareData =
            HeapObject::op_new(size_of::<FunctionTemplateRareData>(), &raw const witness)
                as *mut FunctionTemplateRareData;
        FunctionTemplateRareData::ctor(result, &raw const witness);
        direct_handle_FunctionTemplateRareData_LocalIsolate_ptr(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_ModuleRequest_f9e8(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut DirectHandle_String_,
        args_3: *mut ModuleImportPhase,
        args_4: *mut DirectHandle_FixedArray,
        args_5: *mut i32,
    ) -> DirectHandle_ModuleRequest {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<ModuleRequest>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut ModuleRequest =
            HeapObject::op_new(size_of::<ModuleRequest>(), &raw const witness) as *mut ModuleRequest;
        ModuleRequest::ctor(
            result,
            &raw const witness,
            UnwrapAllocationArg_DirectHandle_String__ref(*args),
            *UnwrapAllocationArg_ModuleImportPhase_ref(args_3),
            UnwrapAllocationArg_DirectHandle_FixedArray_ref(*args_4),
            *UnwrapAllocationArg_i32_ref(args_5),
        );
        direct_handle_ModuleRequest_LocalIsolate_ptr(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_de11(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut DirectHandle_RegExpData,
        args_3: *mut Tagged_Smi,
    ) -> DirectHandle_RegExpBoilerplateDescription {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<RegExpBoilerplateDescription>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut RegExpBoilerplateDescription =
            HeapObject::op_new(size_of::<RegExpBoilerplateDescription>(), &raw const witness)
                as *mut RegExpBoilerplateDescription;
        RegExpBoilerplateDescription::ctor(
            result,
            &raw const witness,
            UnwrapAllocationArg_DirectHandle_RegExpData_ref(*args),
            *UnwrapAllocationArg_Tagged_Smi_ref(args_3),
        );
        direct_handle_RegExpBoilerplateDescription_LocalIsolate_ptr(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_RegExpDataWrapper(this: *mut Self, allocation: AllocationType) -> DirectHandle_RegExpDataWrapper {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<RegExpDataWrapper>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut RegExpDataWrapper =
            HeapObject::op_new(size_of::<RegExpDataWrapper>(), &raw const witness) as *mut RegExpDataWrapper;
        RegExpDataWrapper::ctor(result, &raw const witness);
        direct_handle_RegExpDataWrapper_LocalIsolate_ptr(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_Script_e32e(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut DirectHandle_Union_String__Undefined,
        args_3: *mut i32,
    ) -> DirectHandle_Script {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<Script>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut Script = HeapObject::op_new(size_of::<Script>(), &raw const witness) as *mut Script;
        Script::ctor(result, &raw const witness, UnwrapAllocationArg_e93a(*args), *UnwrapAllocationArg_i32_ref(args_3));
        direct_handle_Script_LocalIsolate_ptr(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_SharedFunctionInfo_u32(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut u32,
    ) -> DirectHandle_SharedFunctionInfo {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<SharedFunctionInfo>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut SharedFunctionInfo =
            HeapObject::op_new(size_of::<SharedFunctionInfo>(), &raw const witness) as *mut SharedFunctionInfo;
        SharedFunctionInfo::ctor(result, &raw const witness, *UnwrapAllocationArg_u32(args) as i32);
        direct_handle_SharedFunctionInfo_LocalIsolate_ptr(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_58bc(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut DirectHandle_SharedFunctionInfo,
        args_3: *mut *mut LocalIsolate,
    ) -> DirectHandle_SharedFunctionInfo {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<SharedFunctionInfo>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut SharedFunctionInfo =
            HeapObject::op_new(size_of::<SharedFunctionInfo>(), &raw const witness) as *mut SharedFunctionInfo;
        SharedFunctionInfo::ctor_Tagged_SharedFunctionInfo(
            result,
            &raw const witness,
            UnwrapAllocationArg_a945(*args),
            IsolateForSandbox::new_LocalIsolate(*UnwrapAllocationArg_LocalIsolate_ptr(args_3)),
        );
        direct_handle_SharedFunctionInfo_LocalIsolate_ptr(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_ee29(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut DirectHandle_Union_String__Undefined,
        args_3: *mut DirectHandle_Union_String__Undefined,
        args_4: *mut DirectHandle_Union_String__Undefined,
        args_5: *mut i32,
        args_6: *mut i32,
        args_7: *mut i32,
        args_8: *mut i32,
    ) -> DirectHandle_SourceTextModuleInfoEntry {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<SourceTextModuleInfoEntry>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut SourceTextModuleInfoEntry =
            HeapObject::op_new(size_of::<SourceTextModuleInfoEntry>(), &raw const witness)
                as *mut SourceTextModuleInfoEntry;
        SourceTextModuleInfoEntry::ctor(
            result,
            &raw const witness,
            UnwrapAllocationArg_e93a(*args),
            UnwrapAllocationArg_e93a(*args_3),
            UnwrapAllocationArg_e93a(*args_4),
            *UnwrapAllocationArg_i32_ref(args_5),
            *UnwrapAllocationArg_i32_ref(args_6),
            *UnwrapAllocationArg_i32_ref(args_7),
            *UnwrapAllocationArg_i32_ref(args_8),
        );
        direct_handle_SourceTextModuleInfoEntry_LocalIsolate_ptr(result, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn New_36a4(
        this: *mut Self,
        allocation: AllocationType,
        args: *mut DirectHandle_FixedArray,
        args_3: *mut DirectHandle_FixedArray,
    ) -> DirectHandle_TemplateObjectDescription {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<TemplateObjectDescription>() as i32,
            allocation,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let result: *mut TemplateObjectDescription =
            HeapObject::op_new(size_of::<TemplateObjectDescription>(), &raw const witness)
                as *mut TemplateObjectDescription;
        TemplateObjectDescription::ctor(
            result,
            &raw const witness,
            UnwrapAllocationArg_DirectHandle_FixedArray_ref(*args),
            UnwrapAllocationArg_DirectHandle_FixedArray_ref(*args_3),
        );
        direct_handle_TemplateObjectDescription_LocalIsolate_ptr(result, Self::isolate(this))
    }
}

impl FactoryBase_Factory {
    #[inline]
    pub unsafe fn New_AccessCheckInfo_1(this: *mut Self) -> DirectHandle_AccessCheckInfo {
        Self::New_AccessCheckInfo(this, 1)
    }

    #[inline]
    pub unsafe fn New_AccessorPair_1(this: *mut Self) -> DirectHandle_AccessorPair { Self::New_AccessorPair(this, 1) }

    #[inline]
    pub unsafe fn New_AliasedArgumentsEntry_0_i32_ref(
        this: *mut Self,
        args: *mut i32,
    ) -> DirectHandle_AliasedArgumentsEntry {
        Self::New_AliasedArgumentsEntry_i32_ref(this, 0, args)
    }

    #[inline]
    pub unsafe fn New_4d19(
        this: *mut Self,
        args: *mut ElementsKind,
        args_2: *mut DirectHandle_FixedArrayBase,
    ) -> DirectHandle_ArrayBoilerplateDescription {
        Self::New_800d(this, 1, args, args_2)
    }

    #[inline]
    pub unsafe fn New_BreakPoint_1_6a87(
        this: *mut Self,
        args: *mut i32,
        args_2: *mut DirectHandle_String_,
    ) -> DirectHandle_BreakPoint {
        Self::New_BreakPoint_9701(this, 1, args, args_2)
    }

    #[inline]
    pub unsafe fn New_BreakPointInfo_1_i32_ref(this: *mut Self, args: *mut i32) -> DirectHandle_BreakPointInfo {
        Self::New_BreakPointInfo_i32_ref(this, 1, args)
    }

    #[inline]
    pub unsafe fn New_CallSiteInfo_0_4b36(
        this: *mut Self,
        args: *mut DirectHandle_JSAny,
        args_2: *mut DirectHandle_Union_Smi_JSFunction,
        args_3: *mut DirectHandle_1ba2,
        args_4: *mut i32,
        args_5: *mut i32,
    ) -> DirectHandle_CallSiteInfo {
        Self::New_CallSiteInfo_30fb(this, 0, args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn New_CallableTask_0_2da2(
        this: *mut Self,
        args: *mut DirectHandle_JSReceiver,
        args_2: *mut DirectHandle_NativeContext,
        args_3: *mut Handle_Object,
    ) -> DirectHandle_CallableTask {
        Self::New_CallableTask_8ca6(this, 0, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn New_CallbackTask_0_2e50(
        this: *mut Self,
        args: *mut DirectHandle_Foreign,
        args_2: *mut DirectHandle_Object,
        args_3: *mut Handle_Object,
    ) -> DirectHandle_CallbackTask {
        Self::New_CallbackTask_d830(this, 0, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn New_Cell_1_Tagged_Smi_ref(this: *mut Self, args: *mut Tagged_Smi) -> DirectHandle_Cell {
        Self::New_Cell_Tagged_Smi_ref(this, 1, args)
    }

    #[inline]
    pub unsafe fn New_Cell_1(this: *mut Self) -> DirectHandle_Cell { Self::New_Cell(this, 1) }

    #[inline]
    pub unsafe fn New_ClassPositions_1_i32_ref_i32_ref(
        this: *mut Self,
        args: *mut i32,
        args_2: *mut i32,
    ) -> DirectHandle_ClassPositions {
        Self::New_ClassPositions_i32_ref_i32_ref(this, 1, args, args_2)
    }

    #[inline]
    pub unsafe fn New_CodeWrapper_1(this: *mut Self) -> DirectHandle_CodeWrapper { Self::New_CodeWrapper(this, 1) }

    #[inline]
    pub unsafe fn New_8dba(
        this: *mut Self,
        args: *mut DirectHandle_ByteArray,
        args_2: *mut DirectHandle_FixedArray,
    ) -> DirectHandle_DebugScriptScopeInfo {
        Self::New_815f(this, 1, args, args_2)
    }

    #[inline]
    pub unsafe fn New_ErrorStackData_0_d1b3(
        this: *mut Self,
        args: *mut DirectHandle_f31b,
        args_2: *mut DirectHandle_StackTraceInfo,
    ) -> DirectHandle_ErrorStackData {
        Self::New_ErrorStackData_d6a4(this, 0, args, args_2)
    }

    #[inline]
    pub unsafe fn New_FeedbackCell_1_0e5d(
        this: *mut Self,
        args: *mut Tagged_ReadOnly_Map,
        args_2: *mut DirectHandle_ClosureFeedbackCellArray,
    ) -> DirectHandle_FeedbackCell {
        Self::New_FeedbackCell_e6af(this, 1, args, args_2)
    }

    #[inline]
    pub unsafe fn New_FeedbackCell_1_905d(
        this: *mut Self,
        args: *mut Tagged_ReadOnly_Map,
    ) -> DirectHandle_FeedbackCell {
        Self::New_FeedbackCell_Tagged_ReadOnly_Map(this, 1, args)
    }

    #[inline]
    pub unsafe fn New_FunctionTemplateRareData_1(this: *mut Self) -> DirectHandle_FunctionTemplateRareData {
        Self::New_FunctionTemplateRareData(this, 1)
    }

    #[inline]
    pub unsafe fn New_ModuleRequest_1_e33c(
        this: *mut Self,
        args: *mut DirectHandle_String_,
        args_2: *mut ModuleImportPhase,
        args_3: *mut DirectHandle_FixedArray,
        args_4: *mut i32,
    ) -> DirectHandle_ModuleRequest {
        Self::New_ModuleRequest_d47a(this, 1, args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn New_4c59(
        this: *mut Self,
        args: *mut DirectHandle_JSPromise,
        args_2: *mut DirectHandle_JSFunction,
        args_3: *mut DirectHandle_JSFunction,
    ) -> DirectHandle_PromiseCapability {
        Self::New_d6e5(this, 0, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn New_4b2a(
        this: *mut Self,
        args: *mut DirectHandle_JSPromise,
        args_2: *mut DirectHandle_JSReceiver,
        args_3: *mut DirectHandle_JSReceiver,
        args_4: *mut DirectHandle_Context,
        args_5: *mut Handle_Object,
    ) -> DirectHandle_PromiseResolveThenableJobTask {
        Self::New_55e6(this, 0, args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn New_PropertyDescriptorObject_0(this: *mut Self) -> DirectHandle_PropertyDescriptorObject {
        Self::New_PropertyDescriptorObject(this, 0)
    }

    #[inline]
    pub unsafe fn New_PrototypeInfo_1(this: *mut Self) -> DirectHandle_PrototypeInfo {
        Self::New_PrototypeInfo(this, 1)
    }

    #[inline]
    pub unsafe fn New_9498(
        this: *mut Self,
        args: *mut DirectHandle_ObjectBoilerplateDescription,
        args_2: *mut DirectHandle_ClosureFeedbackCellArray,
        args_3: *mut DirectHandle_Context,
    ) -> DirectHandle_PrototypeSharedClosureInfo {
        Self::New_7b63(this, 1, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn New_c5da(
        this: *mut Self,
        args: *mut DirectHandle_RegExpData,
        args_2: *mut Tagged_Smi,
    ) -> DirectHandle_RegExpBoilerplateDescription {
        Self::New_b5b3(this, 1, args, args_2)
    }

    #[inline]
    pub unsafe fn New_RegExpDataWrapper_1(this: *mut Self) -> DirectHandle_RegExpDataWrapper {
        Self::New_RegExpDataWrapper(this, 1)
    }

    #[inline]
    pub unsafe fn New_Script_1_8b4b(
        this: *mut Self,
        args: *mut DirectHandle_Script,
        args_2: *mut DirectHandle_String_,
        args_3: *mut i32,
    ) -> DirectHandle_Script {
        Self::New_Script_c591(this, 1, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn New_Script_1_057e(
        this: *mut Self,
        args: *mut DirectHandle_Union_String__Undefined,
        args_2: *mut i32,
    ) -> DirectHandle_Script {
        Self::New_Script_beed(this, 1, args, args_2)
    }

    #[inline]
    pub unsafe fn New_6eaa(
        this: *mut Self,
        args: *mut DirectHandle_SharedFunctionInfo,
        args_2: *mut *mut Isolate,
    ) -> DirectHandle_SharedFunctionInfo {
        Self::New_b7cf(this, 1, args, args_2)
    }

    #[inline]
    pub unsafe fn New_05e8(
        this: *mut Self,
        args: *mut DirectHandle_Union_String__Undefined,
        args_2: *mut DirectHandle_Union_String__Undefined,
        args_3: *mut DirectHandle_Union_String__Undefined,
        args_4: *mut i32,
        args_5: *mut i32,
        args_6: *mut i32,
        args_7: *mut i32,
    ) -> DirectHandle_SourceTextModuleInfoEntry {
        Self::New_8290(this, 1, args, args_2, args_3, args_4, args_5, args_6, args_7)
    }

    #[inline]
    pub unsafe fn New_StackFrameInfo_0_a87e(
        this: *mut Self,
        args: *mut DirectHandle_Union_SharedFunctionInfo_Script,
        args_2: *mut i32,
        args_3: *mut DirectHandle_String_,
        args_4: *mut bool,
    ) -> DirectHandle_StackFrameInfo {
        Self::New_StackFrameInfo_40e4(this, 0, args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn New_StackTraceInfo_0_47d2(
        this: *mut Self,
        args: *mut i32,
        args_2: *mut DirectHandle_FixedArray,
    ) -> DirectHandle_StackTraceInfo {
        Self::New_StackTraceInfo_32c8(this, 0, args, args_2)
    }

    #[inline]
    pub unsafe fn New_65da(
        this: *mut Self,
        args: *mut DirectHandle_FixedArray,
        args_2: *mut DirectHandle_FixedArray,
    ) -> DirectHandle_TemplateObjectDescription {
        Self::New_34fd(this, 1, args, args_2)
    }

    #[inline]
    pub unsafe fn New_WasmExceptionTag_1_i32_ref(this: *mut Self, args: *mut i32) -> DirectHandle_WasmExceptionTag {
        Self::New_WasmExceptionTag_i32_ref(this, 1, args)
    }

    #[inline]
    pub unsafe fn New_WasmFuncRef_1_bca0(
        this: *mut Self,
        args: *mut DirectHandle_WasmInternalFunction,
        args_2: *mut DirectHandle_Map,
    ) -> DirectHandle_WasmFuncRef {
        Self::New_WasmFuncRef_f2dd(this, 1, args, args_2)
    }

    #[inline]
    pub unsafe fn New_3bec(
        this: *mut Self,
        args: *mut *mut Isolate,
        args_2: *mut DirectHandle_acfd,
        args_3: *mut i32,
        args_4: *mut WasmCodePointer,
        args_5: *mut *const CanonicalSig,
    ) -> DirectHandle_WasmInternalFunction {
        Self::New_7c59(this, 8, args, args_2, args_3, args_4, args_5)
    }
}

impl FactoryBase_LocalFactory {
    #[inline]
    pub unsafe fn New_AccessorPair_1(this: *mut Self) -> DirectHandle_AccessorPair { Self::New_AccessorPair(this, 1) }

    #[inline]
    pub unsafe fn New_98b5(
        this: *mut Self,
        args: *mut ElementsKind,
        args_2: *mut DirectHandle_FixedArrayBase,
    ) -> DirectHandle_ArrayBoilerplateDescription {
        Self::New_c168(this, 1, args, args_2)
    }

    #[inline]
    pub unsafe fn New_ClassPositions_1_i32_ref_i32_ref(
        this: *mut Self,
        args: *mut i32,
        args_2: *mut i32,
    ) -> DirectHandle_ClassPositions {
        Self::New_ClassPositions_i32_ref_i32_ref(this, 1, args, args_2)
    }

    #[inline]
    pub unsafe fn New_CodeWrapper_1(this: *mut Self) -> DirectHandle_CodeWrapper { Self::New_CodeWrapper(this, 1) }

    #[inline]
    pub unsafe fn New_FunctionTemplateRareData_1(this: *mut Self) -> DirectHandle_FunctionTemplateRareData {
        Self::New_FunctionTemplateRareData(this, 1)
    }

    #[inline]
    pub unsafe fn New_ModuleRequest_1_2494(
        this: *mut Self,
        args: *mut DirectHandle_String_,
        args_2: *mut ModuleImportPhase,
        args_3: *mut DirectHandle_FixedArray,
        args_4: *mut i32,
    ) -> DirectHandle_ModuleRequest {
        Self::New_ModuleRequest_f9e8(this, 1, args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn New_fc41(
        this: *mut Self,
        args: *mut DirectHandle_RegExpData,
        args_2: *mut Tagged_Smi,
    ) -> DirectHandle_RegExpBoilerplateDescription {
        Self::New_de11(this, 1, args, args_2)
    }

    #[inline]
    pub unsafe fn New_RegExpDataWrapper_1(this: *mut Self) -> DirectHandle_RegExpDataWrapper {
        Self::New_RegExpDataWrapper(this, 1)
    }

    #[inline]
    pub unsafe fn New_Script_1_7ff0(
        this: *mut Self,
        args: *mut DirectHandle_Union_String__Undefined,
        args_2: *mut i32,
    ) -> DirectHandle_Script {
        Self::New_Script_e32e(this, 1, args, args_2)
    }

    #[inline]
    pub unsafe fn New_c525(
        this: *mut Self,
        args: *mut DirectHandle_SharedFunctionInfo,
        args_2: *mut *mut LocalIsolate,
    ) -> DirectHandle_SharedFunctionInfo {
        Self::New_58bc(this, 1, args, args_2)
    }

    #[inline]
    pub unsafe fn New_ff3d(
        this: *mut Self,
        args: *mut DirectHandle_Union_String__Undefined,
        args_2: *mut DirectHandle_Union_String__Undefined,
        args_3: *mut DirectHandle_Union_String__Undefined,
        args_4: *mut i32,
        args_5: *mut i32,
        args_6: *mut i32,
        args_7: *mut i32,
    ) -> DirectHandle_SourceTextModuleInfoEntry {
        Self::New_ee29(this, 1, args, args_2, args_3, args_4, args_5, args_6, args_7)
    }

    #[inline]
    pub unsafe fn New_1c42(
        this: *mut Self,
        args: *mut DirectHandle_FixedArray,
        args_2: *mut DirectHandle_FixedArray,
    ) -> DirectHandle_TemplateObjectDescription {
        Self::New_36a4(this, 1, args, args_2)
    }
}

impl FactoryBase_Factory {
    #[inline]
    pub unsafe fn NewUninitializedHeapNumber_0(this: *mut Self) -> Handle_UninitializedHeapNumber {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<UninitializedHeapNumber>() as i32,
            0,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let p_1 = HeapObject::op_new(size_of::<UninitializedHeapNumber>(), &raw const witness)
            as *mut UninitializedHeapNumber;
        UninitializedHeapNumber::ctor(p_1, &raw const witness);
        handle_UninitializedHeapNumber(p_1, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn NewNumber_1(this: *mut Self, value: f64) -> Handle_Number {
        // Materialize as a SMI if possible.
        let mut int_value: i32 = 0;
        if DoubleToSmiInteger(value, &raw mut int_value) {
            return Handle_Number::new_Smi(handle_Smi(Smi::FromInt(int_value), Self::isolate(this)));
        }
        Handle_Number::new_HeapNumber(Self::NewHeapNumber_1(this, value))
    }

    #[inline]
    pub unsafe fn NewNumber_0(this: *mut Self, value: f64) -> Handle_Number {
        // Materialize as a SMI if possible.
        let mut int_value: i32 = 0;
        if DoubleToSmiInteger(value, &raw mut int_value) {
            return Handle_Number::new_Smi(handle_Smi(Smi::FromInt(int_value), Self::isolate(this)));
        }
        Handle_Number::new_HeapNumber(Self::NewHeapNumber_0(this, value))
    }
}

impl FactoryBase_LocalFactory {
    #[inline]
    pub unsafe fn NewNumber_1(this: *mut Self, value: f64) -> Handle_Number {
        // Materialize as a SMI if possible.
        let mut int_value: i32 = 0;
        if DoubleToSmiInteger(value, &raw mut int_value) {
            return Handle_Number::new_Smi(handle_Smi_LocalIsolate_ptr(Smi::FromInt(int_value), Self::isolate(this)));
        }
        Handle_Number::new_HeapNumber(Self::NewHeapNumber_1(this, value))
    }
}

impl FactoryBase_Factory {
    #[inline]
    pub unsafe fn NewNumberFromInt_0(this: *mut Self, value: i32) -> Handle_Number {
        if Smi::IsValid_i32(value) {
            return Handle_Number::new_Smi(handle_Smi(Smi::FromInt(value), Self::isolate(this)));
        }
        // Bypass NewNumber to avoid various redundant checks.
        Handle_Number::new_HeapNumber(Self::NewHeapNumber_0(this, FastI2D(value)))
    }
}

impl FactoryBase_LocalFactory {
    #[inline]
    pub unsafe fn NewNumberFromInt_1(this: *mut Self, value: i32) -> Handle_Number {
        if Smi::IsValid_i32(value) {
            return Handle_Number::new_Smi(handle_Smi_LocalIsolate_ptr(Smi::FromInt(value), Self::isolate(this)));
        }
        // Bypass NewNumber to avoid various redundant checks.
        Handle_Number::new_HeapNumber(Self::NewHeapNumber_1(this, FastI2D(value)))
    }
}

impl FactoryBase_Factory {
    #[inline]
    pub unsafe fn NewNumberFromUint_1(this: *mut Self, value: u32) -> Handle_Number {
        let int32v = value as i32;
        if int32v >= 0 && Smi::IsValid_i32(int32v) {
            return Handle_Number::new_Smi(handle_Smi(Smi::FromInt(int32v), Self::isolate(this)));
        }
        Handle_Number::new_HeapNumber(Self::NewHeapNumber_1(this, FastUI2D(value)))
    }

    #[inline]
    pub unsafe fn NewNumberFromUint_0(this: *mut Self, value: u32) -> Handle_Number {
        let int32v = value as i32;
        if int32v >= 0 && Smi::IsValid_i32(int32v) {
            return Handle_Number::new_Smi(handle_Smi(Smi::FromInt(int32v), Self::isolate(this)));
        }
        Handle_Number::new_HeapNumber(Self::NewHeapNumber_0(this, FastUI2D(value)))
    }
}

impl FactoryBase_LocalFactory {
    #[inline]
    pub unsafe fn NewNumberFromUint_1(this: *mut Self, value: u32) -> Handle_Number {
        let int32v = value as i32;
        if int32v >= 0 && Smi::IsValid_i32(int32v) {
            return Handle_Number::new_Smi(handle_Smi_LocalIsolate_ptr(Smi::FromInt(int32v), Self::isolate(this)));
        }
        Handle_Number::new_HeapNumber(Self::NewHeapNumber_1(this, FastUI2D(value)))
    }
}

impl FactoryBase_Factory {
    #[inline]
    pub unsafe fn NewNumberFromSize_0(this: *mut Self, value: usize) -> DirectHandle_Number {
        // We can't use Smi::IsValid() here because that operates on a signed
        // intptr_t, and casting from size_t could create a bogus sign bit.
        if value <= Smi::kMaxValue as usize {
            return DirectHandle_Number::new_Smi_DirectHandle_Smi(direct_handle_Smi(
                Smi::FromIntptr(value as isize),
                Self::isolate(this),
            ));
        }
        DirectHandle_Number::new_HeapNumber(Self::NewHeapNumber_0(this, value as f64))
    }

    #[inline]
    pub unsafe fn NewNumberFromInt64_0(this: *mut Self, value: isize) -> DirectHandle_Number {
        if value <= i32::MAX as isize && value >= i32::MIN as isize && Smi::IsValid_i32(value as i32) {
            return DirectHandle_Number::new_Smi_DirectHandle_Smi(direct_handle_Smi(
                Smi::FromInt(value as i32),
                Self::isolate(this),
            ));
        }
        DirectHandle_Number::new_HeapNumber(Self::NewHeapNumber_0(this, value as f64))
    }
}

impl FactoryBase_LocalFactory {
    #[inline]
    pub unsafe fn NewNumberFromInt64_1(this: *mut Self, value: isize) -> DirectHandle_Number {
        if value <= i32::MAX as isize && value >= i32::MIN as isize && Smi::IsValid_i32(value as i32) {
            return DirectHandle_Number::new_Smi_DirectHandle_Smi(direct_handle_Smi_LocalIsolate_ptr(
                Smi::FromInt(value as i32),
                Self::isolate(this),
            ));
        }
        DirectHandle_Number::new_HeapNumber(Self::NewHeapNumber_1(this, value as f64))
    }
}

impl FactoryBase_Factory {
    #[inline]
    pub unsafe fn NewHeapNumber_1(this: *mut Self, value: f64) -> Handle_HeapNumber {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<HeapNumber>() as i32,
            1,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let mut publish_guard = optional_08e4::new();
        let _publish_guard = rt::guard(&raw mut publish_guard);
        let p_1 = HeapObject::op_new(size_of::<HeapNumber>(), &raw const witness) as *mut HeapNumber;
        HeapNumber::ctor(p_1, &raw const witness, value);
        handle_HeapNumber(p_1, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn NewHeapNumber_5(this: *mut Self, value: f64) -> Handle_HeapNumber {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<HeapNumber>() as i32,
            5,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let mut publish_guard = optional_08e4::new();
        let _publish_guard = rt::guard(&raw mut publish_guard);
        optional_08e4::emplace_HeapObject_ptr_AllocationType_0(
            &raw mut publish_guard,
            &mut AllocationWitness::object(&raw const witness),
            &mut 5,
        );
        let p_1 = HeapObject::op_new(size_of::<HeapNumber>(), &raw const witness) as *mut HeapNumber;
        HeapNumber::ctor(p_1, &raw const witness, value);
        handle_HeapNumber(p_1, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn NewHeapNumber_0(this: *mut Self, value: f64) -> Handle_HeapNumber {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<HeapNumber>() as i32,
            0,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let mut publish_guard = optional_08e4::new();
        let _publish_guard = rt::guard(&raw mut publish_guard);
        let p_1 = HeapObject::op_new(size_of::<HeapNumber>(), &raw const witness) as *mut HeapNumber;
        HeapNumber::ctor(p_1, &raw const witness, value);
        handle_HeapNumber(p_1, Self::isolate(this))
    }
}

impl FactoryBase_LocalFactory {
    #[inline]
    pub unsafe fn NewHeapNumber_1(this: *mut Self, value: f64) -> Handle_HeapNumber {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<HeapNumber>() as i32,
            1,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let mut publish_guard = optional_08e4::new();
        let _publish_guard = rt::guard(&raw mut publish_guard);
        let p_1 = HeapObject::op_new(size_of::<HeapNumber>(), &raw const witness) as *mut HeapNumber;
        HeapNumber::ctor(p_1, &raw const witness, value);
        handle_HeapNumber_LocalIsolate_ptr(p_1, Self::isolate(this))
    }
}

impl FactoryBase_Factory {
    #[inline]
    pub unsafe fn NewHeapNumberFromBits_5(this: *mut Self, bits: usize) -> Handle_HeapNumber {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<HeapNumber>() as i32,
            5,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let p_1 = HeapObject::op_new(size_of::<HeapNumber>(), &raw const witness) as *mut HeapNumber;
        HeapNumber::ctor_Float64(p_1, &raw const witness, Float64::FromBits(bits));
        handle_HeapNumber(p_1, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn NewHeapNumberFromBits_0(this: *mut Self, bits: usize) -> Handle_HeapNumber {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<HeapNumber>() as i32,
            0,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let p_1 = HeapObject::op_new(size_of::<HeapNumber>(), &raw const witness) as *mut HeapNumber;
        HeapNumber::ctor_Float64(p_1, &raw const witness, Float64::FromBits(bits));
        handle_HeapNumber(p_1, Self::isolate(this))
    }
}

impl FactoryBase_LocalFactory {
    #[inline]
    pub unsafe fn NewHeapNumberFromBits_1(this: *mut Self, bits: usize) -> Handle_HeapNumber {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<HeapNumber>() as i32,
            1,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let p_1 = HeapObject::op_new(size_of::<HeapNumber>(), &raw const witness) as *mut HeapNumber;
        HeapNumber::ctor_Float64(p_1, &raw const witness, Float64::FromBits(bits));
        handle_HeapNumber_LocalIsolate_ptr(p_1, Self::isolate(this))
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewAccessorPair(this: *mut Self) -> Handle_AccessorPair {
        indirect_handle_AccessorPair(Self::New_AccessorPair_1(this), Self::isolate(this))
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewAccessorPair(this: *mut Self) -> Handle_AccessorPair {
        indirect_handle_AccessorPair_LocalIsolate_ptr(Self::New_AccessorPair_1(this), Self::isolate(this))
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewCode(this: *mut Self, options: *const NewCodeOptions) -> Handle_Code {
        let wrapper = Self::NewCodeWrapper(this);
        let map = Tagged_Map::new_ReadOnly_Map(Self::read_only_roots(this).code_map());
        let size = Map::instance_size(map.op_arrow());
        let code = TrustedCast_Code_HeapObject_Tagged(
            Self::AllocateRawWithImmortalMap(
                this,
                size,
                allocation_type::kTrusted,
                map,
                kTaggedAligned,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        // Allocates the Code object's self-indirect pointer in the Trusted Pointer
        // Table (TPT) in an unpublished state. Due to the split initialization of
        // Code and InstructionStream, publication is deferred to
        // InstructionStream::Finalize() (if a stream exists) once cross-object
        // invariants (such as instruction_start) are established.
        ExposedTrustedObject::InitDontPublish(code.op_arrow() as *mut ExposedTrustedObject, Self::isolate(this));
        Code::initialize_flags(
            code.op_arrow(),
            (*options).kind,
            (*options).is_context_specialized,
            (*options).is_turbofanned,
        );
        Code::set_builtin_id(code.op_arrow(), (*options).builtin);
        Code::set_instruction_size(code.op_arrow(), (*options).instruction_size);
        Code::set_metadata_size(code.op_arrow(), (*options).metadata_size);
        Code::set_inlined_bytecode_size(code.op_arrow(), (*options).inlined_bytecode_size);
        Code::set_osr_offset(code.op_arrow(), (*options).osr_offset);
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(
            !(*options).deoptimization_data.base.is_null() || (*options).osr_offset.IsNone(),
            V8_Fatal,
            c"options.deoptimization_data.is_null() implies options.osr_offset.IsNone()"
        );
        Code::set_handler_table_offset(code.op_arrow(), (*options).handler_table_offset);
        Code::set_constant_pool_offset(code.op_arrow(), (*options).constant_pool_offset);
        Code::set_code_comments_offset(code.op_arrow(), (*options).code_comments_offset);
        Code::set_jump_table_info_offset(code.op_arrow(), (*options).jump_table_info_offset);
        Code::set_unwinding_info_offset(code.op_arrow(), (*options).unwinding_info_offset);
        Code::set_parameter_count(code.op_arrow(), (*options).parameter_count);
        Code::set_js_dispatch_handle(code.op_arrow(), kNullJSDispatchHandle);
        // Set bytecode/interpreter data or deoptimization data.
        if CodeKindUsesBytecodeOrInterpreterData((*options).kind) {
            let data: Tagged_5761 = (*options).bytecode_or_interpreter_data.ToHandleChecked().op_deref();
            Code::set_bytecode_or_interpreter_data(code.op_arrow(), data, UPDATE_WRITE_BARRIER);
        } else if CodeKindUsesDeoptimizationData((*options).kind) {
            Code::set_deoptimization_data(
                code.op_arrow(),
                (*options).deoptimization_data.ToHandleChecked().op_deref(),
                UPDATE_WRITE_BARRIER,
            );
        } else {
            Code::clear_deoptimization_data_and_interpreter_data(code.op_arrow());
        }
        // Set bytecode offset table or source position table.
        if CodeKindUsesBytecodeOffsetTable((*options).kind) {
            Code::set_bytecode_offset_table(
                code.op_arrow(),
                (*options).bytecode_offset_table.ToHandleChecked().op_deref(),
                UPDATE_WRITE_BARRIER,
            );
        } else if CodeKindMayLackSourcePositionTable((*options).kind) {
            let mut table = Handle_TrustedByteArray::new();
            if (*options).source_position_table.ToHandle_TrustedByteArray(&raw mut table) {
                Code::set_source_position_table(code.op_arrow(), table.op_deref(), UPDATE_WRITE_BARRIER);
            } else {
                Code::clear_source_position_table_and_bytecode_offset_table(code.op_arrow());
            }
        } else {
            Code::set_source_position_table(
                code.op_arrow(),
                (*options).source_position_table.ToHandleChecked().op_deref(),
                UPDATE_WRITE_BARRIER,
            );
        }
        // Set instruction stream and entrypoint.
        let mut istream = Handle_InstructionStream::new();
        if (*options).instruction_stream.ToHandle_InstructionStream(&raw mut istream) {
            // This avoids setting the instruction stream start which would publish the
            // object. See `InstructionStream::Finalize()` for the actual finalization
            // sequence.
            Code::set_raw_instruction_stream(
                code.op_arrow(),
                Tagged_Object::new_TaggedImpl_1_usize(istream.op_deref().base.base),
                UPDATE_WRITE_BARRIER,
            );
            Code::set_instruction_start(
                code.op_arrow(),
                IsolateForSandbox::new_Isolate(Self::isolate(this)),
                kNullAddress,
            );
        } else {
            Code::set_raw_instruction_stream(
                code.op_arrow(),
                Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base),
                SKIP_WRITE_BARRIER,
            );
            Code::SetInstructionStartForOffHeapBuiltin(
                code.op_arrow(),
                IsolateForSandbox::new_Isolate(Self::isolate(this)),
                (*options).instruction_start,
            );
            ExposedTrustedObject::Publish(code.op_arrow() as *mut ExposedTrustedObject, Self::isolate(this));
            CodeWrapper::set_code(wrapper.op_arrow().op_arrow().op_arrow(), code, UPDATE_WRITE_BARRIER);
        }
        Code::set_wrapper(code.op_arrow(), wrapper.op_deref(), UPDATE_WRITE_BARRIER);
        Code::clear_padding(code.op_arrow());
        handle_Code(code, Self::isolate(this))
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewCode(this: *mut Self, options: *const NewCodeOptions) -> Handle_Code {
        let wrapper = Self::NewCodeWrapper(this);
        let map = Tagged_Map::new_ReadOnly_Map(Self::read_only_roots(this).code_map());
        let size = Map::instance_size(map.op_arrow());
        let code = TrustedCast_Code_HeapObject_Tagged(
            Self::AllocateRawWithImmortalMap(
                this,
                size,
                allocation_type::kTrusted,
                map,
                kTaggedAligned,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        // Allocates the Code object's self-indirect pointer in the Trusted Pointer
        // Table (TPT) in an unpublished state. Due to the split initialization of
        // Code and InstructionStream, publication is deferred to
        // InstructionStream::Finalize() (if a stream exists) once cross-object
        // invariants (such as instruction_start) are established.
        ExposedTrustedObject::InitDontPublish_LocalIsolate_ptr(
            code.op_arrow() as *mut ExposedTrustedObject,
            Self::isolate(this),
        );
        Code::initialize_flags(
            code.op_arrow(),
            (*options).kind,
            (*options).is_context_specialized,
            (*options).is_turbofanned,
        );
        Code::set_builtin_id(code.op_arrow(), (*options).builtin);
        Code::set_instruction_size(code.op_arrow(), (*options).instruction_size);
        Code::set_metadata_size(code.op_arrow(), (*options).metadata_size);
        Code::set_inlined_bytecode_size(code.op_arrow(), (*options).inlined_bytecode_size);
        Code::set_osr_offset(code.op_arrow(), (*options).osr_offset);
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(
            !(*options).deoptimization_data.base.is_null() || (*options).osr_offset.IsNone(),
            V8_Fatal,
            c"options.deoptimization_data.is_null() implies options.osr_offset.IsNone()"
        );
        Code::set_handler_table_offset(code.op_arrow(), (*options).handler_table_offset);
        Code::set_constant_pool_offset(code.op_arrow(), (*options).constant_pool_offset);
        Code::set_code_comments_offset(code.op_arrow(), (*options).code_comments_offset);
        Code::set_jump_table_info_offset(code.op_arrow(), (*options).jump_table_info_offset);
        Code::set_unwinding_info_offset(code.op_arrow(), (*options).unwinding_info_offset);
        Code::set_parameter_count(code.op_arrow(), (*options).parameter_count);
        Code::set_js_dispatch_handle(code.op_arrow(), kNullJSDispatchHandle);
        // Set bytecode/interpreter data or deoptimization data.
        if CodeKindUsesBytecodeOrInterpreterData((*options).kind) {
            let data: Tagged_5761 = (*options).bytecode_or_interpreter_data.ToHandleChecked().op_deref();
            Code::set_bytecode_or_interpreter_data(code.op_arrow(), data, UPDATE_WRITE_BARRIER);
        } else if CodeKindUsesDeoptimizationData((*options).kind) {
            Code::set_deoptimization_data(
                code.op_arrow(),
                (*options).deoptimization_data.ToHandleChecked().op_deref(),
                UPDATE_WRITE_BARRIER,
            );
        } else {
            Code::clear_deoptimization_data_and_interpreter_data(code.op_arrow());
        }
        // Set bytecode offset table or source position table.
        if CodeKindUsesBytecodeOffsetTable((*options).kind) {
            Code::set_bytecode_offset_table(
                code.op_arrow(),
                (*options).bytecode_offset_table.ToHandleChecked().op_deref(),
                UPDATE_WRITE_BARRIER,
            );
        } else if CodeKindMayLackSourcePositionTable((*options).kind) {
            let mut table = Handle_TrustedByteArray::new();
            if (*options).source_position_table.ToHandle_TrustedByteArray(&raw mut table) {
                Code::set_source_position_table(code.op_arrow(), table.op_deref(), UPDATE_WRITE_BARRIER);
            } else {
                Code::clear_source_position_table_and_bytecode_offset_table(code.op_arrow());
            }
        } else {
            Code::set_source_position_table(
                code.op_arrow(),
                (*options).source_position_table.ToHandleChecked().op_deref(),
                UPDATE_WRITE_BARRIER,
            );
        }
        // Set instruction stream and entrypoint.
        let mut istream = Handle_InstructionStream::new();
        if (*options).instruction_stream.ToHandle_InstructionStream(&raw mut istream) {
            // This avoids setting the instruction stream start which would publish the
            // object. See `InstructionStream::Finalize()` for the actual finalization
            // sequence.
            Code::set_raw_instruction_stream(
                code.op_arrow(),
                Tagged_Object::new_TaggedImpl_1_usize(istream.op_deref().base.base),
                UPDATE_WRITE_BARRIER,
            );
            Code::set_instruction_start(
                code.op_arrow(),
                IsolateForSandbox::new_LocalIsolate(Self::isolate(this)),
                kNullAddress,
            );
        } else {
            Code::set_raw_instruction_stream(
                code.op_arrow(),
                Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base),
                SKIP_WRITE_BARRIER,
            );
            Code::SetInstructionStartForOffHeapBuiltin(
                code.op_arrow(),
                IsolateForSandbox::new_LocalIsolate(Self::isolate(this)),
                (*options).instruction_start,
            );
            ExposedTrustedObject::Publish_IsolateForSandbox(
                code.op_arrow() as *mut ExposedTrustedObject,
                IsolateForSandbox::new_LocalIsolate(Self::isolate(this)),
            );
            CodeWrapper::set_code(wrapper.op_arrow().op_arrow().op_arrow(), code, UPDATE_WRITE_BARRIER);
        }
        Code::set_wrapper(code.op_arrow(), wrapper.op_deref(), UPDATE_WRITE_BARRIER);
        Code::clear_padding(code.op_arrow());
        handle_Code_LocalIsolate_ptr(code, Self::isolate(this))
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewCodeWrapper(this: *mut Self) -> DirectHandle_CodeWrapper { Self::New_CodeWrapper_1(this) }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewCodeWrapper(this: *mut Self) -> DirectHandle_CodeWrapper { Self::New_CodeWrapper_1(this) }
}

impl FactoryBase_Factory {
    pub unsafe fn NewFixedArray(
        this: *mut Self,
        length: u32,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle_FixedArray {
        FixedArray::New_Isolate(Self::isolate(this), length, allocation, hint)
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewFixedArray(
        this: *mut Self,
        length: u32,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> Handle_FixedArray {
        FixedArray::New_LocalIsolate(Self::isolate(this), length, allocation, hint)
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewTrustedFixedArray(
        this: *mut Self,
        length: u32,
        allocation: AllocationType,
    ) -> Handle_TrustedFixedArray {
        // TODO(saelo): Move this check to TrustedFixedArray::New once we have a RO
        // trusted space.
        if length == 0 {
            return Self::empty_trusted_fixed_array(this);
        }
        TrustedFixedArray::New_Isolate(Self::isolate(this), length, allocation)
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewTrustedFixedArray(
        this: *mut Self,
        length: u32,
        allocation: AllocationType,
    ) -> Handle_TrustedFixedArray {
        // TODO(saelo): Move this check to TrustedFixedArray::New once we have a RO
        // trusted space.
        if length == 0 {
            return Self::empty_trusted_fixed_array(this);
        }
        TrustedFixedArray::New_LocalIsolate(Self::isolate(this), length, allocation)
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewProtectedFixedArray(this: *mut Self, length: u32) -> Handle_ProtectedFixedArray {
        if length == 0 {
            return Self::empty_protected_fixed_array(this);
        }
        ProtectedFixedArray::New_Isolate(Self::isolate(this), length)
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewProtectedFixedArray(this: *mut Self, length: u32) -> Handle_ProtectedFixedArray {
        if length == 0 {
            return Self::empty_protected_fixed_array(this);
        }
        ProtectedFixedArray::New_LocalIsolate(Self::isolate(this), length)
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewFixedArrayWithMap(
        this: *mut Self,
        map: DirectHandle_Map,
        length: u32,
        allocation: AllocationType,
    ) -> Handle_FixedArray {
        Self::NewFixedArrayWithFiller(
            this,
            map,
            length,
            DirectHandle_HeapObject::new_Undefined(Self::undefined_value(this)),
            allocation,
        )
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewFixedArrayWithMap(
        this: *mut Self,
        map: DirectHandle_Map,
        length: u32,
        allocation: AllocationType,
    ) -> Handle_FixedArray {
        Self::NewFixedArrayWithFiller(
            this,
            map,
            length,
            DirectHandle_HeapObject::new_Undefined(Self::undefined_value(this)),
            allocation,
        )
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewFixedArrayWithHoles(
        this: *mut Self,
        length: u32,
        allocation: AllocationType,
    ) -> Handle_FixedArray {
        if length == 0 {
            return Self::empty_fixed_array(Self::impl_(this) as *mut Self);
        }
        Self::NewFixedArrayWithFiller(
            this,
            DirectHandle_Map::new_Map(Self::fixed_array_map(this)),
            length,
            DirectHandle_HeapObject::new_TheHole(Self::the_hole_value(this)),
            allocation,
        )
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewFixedArrayWithHoles(
        this: *mut Self,
        length: u32,
        allocation: AllocationType,
    ) -> Handle_FixedArray {
        if length == 0 {
            return Self::empty_fixed_array(Self::impl_(this) as *mut Self);
        }
        Self::NewFixedArrayWithFiller(
            this,
            DirectHandle_Map::new_Map(Self::fixed_array_map(this)),
            length,
            DirectHandle_HeapObject::new_TheHole(Self::the_hole_value(this)),
            allocation,
        )
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewFixedArrayWithFiller(
        this: *mut Self,
        map: DirectHandle_Map,
        length: u32,
        filler: DirectHandle_HeapObject,
        allocation: AllocationType,
    ) -> Handle_FixedArray {
        let result = Self::AllocateRawFixedArray(this, length, allocation);
        HeapObject::set_map_after_allocation_Isolate(
            result.op_arrow(),
            Self::isolate(this),
            map.op_deref(),
            SKIP_WRITE_BARRIER,
        );
        let array = Cast_FixedArray_HeapObject_Tagged(result, SourceLocation::CurrentIfDebug());
        FixedArrayBase::set_length(&raw mut (*array.op_arrow()).base.base, length);
        MemsetTagged_CompressedObjectSlot(
            TaggedArrayBase_FixedArray_Object::RawFieldOfFirstElement(
                array.op_arrow() as *const TaggedArrayBase_FixedArray_Object
            )
            .base,
            Tagged_MaybeObject::new_HeapObject(filler.op_deref()),
            length as usize,
        );
        handle_FixedArray(array, Self::isolate(this))
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewFixedArrayWithFiller(
        this: *mut Self,
        map: DirectHandle_Map,
        length: u32,
        filler: DirectHandle_HeapObject,
        allocation: AllocationType,
    ) -> Handle_FixedArray {
        let result = Self::AllocateRawFixedArray(this, length, allocation);
        HeapObject::set_map_after_allocation_LocalIsolate(
            result.op_arrow(),
            Self::isolate(this),
            map.op_deref(),
            SKIP_WRITE_BARRIER,
        );
        let array = Cast_FixedArray_HeapObject_Tagged(result, SourceLocation::CurrentIfDebug());
        FixedArrayBase::set_length(&raw mut (*array.op_arrow()).base.base, length);
        MemsetTagged_CompressedObjectSlot(
            TaggedArrayBase_FixedArray_Object::RawFieldOfFirstElement(
                array.op_arrow() as *const TaggedArrayBase_FixedArray_Object
            )
            .base,
            Tagged_MaybeObject::new_HeapObject(filler.op_deref()),
            length as usize,
        );
        handle_FixedArray_LocalIsolate_ptr(array, Self::isolate(this))
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewFixedArrayWithZeroes(
        this: *mut Self,
        length: u32,
        allocation: AllocationType,
    ) -> DirectHandle_FixedArray {
        if length == 0 {
            return DirectHandle_FixedArray::new_FixedArray(Self::empty_fixed_array(Self::impl_(this) as *mut Self));
        }
        if length > FixedArray::kMaxLength {
            FatalNoSecurityImpact(c"Invalid FixedArray size %d".as_ptr(), rt::va!(length));
        }
        let result = Self::AllocateRawFixedArray(this, length, allocation);
        HeapObject::set_map_after_allocation_Isolate(
            result.op_arrow(),
            Self::isolate(this),
            Tagged_Map::new_ReadOnly_Map(Self::read_only_roots(this).fixed_array_map()),
            SKIP_WRITE_BARRIER,
        );
        let array = Cast_FixedArray_HeapObject_Tagged(result, SourceLocation::CurrentIfDebug());
        FixedArrayBase::set_length(&raw mut (*array.op_arrow()).base.base, length);
        MemsetTagged_CompressedObjectSlot(
            TaggedArrayBase_FixedArray_Object::RawFieldOfFirstElement(
                array.op_arrow() as *const TaggedArrayBase_FixedArray_Object
            )
            .base,
            Tagged_MaybeObject::new_Smi(Smi::zero()),
            length as usize,
        );
        direct_handle_FixedArray(array, Self::isolate(this))
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewFixedArrayWithZeroes(
        this: *mut Self,
        length: u32,
        allocation: AllocationType,
    ) -> DirectHandle_FixedArray {
        if length == 0 {
            return DirectHandle_FixedArray::new_FixedArray(Self::empty_fixed_array(Self::impl_(this) as *mut Self));
        }
        if length > FixedArray::kMaxLength {
            FatalNoSecurityImpact(c"Invalid FixedArray size %d".as_ptr(), rt::va!(length));
        }
        let result = Self::AllocateRawFixedArray(this, length, allocation);
        HeapObject::set_map_after_allocation_LocalIsolate(
            result.op_arrow(),
            Self::isolate(this),
            Tagged_Map::new_ReadOnly_Map(Self::read_only_roots(this).fixed_array_map()),
            SKIP_WRITE_BARRIER,
        );
        let array = Cast_FixedArray_HeapObject_Tagged(result, SourceLocation::CurrentIfDebug());
        FixedArrayBase::set_length(&raw mut (*array.op_arrow()).base.base, length);
        MemsetTagged_CompressedObjectSlot(
            TaggedArrayBase_FixedArray_Object::RawFieldOfFirstElement(
                array.op_arrow() as *const TaggedArrayBase_FixedArray_Object
            )
            .base,
            Tagged_MaybeObject::new_Smi(Smi::zero()),
            length as usize,
        );
        direct_handle_FixedArray_LocalIsolate_ptr(array, Self::isolate(this))
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewFixedDoubleArray(
        this: *mut Self,
        length: u32,
        allocation: AllocationType,
    ) -> Handle_FixedArrayBase {
        FixedDoubleArray::New_Isolate(Self::isolate(this), length, allocation)
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewFixedDoubleArray(
        this: *mut Self,
        length: u32,
        allocation: AllocationType,
    ) -> Handle_FixedArrayBase {
        FixedDoubleArray::New_LocalIsolate(Self::isolate(this), length, allocation)
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewWeakFixedArrayWithMap(
        this: *mut Self,
        map: Tagged_Map,
        length: u32,
        allocation: AllocationType,
    ) -> Handle_WeakFixedArray {
        let result = Self::AllocateRawArray(
            this,
            TaggedArrayBase_WeakFixedArray_MaybeObject::SizeFor(length as i32),
            allocation,
            AllocationHint::new(),
            kTaggedAligned,
        );
        HeapObject::set_map_after_allocation_Isolate(result.op_arrow(), Self::isolate(this), map, SKIP_WRITE_BARRIER);
        let array = Cast_WeakFixedArray_HeapObject_Tagged(result, SourceLocation::CurrentIfDebug());
        FixedArrayBase::set_length(&raw mut (*array.op_arrow()).base.base, length);
        MemsetTagged_CompressedObjectSlot(
            CompressedObjectSlot::new_CompressedMaybeObjectSlot(
                TaggedArrayBase_WeakFixedArray_MaybeObject::RawFieldOfFirstElement(
                    array.op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject
                )
                .base,
            )
            .base,
            Tagged_MaybeObject::new_ReadOnly_Undefined(Self::read_only_roots(this).undefined_value()),
            length as usize,
        );
        handle_WeakFixedArray(array, Self::isolate(this))
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewWeakFixedArrayWithMap(
        this: *mut Self,
        map: Tagged_Map,
        length: u32,
        allocation: AllocationType,
    ) -> Handle_WeakFixedArray {
        let result = Self::AllocateRawArray(
            this,
            TaggedArrayBase_WeakFixedArray_MaybeObject::SizeFor(length as i32),
            allocation,
            AllocationHint::new(),
            kTaggedAligned,
        );
        HeapObject::set_map_after_allocation_LocalIsolate(
            result.op_arrow(),
            Self::isolate(this),
            map,
            SKIP_WRITE_BARRIER,
        );
        let array = Cast_WeakFixedArray_HeapObject_Tagged(result, SourceLocation::CurrentIfDebug());
        FixedArrayBase::set_length(&raw mut (*array.op_arrow()).base.base, length);
        MemsetTagged_CompressedObjectSlot(
            CompressedObjectSlot::new_CompressedMaybeObjectSlot(
                TaggedArrayBase_WeakFixedArray_MaybeObject::RawFieldOfFirstElement(
                    array.op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject
                )
                .base,
            )
            .base,
            Tagged_MaybeObject::new_ReadOnly_Undefined(Self::read_only_roots(this).undefined_value()),
            length as usize,
        );
        handle_WeakFixedArray_LocalIsolate_ptr(array, Self::isolate(this))
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewWeakFixedArray(this: *mut Self, length: u32, allocation: AllocationType) -> Handle_WeakFixedArray {
        WeakFixedArray::New_Isolate(Self::isolate(this), length, allocation, MaybeDirectHandle_Object::new())
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewWeakFixedArray(this: *mut Self, length: u32, allocation: AllocationType) -> Handle_WeakFixedArray {
        WeakFixedArray::New_LocalIsolate(Self::isolate(this), length, allocation, MaybeDirectHandle_Object::new())
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewTrustedWeakFixedArray(this: *mut Self, length: u32) -> Handle_TrustedWeakFixedArray {
        // TODO(saelo): Move this check to TrustedWeakFixedArray::New once we have a
        // RO trusted space.
        if length == 0 {
            return Self::empty_trusted_weak_fixed_array(this);
        }
        TrustedWeakFixedArray::New_Isolate(Self::isolate(this), length)
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewTrustedWeakFixedArray(this: *mut Self, length: u32) -> Handle_TrustedWeakFixedArray {
        // TODO(saelo): Move this check to TrustedWeakFixedArray::New once we have a
        // RO trusted space.
        if length == 0 {
            return Self::empty_trusted_weak_fixed_array(this);
        }
        TrustedWeakFixedArray::New_LocalIsolate(Self::isolate(this), length)
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewProtectedWeakFixedArray(this: *mut Self, length: u32) -> Handle_ProtectedWeakFixedArray {
        // TODO(saelo): Move this check to ProtectedWeakFixedArray::New once we have
        // a RO trusted space.
        if length == 0 {
            return Self::empty_protected_weak_fixed_array(this);
        }
        ProtectedWeakFixedArray::New_Isolate(Self::isolate(this), length)
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewProtectedWeakFixedArray(this: *mut Self, length: u32) -> Handle_ProtectedWeakFixedArray {
        // TODO(saelo): Move this check to ProtectedWeakFixedArray::New once we have
        // a RO trusted space.
        if length == 0 {
            return Self::empty_protected_weak_fixed_array(this);
        }
        ProtectedWeakFixedArray::New_LocalIsolate(Self::isolate(this), length)
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewByteArray(
        this: *mut Self,
        length: u32,
        allocation: AllocationType,
        alignment: AllocationAlignment,
    ) -> Handle_ByteArray {
        ByteArray::New_Isolate(Self::isolate(this), length, allocation, alignment)
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewByteArray(
        this: *mut Self,
        length: u32,
        allocation: AllocationType,
        alignment: AllocationAlignment,
    ) -> Handle_ByteArray {
        ByteArray::New_LocalIsolate(Self::isolate(this), length, allocation, alignment)
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewTrustedByteArray(
        this: *mut Self,
        length: u32,
        allocation_type: AllocationType,
    ) -> Handle_TrustedByteArray {
        if length == 0 {
            return Self::empty_trusted_byte_array(this);
        }
        TrustedByteArray::New_Isolate(Self::isolate(this), length, allocation_type)
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewTrustedByteArray(
        this: *mut Self,
        length: u32,
        allocation_type: AllocationType,
    ) -> Handle_TrustedByteArray {
        if length == 0 {
            return Self::empty_trusted_byte_array(this);
        }
        TrustedByteArray::New_LocalIsolate(Self::isolate(this), length, allocation_type)
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewDeoptimizationLiteralArray(
        this: *mut Self,
        length: u32,
    ) -> DirectHandle_DeoptimizationLiteralArray {
        DirectHandle_DeoptimizationLiteralArray::new_DeoptimizationLiteralArray(TrustedCast_7fbf(
            Self::NewTrustedWeakFixedArray(this, length),
            SourceLocation::CurrentIfDebug(),
        ))
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewDeoptimizationLiteralArray(
        this: *mut Self,
        length: u32,
    ) -> DirectHandle_DeoptimizationLiteralArray {
        DirectHandle_DeoptimizationLiteralArray::new_DeoptimizationLiteralArray(TrustedCast_7fbf(
            Self::NewTrustedWeakFixedArray(this, length),
            SourceLocation::CurrentIfDebug(),
        ))
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewDeoptimizationFrameTranslation(
        this: *mut Self,
        length: u32,
    ) -> DirectHandle_DeoptimizationFrameTranslation {
        DirectHandle_DeoptimizationFrameTranslation::new_DeoptimizationFrameTranslation(TrustedCast_07e3(
            Self::NewTrustedByteArray(this, length, allocation_type::kTrusted),
            SourceLocation::CurrentIfDebug(),
        ))
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewDeoptimizationFrameTranslation(
        this: *mut Self,
        length: u32,
    ) -> DirectHandle_DeoptimizationFrameTranslation {
        DirectHandle_DeoptimizationFrameTranslation::new_DeoptimizationFrameTranslation(TrustedCast_07e3(
            Self::NewTrustedByteArray(this, length, allocation_type::kTrusted),
            SourceLocation::CurrentIfDebug(),
        ))
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewBytecodeArray(
        this: *mut Self,
        length: i32,
        raw_bytecodes: *const u8,
        frame_size: i32,
        parameter_count: u16,
        max_arguments: u16,
        constant_pool: DirectHandle_TrustedFixedArray,
        handler_table: DirectHandle_TrustedByteArray,
    ) -> Handle_BytecodeArray {
        if length < 0 || length > BytecodeArray::kMaxLength {
            FatalNoSecurityImpact(c"Fatal JavaScript invalid size error %d".as_ptr(), rt::va!(length));
        }
        let wrapper = Self::NewBytecodeWrapper(this, allocation_type::kOld);
        let size = BytecodeArray::SizeFor(length);
        let result = Self::AllocateRawWithImmortalMap(
            this,
            size,
            allocation_type::kTrusted,
            Tagged_Map::new_ReadOnly_Map(Self::read_only_roots(this).bytecode_array_map()),
            kTaggedAligned,
            AllocationHint::new(),
        );
        let instance = TrustedCast_BytecodeArray_HeapObject_Tagged(result, SourceLocation::CurrentIfDebug());
        // BytecodeArrays are initially unpublished and are only published to the
        // sandbox after bytecode verification.
        ExposedTrustedObject::InitDontPublish(instance.op_arrow() as *mut ExposedTrustedObject, Self::isolate(this));
        BytecodeArray::set_length(instance.op_arrow(), length);
        BytecodeArray::set_frame_size(instance.op_arrow(), frame_size);
        BytecodeArray::set_parameter_count(instance.op_arrow(), parameter_count);
        BytecodeArray::set_max_arguments(instance.op_arrow(), max_arguments);
        BytecodeArray::set_incoming_new_target_or_generator_register(instance.op_arrow(), Register::invalid_value());
        BytecodeArray::set_constant_pool(instance.op_arrow(), constant_pool.op_deref(), UPDATE_WRITE_BARRIER);
        BytecodeArray::set_handler_table(instance.op_arrow(), handler_table.op_deref(), UPDATE_WRITE_BARRIER);
        BytecodeArray::clear_source_position_table(instance.op_arrow(), kReleaseStore);
        BytecodeArray::set_wrapper(instance.op_arrow(), wrapper.op_deref(), UPDATE_WRITE_BARRIER);
        CopyBytes_u8(
            BytecodeArray::GetFirstBytecodeAddress(instance.op_arrow()) as *mut u8,
            raw_bytecodes,
            length as usize,
        );
        BytecodeArray::clear_padding(instance.op_arrow());
        handle_BytecodeArray(instance, Self::isolate(this))
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewBytecodeArray(
        this: *mut Self,
        length: i32,
        raw_bytecodes: *const u8,
        frame_size: i32,
        parameter_count: u16,
        max_arguments: u16,
        constant_pool: DirectHandle_TrustedFixedArray,
        handler_table: DirectHandle_TrustedByteArray,
    ) -> Handle_BytecodeArray {
        if length < 0 || length > BytecodeArray::kMaxLength {
            FatalNoSecurityImpact(c"Fatal JavaScript invalid size error %d".as_ptr(), rt::va!(length));
        }
        let wrapper = Self::NewBytecodeWrapper(this, allocation_type::kOld);
        let size = BytecodeArray::SizeFor(length);
        let result = Self::AllocateRawWithImmortalMap(
            this,
            size,
            allocation_type::kTrusted,
            Tagged_Map::new_ReadOnly_Map(Self::read_only_roots(this).bytecode_array_map()),
            kTaggedAligned,
            AllocationHint::new(),
        );
        let instance = TrustedCast_BytecodeArray_HeapObject_Tagged(result, SourceLocation::CurrentIfDebug());
        // BytecodeArrays are initially unpublished and are only published to the
        // sandbox after bytecode verification.
        ExposedTrustedObject::InitDontPublish_LocalIsolate_ptr(
            instance.op_arrow() as *mut ExposedTrustedObject,
            Self::isolate(this),
        );
        BytecodeArray::set_length(instance.op_arrow(), length);
        BytecodeArray::set_frame_size(instance.op_arrow(), frame_size);
        BytecodeArray::set_parameter_count(instance.op_arrow(), parameter_count);
        BytecodeArray::set_max_arguments(instance.op_arrow(), max_arguments);
        BytecodeArray::set_incoming_new_target_or_generator_register(instance.op_arrow(), Register::invalid_value());
        BytecodeArray::set_constant_pool(instance.op_arrow(), constant_pool.op_deref(), UPDATE_WRITE_BARRIER);
        BytecodeArray::set_handler_table(instance.op_arrow(), handler_table.op_deref(), UPDATE_WRITE_BARRIER);
        BytecodeArray::clear_source_position_table(instance.op_arrow(), kReleaseStore);
        BytecodeArray::set_wrapper(instance.op_arrow(), wrapper.op_deref(), UPDATE_WRITE_BARRIER);
        CopyBytes_u8(
            BytecodeArray::GetFirstBytecodeAddress(instance.op_arrow()) as *mut u8,
            raw_bytecodes,
            length as usize,
        );
        BytecodeArray::clear_padding(instance.op_arrow());
        handle_BytecodeArray_LocalIsolate_ptr(instance, Self::isolate(this))
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewBytecodeWrapper(this: *mut Self, allocation: AllocationType) -> DirectHandle_BytecodeWrapper {
        Self::New_BytecodeWrapper(this, allocation)
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewBytecodeWrapper(this: *mut Self, allocation: AllocationType) -> DirectHandle_BytecodeWrapper {
        Self::New_BytecodeWrapper(this, allocation)
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewScript(
        this: *mut Self,
        source: DirectHandle_Union_String__Undefined,
        script_event_type: ScriptEventType,
    ) -> Handle_Script {
        Self::NewScriptWithId(this, source, Isolate::GetNextScriptId(Self::isolate(this)), script_event_type)
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewScript(
        this: *mut Self,
        source: DirectHandle_Union_String__Undefined,
        script_event_type: ScriptEventType,
    ) -> Handle_Script {
        Self::NewScriptWithId(this, source, LocalIsolate::GetNextScriptId(Self::isolate(this)), script_event_type)
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewScriptWithId(
        this: *mut Self,
        mut source: DirectHandle_Union_String__Undefined,
        mut script_id: i32,
        script_event_type: ScriptEventType,
    ) -> Handle_Script {
        // Create and initialize script object.
        let script = indirect_handle_Script(
            Self::New_Script_1_057e(this, &raw mut source, &raw mut script_id),
            Self::isolate(this),
        );
        Factory::ProcessNewScript(Self::impl_(this), DirectHandle_Script::new_Script(script), script_event_type);
        script
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewScriptWithId(
        this: *mut Self,
        mut source: DirectHandle_Union_String__Undefined,
        mut script_id: i32,
        script_event_type: ScriptEventType,
    ) -> Handle_Script {
        // Create and initialize script object.
        let script = indirect_handle_Script_LocalIsolate_ptr(
            Self::New_Script_1_7ff0(this, &raw mut source, &raw mut script_id),
            Self::isolate(this),
        );
        LocalFactory::ProcessNewScript(Self::impl_(this), DirectHandle_Script::new_Script(script), script_event_type);
        script
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewSloppyArgumentsElements(
        this: *mut Self,
        length: u32,
        context: DirectHandle_Context,
        arguments: DirectHandle_FixedArray,
        allocation: AllocationType,
    ) -> DirectHandle_SloppyArgumentsElements {
        let result = Cast_7dfa(
            Self::AllocateRawWithImmortalMap(
                this,
                TaggedArrayBase_bd90::SizeFor(length as i32),
                allocation,
                Tagged_Map::new_ReadOnly_Map(Self::read_only_roots(this).sloppy_arguments_elements_map()),
                kTaggedAligned,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let write_barrier_mode: WriteBarrierMode =
            if allocation == allocation_type::kYoung { SKIP_WRITE_BARRIER } else { UPDATE_WRITE_BARRIER };
        FixedArrayBase::set_length(&raw mut (*result.op_arrow()).base.base, length);
        SloppyArgumentsElements::set_context(result.op_arrow(), context.op_deref(), write_barrier_mode);
        SloppyArgumentsElements::set_arguments(
            result.op_arrow(),
            Tagged_803d::new_FixedArray(arguments.op_deref()),
            write_barrier_mode,
        );
        direct_handle_SloppyArgumentsElements(result, Self::isolate(this))
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewSloppyArgumentsElements(
        this: *mut Self,
        length: u32,
        context: DirectHandle_Context,
        arguments: DirectHandle_FixedArray,
        allocation: AllocationType,
    ) -> DirectHandle_SloppyArgumentsElements {
        let result = Cast_7dfa(
            Self::AllocateRawWithImmortalMap(
                this,
                TaggedArrayBase_bd90::SizeFor(length as i32),
                allocation,
                Tagged_Map::new_ReadOnly_Map(Self::read_only_roots(this).sloppy_arguments_elements_map()),
                kTaggedAligned,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let write_barrier_mode: WriteBarrierMode =
            if allocation == allocation_type::kYoung { SKIP_WRITE_BARRIER } else { UPDATE_WRITE_BARRIER };
        FixedArrayBase::set_length(&raw mut (*result.op_arrow()).base.base, length);
        SloppyArgumentsElements::set_context(result.op_arrow(), context.op_deref(), write_barrier_mode);
        SloppyArgumentsElements::set_arguments(
            result.op_arrow(),
            Tagged_803d::new_FixedArray(arguments.op_deref()),
            write_barrier_mode,
        );
        direct_handle_SloppyArgumentsElements_LocalIsolate_ptr(result, Self::isolate(this))
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewArrayList(this: *mut Self, size: u32, allocation: AllocationType) -> DirectHandle_ArrayList {
        ArrayList::New_Isolate(Self::isolate(this), size, allocation)
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewArrayList(this: *mut Self, size: u32, allocation: AllocationType) -> DirectHandle_ArrayList {
        ArrayList::New_LocalIsolate(Self::isolate(this), size, allocation)
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewSharedFunctionInfoForLiteral(
        this: *mut Self,
        literal: *mut FunctionLiteral,
        script: DirectHandle_Script,
        is_toplevel: bool,
    ) -> Handle_SharedFunctionInfo {
        let kind = FunctionLiteral::kind(literal);
        let shared = Self::NewSharedFunctionInfo_MaybeDirectHandle_String_(
            this,
            MaybeDirectHandle_String_::new_String__MaybeHandle_String_(FunctionLiteral::GetName_Isolate(
                literal,
                Self::isolate(this),
            )),
            MaybeDirectHandle_HeapObject::new(),
            builtin::CompileLazy,
            0,
            kDontAdapt,
            kind,
        );
        SharedFunctionInfo::set_function_literal_id(
            shared.op_arrow().op_arrow(),
            FunctionLiteral::function_literal_id(literal),
            kRelaxedStore,
        );
        FunctionLiteral::set_shared_function_info(literal, shared);
        SharedFunctionInfo::InitFromFunctionLiteral_Isolate(Self::isolate(this), literal, is_toplevel);
        SharedFunctionInfo::SetScript(
            shared.op_arrow().op_arrow(),
            IsolateForSandbox::new_Isolate(Self::isolate(this)),
            Self::read_only_roots(this),
            script.op_deref().base,
            FunctionLiteral::function_literal_id(literal),
            false,
        );
        shared
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewSharedFunctionInfoForLiteral(
        this: *mut Self,
        literal: *mut FunctionLiteral,
        script: DirectHandle_Script,
        is_toplevel: bool,
    ) -> Handle_SharedFunctionInfo {
        let kind = FunctionLiteral::kind(literal);
        let shared = Self::NewSharedFunctionInfo_MaybeDirectHandle_String_(
            this,
            MaybeDirectHandle_String_::new_String__MaybeHandle_String_(FunctionLiteral::GetName_LocalIsolate(
                literal,
                Self::isolate(this),
            )),
            MaybeDirectHandle_HeapObject::new(),
            builtin::CompileLazy,
            0,
            kDontAdapt,
            kind,
        );
        SharedFunctionInfo::set_function_literal_id(
            shared.op_arrow().op_arrow(),
            FunctionLiteral::function_literal_id(literal),
            kRelaxedStore,
        );
        FunctionLiteral::set_shared_function_info(literal, shared);
        SharedFunctionInfo::InitFromFunctionLiteral_LocalIsolate(Self::isolate(this), literal, is_toplevel);
        SharedFunctionInfo::SetScript(
            shared.op_arrow().op_arrow(),
            IsolateForSandbox::new_LocalIsolate(Self::isolate(this)),
            Self::read_only_roots(this),
            script.op_deref().base,
            FunctionLiteral::function_literal_id(literal),
            false,
        );
        shared
    }
}

impl FactoryBase_Factory {
    pub unsafe fn CloneSharedFunctionInfo(
        this: *mut Self,
        mut other: DirectHandle_SharedFunctionInfo,
    ) -> Handle_SharedFunctionInfo {
        indirect_handle_SharedFunctionInfo(
            Self::New_6eaa(this, &raw mut other, &mut Self::isolate(this)),
            Self::isolate(this),
        )
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn CloneSharedFunctionInfo(
        this: *mut Self,
        mut other: DirectHandle_SharedFunctionInfo,
    ) -> Handle_SharedFunctionInfo {
        indirect_handle_SharedFunctionInfo_LocalIsolate_ptr(
            Self::New_c525(this, &raw mut other, &mut Self::isolate(this)),
            Self::isolate(this),
        )
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewSharedFunctionInfoWrapper(
        this: *mut Self,
        sfi: DirectHandle_SharedFunctionInfo,
    ) -> DirectHandle_SharedFunctionInfoWrapper {
        let map = Tagged_Map::new_ReadOnly_Map(Self::read_only_roots(this).shared_function_info_wrapper_map());
        let wrapper = TrustedCast_8b9a(
            Self::NewWithImmortalMap(this, map, allocation_type::kTrusted),
            SourceLocation::CurrentIfDebug(),
        );
        SharedFunctionInfoWrapper::set_shared_info(wrapper.op_arrow(), sfi.op_deref(), UPDATE_WRITE_BARRIER);
        direct_handle_SharedFunctionInfoWrapper(wrapper, Self::isolate(this))
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewSharedFunctionInfoWrapper(
        this: *mut Self,
        sfi: DirectHandle_SharedFunctionInfo,
    ) -> DirectHandle_SharedFunctionInfoWrapper {
        let map = Tagged_Map::new_ReadOnly_Map(Self::read_only_roots(this).shared_function_info_wrapper_map());
        let wrapper = TrustedCast_8b9a(
            Self::NewWithImmortalMap(this, map, allocation_type::kTrusted),
            SourceLocation::CurrentIfDebug(),
        );
        SharedFunctionInfoWrapper::set_shared_info(wrapper.op_arrow(), sfi.op_deref(), UPDATE_WRITE_BARRIER);
        direct_handle_SharedFunctionInfoWrapper_LocalIsolate_ptr(wrapper, Self::isolate(this))
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewPreparseData(this: *mut Self, data_length: i32, children_length: i32) -> Handle_PreparseData {
        let size = PreparseData::SizeFor(data_length, children_length);
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size,
            allocation_type::kOld,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let p_1 = HeapObject::op_new(size_of::<PreparseData>(), &raw const witness) as *mut PreparseData;
        PreparseData::ctor(p_1, &raw const witness, data_length, children_length);
        handle_PreparseData(p_1, Self::isolate(this))
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewPreparseData(this: *mut Self, data_length: i32, children_length: i32) -> Handle_PreparseData {
        let size = PreparseData::SizeFor(data_length, children_length);
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size,
            allocation_type::kOld,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let p_1 = HeapObject::op_new(size_of::<PreparseData>(), &raw const witness) as *mut PreparseData;
        PreparseData::ctor(p_1, &raw const witness, data_length, children_length);
        handle_PreparseData_LocalIsolate_ptr(p_1, Self::isolate(this))
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewUncompiledDataWithoutPreparseData(
        this: *mut Self,
        inferred_name: DirectHandle_String_,
        start_position: i32,
        end_position: i32,
    ) -> DirectHandle_8f68 {
        let size = size_of::<UncompiledDataWithoutPreparseData>() as i32;
        let map = Tagged_Map::new_ReadOnly_Map(Self::read_only_roots(this).uncompiled_data_without_preparse_data_map());
        let result = TrustedCast_8258(
            Self::AllocateRawWithImmortalMap(
                this,
                size,
                allocation_type::kTrusted,
                map,
                kTaggedAligned,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        UncompiledData::set_inferred_name(
            result.op_arrow() as *mut UncompiledData,
            inferred_name.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        UncompiledData::set_start_position(result.op_arrow() as *mut UncompiledData, start_position);
        UncompiledData::set_end_position(result.op_arrow() as *mut UncompiledData, end_position);
        ExposedTrustedObject::InitAndPublish(&raw mut (*result.op_arrow()).base.base, Self::isolate(this));
        direct_handle_f435(result, Self::isolate(this))
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewUncompiledDataWithoutPreparseData(
        this: *mut Self,
        inferred_name: DirectHandle_String_,
        start_position: i32,
        end_position: i32,
    ) -> DirectHandle_8f68 {
        let size = size_of::<UncompiledDataWithoutPreparseData>() as i32;
        let map = Tagged_Map::new_ReadOnly_Map(Self::read_only_roots(this).uncompiled_data_without_preparse_data_map());
        let result = TrustedCast_8258(
            Self::AllocateRawWithImmortalMap(
                this,
                size,
                allocation_type::kTrusted,
                map,
                kTaggedAligned,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        UncompiledData::set_inferred_name(
            result.op_arrow() as *mut UncompiledData,
            inferred_name.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        UncompiledData::set_start_position(result.op_arrow() as *mut UncompiledData, start_position);
        UncompiledData::set_end_position(result.op_arrow() as *mut UncompiledData, end_position);
        ExposedTrustedObject::InitAndPublish_LocalIsolate_ptr(
            &raw mut (*result.op_arrow()).base.base,
            Self::isolate(this),
        );
        direct_handle_a9fb(result, Self::isolate(this))
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewUncompiledDataWithPreparseData(
        this: *mut Self,
        inferred_name: DirectHandle_String_,
        start_position: i32,
        end_position: i32,
        preparse_data: DirectHandle_PreparseData,
    ) -> DirectHandle_UncompiledDataWithPreparseData {
        let size = size_of::<UncompiledDataWithPreparseData>() as i32;
        let map = Tagged_Map::new_ReadOnly_Map(Self::read_only_roots(this).uncompiled_data_with_preparse_data_map());
        let result = TrustedCast_b4a2(
            Self::AllocateRawWithImmortalMap(
                this,
                size,
                allocation_type::kTrusted,
                map,
                kTaggedAligned,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        UncompiledData::set_inferred_name(
            result.op_arrow() as *mut UncompiledData,
            inferred_name.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        UncompiledData::set_start_position(result.op_arrow() as *mut UncompiledData, start_position);
        UncompiledData::set_end_position(result.op_arrow() as *mut UncompiledData, end_position);
        UncompiledDataWithPreparseData::set_preparse_data(
            result.op_arrow(),
            preparse_data.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        ExposedTrustedObject::InitAndPublish(&raw mut (*result.op_arrow()).base.base, Self::isolate(this));
        direct_handle_UncompiledDataWithPreparseData(result, Self::isolate(this))
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewUncompiledDataWithPreparseData(
        this: *mut Self,
        inferred_name: DirectHandle_String_,
        start_position: i32,
        end_position: i32,
        preparse_data: DirectHandle_PreparseData,
    ) -> DirectHandle_UncompiledDataWithPreparseData {
        let size = size_of::<UncompiledDataWithPreparseData>() as i32;
        let map = Tagged_Map::new_ReadOnly_Map(Self::read_only_roots(this).uncompiled_data_with_preparse_data_map());
        let result = TrustedCast_b4a2(
            Self::AllocateRawWithImmortalMap(
                this,
                size,
                allocation_type::kTrusted,
                map,
                kTaggedAligned,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        UncompiledData::set_inferred_name(
            result.op_arrow() as *mut UncompiledData,
            inferred_name.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        UncompiledData::set_start_position(result.op_arrow() as *mut UncompiledData, start_position);
        UncompiledData::set_end_position(result.op_arrow() as *mut UncompiledData, end_position);
        UncompiledDataWithPreparseData::set_preparse_data(
            result.op_arrow(),
            preparse_data.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        ExposedTrustedObject::InitAndPublish_LocalIsolate_ptr(
            &raw mut (*result.op_arrow()).base.base,
            Self::isolate(this),
        );
        direct_handle_UncompiledDataWithPreparseData_LocalIsolate_ptr(result, Self::isolate(this))
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewUncompiledDataWithoutPreparseDataWithJob(
        this: *mut Self,
        inferred_name: DirectHandle_String_,
        start_position: i32,
        end_position: i32,
    ) -> DirectHandle_851e {
        let size = size_of::<UncompiledDataWithoutPreparseDataWithJob>() as i32;
        let map = Tagged_Map::new_ReadOnly_Map(
            Self::read_only_roots(this).uncompiled_data_without_preparse_data_with_job_map(),
        );
        let result = TrustedCast_671c(
            Self::AllocateRawWithImmortalMap(
                this,
                size,
                allocation_type::kTrusted,
                map,
                kTaggedAligned,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        UncompiledData::set_inferred_name(
            &raw mut (*result.op_arrow()).base.base,
            inferred_name.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        UncompiledData::set_start_position(&raw mut (*result.op_arrow()).base.base, start_position);
        UncompiledData::set_end_position(&raw mut (*result.op_arrow()).base.base, end_position);
        UncompiledDataWithoutPreparseDataWithJob::set_job(result.op_arrow(), kNullAddress);
        ExposedTrustedObject::InitAndPublish(&raw mut (*result.op_arrow()).base.base.base, Self::isolate(this));
        direct_handle_5bee(result, Self::isolate(this))
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewUncompiledDataWithoutPreparseDataWithJob(
        this: *mut Self,
        inferred_name: DirectHandle_String_,
        start_position: i32,
        end_position: i32,
    ) -> DirectHandle_851e {
        let size = size_of::<UncompiledDataWithoutPreparseDataWithJob>() as i32;
        let map = Tagged_Map::new_ReadOnly_Map(
            Self::read_only_roots(this).uncompiled_data_without_preparse_data_with_job_map(),
        );
        let result = TrustedCast_671c(
            Self::AllocateRawWithImmortalMap(
                this,
                size,
                allocation_type::kTrusted,
                map,
                kTaggedAligned,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        UncompiledData::set_inferred_name(
            &raw mut (*result.op_arrow()).base.base,
            inferred_name.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        UncompiledData::set_start_position(&raw mut (*result.op_arrow()).base.base, start_position);
        UncompiledData::set_end_position(&raw mut (*result.op_arrow()).base.base, end_position);
        UncompiledDataWithoutPreparseDataWithJob::set_job(result.op_arrow(), kNullAddress);
        ExposedTrustedObject::InitAndPublish_LocalIsolate_ptr(
            &raw mut (*result.op_arrow()).base.base.base,
            Self::isolate(this),
        );
        direct_handle_4e7b(result, Self::isolate(this))
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewUncompiledDataWithPreparseDataAndJob(
        this: *mut Self,
        inferred_name: DirectHandle_String_,
        start_position: i32,
        end_position: i32,
        preparse_data: DirectHandle_PreparseData,
    ) -> DirectHandle_0855 {
        let size = size_of::<UncompiledDataWithPreparseDataAndJob>() as i32;
        let map =
            Tagged_Map::new_ReadOnly_Map(Self::read_only_roots(this).uncompiled_data_with_preparse_data_and_job_map());
        let result = TrustedCast_d7da(
            Self::AllocateRawWithImmortalMap(
                this,
                size,
                allocation_type::kTrusted,
                map,
                kTaggedAligned,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        UncompiledData::set_inferred_name(
            &raw mut (*result.op_arrow()).base.base,
            inferred_name.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        UncompiledData::set_start_position(&raw mut (*result.op_arrow()).base.base, start_position);
        UncompiledData::set_end_position(&raw mut (*result.op_arrow()).base.base, end_position);
        UncompiledDataWithPreparseData::set_preparse_data(
            result.op_arrow() as *mut UncompiledDataWithPreparseData,
            preparse_data.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        UncompiledDataWithPreparseDataAndJob::set_job(result.op_arrow(), kNullAddress);
        ExposedTrustedObject::InitAndPublish(&raw mut (*result.op_arrow()).base.base.base, Self::isolate(this));
        direct_handle_b090(result, Self::isolate(this))
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewUncompiledDataWithPreparseDataAndJob(
        this: *mut Self,
        inferred_name: DirectHandle_String_,
        start_position: i32,
        end_position: i32,
        preparse_data: DirectHandle_PreparseData,
    ) -> DirectHandle_0855 {
        let size = size_of::<UncompiledDataWithPreparseDataAndJob>() as i32;
        let map =
            Tagged_Map::new_ReadOnly_Map(Self::read_only_roots(this).uncompiled_data_with_preparse_data_and_job_map());
        let result = TrustedCast_d7da(
            Self::AllocateRawWithImmortalMap(
                this,
                size,
                allocation_type::kTrusted,
                map,
                kTaggedAligned,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        UncompiledData::set_inferred_name(
            &raw mut (*result.op_arrow()).base.base,
            inferred_name.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        UncompiledData::set_start_position(&raw mut (*result.op_arrow()).base.base, start_position);
        UncompiledData::set_end_position(&raw mut (*result.op_arrow()).base.base, end_position);
        UncompiledDataWithPreparseData::set_preparse_data(
            result.op_arrow() as *mut UncompiledDataWithPreparseData,
            preparse_data.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        UncompiledDataWithPreparseDataAndJob::set_job(result.op_arrow(), kNullAddress);
        ExposedTrustedObject::InitAndPublish_LocalIsolate_ptr(
            &raw mut (*result.op_arrow()).base.base.base,
            Self::isolate(this),
        );
        direct_handle_a47e(result, Self::isolate(this))
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewSharedFunctionInfo_MaybeDirectHandle_String_(
        this: *mut Self,
        maybe_name: MaybeDirectHandle_String_,
        maybe_function_data: MaybeDirectHandle_HeapObject,
        builtin: Builtin,
        len: i32,
        adapt: AdaptArguments,
        kind: FunctionKind,
    ) -> Handle_SharedFunctionInfo {
        let shared = Self::NewSharedFunctionInfo(this, allocation_type::kOld);
        let raw: Tagged_SharedFunctionInfo = shared.op_deref();
        // Function names are assumed to be flat elsewhere.
        let mut shared_name = DirectHandle_String_::new();
        let has_shared_name: bool = maybe_name.ToHandle_String_(&raw mut shared_name);
        if has_shared_name {
            SharedFunctionInfo::set_name_or_scope_info(
                raw.op_arrow(),
                Tagged_Union_Smi_String__ScopeInfo::new_String_(shared_name.op_deref()),
                kReleaseStore,
                UPDATE_WRITE_BARRIER,
            );
        }
        let mut function_data = DirectHandle_HeapObject::new();
        if maybe_function_data.ToHandle_HeapObject(&raw mut function_data) {
            if IsExposedTrustedObject(function_data.op_deref()) {
                SharedFunctionInfo::SetTrustedData(
                    raw.op_arrow(),
                    TrustedCast_cd9e(function_data.op_deref(), SourceLocation::CurrentIfDebug()),
                    UPDATE_WRITE_BARRIER,
                );
            } else {
                SharedFunctionInfo::SetUntrustedData(
                    raw.op_arrow(),
                    Tagged_Object::new_TaggedImpl_1_usize(function_data.op_deref().base),
                    UPDATE_WRITE_BARRIER,
                );
            }
        } else if Builtins::IsBuiltinId_Builtin(builtin) {
            SharedFunctionInfo::set_builtin_id(raw.op_arrow(), builtin);
        }
        SharedFunctionInfo::CalculateConstructAsBuiltin(raw.op_arrow());
        SharedFunctionInfo::set_kind(raw.op_arrow(), kind);
        if *AdaptArguments::to_bool_ref(&raw const adapt) {
            SharedFunctionInfo::set_formal_parameter_count(raw.op_arrow(), JSParameterCount(len) as u16);
        } else {
            SharedFunctionInfo::DontAdaptArguments(raw.op_arrow());
        }
        SharedFunctionInfo::set_length(raw.op_arrow(), len as u16);
        shared
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewSharedFunctionInfo_MaybeDirectHandle_String_(
        this: *mut Self,
        maybe_name: MaybeDirectHandle_String_,
        maybe_function_data: MaybeDirectHandle_HeapObject,
        builtin: Builtin,
        len: i32,
        adapt: AdaptArguments,
        kind: FunctionKind,
    ) -> Handle_SharedFunctionInfo {
        let shared = Self::NewSharedFunctionInfo(this, allocation_type::kOld);
        let raw: Tagged_SharedFunctionInfo = shared.op_deref();
        // Function names are assumed to be flat elsewhere.
        let mut shared_name = DirectHandle_String_::new();
        let has_shared_name: bool = maybe_name.ToHandle_String_(&raw mut shared_name);
        if has_shared_name {
            SharedFunctionInfo::set_name_or_scope_info(
                raw.op_arrow(),
                Tagged_Union_Smi_String__ScopeInfo::new_String_(shared_name.op_deref()),
                kReleaseStore,
                UPDATE_WRITE_BARRIER,
            );
        }
        let mut function_data = DirectHandle_HeapObject::new();
        if maybe_function_data.ToHandle_HeapObject(&raw mut function_data) {
            if IsExposedTrustedObject(function_data.op_deref()) {
                SharedFunctionInfo::SetTrustedData(
                    raw.op_arrow(),
                    TrustedCast_cd9e(function_data.op_deref(), SourceLocation::CurrentIfDebug()),
                    UPDATE_WRITE_BARRIER,
                );
            } else {
                SharedFunctionInfo::SetUntrustedData(
                    raw.op_arrow(),
                    Tagged_Object::new_TaggedImpl_1_usize(function_data.op_deref().base),
                    UPDATE_WRITE_BARRIER,
                );
            }
        } else if Builtins::IsBuiltinId_Builtin(builtin) {
            SharedFunctionInfo::set_builtin_id(raw.op_arrow(), builtin);
        }
        SharedFunctionInfo::CalculateConstructAsBuiltin(raw.op_arrow());
        SharedFunctionInfo::set_kind(raw.op_arrow(), kind);
        if *AdaptArguments::to_bool_ref(&raw const adapt) {
            SharedFunctionInfo::set_formal_parameter_count(raw.op_arrow(), JSParameterCount(len) as u16);
        } else {
            SharedFunctionInfo::DontAdaptArguments(raw.op_arrow());
        }
        SharedFunctionInfo::set_length(raw.op_arrow(), len as u16);
        shared
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewObjectBoilerplateDescription(
        this: *mut Self,
        boilerplate: u32,
        backing_store_size: u32,
    ) -> Handle_ObjectBoilerplateDescription {
        ObjectBoilerplateDescription::New_Isolate(
            Self::isolate(this),
            boilerplate,
            backing_store_size,
            allocation_type::kOld,
        )
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewObjectBoilerplateDescription(
        this: *mut Self,
        boilerplate: u32,
        backing_store_size: u32,
    ) -> Handle_ObjectBoilerplateDescription {
        ObjectBoilerplateDescription::New_LocalIsolate(
            Self::isolate(this),
            boilerplate,
            backing_store_size,
            allocation_type::kOld,
        )
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewArrayBoilerplateDescription(
        this: *mut Self,
        mut elements_kind: ElementsKind,
        mut constant_values: DirectHandle_FixedArrayBase,
    ) -> Handle_ArrayBoilerplateDescription {
        indirect_handle_ArrayBoilerplateDescription(
            Self::New_4d19(this, &raw mut elements_kind, &raw mut constant_values),
            Self::isolate(this),
        )
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewArrayBoilerplateDescription(
        this: *mut Self,
        mut elements_kind: ElementsKind,
        mut constant_values: DirectHandle_FixedArrayBase,
    ) -> Handle_ArrayBoilerplateDescription {
        indirect_handle_ArrayBoilerplateDescription_LocalIsolate_ptr(
            Self::New_98b5(this, &raw mut elements_kind, &raw mut constant_values),
            Self::isolate(this),
        )
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewRegExpDataWrapper(this: *mut Self) -> DirectHandle_RegExpDataWrapper {
        Self::New_RegExpDataWrapper_1(this)
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewRegExpDataWrapper(this: *mut Self) -> DirectHandle_RegExpDataWrapper {
        Self::New_RegExpDataWrapper_1(this)
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewRegExpBoilerplateDescription(
        this: *mut Self,
        mut data: DirectHandle_RegExpData,
        mut flags: Tagged_Smi,
    ) -> DirectHandle_RegExpBoilerplateDescription {
        Self::New_c5da(this, &raw mut data, &raw mut flags)
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewRegExpBoilerplateDescription(
        this: *mut Self,
        mut data: DirectHandle_RegExpData,
        mut flags: Tagged_Smi,
    ) -> DirectHandle_RegExpBoilerplateDescription {
        Self::New_fc41(this, &raw mut data, &raw mut flags)
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewTemplateObjectDescription(
        this: *mut Self,
        mut raw_strings: DirectHandle_FixedArray,
        mut cooked_strings: DirectHandle_FixedArray,
    ) -> Handle_TemplateObjectDescription {
        indirect_handle_TemplateObjectDescription(
            Self::New_65da(this, &raw mut raw_strings, &raw mut cooked_strings),
            Self::isolate(this),
        )
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewTemplateObjectDescription(
        this: *mut Self,
        mut raw_strings: DirectHandle_FixedArray,
        mut cooked_strings: DirectHandle_FixedArray,
    ) -> Handle_TemplateObjectDescription {
        indirect_handle_TemplateObjectDescription_LocalIsolate_ptr(
            Self::New_1c42(this, &raw mut raw_strings, &raw mut cooked_strings),
            Self::isolate(this),
        )
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewFeedbackMetadata(
        this: *mut Self,
        slot_count: i32,
        create_closure_slot_count: i32,
        allocation: AllocationType,
    ) -> Handle_FeedbackMetadata {
        let size = FeedbackMetadata::SizeFor(slot_count, create_closure_slot_count);
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(&raw mut witness, this, size, allocation, kTaggedAligned, AllocationHint::new());
        // Fields have been zeroed out but not initialized, so this object will not
        // pass object verification at this point.
        let p_1 = HeapObject::op_new(size_of::<FeedbackMetadata>(), &raw const witness) as *mut FeedbackMetadata;
        FeedbackMetadata::ctor(p_1, &raw const witness, slot_count, create_closure_slot_count);
        handle_FeedbackMetadata(p_1, Self::isolate(this))
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewFeedbackMetadata(
        this: *mut Self,
        slot_count: i32,
        create_closure_slot_count: i32,
        allocation: AllocationType,
    ) -> Handle_FeedbackMetadata {
        let size = FeedbackMetadata::SizeFor(slot_count, create_closure_slot_count);
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(&raw mut witness, this, size, allocation, kTaggedAligned, AllocationHint::new());
        // Fields have been zeroed out but not initialized, so this object will not
        // pass object verification at this point.
        let p_1 = HeapObject::op_new(size_of::<FeedbackMetadata>(), &raw const witness) as *mut FeedbackMetadata;
        FeedbackMetadata::ctor(p_1, &raw const witness, slot_count, create_closure_slot_count);
        handle_FeedbackMetadata_LocalIsolate_ptr(p_1, Self::isolate(this))
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewCoverageInfo(this: *mut Self, slots: *const ZoneVector_SourceRange) -> Handle_CoverageInfo {
        let slot_count = ZoneVector_SourceRange::size(slots) as i32;
        let size = CoverageInfo::SizeFor(slot_count);
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size,
            allocation_type::kOld,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let p_1 = HeapObject::op_new(size_of::<CoverageInfo>(), &raw const witness) as *mut CoverageInfo;
        CoverageInfo::ctor(p_1, &raw const witness, slots);
        handle_CoverageInfo(p_1, Self::isolate(this))
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewCoverageInfo(this: *mut Self, slots: *const ZoneVector_SourceRange) -> Handle_CoverageInfo {
        let slot_count = ZoneVector_SourceRange::size(slots) as i32;
        let size = CoverageInfo::SizeFor(slot_count);
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size,
            allocation_type::kOld,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let p_1 = HeapObject::op_new(size_of::<CoverageInfo>(), &raw const witness) as *mut CoverageInfo;
        CoverageInfo::ctor(p_1, &raw const witness, slots);
        handle_CoverageInfo_LocalIsolate_ptr(p_1, Self::isolate(this))
    }
}

impl FactoryBase_Factory {
    pub unsafe fn MakeOrFindTwoCharacterString(this: *mut Self, c1: u16, c2: u16) -> Handle_String_ {
        if (c1 | c2) <= Latin1::kMaxChar {
            let mut buffer: [u8; 2] = [c1 as u8, c2 as u8];
            return Handle_String_::new_InternalizedString(Self::InternalizeString_Vector_const_u8(
                this,
                Vector_const_u8::new_u8_ptr(&raw mut buffer as *const u8, 2),
            ));
        }
        let mut buffer: [u16; 2] = [c1, c2];
        Handle_String_::new_InternalizedString(Self::InternalizeString_Vector_const_u16(
            this,
            Vector_const_u16::new_u16_ptr(&raw mut buffer as *const u16, 2),
        ))
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn MakeOrFindTwoCharacterString(this: *mut Self, c1: u16, c2: u16) -> Handle_String_ {
        if (c1 | c2) <= Latin1::kMaxChar {
            let mut buffer: [u8; 2] = [c1 as u8, c2 as u8];
            return Handle_String_::new_InternalizedString(Self::InternalizeString_Vector_const_u8(
                this,
                Vector_const_u8::new_u8_ptr(&raw mut buffer as *const u8, 2),
            ));
        }
        let mut buffer: [u16; 2] = [c1, c2];
        Handle_String_::new_InternalizedString(Self::InternalizeString_Vector_const_u16(
            this,
            Vector_const_u16::new_u16_ptr(&raw mut buffer as *const u16, 2),
        ))
    }
}

impl FactoryBase_Factory {
    pub unsafe fn InternalizeStringWithKey_SeqOneByteSubStringKey(
        this: *mut Self,
        key: *mut SeqOneByteSubStringKey,
    ) -> Handle_InternalizedString {
        indirect_handle_InternalizedString_Isolate_ptr(
            StringTable::LookupKey_SeqOneByteSubStringKey_Isolate(
                Isolate::string_table(Self::isolate(this)),
                Self::isolate(this),
                key,
            ),
            Self::isolate(this),
        )
    }

    pub unsafe fn InternalizeStringWithKey_SeqTwoByteSubStringKey(
        this: *mut Self,
        key: *mut SeqTwoByteSubStringKey,
    ) -> Handle_InternalizedString {
        indirect_handle_InternalizedString_Isolate_ptr(
            StringTable::LookupKey_SeqTwoByteSubStringKey_Isolate(
                Isolate::string_table(Self::isolate(this)),
                Self::isolate(this),
                key,
            ),
            Self::isolate(this),
        )
    }

    pub unsafe fn InternalizeStringWithKey_OneByteStringKey(
        this: *mut Self,
        key: *mut OneByteStringKey,
    ) -> Handle_InternalizedString {
        indirect_handle_InternalizedString_Isolate_ptr(
            StringTable::LookupKey_OneByteStringKey_Isolate(
                Isolate::string_table(Self::isolate(this)),
                Self::isolate(this),
                key,
            ),
            Self::isolate(this),
        )
    }

    pub unsafe fn InternalizeStringWithKey_TwoByteStringKey(
        this: *mut Self,
        key: *mut TwoByteStringKey,
    ) -> Handle_InternalizedString {
        indirect_handle_InternalizedString_Isolate_ptr(
            StringTable::LookupKey_TwoByteStringKey_Isolate(
                Isolate::string_table(Self::isolate(this)),
                Self::isolate(this),
                key,
            ),
            Self::isolate(this),
        )
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn InternalizeStringWithKey_OneByteStringKey(
        this: *mut Self,
        key: *mut OneByteStringKey,
    ) -> Handle_InternalizedString {
        indirect_handle_InternalizedString_LocalIsolate_ptr(
            StringTable::LookupKey_OneByteStringKey_LocalIsolate(
                LocalIsolate::string_table(Self::isolate(this)),
                Self::isolate(this),
                key,
            ),
            Self::isolate(this),
        )
    }

    pub unsafe fn InternalizeStringWithKey_TwoByteStringKey(
        this: *mut Self,
        key: *mut TwoByteStringKey,
    ) -> Handle_InternalizedString {
        indirect_handle_InternalizedString_LocalIsolate_ptr(
            StringTable::LookupKey_TwoByteStringKey_LocalIsolate(
                LocalIsolate::string_table(Self::isolate(this)),
                Self::isolate(this),
                key,
            ),
            Self::isolate(this),
        )
    }
}

impl FactoryBase_Factory {
    pub unsafe fn InternalizeString_Vector_const_u8(
        this: *mut Self,
        string: Vector_const_u8,
    ) -> Handle_InternalizedString {
        let mut key = rt::room!(OneByteStringKey);
        OneByteStringKey::ctor(&raw mut key, string, HashSeed::new_ReadOnlyRoots(Self::read_only_roots(this)));
        Self::InternalizeStringWithKey_OneByteStringKey(this, &raw mut key)
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn InternalizeString_Vector_const_u8(
        this: *mut Self,
        string: Vector_const_u8,
    ) -> Handle_InternalizedString {
        let mut key = rt::room!(OneByteStringKey);
        OneByteStringKey::ctor(&raw mut key, string, HashSeed::new_ReadOnlyRoots(Self::read_only_roots(this)));
        Self::InternalizeStringWithKey_OneByteStringKey(this, &raw mut key)
    }
}

impl FactoryBase_Factory {
    pub unsafe fn InternalizeString_Vector_const_u16(
        this: *mut Self,
        string: Vector_const_u16,
    ) -> Handle_InternalizedString {
        let mut key = rt::room!(TwoByteStringKey);
        TwoByteStringKey::ctor(&raw mut key, string, HashSeed::new_ReadOnlyRoots(Self::read_only_roots(this)));
        Self::InternalizeStringWithKey_TwoByteStringKey(this, &raw mut key)
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn InternalizeString_Vector_const_u16(
        this: *mut Self,
        string: Vector_const_u16,
    ) -> Handle_InternalizedString {
        let mut key = rt::room!(TwoByteStringKey);
        TwoByteStringKey::ctor(&raw mut key, string, HashSeed::new_ReadOnlyRoots(Self::read_only_roots(this)));
        Self::InternalizeStringWithKey_TwoByteStringKey(this, &raw mut key)
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewOneByteInternalizedString(
        this: *mut Self,
        str_: Vector_const_u8,
        raw_hash_field: u32,
    ) -> Handle_InternalizedString {
        let result = Self::AllocateRawOneByteInternalizedString(this, str_.length(), raw_hash_field);
        // No synchronization is needed since the shared string hasn't yet escaped to
        // script.
        let no_gc = DisallowGarbageCollection::new();
        {
            rt::temp!(t_3, SharedStringAccessGuardIfNeeded);
            let this_1 = result.op_arrow().op_arrow();
            SharedStringAccessGuardIfNeeded::NotNeeded(t_3.p());
            let a_4 = t_3.live() as *const SharedStringAccessGuardIfNeeded;
            MemCopy(
                SeqOneByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(this_1, no_gc, a_4) as *mut rt::c_void,
                str_.begin() as *const rt::c_void,
                str_.length() as usize,
            );
        }
        Cast_c1f3(result, SourceLocation::CurrentIfDebug())
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewOneByteInternalizedString(
        this: *mut Self,
        str_: Vector_const_u8,
        raw_hash_field: u32,
    ) -> Handle_InternalizedString {
        let result = Self::AllocateRawOneByteInternalizedString(this, str_.length(), raw_hash_field);
        // No synchronization is needed since the shared string hasn't yet escaped to
        // script.
        let no_gc = DisallowGarbageCollection::new();
        {
            rt::temp!(t_3, SharedStringAccessGuardIfNeeded);
            let this_1 = result.op_arrow().op_arrow();
            SharedStringAccessGuardIfNeeded::NotNeeded(t_3.p());
            let a_4 = t_3.live() as *const SharedStringAccessGuardIfNeeded;
            MemCopy(
                SeqOneByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(this_1, no_gc, a_4) as *mut rt::c_void,
                str_.begin() as *const rt::c_void,
                str_.length() as usize,
            );
        }
        Cast_c1f3(result, SourceLocation::CurrentIfDebug())
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewTwoByteInternalizedString(
        this: *mut Self,
        str_: Vector_const_u16,
        raw_hash_field: u32,
    ) -> Handle_InternalizedString {
        let result = Self::AllocateRawTwoByteInternalizedString(this, str_.length(), raw_hash_field);
        // No synchronization is needed since the shared string hasn't yet escaped to
        // script.
        let no_gc = DisallowGarbageCollection::new();
        {
            rt::temp!(t_3, SharedStringAccessGuardIfNeeded);
            let this_1 = result.op_arrow().op_arrow();
            SharedStringAccessGuardIfNeeded::NotNeeded(t_3.p());
            let a_4 = t_3.live() as *const SharedStringAccessGuardIfNeeded;
            MemCopy(
                SeqTwoByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(this_1, no_gc, a_4) as *mut rt::c_void,
                str_.begin() as *const rt::c_void,
                str_.length().wrapping_mul(kUC16Size) as usize,
            );
        }
        Cast_ed87(result, SourceLocation::CurrentIfDebug())
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewTwoByteInternalizedString(
        this: *mut Self,
        str_: Vector_const_u16,
        raw_hash_field: u32,
    ) -> Handle_InternalizedString {
        let result = Self::AllocateRawTwoByteInternalizedString(this, str_.length(), raw_hash_field);
        // No synchronization is needed since the shared string hasn't yet escaped to
        // script.
        let no_gc = DisallowGarbageCollection::new();
        {
            rt::temp!(t_3, SharedStringAccessGuardIfNeeded);
            let this_1 = result.op_arrow().op_arrow();
            SharedStringAccessGuardIfNeeded::NotNeeded(t_3.p());
            let a_4 = t_3.live() as *const SharedStringAccessGuardIfNeeded;
            MemCopy(
                SeqTwoByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(this_1, no_gc, a_4) as *mut rt::c_void,
                str_.begin() as *const rt::c_void,
                str_.length().wrapping_mul(kUC16Size) as usize,
            );
        }
        Cast_ed87(result, SourceLocation::CurrentIfDebug())
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewOneByteInternalizedStringFromTwoByte(
        this: *mut Self,
        str_: Vector_const_u16,
        raw_hash_field: u32,
    ) -> DirectHandle_InternalizedString {
        let result = DirectHandle_SeqOneByteString::new_SeqOneByteString(Self::AllocateRawOneByteInternalizedString(
            this,
            str_.length(),
            raw_hash_field,
        ));
        let no_gc = DisallowGarbageCollection::new();
        {
            rt::temp!(t_3, SharedStringAccessGuardIfNeeded);
            let this_1 = result.op_arrow().op_arrow().op_arrow();
            SharedStringAccessGuardIfNeeded::NotNeeded(t_3.p());
            let a_4 = t_3.live() as *const SharedStringAccessGuardIfNeeded;
            CopyChars_u16_u8(
                SeqOneByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(this_1, no_gc, a_4),
                str_.begin(),
                str_.length() as usize,
            );
        }
        Cast_fa2f(result, SourceLocation::CurrentIfDebug())
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewOneByteInternalizedStringFromTwoByte(
        this: *mut Self,
        str_: Vector_const_u16,
        raw_hash_field: u32,
    ) -> DirectHandle_InternalizedString {
        let result = DirectHandle_SeqOneByteString::new_SeqOneByteString(Self::AllocateRawOneByteInternalizedString(
            this,
            str_.length(),
            raw_hash_field,
        ));
        let no_gc = DisallowGarbageCollection::new();
        {
            rt::temp!(t_3, SharedStringAccessGuardIfNeeded);
            let this_1 = result.op_arrow().op_arrow().op_arrow();
            SharedStringAccessGuardIfNeeded::NotNeeded(t_3.p());
            let a_4 = t_3.live() as *const SharedStringAccessGuardIfNeeded;
            CopyChars_u16_u8(
                SeqOneByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(this_1, no_gc, a_4),
                str_.begin(),
                str_.length() as usize,
            );
        }
        Cast_fa2f(result, SourceLocation::CurrentIfDebug())
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewRawStringWithMap_SeqOneByteString(
        this: *mut Self,
        length: u32,
        map: Tagged_Map,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> MaybeHandle_SeqOneByteString {
        if length > String_::kMaxLength {
            let isolate__ = Self::isolate(this);
            Isolate::Throw(
                isolate__,
                Factory::NewInvalidStringLengthError(Isolate::factory(isolate__)).op_deref(),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeHandle_SeqOneByteString::new_NullMaybeType(kNullMaybe);
        }
        let size = SeqOneByteString::SizeFor(length as i32);
        let string = Cast_SeqOneByteString_e97b(
            Self::AllocateRawWithImmortalMap(this, size, allocation, map, kTaggedAligned, hint),
            SourceLocation::CurrentIfDebug(),
        );
        SeqOneByteString::clear_padding_destructively(string.op_arrow(), length);
        String_::set_length(&raw mut (*string.op_arrow()).base.base, length);
        Name::set_raw_hash_field(&raw mut (*string.op_arrow()).base.base.base, Name::kEmptyHashField as u32);
        MaybeHandle_SeqOneByteString::new_SeqOneByteString(handle_SeqOneByteString(string, Self::isolate(this)))
    }

    pub unsafe fn NewRawStringWithMap_SeqTwoByteString(
        this: *mut Self,
        length: u32,
        map: Tagged_Map,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> MaybeHandle_SeqTwoByteString {
        if length > String_::kMaxLength {
            let isolate__ = Self::isolate(this);
            Isolate::Throw(
                isolate__,
                Factory::NewInvalidStringLengthError(Isolate::factory(isolate__)).op_deref(),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeHandle_SeqTwoByteString::new_NullMaybeType(kNullMaybe);
        }
        let size = SeqTwoByteString::SizeFor(length as i32);
        let string = Cast_SeqTwoByteString_d8cb(
            Self::AllocateRawWithImmortalMap(this, size, allocation, map, kTaggedAligned, hint),
            SourceLocation::CurrentIfDebug(),
        );
        SeqTwoByteString::clear_padding_destructively(string.op_arrow(), length);
        String_::set_length(&raw mut (*string.op_arrow()).base.base, length);
        Name::set_raw_hash_field(&raw mut (*string.op_arrow()).base.base.base, Name::kEmptyHashField as u32);
        MaybeHandle_SeqTwoByteString::new_SeqTwoByteString(handle_SeqTwoByteString(string, Self::isolate(this)))
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewRawStringWithMap_SeqOneByteString(
        this: *mut Self,
        length: u32,
        map: Tagged_Map,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> MaybeHandle_SeqOneByteString {
        if length > String_::kMaxLength {
            let isolate__ = Self::isolate(this);
            LocalIsolate::Throw(
                isolate__,
                LocalFactory::NewInvalidStringLengthError(LocalIsolate::factory(isolate__)).op_deref(),
            );
            return MaybeHandle_SeqOneByteString::new_NullMaybeType(kNullMaybe);
        }
        let size = SeqOneByteString::SizeFor(length as i32);
        let string = Cast_SeqOneByteString_e97b(
            Self::AllocateRawWithImmortalMap(this, size, allocation, map, kTaggedAligned, hint),
            SourceLocation::CurrentIfDebug(),
        );
        SeqOneByteString::clear_padding_destructively(string.op_arrow(), length);
        String_::set_length(&raw mut (*string.op_arrow()).base.base, length);
        Name::set_raw_hash_field(&raw mut (*string.op_arrow()).base.base.base, Name::kEmptyHashField as u32);
        MaybeHandle_SeqOneByteString::new_SeqOneByteString(handle_SeqOneByteString_LocalIsolate_ptr(
            string,
            Self::isolate(this),
        ))
    }

    pub unsafe fn NewRawStringWithMap_SeqTwoByteString(
        this: *mut Self,
        length: u32,
        map: Tagged_Map,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> MaybeHandle_SeqTwoByteString {
        if length > String_::kMaxLength {
            let isolate__ = Self::isolate(this);
            LocalIsolate::Throw(
                isolate__,
                LocalFactory::NewInvalidStringLengthError(LocalIsolate::factory(isolate__)).op_deref(),
            );
            return MaybeHandle_SeqTwoByteString::new_NullMaybeType(kNullMaybe);
        }
        let size = SeqTwoByteString::SizeFor(length as i32);
        let string = Cast_SeqTwoByteString_d8cb(
            Self::AllocateRawWithImmortalMap(this, size, allocation, map, kTaggedAligned, hint),
            SourceLocation::CurrentIfDebug(),
        );
        SeqTwoByteString::clear_padding_destructively(string.op_arrow(), length);
        String_::set_length(&raw mut (*string.op_arrow()).base.base, length);
        Name::set_raw_hash_field(&raw mut (*string.op_arrow()).base.base.base, Name::kEmptyHashField as u32);
        MaybeHandle_SeqTwoByteString::new_SeqTwoByteString(handle_SeqTwoByteString_LocalIsolate_ptr(
            string,
            Self::isolate(this),
        ))
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewRawOneByteString(
        this: *mut Self,
        length: u32,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> MaybeHandle_SeqOneByteString {
        // TODO(manoskouk): This sometimes uses a shared allocation type. We might
        // have to find its usages and add publish guards.
        let map = Tagged_Map::new_ReadOnly_Map(Self::read_only_roots(this).seq_one_byte_string_map());
        Self::NewRawStringWithMap_SeqOneByteString(
            this,
            length,
            map,
            Self::RefineAllocationTypeForInPlaceInternalizableString(this, allocation, map),
            hint,
        )
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewRawOneByteString(
        this: *mut Self,
        length: u32,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> MaybeHandle_SeqOneByteString {
        // TODO(manoskouk): This sometimes uses a shared allocation type. We might
        // have to find its usages and add publish guards.
        let map = Tagged_Map::new_ReadOnly_Map(Self::read_only_roots(this).seq_one_byte_string_map());
        Self::NewRawStringWithMap_SeqOneByteString(
            this,
            length,
            map,
            Self::RefineAllocationTypeForInPlaceInternalizableString(this, allocation, map),
            hint,
        )
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewRawTwoByteString(
        this: *mut Self,
        length: u32,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> MaybeHandle_SeqTwoByteString {
        // TODO(manoskouk): This sometimes uses a shared allocation type. We might
        // have to find its usages and add publish guards.
        let map = Tagged_Map::new_ReadOnly_Map(Self::read_only_roots(this).seq_two_byte_string_map());
        Self::NewRawStringWithMap_SeqTwoByteString(
            this,
            length,
            map,
            Self::RefineAllocationTypeForInPlaceInternalizableString(this, allocation, map),
            hint,
        )
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewRawTwoByteString(
        this: *mut Self,
        length: u32,
        allocation: AllocationType,
        hint: AllocationHint,
    ) -> MaybeHandle_SeqTwoByteString {
        // TODO(manoskouk): This sometimes uses a shared allocation type. We might
        // have to find its usages and add publish guards.
        let map = Tagged_Map::new_ReadOnly_Map(Self::read_only_roots(this).seq_two_byte_string_map());
        Self::NewRawStringWithMap_SeqTwoByteString(
            this,
            length,
            map,
            Self::RefineAllocationTypeForInPlaceInternalizableString(this, allocation, map),
            hint,
        )
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewRawSharedOneByteString(this: *mut Self, length: u32) -> MaybeHandle_SeqOneByteString {
        Self::NewRawStringWithMap_SeqOneByteString(
            this,
            length,
            Tagged_Map::new_ReadOnly_Map(Self::read_only_roots(this).shared_seq_one_byte_string_map()),
            allocation_type::kSharedOld,
            AllocationHint::new(),
        )
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewRawSharedOneByteString(this: *mut Self, length: u32) -> MaybeHandle_SeqOneByteString {
        Self::NewRawStringWithMap_SeqOneByteString(
            this,
            length,
            Tagged_Map::new_ReadOnly_Map(Self::read_only_roots(this).shared_seq_one_byte_string_map()),
            allocation_type::kSharedOld,
            AllocationHint::new(),
        )
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewRawSharedTwoByteString(this: *mut Self, length: u32) -> MaybeHandle_SeqTwoByteString {
        Self::NewRawStringWithMap_SeqTwoByteString(
            this,
            length,
            Tagged_Map::new_ReadOnly_Map(Self::read_only_roots(this).shared_seq_two_byte_string_map()),
            allocation_type::kSharedOld,
            AllocationHint::new(),
        )
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewRawSharedTwoByteString(this: *mut Self, length: u32) -> MaybeHandle_SeqTwoByteString {
        Self::NewRawStringWithMap_SeqTwoByteString(
            this,
            length,
            Tagged_Map::new_ReadOnly_Map(Self::read_only_roots(this).shared_seq_two_byte_string_map()),
            allocation_type::kSharedOld,
            AllocationHint::new(),
        )
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewConsString_DirectHandle(
        this: *mut Self,
        mut left: DirectHandle_String_,
        mut right: DirectHandle_String_,
        allocation: AllocationType,
    ) -> MaybeDirectHandle_String_ {
        // We check if the string is thin using an acquire load. This guarantees that
        // if it is thin, reading actual() is safe. The string might still
        // concurrently turn thin right after we've checked, but that's fine - we'll
        // just put ThinStrings into a ConsString, which is slightly inefficient, but
        // nothing will go wrong.
        if IsThinString_Tagged_HeapObject_AcquireLoadTag(left.op_deref().base, kAcquireLoad) {
            left = DirectHandle_String_::new_Tagged_String__Isolate_ptr(
                Tagged_String_::new_InternalizedString(ThinString::actual(
                    Cast_ThinString_String__Tagged(left.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                )),
                Self::isolate(this),
            );
        }
        if IsThinString_Tagged_HeapObject_AcquireLoadTag(right.op_deref().base, kAcquireLoad) {
            right = DirectHandle_String_::new_Tagged_String__Isolate_ptr(
                Tagged_String_::new_InternalizedString(ThinString::actual(
                    Cast_ThinString_String__Tagged(right.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                )),
                Self::isolate(this),
            );
        }
        let left_length = String_::length(left.op_arrow().op_arrow().op_arrow());
        if left_length == 0 {
            return MaybeDirectHandle_String_::new_String__DirectHandle_String_(right);
        }
        let right_length = String_::length(right.op_arrow().op_arrow().op_arrow());
        if right_length == 0 {
            return MaybeDirectHandle_String_::new_String__DirectHandle_String_(left);
        }
        let length: u32 = left_length.wrapping_add(right_length);
        if length == 2 {
            let c1 = String_::Get_Isolate_ptr(left.op_arrow().op_arrow().op_arrow(), 0, Self::isolate(this));
            let c2 = String_::Get_Isolate_ptr(right.op_arrow().op_arrow().op_arrow(), 0, Self::isolate(this));
            return MaybeDirectHandle_String_::new_String_(Self::MakeOrFindTwoCharacterString(this, c1, c2));
        }
        // Make sure that an out of memory exception is thrown if the length
        // of the new cons string is too large.
        if length > String_::kMaxLength || length < 0 {
            let isolate__ = Self::isolate(this);
            Isolate::Throw(
                isolate__,
                Factory::NewInvalidStringLengthError(Isolate::factory(isolate__)).op_deref(),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        let left_is_one_byte = String_::IsOneByteRepresentation(left.op_arrow().op_arrow().op_arrow());
        let right_is_one_byte = String_::IsOneByteRepresentation(right.op_arrow().op_arrow().op_arrow());
        let is_one_byte: bool = left_is_one_byte && right_is_one_byte;
        // If the resulting string is small make a flat string.
        if length < ConsString::kMinLength {
            // Note that neither of the two inputs can be a slice because:
            if is_one_byte {
                let result = DirectHandle_SeqOneByteString::new_SeqOneByteString(
                    Self::NewRawOneByteString(this, length, allocation, AllocationHint::new()).ToHandleChecked(),
                );
                let no_gc = DisallowGarbageCollection::new();
                let mut access_guard = SharedStringAccessGuardIfNeeded::new_Isolate_ptr(Self::isolate(this));
                let _access_guard = rt::guard(&raw mut access_guard);
                let dest = SeqOneByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                    result.op_arrow().op_arrow().op_arrow(),
                    no_gc,
                    &raw const access_guard,
                );
                // Copy left part.
                let src = String_::GetDirectStringChars_u8(
                    left.op_arrow().op_arrow().op_arrow(),
                    &raw const no_gc,
                    &raw const access_guard,
                );
                CopyChars_u8_u8(dest, src, left_length as usize);
                // Copy right part.
                let src = String_::GetDirectStringChars_u8(
                    right.op_arrow().op_arrow().op_arrow(),
                    &raw const no_gc,
                    &raw const access_guard,
                );
                CopyChars_u8_u8(dest.offset(left_length as isize), src, right_length as usize);
                return MaybeDirectHandle_String_::new_SeqOneByteString_DirectHandle_SeqOneByteString(result);
            }
            let result = DirectHandle_SeqTwoByteString::new_SeqTwoByteString(
                Self::NewRawTwoByteString(this, length, allocation, AllocationHint::new()).ToHandleChecked(),
            );
            let no_gc = DisallowGarbageCollection::new();
            let mut access_guard = SharedStringAccessGuardIfNeeded::new_Isolate_ptr(Self::isolate(this));
            let _access_guard_2 = rt::guard(&raw mut access_guard);
            let sink = SeqTwoByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                result.op_arrow().op_arrow().op_arrow(),
                no_gc,
                &raw const access_guard,
            );
            String_::WriteToFlat_u16_SharedStringAccessGuardIfNeeded_ref(
                left.op_deref(),
                sink,
                0,
                String_::length(left.op_arrow().op_arrow().op_arrow()),
                &raw const access_guard,
            );
            String_::WriteToFlat_u16_SharedStringAccessGuardIfNeeded_ref(
                right.op_deref(),
                sink.offset(String_::length(left.op_arrow().op_arrow().op_arrow()) as isize),
                0,
                String_::length(right.op_arrow().op_arrow().op_arrow()),
                &raw const access_guard,
            );
            return MaybeDirectHandle_String_::new_SeqTwoByteString(result);
        }
        MaybeDirectHandle_String_::new_String_(Self::NewConsString(
            this,
            left,
            right,
            length as i32,
            is_one_byte,
            allocation,
        ))
    }

    pub unsafe fn NewConsString_Handle(
        this: *mut Self,
        mut left: Handle_String_,
        mut right: Handle_String_,
        allocation: AllocationType,
    ) -> MaybeHandle_String_ {
        // We check if the string is thin using an acquire load. This guarantees that
        // if it is thin, reading actual() is safe. The string might still
        // concurrently turn thin right after we've checked, but that's fine - we'll
        // just put ThinStrings into a ConsString, which is slightly inefficient, but
        // nothing will go wrong.
        if IsThinString_Tagged_HeapObject_AcquireLoadTag(left.op_deref().base, kAcquireLoad) {
            left = Handle_String_::new_Tagged_String__Isolate_ptr(
                Tagged_String_::new_InternalizedString(ThinString::actual(
                    Cast_ThinString_String__Tagged(left.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                )),
                Self::isolate(this),
            );
        }
        if IsThinString_Tagged_HeapObject_AcquireLoadTag(right.op_deref().base, kAcquireLoad) {
            right = Handle_String_::new_Tagged_String__Isolate_ptr(
                Tagged_String_::new_InternalizedString(ThinString::actual(
                    Cast_ThinString_String__Tagged(right.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                )),
                Self::isolate(this),
            );
        }
        let left_length = String_::length(left.op_arrow().op_arrow());
        if left_length == 0 {
            return MaybeHandle_String_::new_String_(right);
        }
        let right_length = String_::length(right.op_arrow().op_arrow());
        if right_length == 0 {
            return MaybeHandle_String_::new_String_(left);
        }
        let length: u32 = left_length.wrapping_add(right_length);
        if length == 2 {
            let c1 = String_::Get_Isolate_ptr(left.op_arrow().op_arrow(), 0, Self::isolate(this));
            let c2 = String_::Get_Isolate_ptr(right.op_arrow().op_arrow(), 0, Self::isolate(this));
            return MaybeHandle_String_::new_String_(Self::MakeOrFindTwoCharacterString(this, c1, c2));
        }
        // Make sure that an out of memory exception is thrown if the length
        // of the new cons string is too large.
        if length > String_::kMaxLength || length < 0 {
            let isolate__ = Self::isolate(this);
            Isolate::Throw(
                isolate__,
                Factory::NewInvalidStringLengthError(Isolate::factory(isolate__)).op_deref(),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        let left_is_one_byte = String_::IsOneByteRepresentation(left.op_arrow().op_arrow());
        let right_is_one_byte = String_::IsOneByteRepresentation(right.op_arrow().op_arrow());
        let is_one_byte: bool = left_is_one_byte && right_is_one_byte;
        // If the resulting string is small make a flat string.
        if length < ConsString::kMinLength {
            // Note that neither of the two inputs can be a slice because:
            if is_one_byte {
                let result: Handle_SeqOneByteString =
                    Self::NewRawOneByteString(this, length, allocation, AllocationHint::new()).ToHandleChecked();
                let no_gc = DisallowGarbageCollection::new();
                let mut access_guard = SharedStringAccessGuardIfNeeded::new_Isolate_ptr(Self::isolate(this));
                let _access_guard = rt::guard(&raw mut access_guard);
                let dest = SeqOneByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                    result.op_arrow().op_arrow(),
                    no_gc,
                    &raw const access_guard,
                );
                // Copy left part.
                let src = String_::GetDirectStringChars_u8(
                    left.op_arrow().op_arrow(),
                    &raw const no_gc,
                    &raw const access_guard,
                );
                CopyChars_u8_u8(dest, src, left_length as usize);
                // Copy right part.
                let src = String_::GetDirectStringChars_u8(
                    right.op_arrow().op_arrow(),
                    &raw const no_gc,
                    &raw const access_guard,
                );
                CopyChars_u8_u8(dest.offset(left_length as isize), src, right_length as usize);
                return MaybeHandle_String_::new_SeqOneByteString(result);
            }
            let result: Handle_SeqTwoByteString =
                Self::NewRawTwoByteString(this, length, allocation, AllocationHint::new()).ToHandleChecked();
            let no_gc = DisallowGarbageCollection::new();
            let mut access_guard = SharedStringAccessGuardIfNeeded::new_Isolate_ptr(Self::isolate(this));
            let _access_guard_2 = rt::guard(&raw mut access_guard);
            let sink = SeqTwoByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                result.op_arrow().op_arrow(),
                no_gc,
                &raw const access_guard,
            );
            String_::WriteToFlat_u16_SharedStringAccessGuardIfNeeded_ref(
                left.op_deref(),
                sink,
                0,
                String_::length(left.op_arrow().op_arrow()),
                &raw const access_guard,
            );
            String_::WriteToFlat_u16_SharedStringAccessGuardIfNeeded_ref(
                right.op_deref(),
                sink.offset(String_::length(left.op_arrow().op_arrow()) as isize),
                0,
                String_::length(right.op_arrow().op_arrow()),
                &raw const access_guard,
            );
            return MaybeHandle_String_::new_SeqTwoByteString(result);
        }
        MaybeHandle_String_::new_String_(Self::NewConsString(
            this,
            DirectHandle_String_::new_String_(left),
            DirectHandle_String_::new_String_(right),
            length as i32,
            is_one_byte,
            allocation,
        ))
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewConsString_DirectHandle(
        this: *mut Self,
        mut left: DirectHandle_String_,
        mut right: DirectHandle_String_,
        allocation: AllocationType,
    ) -> MaybeDirectHandle_String_ {
        // We check if the string is thin using an acquire load. This guarantees that
        // if it is thin, reading actual() is safe. The string might still
        // concurrently turn thin right after we've checked, but that's fine - we'll
        // just put ThinStrings into a ConsString, which is slightly inefficient, but
        // nothing will go wrong.
        if IsThinString_Tagged_HeapObject_AcquireLoadTag(left.op_deref().base, kAcquireLoad) {
            left = DirectHandle_String_::new_Tagged_String__LocalIsolate_ptr(
                Tagged_String_::new_InternalizedString(ThinString::actual(
                    Cast_ThinString_String__Tagged(left.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                )),
                Self::isolate(this),
            );
        }
        if IsThinString_Tagged_HeapObject_AcquireLoadTag(right.op_deref().base, kAcquireLoad) {
            right = DirectHandle_String_::new_Tagged_String__LocalIsolate_ptr(
                Tagged_String_::new_InternalizedString(ThinString::actual(
                    Cast_ThinString_String__Tagged(right.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                )),
                Self::isolate(this),
            );
        }
        let left_length = String_::length(left.op_arrow().op_arrow().op_arrow());
        if left_length == 0 {
            return MaybeDirectHandle_String_::new_String__DirectHandle_String_(right);
        }
        let right_length = String_::length(right.op_arrow().op_arrow().op_arrow());
        if right_length == 0 {
            return MaybeDirectHandle_String_::new_String__DirectHandle_String_(left);
        }
        let length: u32 = left_length.wrapping_add(right_length);
        if length == 2 {
            let c1 = String_::Get_LocalIsolate_ptr(left.op_arrow().op_arrow().op_arrow(), 0, Self::isolate(this));
            let c2 = String_::Get_LocalIsolate_ptr(right.op_arrow().op_arrow().op_arrow(), 0, Self::isolate(this));
            return MaybeDirectHandle_String_::new_String_(Self::MakeOrFindTwoCharacterString(this, c1, c2));
        }
        // Make sure that an out of memory exception is thrown if the length
        // of the new cons string is too large.
        if length > String_::kMaxLength || length < 0 {
            let isolate__ = Self::isolate(this);
            LocalIsolate::Throw(
                isolate__,
                LocalFactory::NewInvalidStringLengthError(LocalIsolate::factory(isolate__)).op_deref(),
            );
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        let left_is_one_byte = String_::IsOneByteRepresentation(left.op_arrow().op_arrow().op_arrow());
        let right_is_one_byte = String_::IsOneByteRepresentation(right.op_arrow().op_arrow().op_arrow());
        let is_one_byte: bool = left_is_one_byte && right_is_one_byte;
        // If the resulting string is small make a flat string.
        if length < ConsString::kMinLength {
            // Note that neither of the two inputs can be a slice because:
            if is_one_byte {
                let result = DirectHandle_SeqOneByteString::new_SeqOneByteString(
                    Self::NewRawOneByteString(this, length, allocation, AllocationHint::new()).ToHandleChecked(),
                );
                let no_gc = DisallowGarbageCollection::new();
                let mut access_guard = rt::room!(SharedStringAccessGuardIfNeeded);
                SharedStringAccessGuardIfNeeded::ctor_LocalIsolate_ptr(&raw mut access_guard, Self::isolate(this));
                let _access_guard = rt::guard(&raw mut access_guard);
                let dest = SeqOneByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                    result.op_arrow().op_arrow().op_arrow(),
                    no_gc,
                    &raw const access_guard,
                );
                // Copy left part.
                let src = String_::GetDirectStringChars_u8(
                    left.op_arrow().op_arrow().op_arrow(),
                    &raw const no_gc,
                    &raw const access_guard,
                );
                CopyChars_u8_u8(dest, src, left_length as usize);
                // Copy right part.
                let src = String_::GetDirectStringChars_u8(
                    right.op_arrow().op_arrow().op_arrow(),
                    &raw const no_gc,
                    &raw const access_guard,
                );
                CopyChars_u8_u8(dest.offset(left_length as isize), src, right_length as usize);
                return MaybeDirectHandle_String_::new_SeqOneByteString_DirectHandle_SeqOneByteString(result);
            }
            let result = DirectHandle_SeqTwoByteString::new_SeqTwoByteString(
                Self::NewRawTwoByteString(this, length, allocation, AllocationHint::new()).ToHandleChecked(),
            );
            let no_gc = DisallowGarbageCollection::new();
            let mut access_guard = rt::room!(SharedStringAccessGuardIfNeeded);
            SharedStringAccessGuardIfNeeded::ctor_LocalIsolate_ptr(&raw mut access_guard, Self::isolate(this));
            let _access_guard_2 = rt::guard(&raw mut access_guard);
            let sink = SeqTwoByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                result.op_arrow().op_arrow().op_arrow(),
                no_gc,
                &raw const access_guard,
            );
            String_::WriteToFlat_u16_SharedStringAccessGuardIfNeeded_ref(
                left.op_deref(),
                sink,
                0,
                String_::length(left.op_arrow().op_arrow().op_arrow()),
                &raw const access_guard,
            );
            String_::WriteToFlat_u16_SharedStringAccessGuardIfNeeded_ref(
                right.op_deref(),
                sink.offset(String_::length(left.op_arrow().op_arrow().op_arrow()) as isize),
                0,
                String_::length(right.op_arrow().op_arrow().op_arrow()),
                &raw const access_guard,
            );
            return MaybeDirectHandle_String_::new_SeqTwoByteString(result);
        }
        MaybeDirectHandle_String_::new_String_(Self::NewConsString(
            this,
            left,
            right,
            length as i32,
            is_one_byte,
            allocation,
        ))
    }

    pub unsafe fn NewConsString_Handle(
        this: *mut Self,
        mut left: Handle_String_,
        mut right: Handle_String_,
        allocation: AllocationType,
    ) -> MaybeHandle_String_ {
        // We check if the string is thin using an acquire load. This guarantees that
        // if it is thin, reading actual() is safe. The string might still
        // concurrently turn thin right after we've checked, but that's fine - we'll
        // just put ThinStrings into a ConsString, which is slightly inefficient, but
        // nothing will go wrong.
        if IsThinString_Tagged_HeapObject_AcquireLoadTag(left.op_deref().base, kAcquireLoad) {
            left = Handle_String_::new_Tagged_String__LocalIsolate_ptr(
                Tagged_String_::new_InternalizedString(ThinString::actual(
                    Cast_ThinString_String__Tagged(left.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                )),
                Self::isolate(this),
            );
        }
        if IsThinString_Tagged_HeapObject_AcquireLoadTag(right.op_deref().base, kAcquireLoad) {
            right = Handle_String_::new_Tagged_String__LocalIsolate_ptr(
                Tagged_String_::new_InternalizedString(ThinString::actual(
                    Cast_ThinString_String__Tagged(right.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                )),
                Self::isolate(this),
            );
        }
        let left_length = String_::length(left.op_arrow().op_arrow());
        if left_length == 0 {
            return MaybeHandle_String_::new_String_(right);
        }
        let right_length = String_::length(right.op_arrow().op_arrow());
        if right_length == 0 {
            return MaybeHandle_String_::new_String_(left);
        }
        let length: u32 = left_length.wrapping_add(right_length);
        if length == 2 {
            let c1 = String_::Get_LocalIsolate_ptr(left.op_arrow().op_arrow(), 0, Self::isolate(this));
            let c2 = String_::Get_LocalIsolate_ptr(right.op_arrow().op_arrow(), 0, Self::isolate(this));
            return MaybeHandle_String_::new_String_(Self::MakeOrFindTwoCharacterString(this, c1, c2));
        }
        // Make sure that an out of memory exception is thrown if the length
        // of the new cons string is too large.
        if length > String_::kMaxLength || length < 0 {
            let isolate__ = Self::isolate(this);
            LocalIsolate::Throw(
                isolate__,
                LocalFactory::NewInvalidStringLengthError(LocalIsolate::factory(isolate__)).op_deref(),
            );
            return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        let left_is_one_byte = String_::IsOneByteRepresentation(left.op_arrow().op_arrow());
        let right_is_one_byte = String_::IsOneByteRepresentation(right.op_arrow().op_arrow());
        let is_one_byte: bool = left_is_one_byte && right_is_one_byte;
        // If the resulting string is small make a flat string.
        if length < ConsString::kMinLength {
            // Note that neither of the two inputs can be a slice because:
            if is_one_byte {
                let result: Handle_SeqOneByteString =
                    Self::NewRawOneByteString(this, length, allocation, AllocationHint::new()).ToHandleChecked();
                let no_gc = DisallowGarbageCollection::new();
                let mut access_guard = rt::room!(SharedStringAccessGuardIfNeeded);
                SharedStringAccessGuardIfNeeded::ctor_LocalIsolate_ptr(&raw mut access_guard, Self::isolate(this));
                let _access_guard = rt::guard(&raw mut access_guard);
                let dest = SeqOneByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                    result.op_arrow().op_arrow(),
                    no_gc,
                    &raw const access_guard,
                );
                // Copy left part.
                let src = String_::GetDirectStringChars_u8(
                    left.op_arrow().op_arrow(),
                    &raw const no_gc,
                    &raw const access_guard,
                );
                CopyChars_u8_u8(dest, src, left_length as usize);
                // Copy right part.
                let src = String_::GetDirectStringChars_u8(
                    right.op_arrow().op_arrow(),
                    &raw const no_gc,
                    &raw const access_guard,
                );
                CopyChars_u8_u8(dest.offset(left_length as isize), src, right_length as usize);
                return MaybeHandle_String_::new_SeqOneByteString(result);
            }
            let result: Handle_SeqTwoByteString =
                Self::NewRawTwoByteString(this, length, allocation, AllocationHint::new()).ToHandleChecked();
            let no_gc = DisallowGarbageCollection::new();
            let mut access_guard = rt::room!(SharedStringAccessGuardIfNeeded);
            SharedStringAccessGuardIfNeeded::ctor_LocalIsolate_ptr(&raw mut access_guard, Self::isolate(this));
            let _access_guard_2 = rt::guard(&raw mut access_guard);
            let sink = SeqTwoByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(
                result.op_arrow().op_arrow(),
                no_gc,
                &raw const access_guard,
            );
            String_::WriteToFlat_u16_SharedStringAccessGuardIfNeeded_ref(
                left.op_deref(),
                sink,
                0,
                String_::length(left.op_arrow().op_arrow()),
                &raw const access_guard,
            );
            String_::WriteToFlat_u16_SharedStringAccessGuardIfNeeded_ref(
                right.op_deref(),
                sink.offset(String_::length(left.op_arrow().op_arrow()) as isize),
                0,
                String_::length(right.op_arrow().op_arrow()),
                &raw const access_guard,
            );
            return MaybeHandle_String_::new_SeqTwoByteString(result);
        }
        MaybeHandle_String_::new_String_(Self::NewConsString(
            this,
            DirectHandle_String_::new_String_(left),
            DirectHandle_String_::new_String_(right),
            length as i32,
            is_one_byte,
            allocation,
        ))
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewConsString(
        this: *mut Self,
        left: DirectHandle_String_,
        right: DirectHandle_String_,
        length: i32,
        one_byte: bool,
        allocation: AllocationType,
    ) -> Handle_String_ {
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            string_view { __data_: c"NewConsString".as_ptr(), __size_: 13 },
        );
        let result = Cast_ConsString_HeapObject_Tagged(
            if one_byte {
                Self::NewWithImmortalMap(
                    this,
                    Tagged_Map::new_ReadOnly_Map(Self::read_only_roots(this).cons_one_byte_string_map()),
                    allocation,
                )
            } else {
                Self::NewWithImmortalMap(
                    this,
                    Tagged_Map::new_ReadOnly_Map(Self::read_only_roots(this).cons_two_byte_string_map()),
                    allocation,
                )
            },
            SourceLocation::CurrentIfDebug(),
        );
        let no_gc = DisallowGarbageCollection::new();
        let mut mode = rt::room!(WriteBarrierModeScope);
        HeapObject::GetWriteBarrierMode(&raw mut mode, &raw mut (*result.op_arrow()).base.base.base.base, no_gc);
        let _mode = rt::guard(&raw mut mode);
        Name::set_raw_hash_field(&raw mut (*result.op_arrow()).base.base, Name::kEmptyHashField as u32);
        String_::set_length(result.op_arrow() as *mut String_, length as u32);
        ConsString::set_first(result.op_arrow(), left.op_deref(), WriteBarrierModeScope::op_deref(&raw mut mode));
        ConsString::set_second(result.op_arrow(), right.op_deref(), WriteBarrierModeScope::op_deref(&raw mut mode));
        Handle_String_::new_ConsString(handle_ConsString(result, Self::isolate(this)))
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewConsString(
        this: *mut Self,
        left: DirectHandle_String_,
        right: DirectHandle_String_,
        length: i32,
        one_byte: bool,
        allocation: AllocationType,
    ) -> Handle_String_ {
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            string_view { __data_: c"NewConsString".as_ptr(), __size_: 13 },
        );
        let result = Cast_ConsString_HeapObject_Tagged(
            if one_byte {
                Self::NewWithImmortalMap(
                    this,
                    Tagged_Map::new_ReadOnly_Map(Self::read_only_roots(this).cons_one_byte_string_map()),
                    allocation,
                )
            } else {
                Self::NewWithImmortalMap(
                    this,
                    Tagged_Map::new_ReadOnly_Map(Self::read_only_roots(this).cons_two_byte_string_map()),
                    allocation,
                )
            },
            SourceLocation::CurrentIfDebug(),
        );
        let no_gc = DisallowGarbageCollection::new();
        let mut mode = rt::room!(WriteBarrierModeScope);
        HeapObject::GetWriteBarrierMode(&raw mut mode, &raw mut (*result.op_arrow()).base.base.base.base, no_gc);
        let _mode = rt::guard(&raw mut mode);
        Name::set_raw_hash_field(&raw mut (*result.op_arrow()).base.base, Name::kEmptyHashField as u32);
        String_::set_length(result.op_arrow() as *mut String_, length as u32);
        ConsString::set_first(result.op_arrow(), left.op_deref(), WriteBarrierModeScope::op_deref(&raw mut mode));
        ConsString::set_second(result.op_arrow(), right.op_deref(), WriteBarrierModeScope::op_deref(&raw mut mode));
        Handle_String_::new_ConsString(handle_ConsString_LocalIsolate_ptr(result, Self::isolate(this)))
    }
}

impl FactoryBase_Factory {
    pub unsafe fn LookupSingleCharacterStringFromCode(this: *mut Self, code: u16) -> Handle_String_ {
        if code as i32 <= String_::kMaxOneByteCharCode {
            return Cast_String__Object_Handle(
                Isolate::root_handle(Self::isolate(this), RootsTable::SingleCharacterStringIndex(code as i32)),
                SourceLocation::CurrentIfDebug(),
            );
        }
        let mut buffer: [u16; 1] = [code];
        Handle_String_::new_InternalizedString(Self::InternalizeString_Vector_const_u16(
            this,
            Vector_const_u16::new_u16_ptr(&raw mut buffer as *const u16, 1),
        ))
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn LookupSingleCharacterStringFromCode(this: *mut Self, code: u16) -> Handle_String_ {
        if code as i32 <= String_::kMaxOneByteCharCode {
            return Cast_String__Object_Handle(
                LocalIsolate::root_handle(Self::isolate(this), RootsTable::SingleCharacterStringIndex(code as i32)),
                SourceLocation::CurrentIfDebug(),
            );
        }
        let mut buffer: [u16; 1] = [code];
        Handle_String_::new_InternalizedString(Self::InternalizeString_Vector_const_u16(
            this,
            Vector_const_u16::new_u16_ptr(&raw mut buffer as *const u16, 1),
        ))
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewStringFromOneByte(
        this: *mut Self,
        string: Vector_const_u8,
        allocation: AllocationType,
    ) -> MaybeHandle_String_ {
        let length: usize = string.size();
        if length == 0 {
            return MaybeHandle_String_::new_InternalizedString(Self::empty_string(this));
        }
        if length == 1 {
            return MaybeHandle_String_::new_String_(Self::LookupSingleCharacterStringFromCode(
                this,
                *string.op_index(0) as u16,
            ));
        }
        if length > String_::kMaxLength as usize {
            let isolate__ = Self::isolate(this);
            Isolate::Throw(
                isolate__,
                Factory::NewInvalidStringLengthError(Isolate::factory(isolate__)).op_deref(),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        let length_uint32 = length as u32;
        let mut result = Handle_SeqOneByteString::new();
        if !Self::NewRawOneByteString(this, length_uint32, allocation, AllocationHint::new())
            .To_SeqOneByteString(&raw mut result)
        {
            return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        let no_gc = DisallowGarbageCollection::new();
        // Copy the characters into the new object.
        // SharedStringAccessGuardIfNeeded is NotNeeded because {result} is freshly
        // allocated and hasn't escaped the factory yet, so it can't be concurrently
        // accessed.
        {
            rt::temp!(t_3, SharedStringAccessGuardIfNeeded);
            let this_1 = Cast_SeqOneByteString_74da(result.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow();
            SharedStringAccessGuardIfNeeded::NotNeeded(t_3.p());
            let a_4 = t_3.live() as *const SharedStringAccessGuardIfNeeded;
            CopyChars_u8_u8(
                SeqOneByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(this_1, no_gc, a_4),
                string.begin(),
                length,
            );
        }
        MaybeHandle_String_::new_SeqOneByteString(result)
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewStringFromOneByte(
        this: *mut Self,
        string: Vector_const_u8,
        allocation: AllocationType,
    ) -> MaybeHandle_String_ {
        let length: usize = string.size();
        if length == 0 {
            return MaybeHandle_String_::new_InternalizedString(Self::empty_string(this));
        }
        if length == 1 {
            return MaybeHandle_String_::new_String_(Self::LookupSingleCharacterStringFromCode(
                this,
                *string.op_index(0) as u16,
            ));
        }
        if length > String_::kMaxLength as usize {
            let isolate__ = Self::isolate(this);
            LocalIsolate::Throw(
                isolate__,
                LocalFactory::NewInvalidStringLengthError(LocalIsolate::factory(isolate__)).op_deref(),
            );
            return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        let length_uint32 = length as u32;
        let mut result = Handle_SeqOneByteString::new();
        if !Self::NewRawOneByteString(this, length_uint32, allocation, AllocationHint::new())
            .To_SeqOneByteString(&raw mut result)
        {
            return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        let no_gc = DisallowGarbageCollection::new();
        // Copy the characters into the new object.
        // SharedStringAccessGuardIfNeeded is NotNeeded because {result} is freshly
        // allocated and hasn't escaped the factory yet, so it can't be concurrently
        // accessed.
        {
            rt::temp!(t_3, SharedStringAccessGuardIfNeeded);
            let this_1 = Cast_SeqOneByteString_74da(result.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow();
            SharedStringAccessGuardIfNeeded::NotNeeded(t_3.p());
            let a_4 = t_3.live() as *const SharedStringAccessGuardIfNeeded;
            CopyChars_u8_u8(
                SeqOneByteString::GetChars_SharedStringAccessGuardIfNeeded_ref(this_1, no_gc, a_4),
                string.begin(),
                length,
            );
        }
        MaybeHandle_String_::new_SeqOneByteString(result)
    }
}

#[inline(always)]
pub unsafe fn StringViewToString_Factory(
    factory: *mut FactoryBase_Factory,
    string: string_view,
    mode: NumberCacheMode,
) -> Handle_String_ {
    // We tenure the allocated string since it is referenced from the
    // number-string cache which lives in the old space.
    let type_: AllocationType =
        if mode == number_cache_mode::kIgnore { allocation_type::kYoung } else { allocation_type::kOld };
    FactoryBase_Factory::NewStringFromAsciiChecked_string_view(factory, string, type_)
}

#[inline(always)]
pub unsafe fn StringViewToString_LocalFactory(
    factory: *mut FactoryBase_LocalFactory,
    string: string_view,
    mode: NumberCacheMode,
) -> Handle_String_ {
    // We tenure the allocated string since it is referenced from the
    // number-string cache which lives in the old space.
    let type_: AllocationType =
        if mode == number_cache_mode::kIgnore { allocation_type::kYoung } else { allocation_type::kOld };
    FactoryBase_LocalFactory::NewStringFromAsciiChecked_string_view(factory, string, type_)
}

impl FactoryBase_Factory {
    pub unsafe fn NumberToString(
        this: *mut Self,
        number: DirectHandle_Object,
        mode: NumberCacheMode,
    ) -> Handle_String_ {
        if IsSmi_Tagged_Object(number.op_deref()) {
            return Self::SmiToString(
                this,
                Cast_Smi_Object_Tagged(number.op_deref(), SourceLocation::CurrentIfDebug()),
                mode,
            );
        }
        let double_value = HeapNumber::value(
            Cast_HeapNumber_Object_DirectHandle(number, SourceLocation::CurrentIfDebug())
                .op_arrow()
                .op_arrow()
                .op_arrow(),
        );
        // Try to canonicalize doubles.
        Self::DoubleToString(this, double_value, true, mode)
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NumberToString(
        this: *mut Self,
        number: DirectHandle_Object,
        mode: NumberCacheMode,
    ) -> Handle_String_ {
        if IsSmi_Tagged_Object(number.op_deref()) {
            return Self::SmiToString(
                this,
                Cast_Smi_Object_Tagged(number.op_deref(), SourceLocation::CurrentIfDebug()),
                mode,
            );
        }
        let double_value = HeapNumber::value(
            Cast_HeapNumber_Object_DirectHandle(number, SourceLocation::CurrentIfDebug())
                .op_arrow()
                .op_arrow()
                .op_arrow(),
        );
        // Try to canonicalize doubles.
        Self::DoubleToString(this, double_value, true, mode)
    }
}

impl FactoryBase_Factory {
    pub unsafe fn DoubleToString(
        this: *mut Self,
        value: f64,
        canonicalize: bool,
        mode: NumberCacheMode,
    ) -> Handle_String_ {
        if canonicalize {
            // Try to canonicalize doubles.
            let mut smi_value: i32 = 0;
            if DoubleToSmiInteger(value, &raw mut smi_value) {
                return Self::SmiToString(this, Smi::FromInt(smi_value), mode);
            }
        }
        // LocalFactory does not have access to number string cache, only
        // main thread Factory does (since it's a mutable root).
        let mut entry = InternalIndex::NotFound();
        let mut value_bits: usize = 0;
        if mode != number_cache_mode::kIgnore {
            value_bits = bit_cast_usize_f64(&raw const value);
            entry = DoubleStringCache::GetEntryFor_Isolate_ptr(Self::isolate(this), value_bits);
        }
        if mode == number_cache_mode::kBoth {
            let cached = DoubleStringCache::Get(Self::isolate(this), entry, value_bits);
            if !IsUndefined(cached.op_deref()) {
                return Cast_String__Object_Handle(cached, SourceLocation::CurrentIfDebug());
            }
        }
        let mut result = Handle_String_::new();
        if value == 0.0 {
            result = Handle_String_::new_InternalizedString(Self::zero_string(this));
        } else if isnan_f64(value) {
            result = Handle_String_::new_InternalizedString(Self::NaN_string(this));
        } else {
            rt::large!(arr, [i8; 32]);
            let buffer = Vector_i8::new_i8_ptr(arr as *mut i8, size_of::<[i8; 32]>());
            let string = DoubleToStringView(value, buffer);
            result = StringViewToString_Factory(this, string, mode);
        }
        if mode != number_cache_mode::kIgnore {
            DoubleStringCache::Set(Self::isolate(this), entry, value_bits, DirectHandle_String_::new_String_(result));
        }
        result
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn DoubleToString(
        this: *mut Self,
        value: f64,
        canonicalize: bool,
        mode: NumberCacheMode,
    ) -> Handle_String_ {
        if canonicalize {
            // Try to canonicalize doubles.
            let mut smi_value: i32 = 0;
            if DoubleToSmiInteger(value, &raw mut smi_value) {
                return Self::SmiToString(this, Smi::FromInt(smi_value), mode);
            }
        }
        // LocalFactory does not have access to number string cache, only
        // main thread Factory does (since it's a mutable root).
        let mut result = Handle_String_::new();
        if value == 0.0 {
            result = Handle_String_::new_InternalizedString(Self::zero_string(this));
        } else if isnan_f64(value) {
            result = Handle_String_::new_InternalizedString(Self::NaN_string(this));
        } else {
            rt::large!(arr, [i8; 32]);
            let buffer = Vector_i8::new_i8_ptr(arr as *mut i8, size_of::<[i8; 32]>());
            let string = DoubleToStringView(value, buffer);
            result = StringViewToString_LocalFactory(this, string, mode);
        }
        result
    }
}

impl FactoryBase_Factory {
    #[inline]
    pub unsafe fn SmiToString(this: *mut Self, number: Tagged_Smi, mode: NumberCacheMode) -> Handle_String_ {
        // LINT.IfChange(CheckPreallocatedNumberStrings)
        let index: i32 = number.value();
        if (index as u32) < kPreallocatedNumberStringTableSize {
            return handle_String_(
                Cast_String__Object_Tagged(
                    TaggedArrayBase_FixedArray_Object::get(
                        Self::preallocated_number_string_table(this).op_arrow().op_arrow()
                            as *const TaggedArrayBase_FixedArray_Object,
                        index as u32,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                Self::isolate(this),
            );
        }
        // LocalFactory does not have access to the number_string_cache, only
        // main thread Factory does (since it's a mutable root).
        let mut entry = InternalIndex::NotFound();
        if mode != number_cache_mode::kIgnore {
            entry = SmiStringCache::GetEntryFor_Isolate_ptr(Self::isolate(this), number);
        }
        if mode == number_cache_mode::kBoth {
            let cached = SmiStringCache::Get(Self::isolate(this), entry, number);
            if !IsUndefined(cached.op_deref()) {
                return Cast_String__Object_Handle(cached, SourceLocation::CurrentIfDebug());
            }
        }
        let mut result = Handle_String_::new();
        {
            rt::large!(arr, [i8; 32]);
            let buffer = Vector_i8::new_i8_ptr(arr as *mut i8, size_of::<[i8; 32]>());
            let string = IntToStringView(number.value(), buffer);
            result = StringViewToString_Factory(this, string, mode);
        }
        if mode != number_cache_mode::kIgnore {
            SmiStringCache::Set(Self::isolate(this), entry, number, DirectHandle_String_::new_String_(result));
        }
        // Compute the hash here (rather than letting the caller take care of it) so
        // that the "cache hit" case above doesn't have to bother with it.
        let raw: Tagged_String_ = result.op_deref();
        if Name::raw_hash_field(raw.op_arrow() as *const Name) == Name::kEmptyHashField as u32 && number.value() >= 0 {
            let raw_hash_field = StringHasher::MakeArrayIndexHash_HashSeed(
                number.value() as u32,
                String_::length(raw.op_arrow()),
                HashSeed::new_ReadOnlyRoots(Self::read_only_roots(this)),
            );
            Name::set_raw_hash_field(raw.op_arrow() as *mut Name, raw_hash_field);
        }
        result
    }
}

impl FactoryBase_LocalFactory {
    #[inline]
    pub unsafe fn SmiToString(this: *mut Self, number: Tagged_Smi, mode: NumberCacheMode) -> Handle_String_ {
        // LINT.IfChange(CheckPreallocatedNumberStrings)
        let index: i32 = number.value();
        if (index as u32) < kPreallocatedNumberStringTableSize {
            return handle_String__LocalIsolate_ptr(
                Cast_String__Object_Tagged(
                    TaggedArrayBase_FixedArray_Object::get(
                        Self::preallocated_number_string_table(this).op_arrow().op_arrow()
                            as *const TaggedArrayBase_FixedArray_Object,
                        index as u32,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                Self::isolate(this),
            );
        }
        // LocalFactory does not have access to the number_string_cache, only
        // main thread Factory does (since it's a mutable root).
        let mut result = Handle_String_::new();
        {
            rt::large!(arr, [i8; 32]);
            let buffer = Vector_i8::new_i8_ptr(arr as *mut i8, size_of::<[i8; 32]>());
            let string = IntToStringView(number.value(), buffer);
            result = StringViewToString_LocalFactory(this, string, mode);
        }
        // Compute the hash here (rather than letting the caller take care of it) so
        // that the "cache hit" case above doesn't have to bother with it.
        let raw: Tagged_String_ = result.op_deref();
        if Name::raw_hash_field(raw.op_arrow() as *const Name) == Name::kEmptyHashField as u32 && number.value() >= 0 {
            let raw_hash_field = StringHasher::MakeArrayIndexHash_HashSeed(
                number.value() as u32,
                String_::length(raw.op_arrow()),
                HashSeed::new_ReadOnlyRoots(Self::read_only_roots(this)),
            );
            Name::set_raw_hash_field(raw.op_arrow() as *mut Name, raw_hash_field);
        }
        result
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewBigInt(this: *mut Self, length: u32, allocation: AllocationType) -> Handle_FreshlyAllocatedBigInt {
        if length > BigIntBase::kMaxLength {
            FatalNoSecurityImpact(c"Fatal JavaScript invalid size error %d".as_ptr(), rt::va!(length));
        }
        let result = Self::AllocateRawWithImmortalMap(
            this,
            BigInt::SizeFor(length) as i32,
            allocation,
            Tagged_Map::new_ReadOnly_Map(Self::read_only_roots(this).bigint_map()),
            kTaggedAligned,
            AllocationHint::new(),
        );
        let bigint = Cast_5928(result, SourceLocation::CurrentIfDebug());
        handle_FreshlyAllocatedBigInt(bigint, Self::isolate(this))
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewBigInt(this: *mut Self, length: u32, allocation: AllocationType) -> Handle_FreshlyAllocatedBigInt {
        if length > BigIntBase::kMaxLength {
            FatalNoSecurityImpact(c"Fatal JavaScript invalid size error %d".as_ptr(), rt::va!(length));
        }
        let result = Self::AllocateRawWithImmortalMap(
            this,
            BigInt::SizeFor(length) as i32,
            allocation,
            Tagged_Map::new_ReadOnly_Map(Self::read_only_roots(this).bigint_map()),
            kTaggedAligned,
            AllocationHint::new(),
        );
        let bigint = Cast_5928(result, SourceLocation::CurrentIfDebug());
        handle_FreshlyAllocatedBigInt_LocalIsolate_ptr(bigint, Self::isolate(this))
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewScopeInfo(this: *mut Self, length: i32, type_: AllocationType) -> Handle_ScopeInfo {
        let size = ScopeInfo::SizeFor(length);
        let obj = Self::AllocateRawWithImmortalMap(
            this,
            size,
            type_,
            Tagged_Map::new_ReadOnly_Map(Self::read_only_roots(this).scope_info_map()),
            kTaggedAligned,
            AllocationHint::new(),
        );
        let scope_info = Cast_ScopeInfo_HeapObject_Tagged(obj, SourceLocation::CurrentIfDebug());
        ScopeInfo::InitializeTaggedMembers(
            scope_info.op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(Self::read_only_roots(this).undefined_value().base.base.base),
            length,
        );
        handle_ScopeInfo(scope_info, Self::isolate(this))
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewScopeInfo(this: *mut Self, length: i32, type_: AllocationType) -> Handle_ScopeInfo {
        let size = ScopeInfo::SizeFor(length);
        let obj = Self::AllocateRawWithImmortalMap(
            this,
            size,
            type_,
            Tagged_Map::new_ReadOnly_Map(Self::read_only_roots(this).scope_info_map()),
            kTaggedAligned,
            AllocationHint::new(),
        );
        let scope_info = Cast_ScopeInfo_HeapObject_Tagged(obj, SourceLocation::CurrentIfDebug());
        ScopeInfo::InitializeTaggedMembers(
            scope_info.op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(Self::read_only_roots(this).undefined_value().base.base.base),
            length,
        );
        handle_ScopeInfo_LocalIsolate_ptr(scope_info, Self::isolate(this))
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewSourceTextModuleInfo(this: *mut Self) -> DirectHandle_SourceTextModuleInfo {
        DirectHandle_SourceTextModuleInfo::new_SourceTextModuleInfo(Cast_c617(
            Self::NewFixedArrayWithMap(
                this,
                DirectHandle_Map::new_Map(Self::module_info_map(this)),
                SourceTextModuleInfo::kLength,
                allocation_type::kOld,
            ),
            SourceLocation::CurrentIfDebug(),
        ))
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewSourceTextModuleInfo(this: *mut Self) -> DirectHandle_SourceTextModuleInfo {
        DirectHandle_SourceTextModuleInfo::new_SourceTextModuleInfo(Cast_c617(
            Self::NewFixedArrayWithMap(
                this,
                DirectHandle_Map::new_Map(Self::module_info_map(this)),
                SourceTextModuleInfo::kLength,
                allocation_type::kOld,
            ),
            SourceLocation::CurrentIfDebug(),
        ))
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewSharedFunctionInfo(this: *mut Self, allocation: AllocationType) -> Handle_SharedFunctionInfo {
        indirect_handle_SharedFunctionInfo(
            Self::New_SharedFunctionInfo_u32(
                this,
                allocation,
                &mut Isolate::GetAndIncNextUniqueSfiId(Self::isolate(this)),
            ),
            Self::isolate(this),
        )
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewSharedFunctionInfo(this: *mut Self, allocation: AllocationType) -> Handle_SharedFunctionInfo {
        indirect_handle_SharedFunctionInfo_LocalIsolate_ptr(
            Self::New_SharedFunctionInfo_u32(
                this,
                allocation,
                &mut LocalIsolate::GetAndIncNextUniqueSfiId(Self::isolate(this)),
            ),
            Self::isolate(this),
        )
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewDescriptorArray(
        this: *mut Self,
        number_of_descriptors: i32,
        slack: i32,
        allocation: AllocationType,
    ) -> Handle_DescriptorArray {
        let number_of_all_descriptors: i32 = number_of_descriptors.wrapping_add(slack);
        let size = DescriptorArray::SizeFor(number_of_all_descriptors);
        let obj = Self::AllocateRawWithImmortalMap(
            this,
            size,
            allocation,
            Tagged_Map::new_ReadOnly_Map(Self::read_only_roots(this).descriptor_array_map()),
            kTaggedAligned,
            AllocationHint::new(),
        );
        let array = Cast_DescriptorArray_69b7(obj, SourceLocation::CurrentIfDebug());
        DescriptorArray::Initialize(
            array.op_arrow(),
            Tagged_EnumCache::new_ReadOnly_EnumCache(Self::read_only_roots(this).empty_enum_cache()),
            Self::read_only_roots(this).undefined_value().base.base,
            number_of_descriptors,
            slack,
        );
        handle_DescriptorArray(array, Self::isolate(this))
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewDescriptorArray(
        this: *mut Self,
        number_of_descriptors: i32,
        slack: i32,
        allocation: AllocationType,
    ) -> Handle_DescriptorArray {
        let number_of_all_descriptors: i32 = number_of_descriptors.wrapping_add(slack);
        let size = DescriptorArray::SizeFor(number_of_all_descriptors);
        let obj = Self::AllocateRawWithImmortalMap(
            this,
            size,
            allocation,
            Tagged_Map::new_ReadOnly_Map(Self::read_only_roots(this).descriptor_array_map()),
            kTaggedAligned,
            AllocationHint::new(),
        );
        let array = Cast_DescriptorArray_69b7(obj, SourceLocation::CurrentIfDebug());
        DescriptorArray::Initialize(
            array.op_arrow(),
            Tagged_EnumCache::new_ReadOnly_EnumCache(Self::read_only_roots(this).empty_enum_cache()),
            Self::read_only_roots(this).undefined_value().base.base,
            number_of_descriptors,
            slack,
        );
        handle_DescriptorArray_LocalIsolate_ptr(array, Self::isolate(this))
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewClassPositions(this: *mut Self, mut start: i32, mut end: i32) -> Handle_ClassPositions {
        indirect_handle_ClassPositions(
            Self::New_ClassPositions_1_i32_ref_i32_ref(this, &raw mut start, &raw mut end),
            Self::isolate(this),
        )
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewClassPositions(this: *mut Self, mut start: i32, mut end: i32) -> Handle_ClassPositions {
        indirect_handle_ClassPositions_LocalIsolate_ptr(
            Self::New_ClassPositions_1_i32_ref_i32_ref(this, &raw mut start, &raw mut end),
            Self::isolate(this),
        )
    }
}

impl FactoryBase_Factory {
    pub unsafe fn AllocateRawOneByteInternalizedString(
        this: *mut Self,
        length: i32,
        raw_hash_field: u32,
    ) -> Handle_SeqOneByteString {
        let _cmp = CmpGEImpl_u32_i32(String_::kMaxLength, length);
        rt::check!(_cmp, V8_Fatal, c"String::kMaxLength >= length");
        let map = Tagged_Map::new_ReadOnly_Map(Self::read_only_roots(this).internalized_one_byte_string_map());
        let size = SeqOneByteString::SizeFor(length);
        // TODO(jgruber): Can we promote these in ReadOnlyPromotion instead? There
        // must've been a reason we didn't do so initially, but it may no longer
        // apply.
        let can_alloc_in_ro_space: bool =
            Factory::CanAllocateInReadOnlySpace(Self::impl_(this)) && size <= kMaxRegularHeapObjectSize;
        let allocation = Self::RefineAllocationTypeForInPlaceInternalizableString(
            this,
            if can_alloc_in_ro_space { allocation_type::kReadOnly } else { allocation_type::kOld },
            map,
        );
        let result =
            Self::AllocateRawWithImmortalMap(this, size, allocation, map, kTaggedAligned, AllocationHint::new());
        let answer = Cast_SeqOneByteString_e97b(result, SourceLocation::CurrentIfDebug());
        SeqOneByteString::clear_padding_destructively(answer.op_arrow(), length as u32);
        String_::set_length(&raw mut (*answer.op_arrow()).base.base, length as u32);
        Name::set_raw_hash_field(&raw mut (*answer.op_arrow()).base.base.base, raw_hash_field);
        handle_SeqOneByteString(answer, Self::isolate(this))
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn AllocateRawOneByteInternalizedString(
        this: *mut Self,
        length: i32,
        raw_hash_field: u32,
    ) -> Handle_SeqOneByteString {
        let _cmp = CmpGEImpl_u32_i32(String_::kMaxLength, length);
        rt::check!(_cmp, V8_Fatal, c"String::kMaxLength >= length");
        let map = Tagged_Map::new_ReadOnly_Map(Self::read_only_roots(this).internalized_one_byte_string_map());
        let size = SeqOneByteString::SizeFor(length);
        // TODO(jgruber): Can we promote these in ReadOnlyPromotion instead? There
        // must've been a reason we didn't do so initially, but it may no longer
        // apply.
        let can_alloc_in_ro_space: bool =
            LocalFactory::CanAllocateInReadOnlySpace(Self::impl_(this)) && size <= kMaxRegularHeapObjectSize;
        let allocation = Self::RefineAllocationTypeForInPlaceInternalizableString(
            this,
            if can_alloc_in_ro_space { allocation_type::kReadOnly } else { allocation_type::kOld },
            map,
        );
        let result =
            Self::AllocateRawWithImmortalMap(this, size, allocation, map, kTaggedAligned, AllocationHint::new());
        let answer = Cast_SeqOneByteString_e97b(result, SourceLocation::CurrentIfDebug());
        SeqOneByteString::clear_padding_destructively(answer.op_arrow(), length as u32);
        String_::set_length(&raw mut (*answer.op_arrow()).base.base, length as u32);
        Name::set_raw_hash_field(&raw mut (*answer.op_arrow()).base.base.base, raw_hash_field);
        handle_SeqOneByteString_LocalIsolate_ptr(answer, Self::isolate(this))
    }
}

impl FactoryBase_Factory {
    pub unsafe fn AllocateRawTwoByteInternalizedString(
        this: *mut Self,
        length: i32,
        raw_hash_field: u32,
    ) -> Handle_SeqTwoByteString {
        let _cmp = CmpGEImpl_u32_i32(String_::kMaxLength, length);
        rt::check!(_cmp, V8_Fatal, c"String::kMaxLength >= length");
        let map = Tagged_Map::new_ReadOnly_Map(Self::read_only_roots(this).internalized_two_byte_string_map());
        let size = SeqTwoByteString::SizeFor(length);
        // TODO(jgruber): Can we promote these in ReadOnlyPromotion instead? There
        // must've been a reason we didn't do so initially, but it may no longer
        // apply.
        let can_alloc_in_ro_space: bool =
            Factory::CanAllocateInReadOnlySpace(Self::impl_(this)) && size <= kMaxRegularHeapObjectSize;
        let answer = Cast_SeqTwoByteString_d8cb(
            Self::AllocateRawWithImmortalMap(
                this,
                size,
                Self::RefineAllocationTypeForInPlaceInternalizableString(
                    this,
                    if can_alloc_in_ro_space { allocation_type::kReadOnly } else { allocation_type::kOld },
                    map,
                ),
                map,
                kTaggedAligned,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        SeqTwoByteString::clear_padding_destructively(answer.op_arrow(), length as u32);
        String_::set_length(&raw mut (*answer.op_arrow()).base.base, length as u32);
        Name::set_raw_hash_field(&raw mut (*answer.op_arrow()).base.base.base, raw_hash_field);
        handle_SeqTwoByteString(answer, Self::isolate(this))
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn AllocateRawTwoByteInternalizedString(
        this: *mut Self,
        length: i32,
        raw_hash_field: u32,
    ) -> Handle_SeqTwoByteString {
        let _cmp = CmpGEImpl_u32_i32(String_::kMaxLength, length);
        rt::check!(_cmp, V8_Fatal, c"String::kMaxLength >= length");
        let map = Tagged_Map::new_ReadOnly_Map(Self::read_only_roots(this).internalized_two_byte_string_map());
        let size = SeqTwoByteString::SizeFor(length);
        // TODO(jgruber): Can we promote these in ReadOnlyPromotion instead? There
        // must've been a reason we didn't do so initially, but it may no longer
        // apply.
        let can_alloc_in_ro_space: bool =
            LocalFactory::CanAllocateInReadOnlySpace(Self::impl_(this)) && size <= kMaxRegularHeapObjectSize;
        let answer = Cast_SeqTwoByteString_d8cb(
            Self::AllocateRawWithImmortalMap(
                this,
                size,
                Self::RefineAllocationTypeForInPlaceInternalizableString(
                    this,
                    if can_alloc_in_ro_space { allocation_type::kReadOnly } else { allocation_type::kOld },
                    map,
                ),
                map,
                kTaggedAligned,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        SeqTwoByteString::clear_padding_destructively(answer.op_arrow(), length as u32);
        String_::set_length(&raw mut (*answer.op_arrow()).base.base, length as u32);
        Name::set_raw_hash_field(&raw mut (*answer.op_arrow()).base.base.base, raw_hash_field);
        handle_SeqTwoByteString_LocalIsolate_ptr(answer, Self::isolate(this))
    }
}

impl FactoryBase_Factory {
    pub unsafe fn AllocateRawArray(
        this: *mut Self,
        size: i32,
        allocation: AllocationType,
        hint: AllocationHint,
        alignment: AllocationAlignment,
    ) -> Tagged_HeapObject {
        let result = Self::AllocateRaw(this, size, allocation, alignment, hint);
        if size > Heap::MaxRegularHeapObjectSize(Heap::AsHeap(Isolate::heap(Self::isolate(this))), allocation)
            && (*v8_flags.p()).use_marking_progress_bar.to_bool()
        {
            MarkingProgressTracker::Enable(
                MutablePage::marking_progress_tracker(LargePage::FromHeapObject(
                    Isolate::GetMainThreadIsolateUnsafe(Self::isolate(this)),
                    result,
                ) as *mut MutablePage),
                size as usize,
            );
        }
        result
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn AllocateRawArray(
        this: *mut Self,
        size: i32,
        allocation: AllocationType,
        hint: AllocationHint,
        alignment: AllocationAlignment,
    ) -> Tagged_HeapObject {
        let result = Self::AllocateRaw(this, size, allocation, alignment, hint);
        if size > Heap::MaxRegularHeapObjectSize(LocalHeap::AsHeap(LocalIsolate::heap(Self::isolate(this))), allocation)
            && (*v8_flags.p()).use_marking_progress_bar.to_bool()
        {
            MarkingProgressTracker::Enable(
                MutablePage::marking_progress_tracker(LargePage::FromHeapObject(
                    LocalIsolate::GetMainThreadIsolateUnsafe(Self::isolate(this)),
                    result,
                ) as *mut MutablePage),
                size as usize,
            );
        }
        result
    }
}

impl FactoryBase_Factory {
    pub unsafe fn AllocateRawFixedArray(this: *mut Self, length: u32, allocation: AllocationType) -> Tagged_HeapObject {
        if length > FixedArray::kMaxLength {
            FatalNoSecurityImpact(c"Fatal JavaScript invalid size error %u".as_ptr(), rt::va!(length));
        }
        Self::AllocateRawArray(
            this,
            TaggedArrayBase_FixedArray_Object::SizeFor(length as i32),
            allocation,
            AllocationHint::new(),
            kTaggedAligned,
        )
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn AllocateRawFixedArray(this: *mut Self, length: u32, allocation: AllocationType) -> Tagged_HeapObject {
        if length > FixedArray::kMaxLength {
            FatalNoSecurityImpact(c"Fatal JavaScript invalid size error %u".as_ptr(), rt::va!(length));
        }
        Self::AllocateRawArray(
            this,
            TaggedArrayBase_FixedArray_Object::SizeFor(length as i32),
            allocation,
            AllocationHint::new(),
            kTaggedAligned,
        )
    }
}

impl FactoryBase_Factory {
    pub unsafe fn AllocateRawWeakArrayList(
        this: *mut Self,
        capacity: u32,
        allocation: AllocationType,
    ) -> Tagged_HeapObject {
        if capacity > WeakArrayList::kMaxCapacity {
            FatalNoSecurityImpact(c"Fatal JavaScript invalid size error %d".as_ptr(), rt::va!(capacity));
        }
        Self::AllocateRawArray(
            this,
            WeakArrayList::SizeForCapacity(capacity),
            allocation,
            AllocationHint::new(),
            kTaggedAligned,
        )
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn AllocateRawWeakArrayList(
        this: *mut Self,
        capacity: u32,
        allocation: AllocationType,
    ) -> Tagged_HeapObject {
        if capacity > WeakArrayList::kMaxCapacity {
            FatalNoSecurityImpact(c"Fatal JavaScript invalid size error %d".as_ptr(), rt::va!(capacity));
        }
        Self::AllocateRawArray(
            this,
            WeakArrayList::SizeForCapacity(capacity),
            allocation,
            AllocationHint::new(),
            kTaggedAligned,
        )
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewWithImmortalMap(
        this: *mut Self,
        map: Tagged_Map,
        allocation: AllocationType,
    ) -> Tagged_HeapObject {
        Self::AllocateRawWithImmortalMap(
            this,
            Map::instance_size(map.op_arrow()),
            allocation,
            map,
            kTaggedAligned,
            AllocationHint::new(),
        )
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewWithImmortalMap(
        this: *mut Self,
        map: Tagged_Map,
        allocation: AllocationType,
    ) -> Tagged_HeapObject {
        Self::AllocateRawWithImmortalMap(
            this,
            Map::instance_size(map.op_arrow()),
            allocation,
            map,
            kTaggedAligned,
            AllocationHint::new(),
        )
    }
}

impl FactoryBase_Factory {
    pub unsafe fn AllocateRawWithImmortalMap(
        this: *mut Self,
        size: i32,
        allocation: AllocationType,
        map: Tagged_Map,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> Tagged_HeapObject {
        let result = Self::AllocateRaw(this, size, allocation, alignment, hint);
        HeapObject::set_map_after_allocation_Isolate(result.op_arrow(), Self::isolate(this), map, SKIP_WRITE_BARRIER);
        result
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn AllocateRawWithImmortalMap(
        this: *mut Self,
        size: i32,
        allocation: AllocationType,
        map: Tagged_Map,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> Tagged_HeapObject {
        let result = Self::AllocateRaw(this, size, allocation, alignment, hint);
        HeapObject::set_map_after_allocation_LocalIsolate(
            result.op_arrow(),
            Self::isolate(this),
            map,
            SKIP_WRITE_BARRIER,
        );
        result
    }
}

impl FactoryBase_Factory {
    pub unsafe fn AllocateWithWitness(
        ret: *mut AllocationWitness,
        this: *mut Self,
        size: i32,
        allocation: AllocationType,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) {
        *ret = AllocationWitness::new(
            Self::AllocateRaw(this, size, allocation, alignment, hint),
            Self::read_only_roots(this),
            allocation,
        );
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn AllocateWithWitness(
        ret: *mut AllocationWitness,
        this: *mut Self,
        size: i32,
        allocation: AllocationType,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) {
        *ret = AllocationWitness::new(
            Self::AllocateRaw(this, size, allocation, alignment, hint),
            Self::read_only_roots(this),
            allocation,
        );
    }
}

impl FactoryBase_Factory {
    pub unsafe fn AllocateRaw(
        this: *mut Self,
        size: i32,
        allocation: AllocationType,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> Tagged_HeapObject {
        Factory::AllocateRaw(Self::impl_(this), size, allocation, alignment, hint)
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn AllocateRaw(
        this: *mut Self,
        size: i32,
        allocation: AllocationType,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> Tagged_HeapObject {
        LocalFactory::AllocateRaw(Self::impl_(this), size, allocation, alignment, hint)
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewSwissNameDictionaryWithCapacity(
        this: *mut Self,
        capacity: u32,
        allocation: AllocationType,
    ) -> Handle_SwissNameDictionary {
        if capacity > SwissNameDictionary::MaxCapacity() {
            FatalNoSecurityImpact(c"Fatal JavaScript invalid size error %u".as_ptr(), rt::va!(capacity));
        }
        if capacity == 0 {
            return Self::empty_swiss_property_dictionary(this);
        }
        let meta_table_length = SwissNameDictionary::MetaTableSizeFor(capacity);
        let meta_table = DirectHandle_ByteArray::new_ByteArray(Self::NewByteArray(
            Self::impl_(this) as *mut Self,
            meta_table_length,
            allocation,
            kTaggedAligned,
        ));
        let map = Tagged_Map::new_ReadOnly_Map(Self::read_only_roots(this).swiss_name_dictionary_map());
        let size = SwissNameDictionary::SizeFor(capacity) as i32;
        let table = Cast_d3e4(
            Self::AllocateRawWithImmortalMap(this, size, allocation, map, kTaggedAligned, AllocationHint::new()),
            SourceLocation::CurrentIfDebug(),
        );
        SwissNameDictionary::Initialize_Isolate(table.op_arrow(), Self::isolate(this), meta_table.op_deref(), capacity);
        handle_SwissNameDictionary(table, Self::isolate(this))
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewSwissNameDictionaryWithCapacity(
        this: *mut Self,
        capacity: u32,
        allocation: AllocationType,
    ) -> Handle_SwissNameDictionary {
        if capacity > SwissNameDictionary::MaxCapacity() {
            FatalNoSecurityImpact(c"Fatal JavaScript invalid size error %u".as_ptr(), rt::va!(capacity));
        }
        if capacity == 0 {
            return Self::empty_swiss_property_dictionary(this);
        }
        let meta_table_length = SwissNameDictionary::MetaTableSizeFor(capacity);
        let meta_table = DirectHandle_ByteArray::new_ByteArray(Self::NewByteArray(
            Self::impl_(this) as *mut Self,
            meta_table_length,
            allocation,
            kTaggedAligned,
        ));
        let map = Tagged_Map::new_ReadOnly_Map(Self::read_only_roots(this).swiss_name_dictionary_map());
        let size = SwissNameDictionary::SizeFor(capacity) as i32;
        let table = Cast_d3e4(
            Self::AllocateRawWithImmortalMap(this, size, allocation, map, kTaggedAligned, AllocationHint::new()),
            SourceLocation::CurrentIfDebug(),
        );
        SwissNameDictionary::Initialize_LocalIsolate(
            table.op_arrow(),
            Self::isolate(this),
            meta_table.op_deref(),
            capacity,
        );
        handle_SwissNameDictionary_LocalIsolate_ptr(table, Self::isolate(this))
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewSwissNameDictionary(
        this: *mut Self,
        at_least_space_for: u32,
        allocation: AllocationType,
    ) -> Handle_SwissNameDictionary {
        Self::NewSwissNameDictionaryWithCapacity(this, SwissNameDictionary::CapacityFor(at_least_space_for), allocation)
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewSwissNameDictionary(
        this: *mut Self,
        at_least_space_for: u32,
        allocation: AllocationType,
    ) -> Handle_SwissNameDictionary {
        Self::NewSwissNameDictionaryWithCapacity(this, SwissNameDictionary::CapacityFor(at_least_space_for), allocation)
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewFunctionTemplateRareData(this: *mut Self) -> DirectHandle_FunctionTemplateRareData {
        Self::New_FunctionTemplateRareData_1(this)
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewFunctionTemplateRareData(this: *mut Self) -> DirectHandle_FunctionTemplateRareData {
        Self::New_FunctionTemplateRareData_1(this)
    }
}

impl FactoryBase_Factory {
    pub unsafe fn GetInPlaceInternalizedStringMap(
        this: *mut Self,
        from_string_map: Tagged_Map,
    ) -> MaybeDirectHandle_Map {
        let instance_type = Map::instance_type(from_string_map.op_arrow());
        let mut map = MaybeDirectHandle_Map::new();
        match instance_type {
            SEQ_TWO_BYTE_STRING_TYPE | SHARED_SEQ_TWO_BYTE_STRING_TYPE => {
                map = MaybeDirectHandle_Map::new_Map(Self::internalized_two_byte_string_map(this));
            }
            SEQ_ONE_BYTE_STRING_TYPE | SHARED_SEQ_ONE_BYTE_STRING_TYPE => {
                map = MaybeDirectHandle_Map::new_Map(Self::internalized_one_byte_string_map(this));
            }
            SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE | EXTERNAL_TWO_BYTE_STRING_TYPE => {
                map = MaybeDirectHandle_Map::new_Map(Self::external_internalized_two_byte_string_map(this));
            }
            SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE | EXTERNAL_ONE_BYTE_STRING_TYPE => {
                map = MaybeDirectHandle_Map::new_Map(Self::external_internalized_one_byte_string_map(this));
            }
            _ => {}
        }
        map
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn GetInPlaceInternalizedStringMap(
        this: *mut Self,
        from_string_map: Tagged_Map,
    ) -> MaybeDirectHandle_Map {
        let instance_type = Map::instance_type(from_string_map.op_arrow());
        let mut map = MaybeDirectHandle_Map::new();
        match instance_type {
            SEQ_TWO_BYTE_STRING_TYPE | SHARED_SEQ_TWO_BYTE_STRING_TYPE => {
                map = MaybeDirectHandle_Map::new_Map(Self::internalized_two_byte_string_map(this));
            }
            SEQ_ONE_BYTE_STRING_TYPE | SHARED_SEQ_ONE_BYTE_STRING_TYPE => {
                map = MaybeDirectHandle_Map::new_Map(Self::internalized_one_byte_string_map(this));
            }
            SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE | EXTERNAL_TWO_BYTE_STRING_TYPE => {
                map = MaybeDirectHandle_Map::new_Map(Self::external_internalized_two_byte_string_map(this));
            }
            SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE | EXTERNAL_ONE_BYTE_STRING_TYPE => {
                map = MaybeDirectHandle_Map::new_Map(Self::external_internalized_one_byte_string_map(this));
            }
            _ => {}
        }
        map
    }
}

impl FactoryBase_Factory {
    pub unsafe fn RefineAllocationTypeForInPlaceInternalizableString(
        this: *mut Self,
        mut allocation: AllocationType,
        string_map: Tagged_Map,
    ) -> AllocationType {
        if FlagValues::single_generation.to_bool() && allocation == allocation_type::kYoung {
            allocation = allocation_type::kOld;
        }
        if allocation != allocation_type::kOld {
            return allocation;
        }
        Factory::AllocationTypeForInPlaceInternalizableString(Self::impl_(this))
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn RefineAllocationTypeForInPlaceInternalizableString(
        this: *mut Self,
        mut allocation: AllocationType,
        string_map: Tagged_Map,
    ) -> AllocationType {
        if FlagValues::single_generation.to_bool() && allocation == allocation_type::kYoung {
            allocation = allocation_type::kOld;
        }
        if allocation != allocation_type::kOld {
            return allocation;
        }
        LocalFactory::AllocationTypeForInPlaceInternalizableString(Self::impl_(this))
    }
}

impl FactoryBase_Factory {
    pub unsafe fn NewJSDispatchHandle(
        this: *mut Self,
        mut parameter_count: u16,
        mut code: DirectHandle_Code,
        mut space: *mut ExternalEntityTable_JSDispatchEntry_536870912_Space,
    ) -> JSDispatchHandle {
        let jdt: *mut JSDispatchTable = Isolate::js_dispatch_table(Self::isolate(this));
        let mut result = JSDispatchTable::TryAllocateAndInitializeEntry(jdt, space, parameter_count, code.op_deref());
        if result.to_bool() {
            return *optional_JSDispatchHandle::op_deref(&raw mut result);
        }
        let allocate_callback = FactoryBase_Factory_NewJSDispatchHandle_Lambda {
            result: &raw mut result,
            jdt,
            space: &raw mut space,
            parameter_count: &raw mut parameter_count,
            code: &raw mut code,
        };
        // Dispatch entries are only freed on major GCs.
        let type_: AllocationType = allocation_type::kOld;
        let allocator = Heap::allocator(Isolate::heap(Self::isolate(this)));
        HeapAllocator::RetryCustomAllocateOrFail(
            allocator,
            base_FunctionRef_fn_1cb19::base_new_Lambda_Lambda_ref_102_5923b(&raw const allocate_callback),
            type_,
            garbage_collection_reason::kAllocationFailure,
        );
        *optional_JSDispatchHandle::op_deref(&raw mut result)
    }
}

impl FactoryBase_LocalFactory {
    pub unsafe fn NewJSDispatchHandle(
        this: *mut Self,
        mut parameter_count: u16,
        mut code: DirectHandle_Code,
        mut space: *mut ExternalEntityTable_JSDispatchEntry_536870912_Space,
    ) -> JSDispatchHandle {
        let jdt: *mut JSDispatchTable = LocalIsolate::js_dispatch_table(Self::isolate(this));
        let mut result = JSDispatchTable::TryAllocateAndInitializeEntry(jdt, space, parameter_count, code.op_deref());
        if result.to_bool() {
            return *optional_JSDispatchHandle::op_deref(&raw mut result);
        }
        let allocate_callback = FactoryBase_LocalFactory_NewJSDispatchHandle_Lambda {
            result: &raw mut result,
            jdt,
            space: &raw mut space,
            parameter_count: &raw mut parameter_count,
            code: &raw mut code,
        };
        // Dispatch entries are only freed on major GCs.
        let type_: AllocationType = allocation_type::kOld;
        let allocator = LocalHeap::allocator(LocalIsolate::heap(Self::isolate(this)));
        HeapAllocator::RetryCustomAllocateOrFail(
            allocator,
            base_FunctionRef_fn_1cb19::base_new_Lambda_Lambda_ref_102_6cfc6(&raw const allocate_callback),
            type_,
            garbage_collection_reason::kAllocationFailure,
        );
        *optional_JSDispatchHandle::op_deref(&raw mut result)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FactoryBase_LocalFactory_NewJSDispatchHandle_Lambda {
    pub result: *mut optional_JSDispatchHandle,
    pub jdt: *mut JSDispatchTable,
    pub space: *mut *mut ExternalEntityTable_JSDispatchEntry_536870912_Space,
    pub parameter_count: *mut u16,
    pub code: *mut DirectHandle_Code,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FactoryBase_Factory_NewJSDispatchHandle_Lambda {
    pub result: *mut optional_JSDispatchHandle,
    pub jdt: *mut JSDispatchTable,
    pub space: *mut *mut ExternalEntityTable_JSDispatchEntry_536870912_Space,
    pub parameter_count: *mut u16,
    pub code: *mut DirectHandle_Code,
}

impl FactoryBase_Factory_NewJSDispatchHandle_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool {
        let from_1 = JSDispatchTable::TryAllocateAndInitializeEntry(
            (*this).jdt,
            *(*this).space,
            *(*this).parameter_count,
            (*(*this).code).op_deref(),
        );
        *(*this).result = from_1;
        (*(*this).result).base.base.base.base.base.has_value()
    }
}

impl FactoryBase_LocalFactory_NewJSDispatchHandle_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool {
        let from_1 = JSDispatchTable::TryAllocateAndInitializeEntry(
            (*this).jdt,
            *(*this).space,
            *(*this).parameter_count,
            (*(*this).code).op_deref(),
        );
        *(*this).result = from_1;
        (*(*this).result).base.base.base.base.base.has_value()
    }
}

pub type NumberCacheMode = i32;
pub mod number_cache_mode {
    pub const kIgnore: i32 = 0;
    pub const kSetOnly: i32 = 1;
    pub const kBoth: i32 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewCodeOptions {
    pub kind: CodeKind,
    pub builtin: Builtin,
    pub is_context_specialized: bool,
    pub is_turbofanned: bool,
    pub parameter_count: u16,
    pub instruction_size: i32,
    pub metadata_size: i32,
    pub inlined_bytecode_size: u32,
    pub osr_offset: BytecodeOffset,
    pub handler_table_offset: i32,
    pub constant_pool_offset: i32,
    pub code_comments_offset: i32,
    pub jump_table_info_offset: i32,
    pub unwinding_info_offset: i32,
    pub bytecode_or_interpreter_data: MaybeHandle_3b26,
    pub deoptimization_data: MaybeHandle_DeoptimizationData,
    pub bytecode_offset_table: MaybeHandle_TrustedByteArray,
    pub source_position_table: MaybeHandle_TrustedByteArray,
    // Either instruction_stream is set and instruction_start is kNullAddress, or
    // instruction_stream is empty and instruction_start a valid target.
    pub instruction_stream: MaybeHandle_InstructionStream,
    pub instruction_start: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FactoryBase_Factory {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FactoryBase_LocalFactory {
    pub _empty: u8,
}

impl FactoryBase_Factory {
    #[inline]
    pub unsafe fn InternalizeString(this: *mut Self, str_: string_view) -> Handle_InternalizedString {
        Self::InternalizeString_Vector_const_u8(
            this,
            OneByteVector_usize(str_.__Cr_data_const_6cc5d(), str_.__Cr_size_const_ed89c()),
        )
    }
}

impl FactoryBase_LocalFactory {
    #[inline]
    pub unsafe fn InternalizeString(this: *mut Self, str_: string_view) -> Handle_InternalizedString {
        Self::InternalizeString_Vector_const_u8(
            this,
            OneByteVector_usize(str_.__Cr_data_const_6cc5d(), str_.__Cr_size_const_ed89c()),
        )
    }
}

impl FactoryBase_Factory {
    #[inline]
    pub unsafe fn NewStringFromAsciiChecked(
        this: *mut Self,
        str_: *const i8,
        allocation: AllocationType,
    ) -> Handle_String_ {
        Self::NewStringFromOneByte(this, OneByteVector(str_), allocation).ToHandleChecked()
    }
}

impl FactoryBase_LocalFactory {
    #[inline]
    pub unsafe fn NewStringFromAsciiChecked(
        this: *mut Self,
        str_: *const i8,
        allocation: AllocationType,
    ) -> Handle_String_ {
        Self::NewStringFromOneByte(this, OneByteVector(str_), allocation).ToHandleChecked()
    }
}

impl FactoryBase_Factory {
    #[inline]
    pub unsafe fn NewStringFromAsciiChecked_string_view(
        this: *mut Self,
        str_: string_view,
        allocation: AllocationType,
    ) -> Handle_String_ {
        Self::NewStringFromOneByte(this, OneByteVector_usize(str_.__Cr_data_const_6cc5d(), str_.length()), allocation)
            .ToHandleChecked()
    }
}

impl FactoryBase_LocalFactory {
    #[inline]
    pub unsafe fn NewStringFromAsciiChecked_string_view(
        this: *mut Self,
        str_: string_view,
        allocation: AllocationType,
    ) -> Handle_String_ {
        Self::NewStringFromOneByte(this, OneByteVector_usize(str_.__Cr_data_const_6cc5d(), str_.length()), allocation)
            .ToHandleChecked()
    }
}

impl FactoryBase_Factory {
    #[inline]
    pub unsafe fn NewConsString_Handle_b522(
        this: *mut Self,
        left: Handle_InternalizedString,
        right: Handle_String_,
        allocation: AllocationType,
    ) -> MaybeHandle_String_ {
        Self::NewConsString_Handle(this, Handle_String_::new_InternalizedString(left), right, allocation)
    }

    #[inline]
    pub unsafe fn NewConsString_Handle_String__6b13(
        this: *mut Self,
        left: Handle_String_,
        right: Handle_InternalizedString,
        allocation: AllocationType,
    ) -> MaybeHandle_String_ {
        Self::NewConsString_Handle(this, left, Handle_String_::new_InternalizedString(right), allocation)
    }
}

impl FactoryBase_LocalFactory {
    #[inline]
    pub unsafe fn NewConsString_Handle_354e(
        this: *mut Self,
        left: Handle_InternalizedString,
        right: Handle_String_,
        allocation: AllocationType,
    ) -> MaybeHandle_String_ {
        Self::NewConsString_Handle(this, Handle_String_::new_InternalizedString(left), right, allocation)
    }
}

impl FactoryBase_Factory {
    // Must be large enough to fit any double, int, or size_t.
    pub const kNumberToStringBufferSize: i32 = 32;
}

impl FactoryBase_LocalFactory {
    pub const kNumberToStringBufferSize: i32 = 32;
}

impl FactoryBase_Factory {
    #[inline]
    pub unsafe fn impl_(this: *mut Self) -> *mut Factory { this as *mut Factory }
}

impl FactoryBase_LocalFactory {
    #[inline]
    pub unsafe fn impl_(this: *mut Self) -> *mut LocalFactory { this as *mut LocalFactory }
}

impl FactoryBase_Factory {
    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate { Factory::isolate(Self::impl_(this)) }
}

impl FactoryBase_LocalFactory {
    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut LocalIsolate { LocalFactory::isolate(Self::impl_(this)) }
}

impl FactoryBase_Factory {
    #[inline]
    pub unsafe fn read_only_roots(this: *mut Self) -> ReadOnlyRoots { Factory::read_only_roots(Self::impl_(this)) }
}

impl FactoryBase_LocalFactory {
    #[inline]
    pub unsafe fn read_only_roots(this: *mut Self) -> ReadOnlyRoots { (*Self::impl_(this)).read_only_roots() }
}
