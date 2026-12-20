// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From tools/debug_helper/get-object-properties.cc

use crate::instance_types;
use crate::gen_::tools::debug_helper::heap_constants_gen::{
    fill_in_unknown_heap_addresses, find_known_object_in_old_space, find_known_object_in_read_only_space,
};
use crate::gen_::torque_generated::class_debug_readers::{
    TQ_OBJECT_VISITOR_TYPE_INFO, TqAccessCheckInfo, TqAccessorInfo, TqAliasedArgumentsEntry,
    TqArrayBoilerplateDescription, TqArrayList, TqAsyncGeneratorRequest, TqAsyncResumeTask, TqAtomRegExpData,
    TqBoolean, TqBreakPoint, TqBreakPointInfo, TqByteArray, TqBytecodeArray, TqBytecodeWrapper, TqCallSiteInfo,
    TqCallableTask, TqCallbackTask, TqCell, TqClassBoilerplate, TqClosureFeedbackCellArray, TqConsString, TqContext,
    TqContextCell, TqCoverageInfo, TqCppGCManagedBase, TqCppHeapExternalObject, TqDataHandler, TqDebugInfo,
    TqDebugScriptScopeInfo, TqDescriptorArray, TqDictionaryTemplateInfo, TqEmbedderDataArray, TqEnumCache,
    TqErrorStackData, TqExposedTrustedObject, TqExtendedMap, TqExternalOneByteString, TqExternalString,
    TqExternalTwoByteString, TqFalse, TqFeedbackCell, TqFeedbackMetadata, TqFeedbackVector, TqFixedArray,
    TqFixedArrayBase, TqFixedDoubleArray, TqForInEnumeratorHolder, TqForeign, TqFunctionTemplateInfo,
    TqFunctionTemplateRareData, TqHeapNumber, TqHeapObject, TqInterceptorInfo, TqInternalizedString, TqInterpreterData,
    TqIrRegExpData, TqJSAPIObjectWithEmbedderSlots, TqJSArgumentsObject, TqJSArray, TqJSArrayBuffer,
    TqJSArrayBufferView, TqJSArrayIterator, TqJSAsyncDisposableStack, TqJSAsyncFromSyncIterator,
    TqJSAsyncFunctionObject, TqJSAsyncGeneratorObject, TqJSBoundFunction, TqJSCollator, TqJSCollection,
    TqJSCollectionIterator, TqJSCustomElementsObject, TqJSDataView, TqJSDataViewOrRabGsabDataView, TqJSDate,
    TqJSDateTimeFormat, TqJSDeferredModuleNamespace, TqJSDetachedTypedArray, TqJSDisplayNames, TqJSDisposableStackBase,
    TqJSDurationFormat, TqJSExternalObject, TqJSFinalizationRegistry, TqJSFunction,
    TqJSFunctionOrBoundFunctionOrWrappedFunction, TqJSFunctionWithPrototype, TqJSFunctionWithoutPrototype,
    TqJSGeneratorObject, TqJSGlobalObject, TqJSGlobalProxy, TqJSInterceptorMap, TqJSIteratorConcatHelper,
    TqJSIteratorDropHelper, TqJSIteratorFilterHelper, TqJSIteratorFlatMapHelper, TqJSIteratorHelper,
    TqJSIteratorHelperSimple, TqJSIteratorMapHelper, TqJSIteratorTakeHelper, TqJSIteratorZipHelper,
    TqJSIteratorZipKeyedHelper, TqJSListFormat, TqJSLocale, TqJSMap, TqJSMapIterator, TqJSMessageObject,
    TqJSModuleNamespace, TqJSNumberFormat, TqJSObject, TqJSObjectWithEmbedderSlots, TqJSPluralRules,
    TqJSPrimitiveWrapper, TqJSPromise, TqJSProxy, TqJSProxyRevocableResult, TqJSRabGsabDataView, TqJSRawJson,
    TqJSReceiver, TqJSRegExp, TqJSRegExpResult, TqJSRegExpResultIndices, TqJSRegExpResultWithIndices,
    TqJSRegExpStringIterator, TqJSRelativeTimeFormat, TqJSSegmentDataObject, TqJSSegmentDataObjectWithIsWordLike,
    TqJSSegmentIterator, TqJSSegmenter, TqJSSegments, TqJSSet, TqJSSetIterator, TqJSShadowRealm,
    TqJSSloppyArgumentsObject, TqJSSpecialObject, TqJSStrictArgumentsObject, TqJSStringIterator,
    TqJSSyncDisposableStack, TqJSTemporalDuration, TqJSTemporalInstant, TqJSTemporalPlainDate,
    TqJSTemporalPlainDateTime, TqJSTemporalPlainMonthDay, TqJSTemporalPlainTime, TqJSTemporalPlainYearMonth,
    TqJSTemporalZonedDateTime, TqJSTypedArray, TqJSV8BreakIterator, TqJSValidIteratorWrapper, TqJSWeakCollection,
    TqJSWeakMap, TqJSWeakRef, TqJSWeakSet, TqJSWrappedFunction, TqMap, TqMegaDomHandler, TqMicrotask, TqModule,
    TqModuleRequest, TqName, TqNull, TqObjectBoilerplateDescription, TqObjectTemplateInfo, TqObjectVisitor, TqOddball,
    TqOnHeapBasicBlockProfilerData, TqPreparseData, TqPrimitiveHeapObject, TqPromiseCapability,
    TqPromiseFulfillReactionJobTask, TqPromiseReaction, TqPromiseReactionJobTask, TqPromiseRejectReactionJobTask,
    TqPromiseResolveThenableJobTask, TqPropertyArray, TqPropertyCell, TqPropertyDescriptorObject,
    TqProtectedFixedArray, TqProtectedWeakFixedArray, TqPrototypeInfo, TqPrototypeSharedClosureInfo,
    TqRegExpBoilerplateDescription, TqRegExpData, TqRegExpDataWrapper, TqRegExpMatchInfo, TqScopeInfo, TqScript,
    TqScriptContextTable, TqScriptOrModule, TqSeqOneByteString, TqSeqString, TqSeqTwoByteString, TqSharedFunctionInfo,
    TqSharedFunctionInfoWrapper, TqSlicedString, TqSloppyArgumentsElements, TqSmallOrderedHashMap,
    TqSmallOrderedHashSet, TqSmallOrderedHashTable, TqSmallOrderedNameDictionary, TqSortState, TqSourceTextModule,
    TqSourceTextModuleInfoEntry, TqStackFrameInfo, TqStackTraceInfo, TqString, TqStruct, TqSwissNameDictionary,
    TqSymbol, TqSyntheticModule, TqTemplateInfo, TqTemplateInfoWithProperties, TqTemplateLiteralObject,
    TqTemplateObjectDescription, TqThinString, TqTrue, TqTrustedByteArray, TqTrustedFixedArray,
    TqTrustedFixedArrayBase, TqTrustedForeign, TqTrustedObject, TqTrustedWeakFixedArray, TqTurbofanBitsetType,
    TqTurbofanHeapConstantType, TqTurbofanOtherNumberConstantType, TqTurbofanRangeType, TqTurbofanType,
    TqTurbofanUnionType, TqTurboshaftFloat64RangeType, TqTurboshaftFloat64SetType, TqTurboshaftFloat64Type,
    TqTurboshaftType, TqTurboshaftWord32RangeType, TqTurboshaftWord32SetType, TqTurboshaftWord32Type,
    TqTurboshaftWord64RangeType, TqTurboshaftWord64SetType, TqTurboshaftWord64Type, TqUncompiledData,
    TqUncompiledDataWithPreparseData, TqUncompiledDataWithPreparseDataAndJob, TqUncompiledDataWithoutPreparseData,
    TqUncompiledDataWithoutPreparseDataWithJob, TqUndefined, TqUninitializedHeapNumber, TqWasmArray,
    TqWasmCapiFunctionData, TqWasmContinuationObject, TqWasmCustomMap, TqWasmCustomMapWrapper, TqWasmExceptionTag,
    TqWasmExportedFunctionData, TqWasmFastApiCallData, TqWasmFuncRef, TqWasmFunctionData, TqWasmGlobalObject,
    TqWasmImportData, TqWasmInstanceObject, TqWasmInternalFunction, TqWasmMemoryObject, TqWasmModuleObject, TqWasmNull,
    TqWasmObject, TqWasmResumeData, TqWasmStackObject, TqWasmStringViewIter, TqWasmStruct, TqWasmSuspenderObject,
    TqWasmSuspendingObject, TqWasmTableObject, TqWasmTagObject, TqWasmTypeInfo, TqWeakArrayList, TqWeakCell,
    TqWeakFixedArray, TqWeakHomomorphicFixedArray,
};
use crate::imports::strcmp;
use crate::include::v8_internal::{
    EXTERNAL_POINTER_INDEX_SHIFT, EXTERNAL_POINTER_PAYLOAD_MASK, HEAP_OBJECT_TAG, HEAP_OBJECT_TAG_MASK, Internals,
    PlatformSmiTagging, SMI_SHIFT_SIZE, SMI_TAG_SIZE, WEAK_HEAP_OBJECT_TAG,
};
use crate::include::v8_maybe::{Destroy, NewWithZone};
use crate::lib::ios::{dec, hex};
use crate::lib::memory::{
    allocator, default_delete, make_unique, make_unique_with_args, make_unique_with_args_5,
    make_unique_with_args_i32_2, make_unique_with_args_i32_i32, make_unique_with_args_i32_i8, unique_ptr,
};
use crate::lib::optional::{OptionalStringBasicString, __optional_destruct_base, __optional_storage_base};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::sstream::stringstream;
use crate::lib::string::{
    add, add_copy, add_copy_copy, add_copy_copy_str, add_str_copy, add_str_string, eq_str, string, u16string,
};
use crate::lib::utility::pair;
use crate::lib::vector::{VectorObjectProperty, VectorStructProperty, vector};
use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_12, BIT_FIELD_SHIFT_23, BIT_FIELD_SHIFT_4, BIT_FIELD_SHIFT_5, BIT_FIELD_SHIFT_6,
    BIT_FIELD_SHIFT_7, BitField,
};
use crate::src::common::globals::{
    CLEARED_WEAK_HEAP_OBJECT_LOWER32, InitializationFlag, IsStaticFlag, MaybeAssignedFlag,
    SCOPE_INFO_MAX_INLINED_LOCAL_NAMES_SIZE, SYSTEM_POINTER_SIZE, SYSTEM_POINTER_SIZE_STATIC, ScopeType, TAGGED_SIZE,
    TAGGED_SIZE_STATIC, VariableAllocationInfo, VariableMode, WEAK_HEAP_OBJECT_MASK, kJSArgcReceiverSlots,
};
use crate::src::common::ptr_compr::V8HeapCompressionScheme;
use crate::src::execution::frame_constants::{CommonFrameConstants, StandardFrameConstants};
use crate::src::execution::frames::StackFrame;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::heap::Heap;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::init::isolate_group::BasePageTableEntry;
use crate::src::objects::code::Code;
use crate::src::objects::instance_type::{
    IS_NOT_STRING_MASK, InstanceType, LAST_STRING_TYPE, STRING_REPRESENTATION_MASK, STRING_TAG,
    UNCACHED_EXTERNAL_STRING_MASK, kExternalStringTag, kUncachedExternalStringTag,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::string::String;
use crate::src::roots::roots::RootIndex;
use crate::src::strings::unicode::{Utf16, Utf8};
use crate::tools::debug_helper::debug_helper;
use crate::tools::debug_helper::copies::lib::memory::{
    make_unique_0, make_unique_i8_object_properties_result, make_unique_i8_object_property, make_unique_str_i32,
    make_unique_str_ref, make_unique_str_usize, make_unique_string_basic_string, make_unique_string_ref,
    make_unique_string_ref_ref,
};
use crate::tools::debug_helper::debug_helper::{HeapAddresses, MemoryAccessResult, PropertyKind, TypeCheckResult};
use crate::tools::debug_helper::debug_helper_internal::{
    ObjectPropertiesResult, ObjectPropertiesResultExtended, ObjectProperty, StackFrameResult, StackFrameResultExtended,
    StructProperty, TqObject, Value, ensure_decompressed, is_pointer_compressed,
};
use crate::tools::debug_helper::heap_constants::{
    KnownInstanceType, KnownInstanceTypeConfidence, find_known_map_instance_types, find_known_object,
};
use rt::offset_of;

pub static TAGGED_VALUE: rt::Const<[i8; 26]> = rt::Const::new(rt::chars(b"v8::internal::TaggedValue"));

pub static SMI: rt::Const<[i8; 18]> = rt::Const::new(rt::chars(b"v8::internal::Smi"));

pub static HEAP_OBJECT: rt::Const<[i8; 25]> = rt::Const::new(rt::chars(b"v8::internal::HeapObject"));

pub static OBJECT_AS_STORED_IN_HEAP: rt::Const<[i8; 49]> =
    rt::Const::new(rt::chars(b"v8::internal::TaggedMember<v8::internal::Object>"));

pub unsafe fn append_address_and_type(ret: *mut string, brief: *const string, address: usize, type_: *const i8) {
    rt::object!(brief_stream = stringstream::construct());
    print_str(
        print_str(
            print_str(
                ostream::shl_2(
                    ostream::shl_usize(
                        ostream::shl_2(
                            print_str(
                                (brief_stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                                c"0x".as_ptr(),
                            ),
                            Some(hex),
                        ),
                        address,
                    ),
                    Some(dec),
                ),
                c" <".as_ptr(),
            ),
            type_,
        ),
        c">".as_ptr(),
    );
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        if string::empty(brief) {
            stringstream::str(ret, brief_stream);
        } else {
            add(
                t_3.p(),
                {
                    add_copy_copy_str(t.p(), brief, c" (".as_ptr());
                    t.live()
                },
                {
                    stringstream::str(t_2.p(), brief_stream);
                    t_2.live()
                },
            );
            add_str_string(ret, t_3.live(), c")".as_ptr());
        }
    }
}

pub unsafe fn join_with_space(ret: *mut string, a: *const string, b: *const string) {
    {
        rt::temp!(t, string);
        if string::empty(a) || string::empty(b) {
            add_copy_copy(ret, a, b);
        } else {
            add_copy_copy_str(t.p(), a, c" ".as_ptr());
            add_copy(ret, t.live(), b);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedObject {
    /// How we discovered the object's type, or why we failed to do so.
    pub type_check_result: TypeCheckResult,
    /// Pointer to some TqObject subclass, representing the most specific known
    /// type for the object.
    pub object: unique_ptr<TqObject, default_delete<TqObject>>,
    /// Collection of other guesses at more specific types than the one represented
    /// by |object|.
    pub possible_types: vector<TypedObject, allocator<TypedObject>>,
}

impl TypedObject {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            type_check_result: (*other).type_check_result,
            object: unique_ptr::<TqObject, default_delete<TqObject>>::new_move(&raw mut (*other).object),
            possible_types: vector::<Self, allocator<Self>>::new_move(&raw mut (*other).possible_types),
        }
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).type_check_result = (*other).type_check_result;
        unique_ptr::<TqObject, default_delete<TqObject>>::assign_move::<(), (), ()>(
            &raw mut (*this).object,
            &raw mut (*other).object,
        );
        vector::<Self, allocator<Self>>::assign_move_move(
            &raw mut (*this).possible_types,
            &raw mut (*other).possible_types,
        );
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<Self, allocator<Self>>::destroy_2(&raw mut (*this).possible_types);
        unique_ptr::<TqObject, default_delete<TqObject>>::destroy::<(), (), ()>(&raw mut (*this).object);
    }
}

rt::forward!(TypedObject as NewWithZone<*mut TypedObject, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(TypedObject as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl TypedObject {
    #[inline]
    pub unsafe fn new(
        type_check_result: TypeCheckResult,
        mut object: unique_ptr<TqObject, default_delete<TqObject>>,
    ) -> Self {
        let _object = rt::guard(&raw mut object);
        Self {
            type_check_result,
            object: unique_ptr::<TqObject, default_delete<TqObject>>::new_move(&raw mut object),
            possible_types: vector::<Self, allocator<Self>>::new(),
        }
    }
}

impl rt::Destroy for TypedObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypedObject) { TypedObject::destroy(this) }
}

pub unsafe fn get_typed_object_by_hint(ret: *mut TypedObject, address: usize, type_hint_string: *mut string) {
    if eq_str(type_hint_string, c"v8::internal::Symbol".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_symbol(
                    &mut rt::scoped(make_unique::<TqSymbol, unique_ptr<TqSymbol, default_delete<TqSymbol>>>(
                        TqSymbol::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::HeapNumber".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_heap_number(
                    &mut rt::scoped(
                        make_unique::<TqHeapNumber, unique_ptr<TqHeapNumber, default_delete<TqHeapNumber>>>(
                            TqHeapNumber::new(address),
                        ),
                    )
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::Oddball".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_oddball(
                    &mut rt::scoped(make_unique::<TqOddball, unique_ptr<TqOddball, default_delete<TqOddball>>>(
                        TqOddball::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::PromiseFulfillReactionJobTask".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_promise_fulfill_reaction_job_task(
                    &mut rt::scoped(make_unique::<
                        TqPromiseFulfillReactionJobTask,
                        unique_ptr<TqPromiseFulfillReactionJobTask, default_delete<TqPromiseFulfillReactionJobTask>>,
                    >(TqPromiseFulfillReactionJobTask::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::PromiseRejectReactionJobTask".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_promise_reject_reaction_job_task(
                    &mut rt::scoped(make_unique::<
                        TqPromiseRejectReactionJobTask,
                        unique_ptr<TqPromiseRejectReactionJobTask, default_delete<TqPromiseRejectReactionJobTask>>,
                    >(TqPromiseRejectReactionJobTask::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::AsyncResumeTask".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_async_resume_task(
                    &mut rt::scoped(make_unique::<
                        TqAsyncResumeTask,
                        unique_ptr<TqAsyncResumeTask, default_delete<TqAsyncResumeTask>>,
                    >(TqAsyncResumeTask::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::CallableTask".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_callable_task(
                    &mut rt::scoped(make_unique::<
                        TqCallableTask,
                        unique_ptr<TqCallableTask, default_delete<TqCallableTask>>,
                    >(TqCallableTask::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::CallbackTask".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_callback_task(
                    &mut rt::scoped(make_unique::<
                        TqCallbackTask,
                        unique_ptr<TqCallbackTask, default_delete<TqCallbackTask>>,
                    >(TqCallbackTask::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::PromiseResolveThenableJobTask".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_promise_resolve_thenable_job_task(
                    &mut rt::scoped(make_unique::<
                        TqPromiseResolveThenableJobTask,
                        unique_ptr<TqPromiseResolveThenableJobTask, default_delete<TqPromiseResolveThenableJobTask>>,
                    >(TqPromiseResolveThenableJobTask::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::AccessCheckInfo".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_access_check_info(
                    &mut rt::scoped(make_unique::<
                        TqAccessCheckInfo,
                        unique_ptr<TqAccessCheckInfo, default_delete<TqAccessCheckInfo>>,
                    >(TqAccessCheckInfo::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::AliasedArgumentsEntry".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_aliased_arguments_entry(
                    &mut rt::scoped(make_unique::<
                        TqAliasedArgumentsEntry,
                        unique_ptr<TqAliasedArgumentsEntry, default_delete<TqAliasedArgumentsEntry>>,
                    >(TqAliasedArgumentsEntry::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::ArrayBoilerplateDescription".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_array_boilerplate_description(
                    &mut rt::scoped(make_unique::<
                        TqArrayBoilerplateDescription,
                        unique_ptr<TqArrayBoilerplateDescription, default_delete<TqArrayBoilerplateDescription>>,
                    >(TqArrayBoilerplateDescription::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::AsyncGeneratorRequest".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_async_generator_request(
                    &mut rt::scoped(make_unique::<
                        TqAsyncGeneratorRequest,
                        unique_ptr<TqAsyncGeneratorRequest, default_delete<TqAsyncGeneratorRequest>>,
                    >(TqAsyncGeneratorRequest::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::BreakPoint".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_break_point(
                    &mut rt::scoped(
                        make_unique::<TqBreakPoint, unique_ptr<TqBreakPoint, default_delete<TqBreakPoint>>>(
                            TqBreakPoint::new(address),
                        ),
                    )
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::BreakPointInfo".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_break_point_info(
                    &mut rt::scoped(make_unique::<
                        TqBreakPointInfo,
                        unique_ptr<TqBreakPointInfo, default_delete<TqBreakPointInfo>>,
                    >(TqBreakPointInfo::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::BytecodeWrapper".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_bytecode_wrapper(
                    &mut rt::scoped(make_unique::<
                        TqBytecodeWrapper,
                        unique_ptr<TqBytecodeWrapper, default_delete<TqBytecodeWrapper>>,
                    >(TqBytecodeWrapper::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::CallSiteInfo".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_call_site_info(
                    &mut rt::scoped(make_unique::<
                        TqCallSiteInfo,
                        unique_ptr<TqCallSiteInfo, default_delete<TqCallSiteInfo>>,
                    >(TqCallSiteInfo::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::ClassBoilerplate".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_class_boilerplate(
                    &mut rt::scoped(make_unique::<
                        TqClassBoilerplate,
                        unique_ptr<TqClassBoilerplate, default_delete<TqClassBoilerplate>>,
                    >(TqClassBoilerplate::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::DebugScriptScopeInfo".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_debug_script_scope_info(
                    &mut rt::scoped(make_unique::<
                        TqDebugScriptScopeInfo,
                        unique_ptr<TqDebugScriptScopeInfo, default_delete<TqDebugScriptScopeInfo>>,
                    >(TqDebugScriptScopeInfo::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::EnumCache".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_enum_cache(
                    &mut rt::scoped(make_unique::<TqEnumCache, unique_ptr<TqEnumCache, default_delete<TqEnumCache>>>(
                        TqEnumCache::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::ErrorStackData".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_error_stack_data(
                    &mut rt::scoped(make_unique::<
                        TqErrorStackData,
                        unique_ptr<TqErrorStackData, default_delete<TqErrorStackData>>,
                    >(TqErrorStackData::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::FeedbackCell".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_feedback_cell(
                    &mut rt::scoped(make_unique::<
                        TqFeedbackCell,
                        unique_ptr<TqFeedbackCell, default_delete<TqFeedbackCell>>,
                    >(TqFeedbackCell::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::ForInEnumeratorHolder".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_for_in_enumerator_holder(
                    &mut rt::scoped(make_unique::<
                        TqForInEnumeratorHolder,
                        unique_ptr<TqForInEnumeratorHolder, default_delete<TqForInEnumeratorHolder>>,
                    >(TqForInEnumeratorHolder::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::FunctionTemplateRareData".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_function_template_rare_data(
                    &mut rt::scoped(make_unique::<
                        TqFunctionTemplateRareData,
                        unique_ptr<TqFunctionTemplateRareData, default_delete<TqFunctionTemplateRareData>>,
                    >(TqFunctionTemplateRareData::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::ModuleRequest".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_module_request(
                    &mut rt::scoped(make_unique::<
                        TqModuleRequest,
                        unique_ptr<TqModuleRequest, default_delete<TqModuleRequest>>,
                    >(TqModuleRequest::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::PromiseCapability".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_promise_capability(
                    &mut rt::scoped(make_unique::<
                        TqPromiseCapability,
                        unique_ptr<TqPromiseCapability, default_delete<TqPromiseCapability>>,
                    >(TqPromiseCapability::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::PromiseReaction".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_promise_reaction(
                    &mut rt::scoped(make_unique::<
                        TqPromiseReaction,
                        unique_ptr<TqPromiseReaction, default_delete<TqPromiseReaction>>,
                    >(TqPromiseReaction::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::PropertyDescriptorObject".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_property_descriptor_object(
                    &mut rt::scoped(make_unique::<
                        TqPropertyDescriptorObject,
                        unique_ptr<TqPropertyDescriptorObject, default_delete<TqPropertyDescriptorObject>>,
                    >(TqPropertyDescriptorObject::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::PrototypeInfo".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_prototype_info(
                    &mut rt::scoped(make_unique::<
                        TqPrototypeInfo,
                        unique_ptr<TqPrototypeInfo, default_delete<TqPrototypeInfo>>,
                    >(TqPrototypeInfo::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::PrototypeSharedClosureInfo".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_prototype_shared_closure_info(
                    &mut rt::scoped(make_unique::<
                        TqPrototypeSharedClosureInfo,
                        unique_ptr<TqPrototypeSharedClosureInfo, default_delete<TqPrototypeSharedClosureInfo>>,
                    >(TqPrototypeSharedClosureInfo::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::RegExpBoilerplateDescription".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_regexp_boilerplate_description(
                    &mut rt::scoped(make_unique::<
                        TqRegExpBoilerplateDescription,
                        unique_ptr<TqRegExpBoilerplateDescription, default_delete<TqRegExpBoilerplateDescription>>,
                    >(TqRegExpBoilerplateDescription::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::RegExpDataWrapper".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_regexp_data_wrapper(
                    &mut rt::scoped(make_unique::<
                        TqRegExpDataWrapper,
                        unique_ptr<TqRegExpDataWrapper, default_delete<TqRegExpDataWrapper>>,
                    >(TqRegExpDataWrapper::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::Script".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_script(
                    &mut rt::scoped(make_unique::<TqScript, unique_ptr<TqScript, default_delete<TqScript>>>(
                        TqScript::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::ScriptOrModule".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_script_or_module(
                    &mut rt::scoped(make_unique::<
                        TqScriptOrModule,
                        unique_ptr<TqScriptOrModule, default_delete<TqScriptOrModule>>,
                    >(TqScriptOrModule::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::SourceTextModuleInfoEntry".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_source_text_module_info_entry(
                    &mut rt::scoped(make_unique::<
                        TqSourceTextModuleInfoEntry,
                        unique_ptr<TqSourceTextModuleInfoEntry, default_delete<TqSourceTextModuleInfoEntry>>,
                    >(TqSourceTextModuleInfoEntry::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::StackFrameInfo".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_stack_frame_info(
                    &mut rt::scoped(make_unique::<
                        TqStackFrameInfo,
                        unique_ptr<TqStackFrameInfo, default_delete<TqStackFrameInfo>>,
                    >(TqStackFrameInfo::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::StackTraceInfo".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_stack_trace_info(
                    &mut rt::scoped(make_unique::<
                        TqStackTraceInfo,
                        unique_ptr<TqStackTraceInfo, default_delete<TqStackTraceInfo>>,
                    >(TqStackTraceInfo::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::TemplateObjectDescription".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_template_object_description(
                    &mut rt::scoped(make_unique::<
                        TqTemplateObjectDescription,
                        unique_ptr<TqTemplateObjectDescription, default_delete<TqTemplateObjectDescription>>,
                    >(TqTemplateObjectDescription::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::WasmExceptionTag".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_exception_tag(
                    &mut rt::scoped(make_unique::<
                        TqWasmExceptionTag,
                        unique_ptr<TqWasmExceptionTag, default_delete<TqWasmExceptionTag>>,
                    >(TqWasmExceptionTag::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::UncompiledDataWithPreparseDataAndJob".as_ptr()) {
        *ret = {
            TypedObject::new(TypeCheckResult::UsedTypeHint, unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_uncompiled_data_with_preparse_data_and_job(&mut rt::scoped(make_unique::<TqUncompiledDataWithPreparseDataAndJob, unique_ptr<TqUncompiledDataWithPreparseDataAndJob, default_delete<TqUncompiledDataWithPreparseDataAndJob>>>(TqUncompiledDataWithPreparseDataAndJob::new(address))).0))
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::UncompiledDataWithoutPreparseDataWithJob".as_ptr()) {
        *ret = {
            TypedObject::new(TypeCheckResult::UsedTypeHint, unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_uncompiled_data_without_preparse_data_with_job(&mut rt::scoped(make_unique::<TqUncompiledDataWithoutPreparseDataWithJob, unique_ptr<TqUncompiledDataWithoutPreparseDataWithJob, default_delete<TqUncompiledDataWithoutPreparseDataWithJob>>>(TqUncompiledDataWithoutPreparseDataWithJob::new(address))).0))
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::AtomRegExpData".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_atom_regexp_data(
                    &mut rt::scoped(make_unique::<
                        TqAtomRegExpData,
                        unique_ptr<TqAtomRegExpData, default_delete<TqAtomRegExpData>>,
                    >(TqAtomRegExpData::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::IrRegExpData".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_ir_regexp_data(
                    &mut rt::scoped(make_unique::<
                        TqIrRegExpData,
                        unique_ptr<TqIrRegExpData, default_delete<TqIrRegExpData>>,
                    >(TqIrRegExpData::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::WasmCapiFunctionData".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_capi_function_data(
                    &mut rt::scoped(make_unique::<
                        TqWasmCapiFunctionData,
                        unique_ptr<TqWasmCapiFunctionData, default_delete<TqWasmCapiFunctionData>>,
                    >(TqWasmCapiFunctionData::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::WasmExportedFunctionData".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_exported_function_data(
                    &mut rt::scoped(make_unique::<
                        TqWasmExportedFunctionData,
                        unique_ptr<TqWasmExportedFunctionData, default_delete<TqWasmExportedFunctionData>>,
                    >(TqWasmExportedFunctionData::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::BytecodeArray".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_bytecode_array(
                    &mut rt::scoped(make_unique::<
                        TqBytecodeArray,
                        unique_ptr<TqBytecodeArray, default_delete<TqBytecodeArray>>,
                    >(TqBytecodeArray::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::DebugInfo".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_debug_info(
                    &mut rt::scoped(make_unique::<TqDebugInfo, unique_ptr<TqDebugInfo, default_delete<TqDebugInfo>>>(
                        TqDebugInfo::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::InterpreterData".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_interpreter_data(
                    &mut rt::scoped(make_unique::<
                        TqInterpreterData,
                        unique_ptr<TqInterpreterData, default_delete<TqInterpreterData>>,
                    >(TqInterpreterData::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::WasmInternalFunction".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_internal_function(
                    &mut rt::scoped(make_unique::<
                        TqWasmInternalFunction,
                        unique_ptr<TqWasmInternalFunction, default_delete<TqWasmInternalFunction>>,
                    >(TqWasmInternalFunction::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::WasmSuspenderObject".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_suspender_object(
                    &mut rt::scoped(make_unique::<
                        TqWasmSuspenderObject,
                        unique_ptr<TqWasmSuspenderObject, default_delete<TqWasmSuspenderObject>>,
                    >(TqWasmSuspenderObject::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::ProtectedFixedArray".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_protected_fixed_array(
                    &mut rt::scoped(make_unique::<
                        TqProtectedFixedArray,
                        unique_ptr<TqProtectedFixedArray, default_delete<TqProtectedFixedArray>>,
                    >(TqProtectedFixedArray::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::ProtectedWeakFixedArray".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_protected_weak_fixed_array(
                    &mut rt::scoped(make_unique::<
                        TqProtectedWeakFixedArray,
                        unique_ptr<TqProtectedWeakFixedArray, default_delete<TqProtectedWeakFixedArray>>,
                    >(TqProtectedWeakFixedArray::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::TrustedByteArray".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_trusted_byte_array(
                    &mut rt::scoped(make_unique::<
                        TqTrustedByteArray,
                        unique_ptr<TqTrustedByteArray, default_delete<TqTrustedByteArray>>,
                    >(TqTrustedByteArray::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::TrustedFixedArray".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_trusted_fixed_array(
                    &mut rt::scoped(make_unique::<
                        TqTrustedFixedArray,
                        unique_ptr<TqTrustedFixedArray, default_delete<TqTrustedFixedArray>>,
                    >(TqTrustedFixedArray::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::TrustedWeakFixedArray".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_trusted_weak_fixed_array(
                    &mut rt::scoped(make_unique::<
                        TqTrustedWeakFixedArray,
                        unique_ptr<TqTrustedWeakFixedArray, default_delete<TqTrustedWeakFixedArray>>,
                    >(TqTrustedWeakFixedArray::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::SharedFunctionInfoWrapper".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_shared_function_info_wrapper(
                    &mut rt::scoped(make_unique::<
                        TqSharedFunctionInfoWrapper,
                        unique_ptr<TqSharedFunctionInfoWrapper, default_delete<TqSharedFunctionInfoWrapper>>,
                    >(TqSharedFunctionInfoWrapper::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::TrustedForeign".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_trusted_foreign(
                    &mut rt::scoped(make_unique::<
                        TqTrustedForeign,
                        unique_ptr<TqTrustedForeign, default_delete<TqTrustedForeign>>,
                    >(TqTrustedForeign::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::WasmImportData".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_import_data(
                    &mut rt::scoped(make_unique::<
                        TqWasmImportData,
                        unique_ptr<TqWasmImportData, default_delete<TqWasmImportData>>,
                    >(TqWasmImportData::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::WasmCustomMap".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_custom_map(
                    &mut rt::scoped(make_unique::<
                        TqWasmCustomMap,
                        unique_ptr<TqWasmCustomMap, default_delete<TqWasmCustomMap>>,
                    >(TqWasmCustomMap::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::Foreign".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_foreign(
                    &mut rt::scoped(make_unique::<TqForeign, unique_ptr<TqForeign, default_delete<TqForeign>>>(
                        TqForeign::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::ByteArray".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_byte_array(
                    &mut rt::scoped(make_unique::<TqByteArray, unique_ptr<TqByteArray, default_delete<TqByteArray>>>(
                        TqByteArray::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::ClosureFeedbackCellArray".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_closure_feedback_cell_array(
                    &mut rt::scoped(make_unique::<
                        TqClosureFeedbackCellArray,
                        unique_ptr<TqClosureFeedbackCellArray, default_delete<TqClosureFeedbackCellArray>>,
                    >(TqClosureFeedbackCellArray::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::FixedDoubleArray".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_fixed_double_array(
                    &mut rt::scoped(make_unique::<
                        TqFixedDoubleArray,
                        unique_ptr<TqFixedDoubleArray, default_delete<TqFixedDoubleArray>>,
                    >(TqFixedDoubleArray::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::ObjectBoilerplateDescription".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_object_boilerplate_description(
                    &mut rt::scoped(make_unique::<
                        TqObjectBoilerplateDescription,
                        unique_ptr<TqObjectBoilerplateDescription, default_delete<TqObjectBoilerplateDescription>>,
                    >(TqObjectBoilerplateDescription::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::RegExpMatchInfo".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_regexp_match_info(
                    &mut rt::scoped(make_unique::<
                        TqRegExpMatchInfo,
                        unique_ptr<TqRegExpMatchInfo, default_delete<TqRegExpMatchInfo>>,
                    >(TqRegExpMatchInfo::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::SloppyArgumentsElements".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_sloppy_arguments_elements(
                    &mut rt::scoped(make_unique::<
                        TqSloppyArgumentsElements,
                        unique_ptr<TqSloppyArgumentsElements, default_delete<TqSloppyArgumentsElements>>,
                    >(TqSloppyArgumentsElements::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::WeakHomomorphicFixedArray".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_weak_homomorphic_fixed_array(
                    &mut rt::scoped(make_unique::<
                        TqWeakHomomorphicFixedArray,
                        unique_ptr<TqWeakHomomorphicFixedArray, default_delete<TqWeakHomomorphicFixedArray>>,
                    >(TqWeakHomomorphicFixedArray::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::TurboshaftFloat64RangeType".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_turboshaft_float64_range_type(
                    &mut rt::scoped(make_unique::<
                        TqTurboshaftFloat64RangeType,
                        unique_ptr<TqTurboshaftFloat64RangeType, default_delete<TqTurboshaftFloat64RangeType>>,
                    >(TqTurboshaftFloat64RangeType::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::TurboshaftFloat64SetType".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_turboshaft_float64_set_type(
                    &mut rt::scoped(make_unique::<
                        TqTurboshaftFloat64SetType,
                        unique_ptr<TqTurboshaftFloat64SetType, default_delete<TqTurboshaftFloat64SetType>>,
                    >(TqTurboshaftFloat64SetType::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::TurboshaftWord32RangeType".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_turboshaft_word32_range_type(
                    &mut rt::scoped(make_unique::<
                        TqTurboshaftWord32RangeType,
                        unique_ptr<TqTurboshaftWord32RangeType, default_delete<TqTurboshaftWord32RangeType>>,
                    >(TqTurboshaftWord32RangeType::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::TurboshaftWord32SetType".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_turboshaft_word32_set_type(
                    &mut rt::scoped(make_unique::<
                        TqTurboshaftWord32SetType,
                        unique_ptr<TqTurboshaftWord32SetType, default_delete<TqTurboshaftWord32SetType>>,
                    >(TqTurboshaftWord32SetType::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::TurboshaftWord64RangeType".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_turboshaft_word64_range_type(
                    &mut rt::scoped(make_unique::<
                        TqTurboshaftWord64RangeType,
                        unique_ptr<TqTurboshaftWord64RangeType, default_delete<TqTurboshaftWord64RangeType>>,
                    >(TqTurboshaftWord64RangeType::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::TurboshaftWord64SetType".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_turboshaft_word64_set_type(
                    &mut rt::scoped(make_unique::<
                        TqTurboshaftWord64SetType,
                        unique_ptr<TqTurboshaftWord64SetType, default_delete<TqTurboshaftWord64SetType>>,
                    >(TqTurboshaftWord64SetType::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::TurbofanBitsetType".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_turbofan_bitset_type(
                    &mut rt::scoped(make_unique::<
                        TqTurbofanBitsetType,
                        unique_ptr<TqTurbofanBitsetType, default_delete<TqTurbofanBitsetType>>,
                    >(TqTurbofanBitsetType::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::TurbofanHeapConstantType".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_turbofan_heap_constant_type(
                    &mut rt::scoped(make_unique::<
                        TqTurbofanHeapConstantType,
                        unique_ptr<TqTurbofanHeapConstantType, default_delete<TqTurbofanHeapConstantType>>,
                    >(TqTurbofanHeapConstantType::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::TurbofanOtherNumberConstantType".as_ptr()) {
        *ret = {
            TypedObject::new(TypeCheckResult::UsedTypeHint, unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_turbofan_other_number_constant_type(&mut rt::scoped(make_unique::<TqTurbofanOtherNumberConstantType, unique_ptr<TqTurbofanOtherNumberConstantType, default_delete<TqTurbofanOtherNumberConstantType>>>(TqTurbofanOtherNumberConstantType::new(address))).0))
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::TurbofanRangeType".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_turbofan_range_type(
                    &mut rt::scoped(make_unique::<
                        TqTurbofanRangeType,
                        unique_ptr<TqTurbofanRangeType, default_delete<TqTurbofanRangeType>>,
                    >(TqTurbofanRangeType::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::TurbofanUnionType".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_turbofan_union_type(
                    &mut rt::scoped(make_unique::<
                        TqTurbofanUnionType,
                        unique_ptr<TqTurbofanUnionType, default_delete<TqTurbofanUnionType>>,
                    >(TqTurbofanUnionType::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::SmallOrderedHashMap".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_small_ordered_hash_map(
                    &mut rt::scoped(make_unique::<
                        TqSmallOrderedHashMap,
                        unique_ptr<TqSmallOrderedHashMap, default_delete<TqSmallOrderedHashMap>>,
                    >(TqSmallOrderedHashMap::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::SmallOrderedHashSet".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_small_ordered_hash_set(
                    &mut rt::scoped(make_unique::<
                        TqSmallOrderedHashSet,
                        unique_ptr<TqSmallOrderedHashSet, default_delete<TqSmallOrderedHashSet>>,
                    >(TqSmallOrderedHashSet::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::SmallOrderedNameDictionary".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_small_ordered_name_dictionary(
                    &mut rt::scoped(make_unique::<
                        TqSmallOrderedNameDictionary,
                        unique_ptr<TqSmallOrderedNameDictionary, default_delete<TqSmallOrderedNameDictionary>>,
                    >(TqSmallOrderedNameDictionary::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::FunctionTemplateInfo".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_function_template_info(
                    &mut rt::scoped(make_unique::<
                        TqFunctionTemplateInfo,
                        unique_ptr<TqFunctionTemplateInfo, default_delete<TqFunctionTemplateInfo>>,
                    >(TqFunctionTemplateInfo::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::ObjectTemplateInfo".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_object_template_info(
                    &mut rt::scoped(make_unique::<
                        TqObjectTemplateInfo,
                        unique_ptr<TqObjectTemplateInfo, default_delete<TqObjectTemplateInfo>>,
                    >(TqObjectTemplateInfo::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::DictionaryTemplateInfo".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_dictionary_template_info(
                    &mut rt::scoped(make_unique::<
                        TqDictionaryTemplateInfo,
                        unique_ptr<TqDictionaryTemplateInfo, default_delete<TqDictionaryTemplateInfo>>,
                    >(TqDictionaryTemplateInfo::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::SourceTextModule".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_source_text_module(
                    &mut rt::scoped(make_unique::<
                        TqSourceTextModule,
                        unique_ptr<TqSourceTextModule, default_delete<TqSourceTextModule>>,
                    >(TqSourceTextModule::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::SyntheticModule".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_synthetic_module(
                    &mut rt::scoped(make_unique::<
                        TqSyntheticModule,
                        unique_ptr<TqSyntheticModule, default_delete<TqSyntheticModule>>,
                    >(TqSyntheticModule::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::AccessorInfo".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_accessor_info(
                    &mut rt::scoped(make_unique::<
                        TqAccessorInfo,
                        unique_ptr<TqAccessorInfo, default_delete<TqAccessorInfo>>,
                    >(TqAccessorInfo::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::ArrayList".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_array_list(
                    &mut rt::scoped(make_unique::<TqArrayList, unique_ptr<TqArrayList, default_delete<TqArrayList>>>(
                        TqArrayList::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::Cell".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_cell(
                    &mut rt::scoped(make_unique::<TqCell, unique_ptr<TqCell, default_delete<TqCell>>>(TqCell::new(
                        address,
                    )))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::ContextCell".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_context_cell(
                    &mut rt::scoped(make_unique::<
                        TqContextCell,
                        unique_ptr<TqContextCell, default_delete<TqContextCell>>,
                    >(TqContextCell::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::CoverageInfo".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_coverage_info(
                    &mut rt::scoped(make_unique::<
                        TqCoverageInfo,
                        unique_ptr<TqCoverageInfo, default_delete<TqCoverageInfo>>,
                    >(TqCoverageInfo::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::CppGCManagedBase".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_cpp_gc_managed_base(
                    &mut rt::scoped(make_unique::<
                        TqCppGCManagedBase,
                        unique_ptr<TqCppGCManagedBase, default_delete<TqCppGCManagedBase>>,
                    >(TqCppGCManagedBase::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::CppHeapExternalObject".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_cpp_heap_external_object(
                    &mut rt::scoped(make_unique::<
                        TqCppHeapExternalObject,
                        unique_ptr<TqCppHeapExternalObject, default_delete<TqCppHeapExternalObject>>,
                    >(TqCppHeapExternalObject::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::DescriptorArray".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_descriptor_array(
                    &mut rt::scoped(make_unique::<
                        TqDescriptorArray,
                        unique_ptr<TqDescriptorArray, default_delete<TqDescriptorArray>>,
                    >(TqDescriptorArray::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::EmbedderDataArray".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_embedder_data_array(
                    &mut rt::scoped(make_unique::<
                        TqEmbedderDataArray,
                        unique_ptr<TqEmbedderDataArray, default_delete<TqEmbedderDataArray>>,
                    >(TqEmbedderDataArray::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::FeedbackMetadata".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_feedback_metadata(
                    &mut rt::scoped(make_unique::<
                        TqFeedbackMetadata,
                        unique_ptr<TqFeedbackMetadata, default_delete<TqFeedbackMetadata>>,
                    >(TqFeedbackMetadata::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::FeedbackVector".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_feedback_vector(
                    &mut rt::scoped(make_unique::<
                        TqFeedbackVector,
                        unique_ptr<TqFeedbackVector, default_delete<TqFeedbackVector>>,
                    >(TqFeedbackVector::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::InterceptorInfo".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_interceptor_info(
                    &mut rt::scoped(make_unique::<
                        TqInterceptorInfo,
                        unique_ptr<TqInterceptorInfo, default_delete<TqInterceptorInfo>>,
                    >(TqInterceptorInfo::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::MegaDomHandler".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_mega_dom_handler(
                    &mut rt::scoped(make_unique::<
                        TqMegaDomHandler,
                        unique_ptr<TqMegaDomHandler, default_delete<TqMegaDomHandler>>,
                    >(TqMegaDomHandler::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::OnHeapBasicBlockProfilerData".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_on_heap_basic_block_profiler_data(
                    &mut rt::scoped(make_unique::<
                        TqOnHeapBasicBlockProfilerData,
                        unique_ptr<TqOnHeapBasicBlockProfilerData, default_delete<TqOnHeapBasicBlockProfilerData>>,
                    >(TqOnHeapBasicBlockProfilerData::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::PreparseData".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_preparse_data(
                    &mut rt::scoped(make_unique::<
                        TqPreparseData,
                        unique_ptr<TqPreparseData, default_delete<TqPreparseData>>,
                    >(TqPreparseData::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::PropertyArray".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_property_array(
                    &mut rt::scoped(make_unique::<
                        TqPropertyArray,
                        unique_ptr<TqPropertyArray, default_delete<TqPropertyArray>>,
                    >(TqPropertyArray::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::PropertyCell".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_property_cell(
                    &mut rt::scoped(make_unique::<
                        TqPropertyCell,
                        unique_ptr<TqPropertyCell, default_delete<TqPropertyCell>>,
                    >(TqPropertyCell::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::ScopeInfo".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_scope_info(
                    &mut rt::scoped(make_unique::<TqScopeInfo, unique_ptr<TqScopeInfo, default_delete<TqScopeInfo>>>(
                        TqScopeInfo::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::ScriptContextTable".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_script_context_table(
                    &mut rt::scoped(make_unique::<
                        TqScriptContextTable,
                        unique_ptr<TqScriptContextTable, default_delete<TqScriptContextTable>>,
                    >(TqScriptContextTable::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::SharedFunctionInfo".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_shared_function_info(
                    &mut rt::scoped(make_unique::<
                        TqSharedFunctionInfo,
                        unique_ptr<TqSharedFunctionInfo, default_delete<TqSharedFunctionInfo>>,
                    >(TqSharedFunctionInfo::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::SortState".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_sort_state(
                    &mut rt::scoped(make_unique::<TqSortState, unique_ptr<TqSortState, default_delete<TqSortState>>>(
                        TqSortState::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::SwissNameDictionary".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_swiss_name_dictionary(
                    &mut rt::scoped(make_unique::<
                        TqSwissNameDictionary,
                        unique_ptr<TqSwissNameDictionary, default_delete<TqSwissNameDictionary>>,
                    >(TqSwissNameDictionary::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::UninitializedHeapNumber".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_uninitialized_heap_number(
                    &mut rt::scoped(make_unique::<
                        TqUninitializedHeapNumber,
                        unique_ptr<TqUninitializedHeapNumber, default_delete<TqUninitializedHeapNumber>>,
                    >(TqUninitializedHeapNumber::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::WasmContinuationObject".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_continuation_object(
                    &mut rt::scoped(make_unique::<
                        TqWasmContinuationObject,
                        unique_ptr<TqWasmContinuationObject, default_delete<TqWasmContinuationObject>>,
                    >(TqWasmContinuationObject::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::WasmFastApiCallData".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_fast_api_call_data(
                    &mut rt::scoped(make_unique::<
                        TqWasmFastApiCallData,
                        unique_ptr<TqWasmFastApiCallData, default_delete<TqWasmFastApiCallData>>,
                    >(TqWasmFastApiCallData::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::WasmFuncRef".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_func_ref(
                    &mut rt::scoped(make_unique::<
                        TqWasmFuncRef,
                        unique_ptr<TqWasmFuncRef, default_delete<TqWasmFuncRef>>,
                    >(TqWasmFuncRef::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::WasmResumeData".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_resume_data(
                    &mut rt::scoped(make_unique::<
                        TqWasmResumeData,
                        unique_ptr<TqWasmResumeData, default_delete<TqWasmResumeData>>,
                    >(TqWasmResumeData::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::WasmStackObject".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_stack_object(
                    &mut rt::scoped(make_unique::<
                        TqWasmStackObject,
                        unique_ptr<TqWasmStackObject, default_delete<TqWasmStackObject>>,
                    >(TqWasmStackObject::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::WasmStringViewIter".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_string_view_iter(
                    &mut rt::scoped(make_unique::<
                        TqWasmStringViewIter,
                        unique_ptr<TqWasmStringViewIter, default_delete<TqWasmStringViewIter>>,
                    >(TqWasmStringViewIter::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::WasmTypeInfo".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_type_info(
                    &mut rt::scoped(make_unique::<
                        TqWasmTypeInfo,
                        unique_ptr<TqWasmTypeInfo, default_delete<TqWasmTypeInfo>>,
                    >(TqWasmTypeInfo::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::WeakArrayList".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_weak_array_list(
                    &mut rt::scoped(make_unique::<
                        TqWeakArrayList,
                        unique_ptr<TqWeakArrayList, default_delete<TqWeakArrayList>>,
                    >(TqWeakArrayList::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::WeakCell".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_weak_cell(
                    &mut rt::scoped(make_unique::<TqWeakCell, unique_ptr<TqWeakCell, default_delete<TqWeakCell>>>(
                        TqWeakCell::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::WasmArray".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_array(
                    &mut rt::scoped(make_unique::<TqWasmArray, unique_ptr<TqWasmArray, default_delete<TqWasmArray>>>(
                        TqWasmArray::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::WasmStruct".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_struct(
                    &mut rt::scoped(
                        make_unique::<TqWasmStruct, unique_ptr<TqWasmStruct, default_delete<TqWasmStruct>>>(
                            TqWasmStruct::new(address),
                        ),
                    )
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSProxy".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_proxy(
                    &mut rt::scoped(make_unique::<TqJSProxy, unique_ptr<TqJSProxy, default_delete<TqJSProxy>>>(
                        TqJSProxy::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSDeferredModuleNamespace".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_deferred_module_namespace(
                    &mut rt::scoped(make_unique::<
                        TqJSDeferredModuleNamespace,
                        unique_ptr<TqJSDeferredModuleNamespace, default_delete<TqJSDeferredModuleNamespace>>,
                    >(TqJSDeferredModuleNamespace::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSGlobalObject".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_global_object(
                    &mut rt::scoped(make_unique::<
                        TqJSGlobalObject,
                        unique_ptr<TqJSGlobalObject, default_delete<TqJSGlobalObject>>,
                    >(TqJSGlobalObject::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSGlobalProxy".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_global_proxy(
                    &mut rt::scoped(make_unique::<
                        TqJSGlobalProxy,
                        unique_ptr<TqJSGlobalProxy, default_delete<TqJSGlobalProxy>>,
                    >(TqJSGlobalProxy::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSPrimitiveWrapper".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_primitive_wrapper(
                    &mut rt::scoped(make_unique::<
                        TqJSPrimitiveWrapper,
                        unique_ptr<TqJSPrimitiveWrapper, default_delete<TqJSPrimitiveWrapper>>,
                    >(TqJSPrimitiveWrapper::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSDataView".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_data_view(
                    &mut rt::scoped(
                        make_unique::<TqJSDataView, unique_ptr<TqJSDataView, default_delete<TqJSDataView>>>(
                            TqJSDataView::new(address),
                        ),
                    )
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSRabGsabDataView".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_rab_gsab_data_view(
                    &mut rt::scoped(make_unique::<
                        TqJSRabGsabDataView,
                        unique_ptr<TqJSRabGsabDataView, default_delete<TqJSRabGsabDataView>>,
                    >(TqJSRabGsabDataView::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSDetachedTypedArray".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_detached_typed_array(
                    &mut rt::scoped(make_unique::<
                        TqJSDetachedTypedArray,
                        unique_ptr<TqJSDetachedTypedArray, default_delete<TqJSDetachedTypedArray>>,
                    >(TqJSDetachedTypedArray::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSArrayBuffer".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_array_buffer(
                    &mut rt::scoped(make_unique::<
                        TqJSArrayBuffer,
                        unique_ptr<TqJSArrayBuffer, default_delete<TqJSArrayBuffer>>,
                    >(TqJSArrayBuffer::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSFunctionWithoutPrototype".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_function_without_prototype(
                    &mut rt::scoped(make_unique::<
                        TqJSFunctionWithoutPrototype,
                        unique_ptr<TqJSFunctionWithoutPrototype, default_delete<TqJSFunctionWithoutPrototype>>,
                    >(TqJSFunctionWithoutPrototype::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSBoundFunction".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_bound_function(
                    &mut rt::scoped(make_unique::<
                        TqJSBoundFunction,
                        unique_ptr<TqJSBoundFunction, default_delete<TqJSBoundFunction>>,
                    >(TqJSBoundFunction::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSWrappedFunction".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_wrapped_function(
                    &mut rt::scoped(make_unique::<
                        TqJSWrappedFunction,
                        unique_ptr<TqJSWrappedFunction, default_delete<TqJSWrappedFunction>>,
                    >(TqJSWrappedFunction::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSIteratorConcatHelper".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_iterator_concat_helper(
                    &mut rt::scoped(make_unique::<
                        TqJSIteratorConcatHelper,
                        unique_ptr<TqJSIteratorConcatHelper, default_delete<TqJSIteratorConcatHelper>>,
                    >(TqJSIteratorConcatHelper::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSIteratorDropHelper".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_iterator_drop_helper(
                    &mut rt::scoped(make_unique::<
                        TqJSIteratorDropHelper,
                        unique_ptr<TqJSIteratorDropHelper, default_delete<TqJSIteratorDropHelper>>,
                    >(TqJSIteratorDropHelper::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSIteratorFilterHelper".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_iterator_filter_helper(
                    &mut rt::scoped(make_unique::<
                        TqJSIteratorFilterHelper,
                        unique_ptr<TqJSIteratorFilterHelper, default_delete<TqJSIteratorFilterHelper>>,
                    >(TqJSIteratorFilterHelper::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSIteratorFlatMapHelper".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_iterator_flat_map_helper(
                    &mut rt::scoped(make_unique::<
                        TqJSIteratorFlatMapHelper,
                        unique_ptr<TqJSIteratorFlatMapHelper, default_delete<TqJSIteratorFlatMapHelper>>,
                    >(TqJSIteratorFlatMapHelper::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSIteratorMapHelper".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_iterator_map_helper(
                    &mut rt::scoped(make_unique::<
                        TqJSIteratorMapHelper,
                        unique_ptr<TqJSIteratorMapHelper, default_delete<TqJSIteratorMapHelper>>,
                    >(TqJSIteratorMapHelper::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSIteratorTakeHelper".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_iterator_take_helper(
                    &mut rt::scoped(make_unique::<
                        TqJSIteratorTakeHelper,
                        unique_ptr<TqJSIteratorTakeHelper, default_delete<TqJSIteratorTakeHelper>>,
                    >(TqJSIteratorTakeHelper::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSIteratorZipKeyedHelper".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_iterator_zip_keyed_helper(
                    &mut rt::scoped(make_unique::<
                        TqJSIteratorZipKeyedHelper,
                        unique_ptr<TqJSIteratorZipKeyedHelper, default_delete<TqJSIteratorZipKeyedHelper>>,
                    >(TqJSIteratorZipKeyedHelper::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSAsyncDisposableStack".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_async_disposable_stack(
                    &mut rt::scoped(make_unique::<
                        TqJSAsyncDisposableStack,
                        unique_ptr<TqJSAsyncDisposableStack, default_delete<TqJSAsyncDisposableStack>>,
                    >(TqJSAsyncDisposableStack::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSSyncDisposableStack".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_sync_disposable_stack(
                    &mut rt::scoped(make_unique::<
                        TqJSSyncDisposableStack,
                        unique_ptr<TqJSSyncDisposableStack, default_delete<TqJSSyncDisposableStack>>,
                    >(TqJSSyncDisposableStack::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSAsyncFunctionObject".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_async_function_object(
                    &mut rt::scoped(make_unique::<
                        TqJSAsyncFunctionObject,
                        unique_ptr<TqJSAsyncFunctionObject, default_delete<TqJSAsyncFunctionObject>>,
                    >(TqJSAsyncFunctionObject::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSAsyncGeneratorObject".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_async_generator_object(
                    &mut rt::scoped(make_unique::<
                        TqJSAsyncGeneratorObject,
                        unique_ptr<TqJSAsyncGeneratorObject, default_delete<TqJSAsyncGeneratorObject>>,
                    >(TqJSAsyncGeneratorObject::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSMap".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_map(
                    &mut rt::scoped(make_unique::<TqJSMap, unique_ptr<TqJSMap, default_delete<TqJSMap>>>(
                        TqJSMap::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSSet".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_set(
                    &mut rt::scoped(make_unique::<TqJSSet, unique_ptr<TqJSSet, default_delete<TqJSSet>>>(
                        TqJSSet::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSPromise".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_promise(
                    &mut rt::scoped(make_unique::<TqJSPromise, unique_ptr<TqJSPromise, default_delete<TqJSPromise>>>(
                        TqJSPromise::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSWeakMap".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_weak_map(
                    &mut rt::scoped(make_unique::<TqJSWeakMap, unique_ptr<TqJSWeakMap, default_delete<TqJSWeakMap>>>(
                        TqJSWeakMap::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSWeakSet".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_weak_set(
                    &mut rt::scoped(make_unique::<TqJSWeakSet, unique_ptr<TqJSWeakSet, default_delete<TqJSWeakSet>>>(
                        TqJSWeakSet::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSArgumentsObject".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_arguments_object(
                    &mut rt::scoped(make_unique::<
                        TqJSArgumentsObject,
                        unique_ptr<TqJSArgumentsObject, default_delete<TqJSArgumentsObject>>,
                    >(TqJSArgumentsObject::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSArray".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_array(
                    &mut rt::scoped(make_unique::<TqJSArray, unique_ptr<TqJSArray, default_delete<TqJSArray>>>(
                        TqJSArray::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSArrayIterator".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_array_iterator(
                    &mut rt::scoped(make_unique::<
                        TqJSArrayIterator,
                        unique_ptr<TqJSArrayIterator, default_delete<TqJSArrayIterator>>,
                    >(TqJSArrayIterator::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSAsyncFromSyncIterator".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_async_from_sync_iterator(
                    &mut rt::scoped(make_unique::<
                        TqJSAsyncFromSyncIterator,
                        unique_ptr<TqJSAsyncFromSyncIterator, default_delete<TqJSAsyncFromSyncIterator>>,
                    >(TqJSAsyncFromSyncIterator::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSCollator".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_collator(
                    &mut rt::scoped(
                        make_unique::<TqJSCollator, unique_ptr<TqJSCollator, default_delete<TqJSCollator>>>(
                            TqJSCollator::new(address),
                        ),
                    )
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSDate".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_date(
                    &mut rt::scoped(make_unique::<TqJSDate, unique_ptr<TqJSDate, default_delete<TqJSDate>>>(
                        TqJSDate::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSDateTimeFormat".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_date_time_format(
                    &mut rt::scoped(make_unique::<
                        TqJSDateTimeFormat,
                        unique_ptr<TqJSDateTimeFormat, default_delete<TqJSDateTimeFormat>>,
                    >(TqJSDateTimeFormat::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSDisplayNames".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_display_names(
                    &mut rt::scoped(make_unique::<
                        TqJSDisplayNames,
                        unique_ptr<TqJSDisplayNames, default_delete<TqJSDisplayNames>>,
                    >(TqJSDisplayNames::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSDurationFormat".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_duration_format(
                    &mut rt::scoped(make_unique::<
                        TqJSDurationFormat,
                        unique_ptr<TqJSDurationFormat, default_delete<TqJSDurationFormat>>,
                    >(TqJSDurationFormat::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSExternalObject".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_external_object(
                    &mut rt::scoped(make_unique::<
                        TqJSExternalObject,
                        unique_ptr<TqJSExternalObject, default_delete<TqJSExternalObject>>,
                    >(TqJSExternalObject::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSFinalizationRegistry".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_finalization_registry(
                    &mut rt::scoped(make_unique::<
                        TqJSFinalizationRegistry,
                        unique_ptr<TqJSFinalizationRegistry, default_delete<TqJSFinalizationRegistry>>,
                    >(TqJSFinalizationRegistry::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSListFormat".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_list_format(
                    &mut rt::scoped(make_unique::<
                        TqJSListFormat,
                        unique_ptr<TqJSListFormat, default_delete<TqJSListFormat>>,
                    >(TqJSListFormat::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSLocale".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_locale(
                    &mut rt::scoped(make_unique::<TqJSLocale, unique_ptr<TqJSLocale, default_delete<TqJSLocale>>>(
                        TqJSLocale::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSMessageObject".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_message_object(
                    &mut rt::scoped(make_unique::<
                        TqJSMessageObject,
                        unique_ptr<TqJSMessageObject, default_delete<TqJSMessageObject>>,
                    >(TqJSMessageObject::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSNumberFormat".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_number_format(
                    &mut rt::scoped(make_unique::<
                        TqJSNumberFormat,
                        unique_ptr<TqJSNumberFormat, default_delete<TqJSNumberFormat>>,
                    >(TqJSNumberFormat::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSPluralRules".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_plural_rules(
                    &mut rt::scoped(make_unique::<
                        TqJSPluralRules,
                        unique_ptr<TqJSPluralRules, default_delete<TqJSPluralRules>>,
                    >(TqJSPluralRules::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSRawJson".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_raw_json(
                    &mut rt::scoped(make_unique::<TqJSRawJson, unique_ptr<TqJSRawJson, default_delete<TqJSRawJson>>>(
                        TqJSRawJson::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSRegExp".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_regexp(
                    &mut rt::scoped(make_unique::<TqJSRegExp, unique_ptr<TqJSRegExp, default_delete<TqJSRegExp>>>(
                        TqJSRegExp::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSRegExpStringIterator".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_regexp_string_iterator(
                    &mut rt::scoped(make_unique::<
                        TqJSRegExpStringIterator,
                        unique_ptr<TqJSRegExpStringIterator, default_delete<TqJSRegExpStringIterator>>,
                    >(TqJSRegExpStringIterator::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSRelativeTimeFormat".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_relative_time_format(
                    &mut rt::scoped(make_unique::<
                        TqJSRelativeTimeFormat,
                        unique_ptr<TqJSRelativeTimeFormat, default_delete<TqJSRelativeTimeFormat>>,
                    >(TqJSRelativeTimeFormat::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSSegmentIterator".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_segment_iterator(
                    &mut rt::scoped(make_unique::<
                        TqJSSegmentIterator,
                        unique_ptr<TqJSSegmentIterator, default_delete<TqJSSegmentIterator>>,
                    >(TqJSSegmentIterator::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSSegmenter".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_segmenter(
                    &mut rt::scoped(make_unique::<
                        TqJSSegmenter,
                        unique_ptr<TqJSSegmenter, default_delete<TqJSSegmenter>>,
                    >(TqJSSegmenter::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSSegments".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_segments(
                    &mut rt::scoped(
                        make_unique::<TqJSSegments, unique_ptr<TqJSSegments, default_delete<TqJSSegments>>>(
                            TqJSSegments::new(address),
                        ),
                    )
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSShadowRealm".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_shadow_realm(
                    &mut rt::scoped(make_unique::<
                        TqJSShadowRealm,
                        unique_ptr<TqJSShadowRealm, default_delete<TqJSShadowRealm>>,
                    >(TqJSShadowRealm::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSStringIterator".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_string_iterator(
                    &mut rt::scoped(make_unique::<
                        TqJSStringIterator,
                        unique_ptr<TqJSStringIterator, default_delete<TqJSStringIterator>>,
                    >(TqJSStringIterator::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSTemporalDuration".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_temporal_duration(
                    &mut rt::scoped(make_unique::<
                        TqJSTemporalDuration,
                        unique_ptr<TqJSTemporalDuration, default_delete<TqJSTemporalDuration>>,
                    >(TqJSTemporalDuration::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSTemporalInstant".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_temporal_instant(
                    &mut rt::scoped(make_unique::<
                        TqJSTemporalInstant,
                        unique_ptr<TqJSTemporalInstant, default_delete<TqJSTemporalInstant>>,
                    >(TqJSTemporalInstant::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSTemporalPlainDate".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_temporal_plain_date(
                    &mut rt::scoped(make_unique::<
                        TqJSTemporalPlainDate,
                        unique_ptr<TqJSTemporalPlainDate, default_delete<TqJSTemporalPlainDate>>,
                    >(TqJSTemporalPlainDate::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSTemporalPlainDateTime".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_temporal_plain_date_time(
                    &mut rt::scoped(make_unique::<
                        TqJSTemporalPlainDateTime,
                        unique_ptr<TqJSTemporalPlainDateTime, default_delete<TqJSTemporalPlainDateTime>>,
                    >(TqJSTemporalPlainDateTime::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSTemporalPlainMonthDay".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_temporal_plain_month_day(
                    &mut rt::scoped(make_unique::<
                        TqJSTemporalPlainMonthDay,
                        unique_ptr<TqJSTemporalPlainMonthDay, default_delete<TqJSTemporalPlainMonthDay>>,
                    >(TqJSTemporalPlainMonthDay::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSTemporalPlainTime".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_temporal_plain_time(
                    &mut rt::scoped(make_unique::<
                        TqJSTemporalPlainTime,
                        unique_ptr<TqJSTemporalPlainTime, default_delete<TqJSTemporalPlainTime>>,
                    >(TqJSTemporalPlainTime::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSTemporalPlainYearMonth".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_temporal_plain_year_month(
                    &mut rt::scoped(make_unique::<
                        TqJSTemporalPlainYearMonth,
                        unique_ptr<TqJSTemporalPlainYearMonth, default_delete<TqJSTemporalPlainYearMonth>>,
                    >(TqJSTemporalPlainYearMonth::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSTemporalZonedDateTime".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_temporal_zoned_date_time(
                    &mut rt::scoped(make_unique::<
                        TqJSTemporalZonedDateTime,
                        unique_ptr<TqJSTemporalZonedDateTime, default_delete<TqJSTemporalZonedDateTime>>,
                    >(TqJSTemporalZonedDateTime::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSV8BreakIterator".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_jsv8_break_iterator(
                    &mut rt::scoped(make_unique::<
                        TqJSV8BreakIterator,
                        unique_ptr<TqJSV8BreakIterator, default_delete<TqJSV8BreakIterator>>,
                    >(TqJSV8BreakIterator::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSValidIteratorWrapper".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_valid_iterator_wrapper(
                    &mut rt::scoped(make_unique::<
                        TqJSValidIteratorWrapper,
                        unique_ptr<TqJSValidIteratorWrapper, default_delete<TqJSValidIteratorWrapper>>,
                    >(TqJSValidIteratorWrapper::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSWeakRef".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_weak_ref(
                    &mut rt::scoped(make_unique::<TqJSWeakRef, unique_ptr<TqJSWeakRef, default_delete<TqJSWeakRef>>>(
                        TqJSWeakRef::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::WasmCustomMapWrapper".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_custom_map_wrapper(
                    &mut rt::scoped(make_unique::<
                        TqWasmCustomMapWrapper,
                        unique_ptr<TqWasmCustomMapWrapper, default_delete<TqWasmCustomMapWrapper>>,
                    >(TqWasmCustomMapWrapper::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::WasmGlobalObject".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_global_object(
                    &mut rt::scoped(make_unique::<
                        TqWasmGlobalObject,
                        unique_ptr<TqWasmGlobalObject, default_delete<TqWasmGlobalObject>>,
                    >(TqWasmGlobalObject::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::WasmInstanceObject".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_instance_object(
                    &mut rt::scoped(make_unique::<
                        TqWasmInstanceObject,
                        unique_ptr<TqWasmInstanceObject, default_delete<TqWasmInstanceObject>>,
                    >(TqWasmInstanceObject::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::WasmMemoryObject".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_memory_object(
                    &mut rt::scoped(make_unique::<
                        TqWasmMemoryObject,
                        unique_ptr<TqWasmMemoryObject, default_delete<TqWasmMemoryObject>>,
                    >(TqWasmMemoryObject::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::WasmModuleObject".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_module_object(
                    &mut rt::scoped(make_unique::<
                        TqWasmModuleObject,
                        unique_ptr<TqWasmModuleObject, default_delete<TqWasmModuleObject>>,
                    >(TqWasmModuleObject::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::WasmSuspendingObject".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_suspending_object(
                    &mut rt::scoped(make_unique::<
                        TqWasmSuspendingObject,
                        unique_ptr<TqWasmSuspendingObject, default_delete<TqWasmSuspendingObject>>,
                    >(TqWasmSuspendingObject::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::WasmTableObject".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_table_object(
                    &mut rt::scoped(make_unique::<
                        TqWasmTableObject,
                        unique_ptr<TqWasmTableObject, default_delete<TqWasmTableObject>>,
                    >(TqWasmTableObject::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::WasmTagObject".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_tag_object(
                    &mut rt::scoped(make_unique::<
                        TqWasmTagObject,
                        unique_ptr<TqWasmTagObject, default_delete<TqWasmTagObject>>,
                    >(TqWasmTagObject::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::String".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_string(
                    &mut rt::scoped(make_unique::<TqString, unique_ptr<TqString, default_delete<TqString>>>(
                        TqString::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::Name".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_name(
                    &mut rt::scoped(make_unique::<TqName, unique_ptr<TqName, default_delete<TqName>>>(TqName::new(
                        address,
                    )))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::PrimitiveHeapObject".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_primitive_heap_object(
                    &mut rt::scoped(make_unique::<
                        TqPrimitiveHeapObject,
                        unique_ptr<TqPrimitiveHeapObject, default_delete<TqPrimitiveHeapObject>>,
                    >(TqPrimitiveHeapObject::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::PromiseReactionJobTask".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_promise_reaction_job_task(
                    &mut rt::scoped(make_unique::<
                        TqPromiseReactionJobTask,
                        unique_ptr<TqPromiseReactionJobTask, default_delete<TqPromiseReactionJobTask>>,
                    >(TqPromiseReactionJobTask::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::Microtask".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_microtask(
                    &mut rt::scoped(make_unique::<TqMicrotask, unique_ptr<TqMicrotask, default_delete<TqMicrotask>>>(
                        TqMicrotask::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::DataHandler".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_data_handler(
                    &mut rt::scoped(make_unique::<
                        TqDataHandler,
                        unique_ptr<TqDataHandler, default_delete<TqDataHandler>>,
                    >(TqDataHandler::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::Struct".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_struct(
                    &mut rt::scoped(make_unique::<TqStruct, unique_ptr<TqStruct, default_delete<TqStruct>>>(
                        TqStruct::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::UncompiledDataWithPreparseData".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_uncompiled_data_with_preparse_data(
                    &mut rt::scoped(make_unique::<
                        TqUncompiledDataWithPreparseData,
                        unique_ptr<TqUncompiledDataWithPreparseData, default_delete<TqUncompiledDataWithPreparseData>>,
                    >(TqUncompiledDataWithPreparseData::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::UncompiledDataWithoutPreparseData".as_ptr()) {
        *ret = {
            TypedObject::new(TypeCheckResult::UsedTypeHint, unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_uncompiled_data_without_preparse_data(&mut rt::scoped(make_unique::<TqUncompiledDataWithoutPreparseData, unique_ptr<TqUncompiledDataWithoutPreparseData, default_delete<TqUncompiledDataWithoutPreparseData>>>(TqUncompiledDataWithoutPreparseData::new(address))).0))
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::UncompiledData".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_uncompiled_data(
                    &mut rt::scoped(make_unique::<
                        TqUncompiledData,
                        unique_ptr<TqUncompiledData, default_delete<TqUncompiledData>>,
                    >(TqUncompiledData::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::RegExpData".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_regexp_data(
                    &mut rt::scoped(
                        make_unique::<TqRegExpData, unique_ptr<TqRegExpData, default_delete<TqRegExpData>>>(
                            TqRegExpData::new(address),
                        ),
                    )
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::WasmFunctionData".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_function_data(
                    &mut rt::scoped(make_unique::<
                        TqWasmFunctionData,
                        unique_ptr<TqWasmFunctionData, default_delete<TqWasmFunctionData>>,
                    >(TqWasmFunctionData::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::ExposedTrustedObject".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_exposed_trusted_object(
                    &mut rt::scoped(make_unique::<
                        TqExposedTrustedObject,
                        unique_ptr<TqExposedTrustedObject, default_delete<TqExposedTrustedObject>>,
                    >(TqExposedTrustedObject::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::TrustedFixedArrayBase".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_trusted_fixed_array_base(
                    &mut rt::scoped(make_unique::<
                        TqTrustedFixedArrayBase,
                        unique_ptr<TqTrustedFixedArrayBase, default_delete<TqTrustedFixedArrayBase>>,
                    >(TqTrustedFixedArrayBase::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::TrustedObject".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_trusted_object(
                    &mut rt::scoped(make_unique::<
                        TqTrustedObject,
                        unique_ptr<TqTrustedObject, default_delete<TqTrustedObject>>,
                    >(TqTrustedObject::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::Map".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_map(
                    &mut rt::scoped(make_unique::<TqMap, unique_ptr<TqMap, default_delete<TqMap>>>(TqMap::new(
                        address,
                    )))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::FixedArray".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_fixed_array(
                    &mut rt::scoped(
                        make_unique::<TqFixedArray, unique_ptr<TqFixedArray, default_delete<TqFixedArray>>>(
                            TqFixedArray::new(address),
                        ),
                    )
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::WeakFixedArray".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_weak_fixed_array(
                    &mut rt::scoped(make_unique::<
                        TqWeakFixedArray,
                        unique_ptr<TqWeakFixedArray, default_delete<TqWeakFixedArray>>,
                    >(TqWeakFixedArray::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::FixedArrayBase".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_fixed_array_base(
                    &mut rt::scoped(make_unique::<
                        TqFixedArrayBase,
                        unique_ptr<TqFixedArrayBase, default_delete<TqFixedArrayBase>>,
                    >(TqFixedArrayBase::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::Context".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_context(
                    &mut rt::scoped(make_unique::<TqContext, unique_ptr<TqContext, default_delete<TqContext>>>(
                        TqContext::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::TurboshaftFloat64Type".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_turboshaft_float64_type(
                    &mut rt::scoped(make_unique::<
                        TqTurboshaftFloat64Type,
                        unique_ptr<TqTurboshaftFloat64Type, default_delete<TqTurboshaftFloat64Type>>,
                    >(TqTurboshaftFloat64Type::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::TurboshaftWord32Type".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_turboshaft_word32_type(
                    &mut rt::scoped(make_unique::<
                        TqTurboshaftWord32Type,
                        unique_ptr<TqTurboshaftWord32Type, default_delete<TqTurboshaftWord32Type>>,
                    >(TqTurboshaftWord32Type::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::TurboshaftWord64Type".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_turboshaft_word64_type(
                    &mut rt::scoped(make_unique::<
                        TqTurboshaftWord64Type,
                        unique_ptr<TqTurboshaftWord64Type, default_delete<TqTurboshaftWord64Type>>,
                    >(TqTurboshaftWord64Type::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::TurboshaftType".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_turboshaft_type(
                    &mut rt::scoped(make_unique::<
                        TqTurboshaftType,
                        unique_ptr<TqTurboshaftType, default_delete<TqTurboshaftType>>,
                    >(TqTurboshaftType::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::TurbofanType".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_turbofan_type(
                    &mut rt::scoped(make_unique::<
                        TqTurbofanType,
                        unique_ptr<TqTurbofanType, default_delete<TqTurbofanType>>,
                    >(TqTurbofanType::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::SmallOrderedHashTable".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_small_ordered_hash_table(
                    &mut rt::scoped(make_unique::<
                        TqSmallOrderedHashTable,
                        unique_ptr<TqSmallOrderedHashTable, default_delete<TqSmallOrderedHashTable>>,
                    >(TqSmallOrderedHashTable::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::TemplateInfoWithProperties".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_template_info_with_properties(
                    &mut rt::scoped(make_unique::<
                        TqTemplateInfoWithProperties,
                        unique_ptr<TqTemplateInfoWithProperties, default_delete<TqTemplateInfoWithProperties>>,
                    >(TqTemplateInfoWithProperties::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::TemplateInfo".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_template_info(
                    &mut rt::scoped(make_unique::<
                        TqTemplateInfo,
                        unique_ptr<TqTemplateInfo, default_delete<TqTemplateInfo>>,
                    >(TqTemplateInfo::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::Module".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_module(
                    &mut rt::scoped(make_unique::<TqModule, unique_ptr<TqModule, default_delete<TqModule>>>(
                        TqModule::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::WasmObject".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_object(
                    &mut rt::scoped(
                        make_unique::<TqWasmObject, unique_ptr<TqWasmObject, default_delete<TqWasmObject>>>(
                            TqWasmObject::new(address),
                        ),
                    )
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSModuleNamespace".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_module_namespace(
                    &mut rt::scoped(make_unique::<
                        TqJSModuleNamespace,
                        unique_ptr<TqJSModuleNamespace, default_delete<TqJSModuleNamespace>>,
                    >(TqJSModuleNamespace::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSSpecialObject".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_special_object(
                    &mut rt::scoped(make_unique::<
                        TqJSSpecialObject,
                        unique_ptr<TqJSSpecialObject, default_delete<TqJSSpecialObject>>,
                    >(TqJSSpecialObject::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSCustomElementsObject".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_custom_elements_object(
                    &mut rt::scoped(make_unique::<
                        TqJSCustomElementsObject,
                        unique_ptr<TqJSCustomElementsObject, default_delete<TqJSCustomElementsObject>>,
                    >(TqJSCustomElementsObject::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSDataViewOrRabGsabDataView".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_data_view_or_rab_gsab_data_view(
                    &mut rt::scoped(make_unique::<
                        TqJSDataViewOrRabGsabDataView,
                        unique_ptr<TqJSDataViewOrRabGsabDataView, default_delete<TqJSDataViewOrRabGsabDataView>>,
                    >(TqJSDataViewOrRabGsabDataView::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSTypedArray".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_typed_array(
                    &mut rt::scoped(make_unique::<
                        TqJSTypedArray,
                        unique_ptr<TqJSTypedArray, default_delete<TqJSTypedArray>>,
                    >(TqJSTypedArray::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSArrayBufferView".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_array_buffer_view(
                    &mut rt::scoped(make_unique::<
                        TqJSArrayBufferView,
                        unique_ptr<TqJSArrayBufferView, default_delete<TqJSArrayBufferView>>,
                    >(TqJSArrayBufferView::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSAPIObjectWithEmbedderSlots".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_jsapi_object_with_embedder_slots(
                    &mut rt::scoped(make_unique::<
                        TqJSAPIObjectWithEmbedderSlots,
                        unique_ptr<TqJSAPIObjectWithEmbedderSlots, default_delete<TqJSAPIObjectWithEmbedderSlots>>,
                    >(TqJSAPIObjectWithEmbedderSlots::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSFunctionWithPrototype".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_function_with_prototype(
                    &mut rt::scoped(make_unique::<
                        TqJSFunctionWithPrototype,
                        unique_ptr<TqJSFunctionWithPrototype, default_delete<TqJSFunctionWithPrototype>>,
                    >(TqJSFunctionWithPrototype::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSFunction".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_function(
                    &mut rt::scoped(
                        make_unique::<TqJSFunction, unique_ptr<TqJSFunction, default_delete<TqJSFunction>>>(
                            TqJSFunction::new(address),
                        ),
                    )
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSFunctionOrBoundFunctionOrWrappedFunction".as_ptr()) {
        *ret = {
            TypedObject::new(TypeCheckResult::UsedTypeHint, unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_function_or_bound_function_or_wrapped_function(&mut rt::scoped(make_unique::<TqJSFunctionOrBoundFunctionOrWrappedFunction, unique_ptr<TqJSFunctionOrBoundFunctionOrWrappedFunction, default_delete<TqJSFunctionOrBoundFunctionOrWrappedFunction>>>(TqJSFunctionOrBoundFunctionOrWrappedFunction::new(address))).0))
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSIteratorHelperSimple".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_iterator_helper_simple(
                    &mut rt::scoped(make_unique::<
                        TqJSIteratorHelperSimple,
                        unique_ptr<TqJSIteratorHelperSimple, default_delete<TqJSIteratorHelperSimple>>,
                    >(TqJSIteratorHelperSimple::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSIteratorZipHelper".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_iterator_zip_helper(
                    &mut rt::scoped(make_unique::<
                        TqJSIteratorZipHelper,
                        unique_ptr<TqJSIteratorZipHelper, default_delete<TqJSIteratorZipHelper>>,
                    >(TqJSIteratorZipHelper::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSIteratorHelper".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_iterator_helper(
                    &mut rt::scoped(make_unique::<
                        TqJSIteratorHelper,
                        unique_ptr<TqJSIteratorHelper, default_delete<TqJSIteratorHelper>>,
                    >(TqJSIteratorHelper::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSMapIterator".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_map_iterator(
                    &mut rt::scoped(make_unique::<
                        TqJSMapIterator,
                        unique_ptr<TqJSMapIterator, default_delete<TqJSMapIterator>>,
                    >(TqJSMapIterator::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSSetIterator".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_set_iterator(
                    &mut rt::scoped(make_unique::<
                        TqJSSetIterator,
                        unique_ptr<TqJSSetIterator, default_delete<TqJSSetIterator>>,
                    >(TqJSSetIterator::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSCollectionIterator".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_collection_iterator(
                    &mut rt::scoped(make_unique::<
                        TqJSCollectionIterator,
                        unique_ptr<TqJSCollectionIterator, default_delete<TqJSCollectionIterator>>,
                    >(TqJSCollectionIterator::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSDisposableStackBase".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_disposable_stack_base(
                    &mut rt::scoped(make_unique::<
                        TqJSDisposableStackBase,
                        unique_ptr<TqJSDisposableStackBase, default_delete<TqJSDisposableStackBase>>,
                    >(TqJSDisposableStackBase::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSGeneratorObject".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_generator_object(
                    &mut rt::scoped(make_unique::<
                        TqJSGeneratorObject,
                        unique_ptr<TqJSGeneratorObject, default_delete<TqJSGeneratorObject>>,
                    >(TqJSGeneratorObject::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSCollection".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_collection(
                    &mut rt::scoped(make_unique::<
                        TqJSCollection,
                        unique_ptr<TqJSCollection, default_delete<TqJSCollection>>,
                    >(TqJSCollection::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSObjectWithEmbedderSlots".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_object_with_embedder_slots(
                    &mut rt::scoped(make_unique::<
                        TqJSObjectWithEmbedderSlots,
                        unique_ptr<TqJSObjectWithEmbedderSlots, default_delete<TqJSObjectWithEmbedderSlots>>,
                    >(TqJSObjectWithEmbedderSlots::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSWeakCollection".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_weak_collection(
                    &mut rt::scoped(make_unique::<
                        TqJSWeakCollection,
                        unique_ptr<TqJSWeakCollection, default_delete<TqJSWeakCollection>>,
                    >(TqJSWeakCollection::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSObject".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_object(
                    &mut rt::scoped(make_unique::<TqJSObject, unique_ptr<TqJSObject, default_delete<TqJSObject>>>(
                        TqJSObject::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::JSReceiver".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_receiver(
                    &mut rt::scoped(
                        make_unique::<TqJSReceiver, unique_ptr<TqJSReceiver, default_delete<TqJSReceiver>>>(
                            TqJSReceiver::new(address),
                        ),
                    )
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::SeqOneByteString".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_seq_one_byte_string(
                    &mut rt::scoped(make_unique::<
                        TqSeqOneByteString,
                        unique_ptr<TqSeqOneByteString, default_delete<TqSeqOneByteString>>,
                    >(TqSeqOneByteString::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::SeqTwoByteString".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_seq_two_byte_string(
                    &mut rt::scoped(make_unique::<
                        TqSeqTwoByteString,
                        unique_ptr<TqSeqTwoByteString, default_delete<TqSeqTwoByteString>>,
                    >(TqSeqTwoByteString::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::ConsString".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_cons_string(
                    &mut rt::scoped(
                        make_unique::<TqConsString, unique_ptr<TqConsString, default_delete<TqConsString>>>(
                            TqConsString::new(address),
                        ),
                    )
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::ExternalOneByteString".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_external_one_byte_string(
                    &mut rt::scoped(make_unique::<
                        TqExternalOneByteString,
                        unique_ptr<TqExternalOneByteString, default_delete<TqExternalOneByteString>>,
                    >(TqExternalOneByteString::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::ExternalTwoByteString".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_external_two_byte_string(
                    &mut rt::scoped(make_unique::<
                        TqExternalTwoByteString,
                        unique_ptr<TqExternalTwoByteString, default_delete<TqExternalTwoByteString>>,
                    >(TqExternalTwoByteString::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::SlicedString".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_sliced_string(
                    &mut rt::scoped(make_unique::<
                        TqSlicedString,
                        unique_ptr<TqSlicedString, default_delete<TqSlicedString>>,
                    >(TqSlicedString::new(address)))
                    .0,
                ),
            )
        };
        return;
    }
    if eq_str(type_hint_string, c"v8::internal::ThinString".as_ptr()) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UsedTypeHint,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_thin_string(
                    &mut rt::scoped(
                        make_unique::<TqThinString, unique_ptr<TqThinString, default_delete<TqThinString>>>(
                            TqThinString::new(address),
                        ),
                    )
                    .0,
                ),
            )
        };
        return;
    }
    *ret = {
        TypedObject::new(
            TypeCheckResult::UnknownTypeHint,
            unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr::<
                unique_ptr<TqHeapObject, default_delete<TqHeapObject>>,
                TqHeapObject,
            >(
                &mut rt::scoped(make_unique::<TqHeapObject, unique_ptr<TqHeapObject, default_delete<TqHeapObject>>>(
                    TqHeapObject::new(address),
                ))
                .0,
            ),
        )
    };
}

pub unsafe fn get_typed_object_for_string(
    ret: *mut TypedObject,
    mut address: usize,
    type_: InstanceType,
    mut type_source: TypeCheckResult,
) {
    String::dispatch_to_specific_type_without_cast(ret, type_, &raw mut address, &raw mut type_source);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringGetDispatcher {
    pub _empty: u8,
}

impl StringGetDispatcher {
    #[inline]
    pub unsafe fn handle_cons_string(ret: *mut TypedObject, address: usize, type_source: TypeCheckResult) {
        *ret = {
            TypedObject::new(
                type_source,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_cons_string(
                    &mut rt::scoped(
                        make_unique::<TqConsString, unique_ptr<TqConsString, default_delete<TqConsString>>>(
                            TqConsString::new(address),
                        ),
                    )
                    .0,
                ),
            )
        };
    }

    #[inline]
    pub unsafe fn handle_external_one_byte_string(ret: *mut TypedObject, address: usize, type_source: TypeCheckResult) {
        *ret = {
            TypedObject::new(
                type_source,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_external_one_byte_string(
                    &mut rt::scoped(make_unique::<
                        TqExternalOneByteString,
                        unique_ptr<TqExternalOneByteString, default_delete<TqExternalOneByteString>>,
                    >(TqExternalOneByteString::new(address)))
                    .0,
                ),
            )
        };
    }

    #[inline]
    pub unsafe fn handle_external_two_byte_string(ret: *mut TypedObject, address: usize, type_source: TypeCheckResult) {
        *ret = {
            TypedObject::new(
                type_source,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_external_two_byte_string(
                    &mut rt::scoped(make_unique::<
                        TqExternalTwoByteString,
                        unique_ptr<TqExternalTwoByteString, default_delete<TqExternalTwoByteString>>,
                    >(TqExternalTwoByteString::new(address)))
                    .0,
                ),
            )
        };
    }

    #[inline]
    pub unsafe fn handle_seq_one_byte_string(ret: *mut TypedObject, address: usize, type_source: TypeCheckResult) {
        *ret = {
            TypedObject::new(
                type_source,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_seq_one_byte_string(
                    &mut rt::scoped(make_unique::<
                        TqSeqOneByteString,
                        unique_ptr<TqSeqOneByteString, default_delete<TqSeqOneByteString>>,
                    >(TqSeqOneByteString::new(address)))
                    .0,
                ),
            )
        };
    }

    #[inline]
    pub unsafe fn handle_seq_two_byte_string(ret: *mut TypedObject, address: usize, type_source: TypeCheckResult) {
        *ret = {
            TypedObject::new(
                type_source,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_seq_two_byte_string(
                    &mut rt::scoped(make_unique::<
                        TqSeqTwoByteString,
                        unique_ptr<TqSeqTwoByteString, default_delete<TqSeqTwoByteString>>,
                    >(TqSeqTwoByteString::new(address)))
                    .0,
                ),
            )
        };
    }

    #[inline]
    pub unsafe fn handle_sliced_string(ret: *mut TypedObject, address: usize, type_source: TypeCheckResult) {
        *ret = {
            TypedObject::new(
                type_source,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_sliced_string(
                    &mut rt::scoped(make_unique::<
                        TqSlicedString,
                        unique_ptr<TqSlicedString, default_delete<TqSlicedString>>,
                    >(TqSlicedString::new(address)))
                    .0,
                ),
            )
        };
    }

    #[inline]
    pub unsafe fn handle_thin_string(ret: *mut TypedObject, address: usize, type_source: TypeCheckResult) {
        *ret = {
            TypedObject::new(
                type_source,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_thin_string(
                    &mut rt::scoped(
                        make_unique::<TqThinString, unique_ptr<TqThinString, default_delete<TqThinString>>>(
                            TqThinString::new(address),
                        ),
                    )
                    .0,
                ),
            )
        };
    }

    #[inline]
    pub unsafe fn handle_invalid_string(ret: *mut TypedObject, address: usize, type_source: TypeCheckResult) {
        *ret = {
            TypedObject::new(
                TypeCheckResult::UnknownInstanceType,
                unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_string(
                    &mut rt::scoped(make_unique::<TqString, unique_ptr<TqString, default_delete<TqString>>>(
                        TqString::new(address),
                    ))
                    .0,
                ),
            )
        };
    }
}

pub unsafe fn get_typed_object_by_instance_type(
    ret: *mut TypedObject,
    address: usize,
    type_: InstanceType,
    type_source: TypeCheckResult,
) {
    match type_ {
        instance_types::SYMBOL_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_symbol(
                        &mut rt::scoped(make_unique::<TqSymbol, unique_ptr<TqSymbol, default_delete<TqSymbol>>>(
                            TqSymbol::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::HEAP_NUMBER_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_heap_number(
                        &mut rt::scoped(make_unique::<
                            TqHeapNumber,
                            unique_ptr<TqHeapNumber, default_delete<TqHeapNumber>>,
                        >(TqHeapNumber::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::ODDBALL_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_oddball(
                        &mut rt::scoped(make_unique::<TqOddball, unique_ptr<TqOddball, default_delete<TqOddball>>>(
                            TqOddball::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE => {
            *ret = {
                TypedObject::new(type_source, unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_promise_fulfill_reaction_job_task(&mut rt::scoped(make_unique::<TqPromiseFulfillReactionJobTask, unique_ptr<TqPromiseFulfillReactionJobTask, default_delete<TqPromiseFulfillReactionJobTask>>>(TqPromiseFulfillReactionJobTask::new(address))).0))
            };
        }
        instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE => {
            *ret = {
                TypedObject::new(type_source, unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_promise_reject_reaction_job_task(&mut rt::scoped(make_unique::<TqPromiseRejectReactionJobTask, unique_ptr<TqPromiseRejectReactionJobTask, default_delete<TqPromiseRejectReactionJobTask>>>(TqPromiseRejectReactionJobTask::new(address))).0))
            };
        }
        instance_types::ASYNC_RESUME_TASK_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_async_resume_task(
                        &mut rt::scoped(make_unique::<
                            TqAsyncResumeTask,
                            unique_ptr<TqAsyncResumeTask, default_delete<TqAsyncResumeTask>>,
                        >(TqAsyncResumeTask::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::CALLABLE_TASK_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_callable_task(
                        &mut rt::scoped(make_unique::<
                            TqCallableTask,
                            unique_ptr<TqCallableTask, default_delete<TqCallableTask>>,
                        >(TqCallableTask::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::CALLBACK_TASK_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_callback_task(
                        &mut rt::scoped(make_unique::<
                            TqCallbackTask,
                            unique_ptr<TqCallbackTask, default_delete<TqCallbackTask>>,
                        >(TqCallbackTask::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE => {
            *ret = {
                TypedObject::new(type_source, unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_promise_resolve_thenable_job_task(&mut rt::scoped(make_unique::<TqPromiseResolveThenableJobTask, unique_ptr<TqPromiseResolveThenableJobTask, default_delete<TqPromiseResolveThenableJobTask>>>(TqPromiseResolveThenableJobTask::new(address))).0))
            };
        }
        instance_types::ACCESS_CHECK_INFO_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_access_check_info(
                        &mut rt::scoped(make_unique::<
                            TqAccessCheckInfo,
                            unique_ptr<TqAccessCheckInfo, default_delete<TqAccessCheckInfo>>,
                        >(TqAccessCheckInfo::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_aliased_arguments_entry(
                        &mut rt::scoped(make_unique::<
                            TqAliasedArgumentsEntry,
                            unique_ptr<TqAliasedArgumentsEntry, default_delete<TqAliasedArgumentsEntry>>,
                        >(TqAliasedArgumentsEntry::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_array_boilerplate_description(
                        &mut rt::scoped(make_unique::<
                            TqArrayBoilerplateDescription,
                            unique_ptr<TqArrayBoilerplateDescription, default_delete<TqArrayBoilerplateDescription>>,
                        >(TqArrayBoilerplateDescription::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::ASYNC_GENERATOR_REQUEST_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_async_generator_request(
                        &mut rt::scoped(make_unique::<
                            TqAsyncGeneratorRequest,
                            unique_ptr<TqAsyncGeneratorRequest, default_delete<TqAsyncGeneratorRequest>>,
                        >(TqAsyncGeneratorRequest::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::BREAK_POINT_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_break_point(
                        &mut rt::scoped(make_unique::<
                            TqBreakPoint,
                            unique_ptr<TqBreakPoint, default_delete<TqBreakPoint>>,
                        >(TqBreakPoint::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::BREAK_POINT_INFO_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_break_point_info(
                        &mut rt::scoped(make_unique::<
                            TqBreakPointInfo,
                            unique_ptr<TqBreakPointInfo, default_delete<TqBreakPointInfo>>,
                        >(TqBreakPointInfo::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::BYTECODE_WRAPPER_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_bytecode_wrapper(
                        &mut rt::scoped(make_unique::<
                            TqBytecodeWrapper,
                            unique_ptr<TqBytecodeWrapper, default_delete<TqBytecodeWrapper>>,
                        >(TqBytecodeWrapper::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::CALL_SITE_INFO_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_call_site_info(
                        &mut rt::scoped(make_unique::<
                            TqCallSiteInfo,
                            unique_ptr<TqCallSiteInfo, default_delete<TqCallSiteInfo>>,
                        >(TqCallSiteInfo::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::CLASS_BOILERPLATE_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_class_boilerplate(
                        &mut rt::scoped(make_unique::<
                            TqClassBoilerplate,
                            unique_ptr<TqClassBoilerplate, default_delete<TqClassBoilerplate>>,
                        >(TqClassBoilerplate::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_debug_script_scope_info(
                        &mut rt::scoped(make_unique::<
                            TqDebugScriptScopeInfo,
                            unique_ptr<TqDebugScriptScopeInfo, default_delete<TqDebugScriptScopeInfo>>,
                        >(TqDebugScriptScopeInfo::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::ENUM_CACHE_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_enum_cache(
                        &mut rt::scoped(
                            make_unique::<TqEnumCache, unique_ptr<TqEnumCache, default_delete<TqEnumCache>>>(
                                TqEnumCache::new(address),
                            ),
                        )
                        .0,
                    ),
                )
            };
        }
        instance_types::ERROR_STACK_DATA_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_error_stack_data(
                        &mut rt::scoped(make_unique::<
                            TqErrorStackData,
                            unique_ptr<TqErrorStackData, default_delete<TqErrorStackData>>,
                        >(TqErrorStackData::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::FEEDBACK_CELL_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_feedback_cell(
                        &mut rt::scoped(make_unique::<
                            TqFeedbackCell,
                            unique_ptr<TqFeedbackCell, default_delete<TqFeedbackCell>>,
                        >(TqFeedbackCell::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_for_in_enumerator_holder(
                        &mut rt::scoped(make_unique::<
                            TqForInEnumeratorHolder,
                            unique_ptr<TqForInEnumeratorHolder, default_delete<TqForInEnumeratorHolder>>,
                        >(TqForInEnumeratorHolder::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_function_template_rare_data(
                        &mut rt::scoped(make_unique::<
                            TqFunctionTemplateRareData,
                            unique_ptr<TqFunctionTemplateRareData, default_delete<TqFunctionTemplateRareData>>,
                        >(TqFunctionTemplateRareData::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::MODULE_REQUEST_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_module_request(
                        &mut rt::scoped(make_unique::<
                            TqModuleRequest,
                            unique_ptr<TqModuleRequest, default_delete<TqModuleRequest>>,
                        >(TqModuleRequest::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::PROMISE_CAPABILITY_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_promise_capability(
                        &mut rt::scoped(make_unique::<
                            TqPromiseCapability,
                            unique_ptr<TqPromiseCapability, default_delete<TqPromiseCapability>>,
                        >(TqPromiseCapability::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::PROMISE_REACTION_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_promise_reaction(
                        &mut rt::scoped(make_unique::<
                            TqPromiseReaction,
                            unique_ptr<TqPromiseReaction, default_delete<TqPromiseReaction>>,
                        >(TqPromiseReaction::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_property_descriptor_object(
                        &mut rt::scoped(make_unique::<
                            TqPropertyDescriptorObject,
                            unique_ptr<TqPropertyDescriptorObject, default_delete<TqPropertyDescriptorObject>>,
                        >(TqPropertyDescriptorObject::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::PROTOTYPE_INFO_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_prototype_info(
                        &mut rt::scoped(make_unique::<
                            TqPrototypeInfo,
                            unique_ptr<TqPrototypeInfo, default_delete<TqPrototypeInfo>>,
                        >(TqPrototypeInfo::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_prototype_shared_closure_info(
                        &mut rt::scoped(make_unique::<
                            TqPrototypeSharedClosureInfo,
                            unique_ptr<TqPrototypeSharedClosureInfo, default_delete<TqPrototypeSharedClosureInfo>>,
                        >(TqPrototypeSharedClosureInfo::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_regexp_boilerplate_description(
                        &mut rt::scoped(make_unique::<
                            TqRegExpBoilerplateDescription,
                            unique_ptr<TqRegExpBoilerplateDescription, default_delete<TqRegExpBoilerplateDescription>>,
                        >(TqRegExpBoilerplateDescription::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::REG_EXP_DATA_WRAPPER_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_regexp_data_wrapper(
                        &mut rt::scoped(make_unique::<
                            TqRegExpDataWrapper,
                            unique_ptr<TqRegExpDataWrapper, default_delete<TqRegExpDataWrapper>>,
                        >(TqRegExpDataWrapper::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::SCRIPT_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_script(
                        &mut rt::scoped(make_unique::<TqScript, unique_ptr<TqScript, default_delete<TqScript>>>(
                            TqScript::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::SCRIPT_OR_MODULE_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_script_or_module(
                        &mut rt::scoped(make_unique::<
                            TqScriptOrModule,
                            unique_ptr<TqScriptOrModule, default_delete<TqScriptOrModule>>,
                        >(TqScriptOrModule::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_source_text_module_info_entry(
                        &mut rt::scoped(make_unique::<
                            TqSourceTextModuleInfoEntry,
                            unique_ptr<TqSourceTextModuleInfoEntry, default_delete<TqSourceTextModuleInfoEntry>>,
                        >(TqSourceTextModuleInfoEntry::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::STACK_FRAME_INFO_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_stack_frame_info(
                        &mut rt::scoped(make_unique::<
                            TqStackFrameInfo,
                            unique_ptr<TqStackFrameInfo, default_delete<TqStackFrameInfo>>,
                        >(TqStackFrameInfo::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::STACK_TRACE_INFO_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_stack_trace_info(
                        &mut rt::scoped(make_unique::<
                            TqStackTraceInfo,
                            unique_ptr<TqStackTraceInfo, default_delete<TqStackTraceInfo>>,
                        >(TqStackTraceInfo::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_template_object_description(
                        &mut rt::scoped(make_unique::<
                            TqTemplateObjectDescription,
                            unique_ptr<TqTemplateObjectDescription, default_delete<TqTemplateObjectDescription>>,
                        >(TqTemplateObjectDescription::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::WASM_EXCEPTION_TAG_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_exception_tag(
                        &mut rt::scoped(make_unique::<
                            TqWasmExceptionTag,
                            unique_ptr<TqWasmExceptionTag, default_delete<TqWasmExceptionTag>>,
                        >(TqWasmExceptionTag::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE => {
            *ret = {
                TypedObject::new(type_source, unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_uncompiled_data_with_preparse_data_and_job(&mut rt::scoped(make_unique::<TqUncompiledDataWithPreparseDataAndJob, unique_ptr<TqUncompiledDataWithPreparseDataAndJob, default_delete<TqUncompiledDataWithPreparseDataAndJob>>>(TqUncompiledDataWithPreparseDataAndJob::new(address))).0))
            };
        }
        instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE => {
            *ret = {
                TypedObject::new(type_source, unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_uncompiled_data_without_preparse_data_with_job(&mut rt::scoped(make_unique::<TqUncompiledDataWithoutPreparseDataWithJob, unique_ptr<TqUncompiledDataWithoutPreparseDataWithJob, default_delete<TqUncompiledDataWithoutPreparseDataWithJob>>>(TqUncompiledDataWithoutPreparseDataWithJob::new(address))).0))
            };
        }
        instance_types::ATOM_REG_EXP_DATA_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_atom_regexp_data(
                        &mut rt::scoped(make_unique::<
                            TqAtomRegExpData,
                            unique_ptr<TqAtomRegExpData, default_delete<TqAtomRegExpData>>,
                        >(TqAtomRegExpData::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::IR_REG_EXP_DATA_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_ir_regexp_data(
                        &mut rt::scoped(make_unique::<
                            TqIrRegExpData,
                            unique_ptr<TqIrRegExpData, default_delete<TqIrRegExpData>>,
                        >(TqIrRegExpData::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::WASM_CAPI_FUNCTION_DATA_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_capi_function_data(
                        &mut rt::scoped(make_unique::<
                            TqWasmCapiFunctionData,
                            unique_ptr<TqWasmCapiFunctionData, default_delete<TqWasmCapiFunctionData>>,
                        >(TqWasmCapiFunctionData::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::WASM_EXPORTED_FUNCTION_DATA_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_exported_function_data(
                        &mut rt::scoped(make_unique::<
                            TqWasmExportedFunctionData,
                            unique_ptr<TqWasmExportedFunctionData, default_delete<TqWasmExportedFunctionData>>,
                        >(TqWasmExportedFunctionData::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::BYTECODE_ARRAY_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_bytecode_array(
                        &mut rt::scoped(make_unique::<
                            TqBytecodeArray,
                            unique_ptr<TqBytecodeArray, default_delete<TqBytecodeArray>>,
                        >(TqBytecodeArray::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::DEBUG_INFO_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_debug_info(
                        &mut rt::scoped(
                            make_unique::<TqDebugInfo, unique_ptr<TqDebugInfo, default_delete<TqDebugInfo>>>(
                                TqDebugInfo::new(address),
                            ),
                        )
                        .0,
                    ),
                )
            };
        }
        instance_types::INTERPRETER_DATA_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_interpreter_data(
                        &mut rt::scoped(make_unique::<
                            TqInterpreterData,
                            unique_ptr<TqInterpreterData, default_delete<TqInterpreterData>>,
                        >(TqInterpreterData::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::WASM_INTERNAL_FUNCTION_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_internal_function(
                        &mut rt::scoped(make_unique::<
                            TqWasmInternalFunction,
                            unique_ptr<TqWasmInternalFunction, default_delete<TqWasmInternalFunction>>,
                        >(TqWasmInternalFunction::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::WASM_SUSPENDER_OBJECT_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_suspender_object(
                        &mut rt::scoped(make_unique::<
                            TqWasmSuspenderObject,
                            unique_ptr<TqWasmSuspenderObject, default_delete<TqWasmSuspenderObject>>,
                        >(TqWasmSuspenderObject::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::PROTECTED_FIXED_ARRAY_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_protected_fixed_array(
                        &mut rt::scoped(make_unique::<
                            TqProtectedFixedArray,
                            unique_ptr<TqProtectedFixedArray, default_delete<TqProtectedFixedArray>>,
                        >(TqProtectedFixedArray::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::PROTECTED_WEAK_FIXED_ARRAY_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_protected_weak_fixed_array(
                        &mut rt::scoped(make_unique::<
                            TqProtectedWeakFixedArray,
                            unique_ptr<TqProtectedWeakFixedArray, default_delete<TqProtectedWeakFixedArray>>,
                        >(TqProtectedWeakFixedArray::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::TRUSTED_BYTE_ARRAY_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_trusted_byte_array(
                        &mut rt::scoped(make_unique::<
                            TqTrustedByteArray,
                            unique_ptr<TqTrustedByteArray, default_delete<TqTrustedByteArray>>,
                        >(TqTrustedByteArray::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::TRUSTED_FIXED_ARRAY_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_trusted_fixed_array(
                        &mut rt::scoped(make_unique::<
                            TqTrustedFixedArray,
                            unique_ptr<TqTrustedFixedArray, default_delete<TqTrustedFixedArray>>,
                        >(TqTrustedFixedArray::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::TRUSTED_WEAK_FIXED_ARRAY_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_trusted_weak_fixed_array(
                        &mut rt::scoped(make_unique::<
                            TqTrustedWeakFixedArray,
                            unique_ptr<TqTrustedWeakFixedArray, default_delete<TqTrustedWeakFixedArray>>,
                        >(TqTrustedWeakFixedArray::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::SHARED_FUNCTION_INFO_WRAPPER_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_shared_function_info_wrapper(
                        &mut rt::scoped(make_unique::<
                            TqSharedFunctionInfoWrapper,
                            unique_ptr<TqSharedFunctionInfoWrapper, default_delete<TqSharedFunctionInfoWrapper>>,
                        >(TqSharedFunctionInfoWrapper::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::TRUSTED_FOREIGN_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_trusted_foreign(
                        &mut rt::scoped(make_unique::<
                            TqTrustedForeign,
                            unique_ptr<TqTrustedForeign, default_delete<TqTrustedForeign>>,
                        >(TqTrustedForeign::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::WASM_IMPORT_DATA_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_import_data(
                        &mut rt::scoped(make_unique::<
                            TqWasmImportData,
                            unique_ptr<TqWasmImportData, default_delete<TqWasmImportData>>,
                        >(TqWasmImportData::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::WASM_CUSTOM_MAP_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_custom_map(
                        &mut rt::scoped(make_unique::<
                            TqWasmCustomMap,
                            unique_ptr<TqWasmCustomMap, default_delete<TqWasmCustomMap>>,
                        >(TqWasmCustomMap::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::FOREIGN_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_foreign(
                        &mut rt::scoped(make_unique::<TqForeign, unique_ptr<TqForeign, default_delete<TqForeign>>>(
                            TqForeign::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::BYTE_ARRAY_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_byte_array(
                        &mut rt::scoped(
                            make_unique::<TqByteArray, unique_ptr<TqByteArray, default_delete<TqByteArray>>>(
                                TqByteArray::new(address),
                            ),
                        )
                        .0,
                    ),
                )
            };
        }
        instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_closure_feedback_cell_array(
                        &mut rt::scoped(make_unique::<
                            TqClosureFeedbackCellArray,
                            unique_ptr<TqClosureFeedbackCellArray, default_delete<TqClosureFeedbackCellArray>>,
                        >(TqClosureFeedbackCellArray::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::FIXED_DOUBLE_ARRAY_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_fixed_double_array(
                        &mut rt::scoped(make_unique::<
                            TqFixedDoubleArray,
                            unique_ptr<TqFixedDoubleArray, default_delete<TqFixedDoubleArray>>,
                        >(TqFixedDoubleArray::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_object_boilerplate_description(
                        &mut rt::scoped(make_unique::<
                            TqObjectBoilerplateDescription,
                            unique_ptr<TqObjectBoilerplateDescription, default_delete<TqObjectBoilerplateDescription>>,
                        >(TqObjectBoilerplateDescription::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::REG_EXP_MATCH_INFO_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_regexp_match_info(
                        &mut rt::scoped(make_unique::<
                            TqRegExpMatchInfo,
                            unique_ptr<TqRegExpMatchInfo, default_delete<TqRegExpMatchInfo>>,
                        >(TqRegExpMatchInfo::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_sloppy_arguments_elements(
                        &mut rt::scoped(make_unique::<
                            TqSloppyArgumentsElements,
                            unique_ptr<TqSloppyArgumentsElements, default_delete<TqSloppyArgumentsElements>>,
                        >(TqSloppyArgumentsElements::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_weak_homomorphic_fixed_array(
                        &mut rt::scoped(make_unique::<
                            TqWeakHomomorphicFixedArray,
                            unique_ptr<TqWeakHomomorphicFixedArray, default_delete<TqWeakHomomorphicFixedArray>>,
                        >(TqWeakHomomorphicFixedArray::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_turboshaft_float64_range_type(
                        &mut rt::scoped(make_unique::<
                            TqTurboshaftFloat64RangeType,
                            unique_ptr<TqTurboshaftFloat64RangeType, default_delete<TqTurboshaftFloat64RangeType>>,
                        >(TqTurboshaftFloat64RangeType::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::TURBOSHAFT_FLOAT64_SET_TYPE_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_turboshaft_float64_set_type(
                        &mut rt::scoped(make_unique::<
                            TqTurboshaftFloat64SetType,
                            unique_ptr<TqTurboshaftFloat64SetType, default_delete<TqTurboshaftFloat64SetType>>,
                        >(TqTurboshaftFloat64SetType::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::TURBOSHAFT_WORD32_RANGE_TYPE_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_turboshaft_word32_range_type(
                        &mut rt::scoped(make_unique::<
                            TqTurboshaftWord32RangeType,
                            unique_ptr<TqTurboshaftWord32RangeType, default_delete<TqTurboshaftWord32RangeType>>,
                        >(TqTurboshaftWord32RangeType::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::TURBOSHAFT_WORD32_SET_TYPE_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_turboshaft_word32_set_type(
                        &mut rt::scoped(make_unique::<
                            TqTurboshaftWord32SetType,
                            unique_ptr<TqTurboshaftWord32SetType, default_delete<TqTurboshaftWord32SetType>>,
                        >(TqTurboshaftWord32SetType::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::TURBOSHAFT_WORD64_RANGE_TYPE_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_turboshaft_word64_range_type(
                        &mut rt::scoped(make_unique::<
                            TqTurboshaftWord64RangeType,
                            unique_ptr<TqTurboshaftWord64RangeType, default_delete<TqTurboshaftWord64RangeType>>,
                        >(TqTurboshaftWord64RangeType::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::TURBOSHAFT_WORD64_SET_TYPE_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_turboshaft_word64_set_type(
                        &mut rt::scoped(make_unique::<
                            TqTurboshaftWord64SetType,
                            unique_ptr<TqTurboshaftWord64SetType, default_delete<TqTurboshaftWord64SetType>>,
                        >(TqTurboshaftWord64SetType::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::TURBOFAN_BITSET_TYPE_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_turbofan_bitset_type(
                        &mut rt::scoped(make_unique::<
                            TqTurbofanBitsetType,
                            unique_ptr<TqTurbofanBitsetType, default_delete<TqTurbofanBitsetType>>,
                        >(TqTurbofanBitsetType::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::TURBOFAN_HEAP_CONSTANT_TYPE_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_turbofan_heap_constant_type(
                        &mut rt::scoped(make_unique::<
                            TqTurbofanHeapConstantType,
                            unique_ptr<TqTurbofanHeapConstantType, default_delete<TqTurbofanHeapConstantType>>,
                        >(TqTurbofanHeapConstantType::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE => {
            *ret = {
                TypedObject::new(type_source, unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_turbofan_other_number_constant_type(&mut rt::scoped(make_unique::<TqTurbofanOtherNumberConstantType, unique_ptr<TqTurbofanOtherNumberConstantType, default_delete<TqTurbofanOtherNumberConstantType>>>(TqTurbofanOtherNumberConstantType::new(address))).0))
            };
        }
        instance_types::TURBOFAN_RANGE_TYPE_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_turbofan_range_type(
                        &mut rt::scoped(make_unique::<
                            TqTurbofanRangeType,
                            unique_ptr<TqTurbofanRangeType, default_delete<TqTurbofanRangeType>>,
                        >(TqTurbofanRangeType::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::TURBOFAN_UNION_TYPE_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_turbofan_union_type(
                        &mut rt::scoped(make_unique::<
                            TqTurbofanUnionType,
                            unique_ptr<TqTurbofanUnionType, default_delete<TqTurbofanUnionType>>,
                        >(TqTurbofanUnionType::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::SMALL_ORDERED_HASH_MAP_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_small_ordered_hash_map(
                        &mut rt::scoped(make_unique::<
                            TqSmallOrderedHashMap,
                            unique_ptr<TqSmallOrderedHashMap, default_delete<TqSmallOrderedHashMap>>,
                        >(TqSmallOrderedHashMap::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::SMALL_ORDERED_HASH_SET_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_small_ordered_hash_set(
                        &mut rt::scoped(make_unique::<
                            TqSmallOrderedHashSet,
                            unique_ptr<TqSmallOrderedHashSet, default_delete<TqSmallOrderedHashSet>>,
                        >(TqSmallOrderedHashSet::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_small_ordered_name_dictionary(
                        &mut rt::scoped(make_unique::<
                            TqSmallOrderedNameDictionary,
                            unique_ptr<TqSmallOrderedNameDictionary, default_delete<TqSmallOrderedNameDictionary>>,
                        >(TqSmallOrderedNameDictionary::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::FUNCTION_TEMPLATE_INFO_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_function_template_info(
                        &mut rt::scoped(make_unique::<
                            TqFunctionTemplateInfo,
                            unique_ptr<TqFunctionTemplateInfo, default_delete<TqFunctionTemplateInfo>>,
                        >(TqFunctionTemplateInfo::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::OBJECT_TEMPLATE_INFO_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_object_template_info(
                        &mut rt::scoped(make_unique::<
                            TqObjectTemplateInfo,
                            unique_ptr<TqObjectTemplateInfo, default_delete<TqObjectTemplateInfo>>,
                        >(TqObjectTemplateInfo::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::DICTIONARY_TEMPLATE_INFO_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_dictionary_template_info(
                        &mut rt::scoped(make_unique::<
                            TqDictionaryTemplateInfo,
                            unique_ptr<TqDictionaryTemplateInfo, default_delete<TqDictionaryTemplateInfo>>,
                        >(TqDictionaryTemplateInfo::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::SOURCE_TEXT_MODULE_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_source_text_module(
                        &mut rt::scoped(make_unique::<
                            TqSourceTextModule,
                            unique_ptr<TqSourceTextModule, default_delete<TqSourceTextModule>>,
                        >(TqSourceTextModule::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::SYNTHETIC_MODULE_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_synthetic_module(
                        &mut rt::scoped(make_unique::<
                            TqSyntheticModule,
                            unique_ptr<TqSyntheticModule, default_delete<TqSyntheticModule>>,
                        >(TqSyntheticModule::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::ACCESSOR_INFO_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_accessor_info(
                        &mut rt::scoped(make_unique::<
                            TqAccessorInfo,
                            unique_ptr<TqAccessorInfo, default_delete<TqAccessorInfo>>,
                        >(TqAccessorInfo::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::ARRAY_LIST_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_array_list(
                        &mut rt::scoped(
                            make_unique::<TqArrayList, unique_ptr<TqArrayList, default_delete<TqArrayList>>>(
                                TqArrayList::new(address),
                            ),
                        )
                        .0,
                    ),
                )
            };
        }
        instance_types::CELL_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_cell(
                        &mut rt::scoped(make_unique::<TqCell, unique_ptr<TqCell, default_delete<TqCell>>>(
                            TqCell::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::CONTEXT_CELL_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_context_cell(
                        &mut rt::scoped(make_unique::<
                            TqContextCell,
                            unique_ptr<TqContextCell, default_delete<TqContextCell>>,
                        >(TqContextCell::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::COVERAGE_INFO_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_coverage_info(
                        &mut rt::scoped(make_unique::<
                            TqCoverageInfo,
                            unique_ptr<TqCoverageInfo, default_delete<TqCoverageInfo>>,
                        >(TqCoverageInfo::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::CPP_GCMANAGED_BASE_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_cpp_gc_managed_base(
                        &mut rt::scoped(make_unique::<
                            TqCppGCManagedBase,
                            unique_ptr<TqCppGCManagedBase, default_delete<TqCppGCManagedBase>>,
                        >(TqCppGCManagedBase::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::CPP_HEAP_EXTERNAL_OBJECT_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_cpp_heap_external_object(
                        &mut rt::scoped(make_unique::<
                            TqCppHeapExternalObject,
                            unique_ptr<TqCppHeapExternalObject, default_delete<TqCppHeapExternalObject>>,
                        >(TqCppHeapExternalObject::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::DESCRIPTOR_ARRAY_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_descriptor_array(
                        &mut rt::scoped(make_unique::<
                            TqDescriptorArray,
                            unique_ptr<TqDescriptorArray, default_delete<TqDescriptorArray>>,
                        >(TqDescriptorArray::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::EMBEDDER_DATA_ARRAY_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_embedder_data_array(
                        &mut rt::scoped(make_unique::<
                            TqEmbedderDataArray,
                            unique_ptr<TqEmbedderDataArray, default_delete<TqEmbedderDataArray>>,
                        >(TqEmbedderDataArray::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::FEEDBACK_METADATA_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_feedback_metadata(
                        &mut rt::scoped(make_unique::<
                            TqFeedbackMetadata,
                            unique_ptr<TqFeedbackMetadata, default_delete<TqFeedbackMetadata>>,
                        >(TqFeedbackMetadata::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::FEEDBACK_VECTOR_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_feedback_vector(
                        &mut rt::scoped(make_unique::<
                            TqFeedbackVector,
                            unique_ptr<TqFeedbackVector, default_delete<TqFeedbackVector>>,
                        >(TqFeedbackVector::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::INTERCEPTOR_INFO_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_interceptor_info(
                        &mut rt::scoped(make_unique::<
                            TqInterceptorInfo,
                            unique_ptr<TqInterceptorInfo, default_delete<TqInterceptorInfo>>,
                        >(TqInterceptorInfo::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::MEGA_DOM_HANDLER_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_mega_dom_handler(
                        &mut rt::scoped(make_unique::<
                            TqMegaDomHandler,
                            unique_ptr<TqMegaDomHandler, default_delete<TqMegaDomHandler>>,
                        >(TqMegaDomHandler::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE => {
            *ret = {
                TypedObject::new(type_source, unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_on_heap_basic_block_profiler_data(&mut rt::scoped(make_unique::<TqOnHeapBasicBlockProfilerData, unique_ptr<TqOnHeapBasicBlockProfilerData, default_delete<TqOnHeapBasicBlockProfilerData>>>(TqOnHeapBasicBlockProfilerData::new(address))).0))
            };
        }
        instance_types::PREPARSE_DATA_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_preparse_data(
                        &mut rt::scoped(make_unique::<
                            TqPreparseData,
                            unique_ptr<TqPreparseData, default_delete<TqPreparseData>>,
                        >(TqPreparseData::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::PROPERTY_ARRAY_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_property_array(
                        &mut rt::scoped(make_unique::<
                            TqPropertyArray,
                            unique_ptr<TqPropertyArray, default_delete<TqPropertyArray>>,
                        >(TqPropertyArray::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::PROPERTY_CELL_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_property_cell(
                        &mut rt::scoped(make_unique::<
                            TqPropertyCell,
                            unique_ptr<TqPropertyCell, default_delete<TqPropertyCell>>,
                        >(TqPropertyCell::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::SCOPE_INFO_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_scope_info(
                        &mut rt::scoped(
                            make_unique::<TqScopeInfo, unique_ptr<TqScopeInfo, default_delete<TqScopeInfo>>>(
                                TqScopeInfo::new(address),
                            ),
                        )
                        .0,
                    ),
                )
            };
        }
        instance_types::SCRIPT_CONTEXT_TABLE_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_script_context_table(
                        &mut rt::scoped(make_unique::<
                            TqScriptContextTable,
                            unique_ptr<TqScriptContextTable, default_delete<TqScriptContextTable>>,
                        >(TqScriptContextTable::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::SHARED_FUNCTION_INFO_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_shared_function_info(
                        &mut rt::scoped(make_unique::<
                            TqSharedFunctionInfo,
                            unique_ptr<TqSharedFunctionInfo, default_delete<TqSharedFunctionInfo>>,
                        >(TqSharedFunctionInfo::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::SORT_STATE_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_sort_state(
                        &mut rt::scoped(
                            make_unique::<TqSortState, unique_ptr<TqSortState, default_delete<TqSortState>>>(
                                TqSortState::new(address),
                            ),
                        )
                        .0,
                    ),
                )
            };
        }
        instance_types::SWISS_NAME_DICTIONARY_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_swiss_name_dictionary(
                        &mut rt::scoped(make_unique::<
                            TqSwissNameDictionary,
                            unique_ptr<TqSwissNameDictionary, default_delete<TqSwissNameDictionary>>,
                        >(TqSwissNameDictionary::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_uninitialized_heap_number(
                        &mut rt::scoped(make_unique::<
                            TqUninitializedHeapNumber,
                            unique_ptr<TqUninitializedHeapNumber, default_delete<TqUninitializedHeapNumber>>,
                        >(TqUninitializedHeapNumber::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::WASM_CONTINUATION_OBJECT_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_continuation_object(
                        &mut rt::scoped(make_unique::<
                            TqWasmContinuationObject,
                            unique_ptr<TqWasmContinuationObject, default_delete<TqWasmContinuationObject>>,
                        >(TqWasmContinuationObject::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::WASM_FAST_API_CALL_DATA_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_fast_api_call_data(
                        &mut rt::scoped(make_unique::<
                            TqWasmFastApiCallData,
                            unique_ptr<TqWasmFastApiCallData, default_delete<TqWasmFastApiCallData>>,
                        >(TqWasmFastApiCallData::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::WASM_FUNC_REF_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_func_ref(
                        &mut rt::scoped(make_unique::<
                            TqWasmFuncRef,
                            unique_ptr<TqWasmFuncRef, default_delete<TqWasmFuncRef>>,
                        >(TqWasmFuncRef::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::WASM_RESUME_DATA_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_resume_data(
                        &mut rt::scoped(make_unique::<
                            TqWasmResumeData,
                            unique_ptr<TqWasmResumeData, default_delete<TqWasmResumeData>>,
                        >(TqWasmResumeData::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::WASM_STACK_OBJECT_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_stack_object(
                        &mut rt::scoped(make_unique::<
                            TqWasmStackObject,
                            unique_ptr<TqWasmStackObject, default_delete<TqWasmStackObject>>,
                        >(TqWasmStackObject::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::WASM_STRING_VIEW_ITER_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_string_view_iter(
                        &mut rt::scoped(make_unique::<
                            TqWasmStringViewIter,
                            unique_ptr<TqWasmStringViewIter, default_delete<TqWasmStringViewIter>>,
                        >(TqWasmStringViewIter::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::WASM_TYPE_INFO_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_type_info(
                        &mut rt::scoped(make_unique::<
                            TqWasmTypeInfo,
                            unique_ptr<TqWasmTypeInfo, default_delete<TqWasmTypeInfo>>,
                        >(TqWasmTypeInfo::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::WEAK_ARRAY_LIST_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_weak_array_list(
                        &mut rt::scoped(make_unique::<
                            TqWeakArrayList,
                            unique_ptr<TqWeakArrayList, default_delete<TqWeakArrayList>>,
                        >(TqWeakArrayList::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::WEAK_CELL_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_weak_cell(
                        &mut rt::scoped(make_unique::<TqWeakCell, unique_ptr<TqWeakCell, default_delete<TqWeakCell>>>(
                            TqWeakCell::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::WASM_ARRAY_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_array(
                        &mut rt::scoped(
                            make_unique::<TqWasmArray, unique_ptr<TqWasmArray, default_delete<TqWasmArray>>>(
                                TqWasmArray::new(address),
                            ),
                        )
                        .0,
                    ),
                )
            };
        }
        instance_types::WASM_STRUCT_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_struct(
                        &mut rt::scoped(make_unique::<
                            TqWasmStruct,
                            unique_ptr<TqWasmStruct, default_delete<TqWasmStruct>>,
                        >(TqWasmStruct::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_PROXY_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_proxy(
                        &mut rt::scoped(make_unique::<TqJSProxy, unique_ptr<TqJSProxy, default_delete<TqJSProxy>>>(
                            TqJSProxy::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_deferred_module_namespace(
                        &mut rt::scoped(make_unique::<
                            TqJSDeferredModuleNamespace,
                            unique_ptr<TqJSDeferredModuleNamespace, default_delete<TqJSDeferredModuleNamespace>>,
                        >(TqJSDeferredModuleNamespace::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_GLOBAL_OBJECT_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_global_object(
                        &mut rt::scoped(make_unique::<
                            TqJSGlobalObject,
                            unique_ptr<TqJSGlobalObject, default_delete<TqJSGlobalObject>>,
                        >(TqJSGlobalObject::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_GLOBAL_PROXY_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_global_proxy(
                        &mut rt::scoped(make_unique::<
                            TqJSGlobalProxy,
                            unique_ptr<TqJSGlobalProxy, default_delete<TqJSGlobalProxy>>,
                        >(TqJSGlobalProxy::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_PRIMITIVE_WRAPPER_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_primitive_wrapper(
                        &mut rt::scoped(make_unique::<
                            TqJSPrimitiveWrapper,
                            unique_ptr<TqJSPrimitiveWrapper, default_delete<TqJSPrimitiveWrapper>>,
                        >(TqJSPrimitiveWrapper::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_DATA_VIEW_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_data_view(
                        &mut rt::scoped(make_unique::<
                            TqJSDataView,
                            unique_ptr<TqJSDataView, default_delete<TqJSDataView>>,
                        >(TqJSDataView::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_rab_gsab_data_view(
                        &mut rt::scoped(make_unique::<
                            TqJSRabGsabDataView,
                            unique_ptr<TqJSRabGsabDataView, default_delete<TqJSRabGsabDataView>>,
                        >(TqJSRabGsabDataView::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_DETACHED_TYPED_ARRAY_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_detached_typed_array(
                        &mut rt::scoped(make_unique::<
                            TqJSDetachedTypedArray,
                            unique_ptr<TqJSDetachedTypedArray, default_delete<TqJSDetachedTypedArray>>,
                        >(TqJSDetachedTypedArray::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_ARRAY_BUFFER_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_array_buffer(
                        &mut rt::scoped(make_unique::<
                            TqJSArrayBuffer,
                            unique_ptr<TqJSArrayBuffer, default_delete<TqJSArrayBuffer>>,
                        >(TqJSArrayBuffer::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_function_without_prototype(
                        &mut rt::scoped(make_unique::<
                            TqJSFunctionWithoutPrototype,
                            unique_ptr<TqJSFunctionWithoutPrototype, default_delete<TqJSFunctionWithoutPrototype>>,
                        >(TqJSFunctionWithoutPrototype::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_BOUND_FUNCTION_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_bound_function(
                        &mut rt::scoped(make_unique::<
                            TqJSBoundFunction,
                            unique_ptr<TqJSBoundFunction, default_delete<TqJSBoundFunction>>,
                        >(TqJSBoundFunction::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_WRAPPED_FUNCTION_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_wrapped_function(
                        &mut rt::scoped(make_unique::<
                            TqJSWrappedFunction,
                            unique_ptr<TqJSWrappedFunction, default_delete<TqJSWrappedFunction>>,
                        >(TqJSWrappedFunction::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_ITERATOR_CONCAT_HELPER_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_iterator_concat_helper(
                        &mut rt::scoped(make_unique::<
                            TqJSIteratorConcatHelper,
                            unique_ptr<TqJSIteratorConcatHelper, default_delete<TqJSIteratorConcatHelper>>,
                        >(TqJSIteratorConcatHelper::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_ITERATOR_DROP_HELPER_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_iterator_drop_helper(
                        &mut rt::scoped(make_unique::<
                            TqJSIteratorDropHelper,
                            unique_ptr<TqJSIteratorDropHelper, default_delete<TqJSIteratorDropHelper>>,
                        >(TqJSIteratorDropHelper::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_ITERATOR_FILTER_HELPER_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_iterator_filter_helper(
                        &mut rt::scoped(make_unique::<
                            TqJSIteratorFilterHelper,
                            unique_ptr<TqJSIteratorFilterHelper, default_delete<TqJSIteratorFilterHelper>>,
                        >(TqJSIteratorFilterHelper::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_ITERATOR_FLAT_MAP_HELPER_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_iterator_flat_map_helper(
                        &mut rt::scoped(make_unique::<
                            TqJSIteratorFlatMapHelper,
                            unique_ptr<TqJSIteratorFlatMapHelper, default_delete<TqJSIteratorFlatMapHelper>>,
                        >(TqJSIteratorFlatMapHelper::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_ITERATOR_MAP_HELPER_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_iterator_map_helper(
                        &mut rt::scoped(make_unique::<
                            TqJSIteratorMapHelper,
                            unique_ptr<TqJSIteratorMapHelper, default_delete<TqJSIteratorMapHelper>>,
                        >(TqJSIteratorMapHelper::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_ITERATOR_TAKE_HELPER_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_iterator_take_helper(
                        &mut rt::scoped(make_unique::<
                            TqJSIteratorTakeHelper,
                            unique_ptr<TqJSIteratorTakeHelper, default_delete<TqJSIteratorTakeHelper>>,
                        >(TqJSIteratorTakeHelper::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_ITERATOR_ZIP_KEYED_HELPER_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_iterator_zip_keyed_helper(
                        &mut rt::scoped(make_unique::<
                            TqJSIteratorZipKeyedHelper,
                            unique_ptr<TqJSIteratorZipKeyedHelper, default_delete<TqJSIteratorZipKeyedHelper>>,
                        >(TqJSIteratorZipKeyedHelper::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_ASYNC_DISPOSABLE_STACK_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_async_disposable_stack(
                        &mut rt::scoped(make_unique::<
                            TqJSAsyncDisposableStack,
                            unique_ptr<TqJSAsyncDisposableStack, default_delete<TqJSAsyncDisposableStack>>,
                        >(TqJSAsyncDisposableStack::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_SYNC_DISPOSABLE_STACK_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_sync_disposable_stack(
                        &mut rt::scoped(make_unique::<
                            TqJSSyncDisposableStack,
                            unique_ptr<TqJSSyncDisposableStack, default_delete<TqJSSyncDisposableStack>>,
                        >(TqJSSyncDisposableStack::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_async_function_object(
                        &mut rt::scoped(make_unique::<
                            TqJSAsyncFunctionObject,
                            unique_ptr<TqJSAsyncFunctionObject, default_delete<TqJSAsyncFunctionObject>>,
                        >(TqJSAsyncFunctionObject::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_async_generator_object(
                        &mut rt::scoped(make_unique::<
                            TqJSAsyncGeneratorObject,
                            unique_ptr<TqJSAsyncGeneratorObject, default_delete<TqJSAsyncGeneratorObject>>,
                        >(TqJSAsyncGeneratorObject::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_MAP_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_map(
                        &mut rt::scoped(make_unique::<TqJSMap, unique_ptr<TqJSMap, default_delete<TqJSMap>>>(
                            TqJSMap::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_SET_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_set(
                        &mut rt::scoped(make_unique::<TqJSSet, unique_ptr<TqJSSet, default_delete<TqJSSet>>>(
                            TqJSSet::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_PROMISE_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_promise(
                        &mut rt::scoped(
                            make_unique::<TqJSPromise, unique_ptr<TqJSPromise, default_delete<TqJSPromise>>>(
                                TqJSPromise::new(address),
                            ),
                        )
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_WEAK_MAP_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_weak_map(
                        &mut rt::scoped(
                            make_unique::<TqJSWeakMap, unique_ptr<TqJSWeakMap, default_delete<TqJSWeakMap>>>(
                                TqJSWeakMap::new(address),
                            ),
                        )
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_WEAK_SET_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_weak_set(
                        &mut rt::scoped(
                            make_unique::<TqJSWeakSet, unique_ptr<TqJSWeakSet, default_delete<TqJSWeakSet>>>(
                                TqJSWeakSet::new(address),
                            ),
                        )
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_ARGUMENTS_OBJECT_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_arguments_object(
                        &mut rt::scoped(make_unique::<
                            TqJSArgumentsObject,
                            unique_ptr<TqJSArgumentsObject, default_delete<TqJSArgumentsObject>>,
                        >(TqJSArgumentsObject::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_ARRAY_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_array(
                        &mut rt::scoped(make_unique::<TqJSArray, unique_ptr<TqJSArray, default_delete<TqJSArray>>>(
                            TqJSArray::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_ARRAY_ITERATOR_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_array_iterator(
                        &mut rt::scoped(make_unique::<
                            TqJSArrayIterator,
                            unique_ptr<TqJSArrayIterator, default_delete<TqJSArrayIterator>>,
                        >(TqJSArrayIterator::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_async_from_sync_iterator(
                        &mut rt::scoped(make_unique::<
                            TqJSAsyncFromSyncIterator,
                            unique_ptr<TqJSAsyncFromSyncIterator, default_delete<TqJSAsyncFromSyncIterator>>,
                        >(TqJSAsyncFromSyncIterator::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_COLLATOR_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_collator(
                        &mut rt::scoped(make_unique::<
                            TqJSCollator,
                            unique_ptr<TqJSCollator, default_delete<TqJSCollator>>,
                        >(TqJSCollator::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_DATE_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_date(
                        &mut rt::scoped(make_unique::<TqJSDate, unique_ptr<TqJSDate, default_delete<TqJSDate>>>(
                            TqJSDate::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_DATE_TIME_FORMAT_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_date_time_format(
                        &mut rt::scoped(make_unique::<
                            TqJSDateTimeFormat,
                            unique_ptr<TqJSDateTimeFormat, default_delete<TqJSDateTimeFormat>>,
                        >(TqJSDateTimeFormat::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_DISPLAY_NAMES_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_display_names(
                        &mut rt::scoped(make_unique::<
                            TqJSDisplayNames,
                            unique_ptr<TqJSDisplayNames, default_delete<TqJSDisplayNames>>,
                        >(TqJSDisplayNames::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_DURATION_FORMAT_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_duration_format(
                        &mut rt::scoped(make_unique::<
                            TqJSDurationFormat,
                            unique_ptr<TqJSDurationFormat, default_delete<TqJSDurationFormat>>,
                        >(TqJSDurationFormat::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_EXTERNAL_OBJECT_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_external_object(
                        &mut rt::scoped(make_unique::<
                            TqJSExternalObject,
                            unique_ptr<TqJSExternalObject, default_delete<TqJSExternalObject>>,
                        >(TqJSExternalObject::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_FINALIZATION_REGISTRY_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_finalization_registry(
                        &mut rt::scoped(make_unique::<
                            TqJSFinalizationRegistry,
                            unique_ptr<TqJSFinalizationRegistry, default_delete<TqJSFinalizationRegistry>>,
                        >(TqJSFinalizationRegistry::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_LIST_FORMAT_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_list_format(
                        &mut rt::scoped(make_unique::<
                            TqJSListFormat,
                            unique_ptr<TqJSListFormat, default_delete<TqJSListFormat>>,
                        >(TqJSListFormat::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_LOCALE_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_locale(
                        &mut rt::scoped(make_unique::<TqJSLocale, unique_ptr<TqJSLocale, default_delete<TqJSLocale>>>(
                            TqJSLocale::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_MESSAGE_OBJECT_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_message_object(
                        &mut rt::scoped(make_unique::<
                            TqJSMessageObject,
                            unique_ptr<TqJSMessageObject, default_delete<TqJSMessageObject>>,
                        >(TqJSMessageObject::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_NUMBER_FORMAT_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_number_format(
                        &mut rt::scoped(make_unique::<
                            TqJSNumberFormat,
                            unique_ptr<TqJSNumberFormat, default_delete<TqJSNumberFormat>>,
                        >(TqJSNumberFormat::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_PLURAL_RULES_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_plural_rules(
                        &mut rt::scoped(make_unique::<
                            TqJSPluralRules,
                            unique_ptr<TqJSPluralRules, default_delete<TqJSPluralRules>>,
                        >(TqJSPluralRules::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_RAW_JSON_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_raw_json(
                        &mut rt::scoped(
                            make_unique::<TqJSRawJson, unique_ptr<TqJSRawJson, default_delete<TqJSRawJson>>>(
                                TqJSRawJson::new(address),
                            ),
                        )
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_REG_EXP_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_regexp(
                        &mut rt::scoped(make_unique::<TqJSRegExp, unique_ptr<TqJSRegExp, default_delete<TqJSRegExp>>>(
                            TqJSRegExp::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_REG_EXP_STRING_ITERATOR_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_regexp_string_iterator(
                        &mut rt::scoped(make_unique::<
                            TqJSRegExpStringIterator,
                            unique_ptr<TqJSRegExpStringIterator, default_delete<TqJSRegExpStringIterator>>,
                        >(TqJSRegExpStringIterator::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_RELATIVE_TIME_FORMAT_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_relative_time_format(
                        &mut rt::scoped(make_unique::<
                            TqJSRelativeTimeFormat,
                            unique_ptr<TqJSRelativeTimeFormat, default_delete<TqJSRelativeTimeFormat>>,
                        >(TqJSRelativeTimeFormat::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_SEGMENT_ITERATOR_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_segment_iterator(
                        &mut rt::scoped(make_unique::<
                            TqJSSegmentIterator,
                            unique_ptr<TqJSSegmentIterator, default_delete<TqJSSegmentIterator>>,
                        >(TqJSSegmentIterator::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_SEGMENTER_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_segmenter(
                        &mut rt::scoped(make_unique::<
                            TqJSSegmenter,
                            unique_ptr<TqJSSegmenter, default_delete<TqJSSegmenter>>,
                        >(TqJSSegmenter::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_SEGMENTS_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_segments(
                        &mut rt::scoped(make_unique::<
                            TqJSSegments,
                            unique_ptr<TqJSSegments, default_delete<TqJSSegments>>,
                        >(TqJSSegments::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_SHADOW_REALM_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_shadow_realm(
                        &mut rt::scoped(make_unique::<
                            TqJSShadowRealm,
                            unique_ptr<TqJSShadowRealm, default_delete<TqJSShadowRealm>>,
                        >(TqJSShadowRealm::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_STRING_ITERATOR_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_string_iterator(
                        &mut rt::scoped(make_unique::<
                            TqJSStringIterator,
                            unique_ptr<TqJSStringIterator, default_delete<TqJSStringIterator>>,
                        >(TqJSStringIterator::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_TEMPORAL_DURATION_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_temporal_duration(
                        &mut rt::scoped(make_unique::<
                            TqJSTemporalDuration,
                            unique_ptr<TqJSTemporalDuration, default_delete<TqJSTemporalDuration>>,
                        >(TqJSTemporalDuration::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_TEMPORAL_INSTANT_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_temporal_instant(
                        &mut rt::scoped(make_unique::<
                            TqJSTemporalInstant,
                            unique_ptr<TqJSTemporalInstant, default_delete<TqJSTemporalInstant>>,
                        >(TqJSTemporalInstant::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_TEMPORAL_PLAIN_DATE_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_temporal_plain_date(
                        &mut rt::scoped(make_unique::<
                            TqJSTemporalPlainDate,
                            unique_ptr<TqJSTemporalPlainDate, default_delete<TqJSTemporalPlainDate>>,
                        >(TqJSTemporalPlainDate::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_TEMPORAL_PLAIN_DATE_TIME_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_temporal_plain_date_time(
                        &mut rt::scoped(make_unique::<
                            TqJSTemporalPlainDateTime,
                            unique_ptr<TqJSTemporalPlainDateTime, default_delete<TqJSTemporalPlainDateTime>>,
                        >(TqJSTemporalPlainDateTime::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_temporal_plain_month_day(
                        &mut rt::scoped(make_unique::<
                            TqJSTemporalPlainMonthDay,
                            unique_ptr<TqJSTemporalPlainMonthDay, default_delete<TqJSTemporalPlainMonthDay>>,
                        >(TqJSTemporalPlainMonthDay::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_TEMPORAL_PLAIN_TIME_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_temporal_plain_time(
                        &mut rt::scoped(make_unique::<
                            TqJSTemporalPlainTime,
                            unique_ptr<TqJSTemporalPlainTime, default_delete<TqJSTemporalPlainTime>>,
                        >(TqJSTemporalPlainTime::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_temporal_plain_year_month(
                        &mut rt::scoped(make_unique::<
                            TqJSTemporalPlainYearMonth,
                            unique_ptr<TqJSTemporalPlainYearMonth, default_delete<TqJSTemporalPlainYearMonth>>,
                        >(TqJSTemporalPlainYearMonth::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_TEMPORAL_ZONED_DATE_TIME_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_temporal_zoned_date_time(
                        &mut rt::scoped(make_unique::<
                            TqJSTemporalZonedDateTime,
                            unique_ptr<TqJSTemporalZonedDateTime, default_delete<TqJSTemporalZonedDateTime>>,
                        >(TqJSTemporalZonedDateTime::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_V8_BREAK_ITERATOR_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_jsv8_break_iterator(
                        &mut rt::scoped(make_unique::<
                            TqJSV8BreakIterator,
                            unique_ptr<TqJSV8BreakIterator, default_delete<TqJSV8BreakIterator>>,
                        >(TqJSV8BreakIterator::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_VALID_ITERATOR_WRAPPER_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_valid_iterator_wrapper(
                        &mut rt::scoped(make_unique::<
                            TqJSValidIteratorWrapper,
                            unique_ptr<TqJSValidIteratorWrapper, default_delete<TqJSValidIteratorWrapper>>,
                        >(TqJSValidIteratorWrapper::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_WEAK_REF_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_weak_ref(
                        &mut rt::scoped(
                            make_unique::<TqJSWeakRef, unique_ptr<TqJSWeakRef, default_delete<TqJSWeakRef>>>(
                                TqJSWeakRef::new(address),
                            ),
                        )
                        .0,
                    ),
                )
            };
        }
        instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_custom_map_wrapper(
                        &mut rt::scoped(make_unique::<
                            TqWasmCustomMapWrapper,
                            unique_ptr<TqWasmCustomMapWrapper, default_delete<TqWasmCustomMapWrapper>>,
                        >(TqWasmCustomMapWrapper::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::WASM_GLOBAL_OBJECT_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_global_object(
                        &mut rt::scoped(make_unique::<
                            TqWasmGlobalObject,
                            unique_ptr<TqWasmGlobalObject, default_delete<TqWasmGlobalObject>>,
                        >(TqWasmGlobalObject::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::WASM_INSTANCE_OBJECT_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_instance_object(
                        &mut rt::scoped(make_unique::<
                            TqWasmInstanceObject,
                            unique_ptr<TqWasmInstanceObject, default_delete<TqWasmInstanceObject>>,
                        >(TqWasmInstanceObject::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::WASM_MEMORY_OBJECT_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_memory_object(
                        &mut rt::scoped(make_unique::<
                            TqWasmMemoryObject,
                            unique_ptr<TqWasmMemoryObject, default_delete<TqWasmMemoryObject>>,
                        >(TqWasmMemoryObject::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::WASM_MODULE_OBJECT_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_module_object(
                        &mut rt::scoped(make_unique::<
                            TqWasmModuleObject,
                            unique_ptr<TqWasmModuleObject, default_delete<TqWasmModuleObject>>,
                        >(TqWasmModuleObject::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::WASM_SUSPENDING_OBJECT_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_suspending_object(
                        &mut rt::scoped(make_unique::<
                            TqWasmSuspendingObject,
                            unique_ptr<TqWasmSuspendingObject, default_delete<TqWasmSuspendingObject>>,
                        >(TqWasmSuspendingObject::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::WASM_TABLE_OBJECT_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_table_object(
                        &mut rt::scoped(make_unique::<
                            TqWasmTableObject,
                            unique_ptr<TqWasmTableObject, default_delete<TqWasmTableObject>>,
                        >(TqWasmTableObject::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::WASM_TAG_OBJECT_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_tag_object(
                        &mut rt::scoped(make_unique::<
                            TqWasmTagObject,
                            unique_ptr<TqWasmTagObject, default_delete<TqWasmTagObject>>,
                        >(TqWasmTagObject::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE => {
            *ret = {
                TypedObject::new(type_source, unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_uncompiled_data_with_preparse_data(&mut rt::scoped(make_unique::<TqUncompiledDataWithPreparseData, unique_ptr<TqUncompiledDataWithPreparseData, default_delete<TqUncompiledDataWithPreparseData>>>(TqUncompiledDataWithPreparseData::new(address))).0))
            };
        }
        instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE => {
            *ret = {
                TypedObject::new(type_source, unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_uncompiled_data_without_preparse_data(&mut rt::scoped(make_unique::<TqUncompiledDataWithoutPreparseData, unique_ptr<TqUncompiledDataWithoutPreparseData, default_delete<TqUncompiledDataWithoutPreparseData>>>(TqUncompiledDataWithoutPreparseData::new(address))).0))
            };
        }
        instance_types::REG_EXP_DATA_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_regexp_data(
                        &mut rt::scoped(make_unique::<
                            TqRegExpData,
                            unique_ptr<TqRegExpData, default_delete<TqRegExpData>>,
                        >(TqRegExpData::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::WASM_FUNCTION_DATA_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_function_data(
                        &mut rt::scoped(make_unique::<
                            TqWasmFunctionData,
                            unique_ptr<TqWasmFunctionData, default_delete<TqWasmFunctionData>>,
                        >(TqWasmFunctionData::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::MAP_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_map(
                        &mut rt::scoped(make_unique::<TqMap, unique_ptr<TqMap, default_delete<TqMap>>>(TqMap::new(
                            address,
                        )))
                        .0,
                    ),
                )
            };
        }
        instance_types::FIXED_ARRAY_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_fixed_array(
                        &mut rt::scoped(make_unique::<
                            TqFixedArray,
                            unique_ptr<TqFixedArray, default_delete<TqFixedArray>>,
                        >(TqFixedArray::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::WEAK_FIXED_ARRAY_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_weak_fixed_array(
                        &mut rt::scoped(make_unique::<
                            TqWeakFixedArray,
                            unique_ptr<TqWeakFixedArray, default_delete<TqWeakFixedArray>>,
                        >(TqWeakFixedArray::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_OBJECT_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_object(
                        &mut rt::scoped(make_unique::<TqJSObject, unique_ptr<TqJSObject, default_delete<TqJSObject>>>(
                            TqJSObject::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_MODULE_NAMESPACE_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_module_namespace(
                        &mut rt::scoped(make_unique::<
                            TqJSModuleNamespace,
                            unique_ptr<TqJSModuleNamespace, default_delete<TqJSModuleNamespace>>,
                        >(TqJSModuleNamespace::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_TYPED_ARRAY_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_typed_array(
                        &mut rt::scoped(make_unique::<
                            TqJSTypedArray,
                            unique_ptr<TqJSTypedArray, default_delete<TqJSTypedArray>>,
                        >(TqJSTypedArray::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_FUNCTION_WITH_PROTOTYPE_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_function_with_prototype(
                        &mut rt::scoped(make_unique::<
                            TqJSFunctionWithPrototype,
                            unique_ptr<TqJSFunctionWithPrototype, default_delete<TqJSFunctionWithPrototype>>,
                        >(TqJSFunctionWithPrototype::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_ITERATOR_ZIP_HELPER_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_iterator_zip_helper(
                        &mut rt::scoped(make_unique::<
                            TqJSIteratorZipHelper,
                            unique_ptr<TqJSIteratorZipHelper, default_delete<TqJSIteratorZipHelper>>,
                        >(TqJSIteratorZipHelper::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_DISPOSABLE_STACK_BASE_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_disposable_stack_base(
                        &mut rt::scoped(make_unique::<
                            TqJSDisposableStackBase,
                            unique_ptr<TqJSDisposableStackBase, default_delete<TqJSDisposableStackBase>>,
                        >(TqJSDisposableStackBase::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_GENERATOR_OBJECT_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_generator_object(
                        &mut rt::scoped(make_unique::<
                            TqJSGeneratorObject,
                            unique_ptr<TqJSGeneratorObject, default_delete<TqJSGeneratorObject>>,
                        >(TqJSGeneratorObject::new(address)))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE => {
            *ret = {
                TypedObject::new(
                    type_source,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_object_with_embedder_slots(
                        &mut rt::scoped(make_unique::<
                            TqJSObjectWithEmbedderSlots,
                            unique_ptr<TqJSObjectWithEmbedderSlots, default_delete<TqJSObjectWithEmbedderSlots>>,
                        >(TqJSObjectWithEmbedderSlots::new(address)))
                        .0,
                    ),
                )
            };
        }
        _ => {
            // Special case: concrete subtypes of String are not included in the
            // main instance type list because they use the low bits of the instance
            // type enum as flags.
            if type_ <= LAST_STRING_TYPE {
                get_typed_object_for_string(ret, address, type_, type_source);
                return;
            }
            if type_ >= instance_types::FIRST_STRING_TYPE && type_ <= LAST_STRING_TYPE {
                *ret = {
                    TypedObject::new(
                        type_source,
                        unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_string(
                            &mut rt::scoped(make_unique::<TqString, unique_ptr<TqString, default_delete<TqString>>>(
                                TqString::new(address),
                            ))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_NAME_TYPE && type_ <= instance_types::LAST_NAME_TYPE {
                *ret = {
                    TypedObject::new(
                        type_source,
                        unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_name(
                            &mut rt::scoped(make_unique::<TqName, unique_ptr<TqName, default_delete<TqName>>>(
                                TqName::new(address),
                            ))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_PRIMITIVE_HEAP_OBJECT_TYPE
                && type_ <= instance_types::LAST_PRIMITIVE_HEAP_OBJECT_TYPE
            {
                *ret = {
                    TypedObject::new(
                        type_source,
                        unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_primitive_heap_object(
                            &mut rt::scoped(make_unique::<
                                TqPrimitiveHeapObject,
                                unique_ptr<TqPrimitiveHeapObject, default_delete<TqPrimitiveHeapObject>>,
                            >(TqPrimitiveHeapObject::new(address)))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_PROMISE_REACTION_JOB_TASK_TYPE
                && type_ <= instance_types::LAST_PROMISE_REACTION_JOB_TASK_TYPE
            {
                *ret = {
                    TypedObject::new(
                        type_source,
                        unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_promise_reaction_job_task(
                            &mut rt::scoped(make_unique::<
                                TqPromiseReactionJobTask,
                                unique_ptr<TqPromiseReactionJobTask, default_delete<TqPromiseReactionJobTask>>,
                            >(TqPromiseReactionJobTask::new(address)))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_MICROTASK_TYPE && type_ <= instance_types::LAST_MICROTASK_TYPE {
                *ret = {
                    TypedObject::new(
                        type_source,
                        unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_microtask(
                            &mut rt::scoped(make_unique::<
                                TqMicrotask,
                                unique_ptr<TqMicrotask, default_delete<TqMicrotask>>,
                            >(TqMicrotask::new(address)))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_DATA_HANDLER_TYPE && type_ <= instance_types::LAST_DATA_HANDLER_TYPE {
                *ret = {
                    TypedObject::new(
                        type_source,
                        unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_data_handler(
                            &mut rt::scoped(make_unique::<
                                TqDataHandler,
                                unique_ptr<TqDataHandler, default_delete<TqDataHandler>>,
                            >(TqDataHandler::new(address)))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_STRUCT_TYPE && type_ <= instance_types::LAST_STRUCT_TYPE {
                *ret = {
                    TypedObject::new(
                        type_source,
                        unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_struct(
                            &mut rt::scoped(make_unique::<TqStruct, unique_ptr<TqStruct, default_delete<TqStruct>>>(
                                TqStruct::new(address),
                            ))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE
                && type_ <= instance_types::LAST_UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE
            {
                *ret = {
                    TypedObject::new(type_source, unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_uncompiled_data_with_preparse_data(&mut rt::scoped(make_unique::<TqUncompiledDataWithPreparseData, unique_ptr<TqUncompiledDataWithPreparseData, default_delete<TqUncompiledDataWithPreparseData>>>(TqUncompiledDataWithPreparseData::new(address))).0))
                };
                return;
            }
            if type_ >= instance_types::FIRST_UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE
                && type_ <= instance_types::LAST_UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE
            {
                *ret = {
                    TypedObject::new(type_source, unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_uncompiled_data_without_preparse_data(&mut rt::scoped(make_unique::<TqUncompiledDataWithoutPreparseData, unique_ptr<TqUncompiledDataWithoutPreparseData, default_delete<TqUncompiledDataWithoutPreparseData>>>(TqUncompiledDataWithoutPreparseData::new(address))).0))
                };
                return;
            }
            if type_ >= instance_types::FIRST_UNCOMPILED_DATA_TYPE && type_ <= instance_types::LAST_UNCOMPILED_DATA_TYPE
            {
                *ret = {
                    TypedObject::new(
                        type_source,
                        unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_uncompiled_data(
                            &mut rt::scoped(make_unique::<
                                TqUncompiledData,
                                unique_ptr<TqUncompiledData, default_delete<TqUncompiledData>>,
                            >(TqUncompiledData::new(address)))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_REG_EXP_DATA_TYPE && type_ <= instance_types::LAST_REG_EXP_DATA_TYPE {
                *ret = {
                    TypedObject::new(
                        type_source,
                        unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_regexp_data(
                            &mut rt::scoped(make_unique::<
                                TqRegExpData,
                                unique_ptr<TqRegExpData, default_delete<TqRegExpData>>,
                            >(TqRegExpData::new(address)))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_WASM_FUNCTION_DATA_TYPE
                && type_ <= instance_types::LAST_WASM_FUNCTION_DATA_TYPE
            {
                *ret = {
                    TypedObject::new(
                        type_source,
                        unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_function_data(
                            &mut rt::scoped(make_unique::<
                                TqWasmFunctionData,
                                unique_ptr<TqWasmFunctionData, default_delete<TqWasmFunctionData>>,
                            >(TqWasmFunctionData::new(address)))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_EXPOSED_TRUSTED_OBJECT_TYPE
                && type_ <= instance_types::LAST_EXPOSED_TRUSTED_OBJECT_TYPE
            {
                *ret = {
                    TypedObject::new(
                        type_source,
                        unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_exposed_trusted_object(
                            &mut rt::scoped(make_unique::<
                                TqExposedTrustedObject,
                                unique_ptr<TqExposedTrustedObject, default_delete<TqExposedTrustedObject>>,
                            >(TqExposedTrustedObject::new(address)))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_TRUSTED_FIXED_ARRAY_BASE_TYPE
                && type_ <= instance_types::LAST_TRUSTED_FIXED_ARRAY_BASE_TYPE
            {
                *ret = {
                    TypedObject::new(
                        type_source,
                        unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_trusted_fixed_array_base(
                            &mut rt::scoped(make_unique::<
                                TqTrustedFixedArrayBase,
                                unique_ptr<TqTrustedFixedArrayBase, default_delete<TqTrustedFixedArrayBase>>,
                            >(TqTrustedFixedArrayBase::new(address)))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_TRUSTED_OBJECT_TYPE && type_ <= instance_types::LAST_TRUSTED_OBJECT_TYPE {
                *ret = {
                    TypedObject::new(
                        type_source,
                        unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_trusted_object(
                            &mut rt::scoped(make_unique::<
                                TqTrustedObject,
                                unique_ptr<TqTrustedObject, default_delete<TqTrustedObject>>,
                            >(TqTrustedObject::new(address)))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_MAP_TYPE && type_ <= instance_types::LAST_MAP_TYPE {
                *ret = {
                    TypedObject::new(
                        type_source,
                        unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_map(
                            &mut rt::scoped(make_unique::<TqMap, unique_ptr<TqMap, default_delete<TqMap>>>(
                                TqMap::new(address),
                            ))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_FIXED_ARRAY_TYPE && type_ <= instance_types::LAST_FIXED_ARRAY_TYPE {
                *ret = {
                    TypedObject::new(
                        type_source,
                        unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_fixed_array(
                            &mut rt::scoped(make_unique::<
                                TqFixedArray,
                                unique_ptr<TqFixedArray, default_delete<TqFixedArray>>,
                            >(TqFixedArray::new(address)))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_WEAK_FIXED_ARRAY_TYPE
                && type_ <= instance_types::LAST_WEAK_FIXED_ARRAY_TYPE
            {
                *ret = {
                    TypedObject::new(
                        type_source,
                        unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_weak_fixed_array(
                            &mut rt::scoped(make_unique::<
                                TqWeakFixedArray,
                                unique_ptr<TqWeakFixedArray, default_delete<TqWeakFixedArray>>,
                            >(TqWeakFixedArray::new(address)))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_FIXED_ARRAY_BASE_TYPE
                && type_ <= instance_types::LAST_FIXED_ARRAY_BASE_TYPE
            {
                *ret = {
                    TypedObject::new(
                        type_source,
                        unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_fixed_array_base(
                            &mut rt::scoped(make_unique::<
                                TqFixedArrayBase,
                                unique_ptr<TqFixedArrayBase, default_delete<TqFixedArrayBase>>,
                            >(TqFixedArrayBase::new(address)))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_CONTEXT_TYPE && type_ <= instance_types::LAST_CONTEXT_TYPE {
                *ret = {
                    TypedObject::new(
                        type_source,
                        unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_context(
                            &mut rt::scoped(
                                make_unique::<TqContext, unique_ptr<TqContext, default_delete<TqContext>>>(
                                    TqContext::new(address),
                                ),
                            )
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_TURBOSHAFT_FLOAT64_TYPE_TYPE
                && type_ <= instance_types::LAST_TURBOSHAFT_FLOAT64_TYPE_TYPE
            {
                *ret = {
                    TypedObject::new(
                        type_source,
                        unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_turboshaft_float64_type(
                            &mut rt::scoped(make_unique::<
                                TqTurboshaftFloat64Type,
                                unique_ptr<TqTurboshaftFloat64Type, default_delete<TqTurboshaftFloat64Type>>,
                            >(TqTurboshaftFloat64Type::new(address)))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_TURBOSHAFT_WORD32_TYPE_TYPE
                && type_ <= instance_types::LAST_TURBOSHAFT_WORD32_TYPE_TYPE
            {
                *ret = {
                    TypedObject::new(
                        type_source,
                        unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_turboshaft_word32_type(
                            &mut rt::scoped(make_unique::<
                                TqTurboshaftWord32Type,
                                unique_ptr<TqTurboshaftWord32Type, default_delete<TqTurboshaftWord32Type>>,
                            >(TqTurboshaftWord32Type::new(address)))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_TURBOSHAFT_WORD64_TYPE_TYPE
                && type_ <= instance_types::LAST_TURBOSHAFT_WORD64_TYPE_TYPE
            {
                *ret = {
                    TypedObject::new(
                        type_source,
                        unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_turboshaft_word64_type(
                            &mut rt::scoped(make_unique::<
                                TqTurboshaftWord64Type,
                                unique_ptr<TqTurboshaftWord64Type, default_delete<TqTurboshaftWord64Type>>,
                            >(TqTurboshaftWord64Type::new(address)))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_TURBOSHAFT_TYPE_TYPE && type_ <= instance_types::LAST_TURBOSHAFT_TYPE_TYPE
            {
                *ret = {
                    TypedObject::new(
                        type_source,
                        unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_turboshaft_type(
                            &mut rt::scoped(make_unique::<
                                TqTurboshaftType,
                                unique_ptr<TqTurboshaftType, default_delete<TqTurboshaftType>>,
                            >(TqTurboshaftType::new(address)))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_TURBOFAN_TYPE_TYPE && type_ <= instance_types::LAST_TURBOFAN_TYPE_TYPE {
                *ret = {
                    TypedObject::new(
                        type_source,
                        unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_turbofan_type(
                            &mut rt::scoped(make_unique::<
                                TqTurbofanType,
                                unique_ptr<TqTurbofanType, default_delete<TqTurbofanType>>,
                            >(TqTurbofanType::new(address)))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_SMALL_ORDERED_HASH_TABLE_TYPE
                && type_ <= instance_types::LAST_SMALL_ORDERED_HASH_TABLE_TYPE
            {
                *ret = {
                    TypedObject::new(
                        type_source,
                        unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_small_ordered_hash_table(
                            &mut rt::scoped(make_unique::<
                                TqSmallOrderedHashTable,
                                unique_ptr<TqSmallOrderedHashTable, default_delete<TqSmallOrderedHashTable>>,
                            >(TqSmallOrderedHashTable::new(address)))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_TEMPLATE_INFO_WITH_PROPERTIES_TYPE
                && type_ <= instance_types::LAST_TEMPLATE_INFO_WITH_PROPERTIES_TYPE
            {
                *ret = {
                    TypedObject::new(type_source, unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_template_info_with_properties(&mut rt::scoped(make_unique::<TqTemplateInfoWithProperties, unique_ptr<TqTemplateInfoWithProperties, default_delete<TqTemplateInfoWithProperties>>>(TqTemplateInfoWithProperties::new(address))).0))
                };
                return;
            }
            if type_ >= instance_types::FIRST_TEMPLATE_INFO_TYPE && type_ <= instance_types::LAST_TEMPLATE_INFO_TYPE {
                *ret = {
                    TypedObject::new(
                        type_source,
                        unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_template_info(
                            &mut rt::scoped(make_unique::<
                                TqTemplateInfo,
                                unique_ptr<TqTemplateInfo, default_delete<TqTemplateInfo>>,
                            >(TqTemplateInfo::new(address)))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_MODULE_TYPE && type_ <= instance_types::LAST_MODULE_TYPE {
                *ret = {
                    TypedObject::new(
                        type_source,
                        unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_module(
                            &mut rt::scoped(make_unique::<TqModule, unique_ptr<TqModule, default_delete<TqModule>>>(
                                TqModule::new(address),
                            ))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_WASM_OBJECT_TYPE && type_ <= instance_types::LAST_WASM_OBJECT_TYPE {
                *ret = {
                    TypedObject::new(
                        type_source,
                        unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_wasm_object(
                            &mut rt::scoped(make_unique::<
                                TqWasmObject,
                                unique_ptr<TqWasmObject, default_delete<TqWasmObject>>,
                            >(TqWasmObject::new(address)))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_JS_MODULE_NAMESPACE_TYPE
                && type_ <= instance_types::LAST_JS_MODULE_NAMESPACE_TYPE
            {
                *ret = {
                    TypedObject::new(
                        type_source,
                        unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_module_namespace(
                            &mut rt::scoped(make_unique::<
                                TqJSModuleNamespace,
                                unique_ptr<TqJSModuleNamespace, default_delete<TqJSModuleNamespace>>,
                            >(TqJSModuleNamespace::new(address)))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_JS_SPECIAL_OBJECT_TYPE
                && type_ <= instance_types::LAST_JS_SPECIAL_OBJECT_TYPE
            {
                *ret = {
                    TypedObject::new(
                        type_source,
                        unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_special_object(
                            &mut rt::scoped(make_unique::<
                                TqJSSpecialObject,
                                unique_ptr<TqJSSpecialObject, default_delete<TqJSSpecialObject>>,
                            >(TqJSSpecialObject::new(address)))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_JS_CUSTOM_ELEMENTS_OBJECT_TYPE
                && type_ <= instance_types::LAST_JS_CUSTOM_ELEMENTS_OBJECT_TYPE
            {
                *ret = {
                    TypedObject::new(
                        type_source,
                        unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_custom_elements_object(
                            &mut rt::scoped(make_unique::<
                                TqJSCustomElementsObject,
                                unique_ptr<TqJSCustomElementsObject, default_delete<TqJSCustomElementsObject>>,
                            >(TqJSCustomElementsObject::new(address)))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_JS_DATA_VIEW_OR_RAB_GSAB_DATA_VIEW_TYPE
                && type_ <= instance_types::LAST_JS_DATA_VIEW_OR_RAB_GSAB_DATA_VIEW_TYPE
            {
                *ret = {
                    TypedObject::new(type_source, unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_data_view_or_rab_gsab_data_view(&mut rt::scoped(make_unique::<TqJSDataViewOrRabGsabDataView, unique_ptr<TqJSDataViewOrRabGsabDataView, default_delete<TqJSDataViewOrRabGsabDataView>>>(TqJSDataViewOrRabGsabDataView::new(address))).0))
                };
                return;
            }
            if type_ >= instance_types::FIRST_JS_TYPED_ARRAY_TYPE && type_ <= instance_types::LAST_JS_TYPED_ARRAY_TYPE {
                *ret = {
                    TypedObject::new(
                        type_source,
                        unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_typed_array(
                            &mut rt::scoped(make_unique::<
                                TqJSTypedArray,
                                unique_ptr<TqJSTypedArray, default_delete<TqJSTypedArray>>,
                            >(TqJSTypedArray::new(address)))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_JS_ARRAY_BUFFER_VIEW_TYPE
                && type_ <= instance_types::LAST_JS_ARRAY_BUFFER_VIEW_TYPE
            {
                *ret = {
                    TypedObject::new(
                        type_source,
                        unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_array_buffer_view(
                            &mut rt::scoped(make_unique::<
                                TqJSArrayBufferView,
                                unique_ptr<TqJSArrayBufferView, default_delete<TqJSArrayBufferView>>,
                            >(TqJSArrayBufferView::new(address)))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_JS_APIOBJECT_WITH_EMBEDDER_SLOTS_TYPE
                && type_ <= instance_types::LAST_JS_APIOBJECT_WITH_EMBEDDER_SLOTS_TYPE
            {
                *ret = {
                    TypedObject::new(type_source, unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_jsapi_object_with_embedder_slots(&mut rt::scoped(make_unique::<TqJSAPIObjectWithEmbedderSlots, unique_ptr<TqJSAPIObjectWithEmbedderSlots, default_delete<TqJSAPIObjectWithEmbedderSlots>>>(TqJSAPIObjectWithEmbedderSlots::new(address))).0))
                };
                return;
            }
            if type_ >= instance_types::FIRST_JS_FUNCTION_WITH_PROTOTYPE_TYPE
                && type_ <= instance_types::LAST_JS_FUNCTION_WITH_PROTOTYPE_TYPE
            {
                *ret = {
                    TypedObject::new(
                        type_source,
                        unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_function_with_prototype(
                            &mut rt::scoped(make_unique::<
                                TqJSFunctionWithPrototype,
                                unique_ptr<TqJSFunctionWithPrototype, default_delete<TqJSFunctionWithPrototype>>,
                            >(TqJSFunctionWithPrototype::new(address)))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_JS_FUNCTION_TYPE && type_ <= instance_types::LAST_JS_FUNCTION_TYPE {
                *ret = {
                    TypedObject::new(
                        type_source,
                        unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_function(
                            &mut rt::scoped(make_unique::<
                                TqJSFunction,
                                unique_ptr<TqJSFunction, default_delete<TqJSFunction>>,
                            >(TqJSFunction::new(address)))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_JS_FUNCTION_OR_BOUND_FUNCTION_OR_WRAPPED_FUNCTION_TYPE
                && type_ <= instance_types::LAST_JS_FUNCTION_OR_BOUND_FUNCTION_OR_WRAPPED_FUNCTION_TYPE
            {
                *ret = {
                    TypedObject::new(type_source, unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_function_or_bound_function_or_wrapped_function(&mut rt::scoped(make_unique::<TqJSFunctionOrBoundFunctionOrWrappedFunction, unique_ptr<TqJSFunctionOrBoundFunctionOrWrappedFunction, default_delete<TqJSFunctionOrBoundFunctionOrWrappedFunction>>>(TqJSFunctionOrBoundFunctionOrWrappedFunction::new(address))).0))
                };
                return;
            }
            if type_ >= instance_types::FIRST_JS_ITERATOR_HELPER_SIMPLE_TYPE
                && type_ <= instance_types::LAST_JS_ITERATOR_HELPER_SIMPLE_TYPE
            {
                *ret = {
                    TypedObject::new(
                        type_source,
                        unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_iterator_helper_simple(
                            &mut rt::scoped(make_unique::<
                                TqJSIteratorHelperSimple,
                                unique_ptr<TqJSIteratorHelperSimple, default_delete<TqJSIteratorHelperSimple>>,
                            >(TqJSIteratorHelperSimple::new(address)))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_JS_ITERATOR_ZIP_HELPER_TYPE
                && type_ <= instance_types::LAST_JS_ITERATOR_ZIP_HELPER_TYPE
            {
                *ret = {
                    TypedObject::new(
                        type_source,
                        unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_iterator_zip_helper(
                            &mut rt::scoped(make_unique::<
                                TqJSIteratorZipHelper,
                                unique_ptr<TqJSIteratorZipHelper, default_delete<TqJSIteratorZipHelper>>,
                            >(TqJSIteratorZipHelper::new(address)))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_JS_ITERATOR_HELPER_TYPE
                && type_ <= instance_types::LAST_JS_ITERATOR_HELPER_TYPE
            {
                *ret = {
                    TypedObject::new(
                        type_source,
                        unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_iterator_helper(
                            &mut rt::scoped(make_unique::<
                                TqJSIteratorHelper,
                                unique_ptr<TqJSIteratorHelper, default_delete<TqJSIteratorHelper>>,
                            >(TqJSIteratorHelper::new(address)))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_JS_MAP_ITERATOR_TYPE && type_ <= instance_types::LAST_JS_MAP_ITERATOR_TYPE
            {
                *ret = {
                    TypedObject::new(
                        type_source,
                        unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_map_iterator(
                            &mut rt::scoped(make_unique::<
                                TqJSMapIterator,
                                unique_ptr<TqJSMapIterator, default_delete<TqJSMapIterator>>,
                            >(TqJSMapIterator::new(address)))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_JS_SET_ITERATOR_TYPE && type_ <= instance_types::LAST_JS_SET_ITERATOR_TYPE
            {
                *ret = {
                    TypedObject::new(
                        type_source,
                        unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_set_iterator(
                            &mut rt::scoped(make_unique::<
                                TqJSSetIterator,
                                unique_ptr<TqJSSetIterator, default_delete<TqJSSetIterator>>,
                            >(TqJSSetIterator::new(address)))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_JS_COLLECTION_ITERATOR_TYPE
                && type_ <= instance_types::LAST_JS_COLLECTION_ITERATOR_TYPE
            {
                *ret = {
                    TypedObject::new(
                        type_source,
                        unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_collection_iterator(
                            &mut rt::scoped(make_unique::<
                                TqJSCollectionIterator,
                                unique_ptr<TqJSCollectionIterator, default_delete<TqJSCollectionIterator>>,
                            >(TqJSCollectionIterator::new(address)))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_JS_DISPOSABLE_STACK_BASE_TYPE
                && type_ <= instance_types::LAST_JS_DISPOSABLE_STACK_BASE_TYPE
            {
                *ret = {
                    TypedObject::new(
                        type_source,
                        unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_disposable_stack_base(
                            &mut rt::scoped(make_unique::<
                                TqJSDisposableStackBase,
                                unique_ptr<TqJSDisposableStackBase, default_delete<TqJSDisposableStackBase>>,
                            >(TqJSDisposableStackBase::new(address)))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_JS_GENERATOR_OBJECT_TYPE
                && type_ <= instance_types::LAST_JS_GENERATOR_OBJECT_TYPE
            {
                *ret = {
                    TypedObject::new(
                        type_source,
                        unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_generator_object(
                            &mut rt::scoped(make_unique::<
                                TqJSGeneratorObject,
                                unique_ptr<TqJSGeneratorObject, default_delete<TqJSGeneratorObject>>,
                            >(TqJSGeneratorObject::new(address)))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_JS_COLLECTION_TYPE && type_ <= instance_types::LAST_JS_COLLECTION_TYPE {
                *ret = {
                    TypedObject::new(
                        type_source,
                        unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_collection(
                            &mut rt::scoped(make_unique::<
                                TqJSCollection,
                                unique_ptr<TqJSCollection, default_delete<TqJSCollection>>,
                            >(TqJSCollection::new(address)))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE
                && type_ <= instance_types::LAST_JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE
            {
                *ret = {
                    TypedObject::new(type_source, unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_object_with_embedder_slots(&mut rt::scoped(make_unique::<TqJSObjectWithEmbedderSlots, unique_ptr<TqJSObjectWithEmbedderSlots, default_delete<TqJSObjectWithEmbedderSlots>>>(TqJSObjectWithEmbedderSlots::new(address))).0))
                };
                return;
            }
            if type_ >= instance_types::FIRST_JS_WEAK_COLLECTION_TYPE
                && type_ <= instance_types::LAST_JS_WEAK_COLLECTION_TYPE
            {
                *ret = {
                    TypedObject::new(
                        type_source,
                        unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_weak_collection(
                            &mut rt::scoped(make_unique::<
                                TqJSWeakCollection,
                                unique_ptr<TqJSWeakCollection, default_delete<TqJSWeakCollection>>,
                            >(TqJSWeakCollection::new(address)))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_JS_OBJECT_TYPE && type_ <= instance_types::LAST_JS_OBJECT_TYPE {
                *ret = {
                    TypedObject::new(
                        type_source,
                        unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_object(
                            &mut rt::scoped(make_unique::<
                                TqJSObject,
                                unique_ptr<TqJSObject, default_delete<TqJSObject>>,
                            >(TqJSObject::new(address)))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_JS_RECEIVER_TYPE && type_ <= instance_types::LAST_JS_RECEIVER_TYPE {
                *ret = {
                    TypedObject::new(
                        type_source,
                        unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr_tq_js_receiver(
                            &mut rt::scoped(make_unique::<
                                TqJSReceiver,
                                unique_ptr<TqJSReceiver, default_delete<TqJSReceiver>>,
                            >(TqJSReceiver::new(address)))
                            .0,
                        ),
                    )
                };
                return;
            }
            *ret = {
                TypedObject::new(
                    TypeCheckResult::UnknownInstanceType,
                    unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr::<
                        unique_ptr<TqHeapObject, default_delete<TqHeapObject>>,
                        TqHeapObject,
                    >(
                        &mut rt::scoped(make_unique::<
                            TqHeapObject,
                            unique_ptr<TqHeapObject, default_delete<TqHeapObject>>,
                        >(TqHeapObject::new(address)))
                        .0,
                    ),
                )
            };
        }
    }
}

pub unsafe fn is_typed_heap_object_instance_type_of(
    address: usize,
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    instance_type: InstanceType,
) -> bool {
    rt::scoped!(unique_ptr<TqHeapObject, default_delete<TqHeapObject>>, heap_object = make_unique::<TqHeapObject, unique_ptr<TqHeapObject, default_delete<TqHeapObject>>>(TqHeapObject::new(address)));
    let map_ptr = TqHeapObject::get_map_value(heap_object.arrow(), accessor);
    if matches!(map_ptr.validity, MemoryAccessResult::Ok) {
        let type_ = TqMap::get_instance_type_value(&rt::scoped(TqMap::new(map_ptr.value)).0, accessor);
        if matches!(type_.validity, MemoryAccessResult::Ok) {
            return instance_type == type_.value;
        }
    }
    false
}

pub unsafe fn get_typed_heap_object(
    ret: *mut TypedObject,
    address: usize,
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    type_hint: *const i8,
    heap_addresses: *const HeapAddresses,
) {
    rt::scoped!(unique_ptr<TqHeapObject, default_delete<TqHeapObject>>, heap_object = make_unique::<TqHeapObject, unique_ptr<TqHeapObject, default_delete<TqHeapObject>>>(TqHeapObject::new(address)));
    let map_ptr = TqHeapObject::get_map_value(heap_object.arrow(), accessor);
    if !matches!(map_ptr.validity, MemoryAccessResult::Ok) {
        // If we can't read the Map pointer from the object, then we likely can't
        // read anything else, so there's not any point in attempting to use the
        // type hint. Just return a failure.
        *ret = TypedObject::new(
            if matches!(map_ptr.validity, MemoryAccessResult::AddressNotValid) {
                TypeCheckResult::ObjectPointerInvalid
            } else {
                TypeCheckResult::ObjectPointerValidButInaccessible
            },
            unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr::<
                unique_ptr<TqHeapObject, default_delete<TqHeapObject>>,
                TqHeapObject,
            >(&raw mut heap_object),
        );
        return;
    }
    let type_ = TqMap::get_instance_type_value(&rt::scoped(TqMap::new(map_ptr.value)).0, accessor);
    if matches!(type_.validity, MemoryAccessResult::Ok) {
        get_typed_object_by_instance_type(ret, address, type_.value, TypeCheckResult::UsedMap);
        return;
    }
    // We can't read the Map, so check whether it is in the list of known Maps,
    // as another way to get its instance type.
    rt::object!(KnownInstanceType, known_map_type = find_known_map_instance_types(map_ptr.value, heap_addresses));
    if matches!((*known_map_type).confidence, KnownInstanceTypeConfidence::High) {
        get_typed_object_by_instance_type(
            ret,
            address,
            *vector::<u16, allocator<u16>>::index_mut(&raw mut (*known_map_type).types, 0),
            TypeCheckResult::KnownMapPointer,
        );
        return;
    }
    // Create a basic result that says that the object is a HeapObject and we
    // couldn't read its Map.
    *ret = TypedObject::new(
        if matches!(type_.validity, MemoryAccessResult::AddressNotValid) {
            TypeCheckResult::MapPointerInvalid
        } else {
            TypeCheckResult::MapPointerValidButInaccessible
        },
        unique_ptr::<TqObject, default_delete<TqObject>>::from_unique_ptr::<
            unique_ptr<TqHeapObject, default_delete<TqHeapObject>>,
            TqHeapObject,
        >(&raw mut heap_object),
    );
    let _result = rt::guard(ret);
    // If a type hint is available, it may give us something more specific than
    // HeapObject. However, a type hint of Object would be even less specific, so
    // we'll only use the type hint if it's a subclass of HeapObject.
    if !type_hint.is_null() {
        rt::object!(
            TypedObject,
            hint_result = get_typed_object_by_hint(
                address,
                &mut rt::scoped(string::with_s(type_hint, rt::zeroed!(allocator<i8>))).0
            )
        );
        if TqObject::dyn_is_superclass_of((*ret).object.arrow(), (*hint_result).object.get()) {
            TypedObject::assign_move(ret, hint_result);
        }
    }
    // If low-confidence results are available from known Maps, include them only
    // if they don't contradict the primary type and would provide some additional
    // specificity.
    for type_guess in rt::values(
        vector::<u16, allocator<u16>>::begin_mut(&raw mut (*known_map_type).types).__i,
        vector::<u16, allocator<u16>>::end_mut(&raw mut (*known_map_type).types).__i,
    ) {
        rt::object!(
            TypedObject,
            guess_result = get_typed_object_by_instance_type(address, type_guess, TypeCheckResult::KnownMapPointer)
        );
        if TqObject::dyn_is_superclass_of((*ret).object.arrow(), (*guess_result).object.get()) {
            vector::<TypedObject, allocator<TypedObject>>::push_back_move_6(
                &raw mut (*ret).possible_types,
                guess_result,
            );
        }
    }
    core::mem::forget(_result);
}

/// An object visitor that accumulates the first few characters of a string.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadStringVisitor {
    pub base: TqObjectVisitor,
    /// Result string.
    pub string: u16string,
    pub accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    pub heap_addresses: *const HeapAddresses,
    /// Index of next char to read.
    pub index: i32,
    /// Don't read past this index (set by SlicedString).
    pub limit: i32,
    /// Whether to stop further work.
    pub done: bool,
    /// Whether an error was encountered before any valid data.
    pub failed: bool,
    /// If the string's characters are in a contiguous block of memory (including
    /// sequential strings, external strings where we could determine the raw data
    /// location, and thin or sliced strings pointing to either of those), then
    /// after this visitor has run, the character data's address, size per
    /// character, and number of characters will be present in the following
    /// fields.
    pub raw_characters_address: usize,
    pub size_per_character: i32,
    pub num_characters: i32,
}

impl ReadStringVisitor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(READ_STRING_VISITOR_VTABLE);
        u16string::destroy_u16(&raw mut (*this).string);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadStringVisitorResult {
    pub maybe_truncated_string: OptionalStringBasicString,
    pub maybe_raw_characters_property: unique_ptr<ObjectProperty, default_delete<ObjectProperty>>,
}

impl rt::Destroy for ReadStringVisitorResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReadStringVisitorResult) { ReadStringVisitorResult::destroy(this) }
}

/// Temporarily adds offsets to both index and limit, to handle ConsString
/// and SlicedString.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexModifier {
    pub that: *mut ReadStringVisitor,
    pub index_adjust: i32,
    pub limit_adjust: i32,
}

impl IndexModifier {
    #[inline]
    pub unsafe fn new(that: *mut ReadStringVisitor, index_adjust: i32, limit_adjust: i32) -> Self {
        let this = Self { that, index_adjust, limit_adjust };
        (*this.that).index = (*this.that).index.wrapping_add(this.index_adjust);
        (*this.that).limit = (*this.that).limit.wrapping_add(this.limit_adjust);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*(*this).that).index = (*(*this).that).index.wrapping_sub((*this).index_adjust);
        (*(*this).that).limit = (*(*this).that).limit.wrapping_sub((*this).limit_adjust);
    }
}

impl rt::Destroy for IndexModifier {
    #[inline(always)]
    unsafe fn destroy(this: *mut IndexModifier) { IndexModifier::destroy(this) }
}

impl ReadStringVisitorResult {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<ObjectProperty, default_delete<ObjectProperty>>::destroy_2::<()>(
            &raw mut (*this).maybe_raw_characters_property,
        );
        OptionalStringBasicString::destroy(&raw mut (*this).maybe_truncated_string);
    }
}

impl ReadStringVisitor {
    #[inline]
    pub unsafe fn visit(
        ret: *mut ReadStringVisitorResult,
        accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
        heap_addresses: *const HeapAddresses,
        object: *const TqString,
    ) {
        rt::scoped!(Self, visitor = Self::new(accessor, heap_addresses));
        TqString::dyn_visit(object, &raw mut visitor as *mut TqObjectVisitor);
        Self::get_string(&raw mut (*ret).maybe_truncated_string, &raw mut visitor);
        (*ret).maybe_raw_characters_property = Self::get_raw_characters_property(&raw mut visitor);
    }

    /// Returns the result as UTF-8 once visiting is complete.
    #[inline]
    pub unsafe fn get_string(ret: *mut OptionalStringBasicString, this: *mut Self) {
        if (*this).failed {
            *ret = OptionalStringBasicString::new();
            return;
        }
        rt::scoped!(vector<i8, allocator<i8>>, result = vector::<i8, allocator<i8>>::with_n_usize(u16string::size(&raw const (*this).string).wrapping_mul(Utf16::MAX_EXTRA_UTF8_BYTES_FOR_ONE_UTF16_CODE_UNIT as usize)));
        let mut write_index: u32 = 0;
        let mut prev_char = Utf16::NO_PREVIOUS_CHARACTER;
        let mut read_index: usize = 0;
        while read_index < u16string::size(&raw const (*this).string) {
            let character = *u16string::index_mut(&raw mut (*this).string, read_index);
            write_index = write_index.wrapping_add(Utf8::encode(
                vector::<i8, allocator<i8>>::data_mut(&raw mut result).offset(write_index as isize),
                character as u32,
                prev_char,
                /* replace_invalid= */ true,
            ));
            prev_char = character as i32;
            read_index += 1;
        }
        *ret = {
            OptionalStringBasicString::from_v(
                &mut rt::scoped(string::with_s_and_n(
                    vector::<i8, allocator<i8>>::data_mut(&raw mut result),
                    write_index as usize,
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            )
        };
    }

    /// Returns a property referring to the address of the flattened character
    /// array, if possible, once visiting is complete.
    #[inline]
    pub unsafe fn get_raw_characters_property(
        this: *mut Self,
    ) -> unique_ptr<ObjectProperty, default_delete<ObjectProperty>> {
        if (*this).failed || (*this).raw_characters_address == 0 {
            return unique_ptr::new();
        }
        let mut type_: *const i8 =
            if (*this).size_per_character == 1 { c"char".as_ptr() } else { c"char16_t".as_ptr() };
        make_unique_with_args_5::<15>(
            rt::literal(b"raw_characters\0"),
            &raw mut type_,
            &raw mut (*this).raw_characters_address,
            &raw mut (*this).num_characters,
            &raw mut (*this).size_per_character,
            &mut rt::scoped(VectorStructProperty::new()).0,
            &mut PropertyKind::ArrayOfKnownSize,
        )
    }

    #[inline]
    pub unsafe fn read_value_u16(this: *mut Self, data_address: usize, index: i32) -> Value<u16> {
        let mut value: u16 = 0;
        let validity = MemoryAccessResult::from_raw(rt::known((*this).accessor)(
            data_address.wrapping_add((index as usize).wrapping_mul(size_of::<u16>())),
            &raw mut value as *mut rt::c_void,
            size_of::<u16>(),
        ));
        Value::<u16> { validity, value }
    }

    #[inline]
    pub unsafe fn read_value_i8(this: *mut Self, data_address: usize, index: i32) -> Value<i8> {
        let mut value: i8 = 0;
        let validity = MemoryAccessResult::from_raw(rt::known((*this).accessor)(
            data_address.wrapping_add(index as usize * size_of::<i8>()),
            &raw mut value as *mut rt::c_void,
            size_of::<i8>(),
        ));
        Value::<i8> { validity, value }
    }

    #[inline]
    pub unsafe fn read_value_u32(this: *mut Self, data_address: usize, index: i32) -> Value<u32> {
        let mut value: u32 = 0;
        let validity = MemoryAccessResult::from_raw(rt::known((*this).accessor)(
            data_address.wrapping_add((index as usize).wrapping_mul(size_of::<u32>())),
            &raw mut value as *mut rt::c_void,
            size_of::<u32>(),
        ));
        Value::<u32> { validity, value }
    }

    #[inline]
    pub unsafe fn read_value_usize(this: *mut Self, data_address: usize, index: i32) -> Value<usize> {
        let mut value: usize = 0;
        let validity = MemoryAccessResult::from_raw(rt::known((*this).accessor)(
            data_address.wrapping_add((index as usize).wrapping_mul(size_of::<usize>())),
            &raw mut value as *mut rt::c_void,
            size_of::<usize>(),
        ));
        Value::<usize> { validity, value }
    }

    #[inline]
    pub unsafe fn read_value_base_page_table_entry(
        this: *mut Self,
        data_address: usize,
        index: i32,
    ) -> Value<BasePageTableEntry> {
        let mut value = BasePageTableEntry::new();
        let validity = MemoryAccessResult::from_raw(rt::known((*this).accessor)(
            data_address.wrapping_add((index as usize).wrapping_mul(size_of::<BasePageTableEntry>())),
            &raw mut value as *mut rt::c_void,
            size_of::<BasePageTableEntry>(),
        ));
        Value::<BasePageTableEntry> { validity, value }
    }

    #[inline]
    pub unsafe fn read_string_characters_u16(this: *mut Self, object: *const TqString, data_address: usize) {
        let length = Self::get_or_finish::<i32>(this, TqString::get_length_value(object, (*this).accessor));
        if u16string::size(&raw const (*this).string) == 0 {
            (*this).raw_characters_address =
                data_address.wrapping_add(((*this).index as usize).wrapping_mul(size_of::<u16>()));
            (*this).size_per_character = size_of::<u16>() as i32;
            (*this).num_characters = length.min((*this).limit).wrapping_sub((*this).index);
        }
        while (*this).index < length && (*this).index < (*this).limit && !(*this).done {
            let c = Self::get_or_finish::<u16>(this, Self::read_value_u16(this, data_address, (*this).index));
            if !(*this).done {
                Self::add_character(this, c);
            }
            (*this).index = (*this).index.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn read_string_characters_i8(this: *mut Self, object: *const TqString, data_address: usize) {
        let length = Self::get_or_finish::<i32>(this, TqString::get_length_value(object, (*this).accessor));
        if u16string::size(&raw const (*this).string) == 0 {
            (*this).raw_characters_address = data_address.wrapping_add((*this).index as usize * size_of::<i8>());
            (*this).size_per_character = size_of::<i8>() as i32;
            (*this).num_characters = length.min((*this).limit).wrapping_sub((*this).index);
        }
        while (*this).index < length && (*this).index < (*this).limit && !(*this).done {
            let c = Self::get_or_finish::<i8>(this, Self::read_value_i8(this, data_address, (*this).index)) as u16;
            if !(*this).done {
                Self::add_character(this, c);
            }
            (*this).index = (*this).index.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn read_seq_string<TString: Copy, TChar: Copy>(this: *mut Self, object: *const TString)
    where
        Self: ReadStringCharacters<TChar>,
        TString: GetCharsAddress,
    {
        <Self as ReadStringCharacters<TChar>>::read_string_characters(
            this,
            object as *const TqString,
            <TString as GetCharsAddress>::get_chars_address(object),
        );
    }

    #[inline]
    pub unsafe fn read_external_string<TChar: Copy>(this: *mut Self, object: *const TqExternalString)
    where
        Self: ReadStringCharacters<TChar>,
    {
        // Uncached external strings require knowledge of the embedder. For now, we
        // only read cached external strings.
        if Self::is_external_string_cached(this, object) {
            let resource_data =
                Self::get_or_finish::<u32>(this, TqExternalString::get_resource_data_value(object, (*this).accessor));
            let memory_chunk = MemoryChunk::address(MemoryChunk::from_address(TqHeapObject::get_map_address(
                &raw const (*object).base.base.base.base,
            )));
            let metadata_index = Self::get_or_finish::<u32>(
                this,
                Self::read_value_u32(this, memory_chunk.wrapping_add(MemoryChunk::metadata_index_offset() as usize), 0),
            );
            let metadata_entry = Self::get_or_finish::<BasePageTableEntry>(
                this,
                Self::read_value_base_page_table_entry(
                    this,
                    (*(*this).heap_addresses).metadata_pointer_table,
                    metadata_index as i32,
                ),
            );
            let metadata_address = metadata_entry.metadata() as usize;
            let heap = Self::get_or_finish::<usize>(
                this,
                Self::read_value_usize(this, metadata_address.wrapping_add(BasePage::heap_offset() as usize), 0),
            );
            // Get the Isolate pointer from the Heap object. The Heap class has a
            // field "Isolate* isolate" that points to the owning Isolate. The offset
            // of this field is provided by the debugger (from PDB symbols). If the
            // offset is not available (zero), fall back to using Isolate::from_heap()
            // which may fail if the offset differs between builds.
            let isolate: *mut Isolate = if (*(*this).heap_addresses).isolate_heap_member_offset != 0 {
                // Read the Isolate* pointer from Heap::isolate field.
                let isolate_address = Self::get_or_finish::<usize>(
                    this,
                    Self::read_value_usize(
                        this,
                        heap.wrapping_add((*(*this).heap_addresses).isolate_heap_member_offset),
                        0,
                    ),
                );
                isolate_address as *mut Isolate
            } else {
                Isolate::from_heap(heap as *mut Heap)
            };
            let external_pointer_table_address_address =
                Isolate::shared_external_pointer_table_address_address(isolate);
            let external_pointer_table_address = Self::get_or_finish::<usize>(
                this,
                Self::read_value_usize(this, external_pointer_table_address_address, 0),
            );
            let external_pointer_table =
                Self::get_or_finish::<usize>(this, Self::read_value_usize(this, external_pointer_table_address, 0));
            let index = (resource_data >> EXTERNAL_POINTER_INDEX_SHIFT) as i32;
            let tagged_data =
                Self::get_or_finish::<usize>(this, Self::read_value_usize(this, external_pointer_table, index));
            // We don't really need to perform the type check here.
            let data_address = tagged_data & EXTERNAL_POINTER_PAYLOAD_MASK;
            if (*this).done {
                return;
            }
            <Self as ReadStringCharacters<TChar>>::read_string_characters(
                this,
                object as *const TqString,
                data_address,
            );
        } else {
            // TODO(v8:9376): Come up with some way that a caller with full knowledge
            // of a particular embedder could provide a callback function for getting
            // uncached string data.
            Self::add_ellipsis_and_finish(this);
        }
    }

    /// Unpacks a value that was fetched from the debuggee. If the value indicates
    /// that it couldn't successfully fetch memory, then prevents further work.
    #[inline]
    pub unsafe fn get_or_finish<T: Copy>(this: *mut Self, value: Value<T>) -> T {
        if !matches!(value.validity, MemoryAccessResult::Ok) {
            Self::add_ellipsis_and_finish(this);
        }
        value.value
    }

    #[inline]
    pub unsafe fn visit_seq_one_byte_string(this: *mut Self, object: *const TqSeqOneByteString) {
        Self::read_seq_string::<TqSeqOneByteString, i8>(this, object);
    }

    #[inline]
    pub unsafe fn visit_seq_two_byte_string(this: *mut Self, object: *const TqSeqTwoByteString) {
        Self::read_seq_string::<TqSeqTwoByteString, u16>(this, object);
    }

    #[inline]
    pub unsafe fn visit_cons_string(this: *mut Self, object: *const TqConsString) {
        let first_address = Self::get_or_finish::<usize>(this, TqConsString::get_first_value(object, (*this).accessor));
        if (*this).done {
            return;
        }
        rt::scoped!(unique_ptr<TqObject, default_delete<TqObject>>, first = {
            rt::temp!(t, TypedObject);
            get_typed_heap_object(t.p(), first_address, (*this).accessor, std::ptr::null::<i8>(), (*this).heap_addresses);
            unique_ptr::<TqObject, default_delete<TqObject>>::new_move(&raw mut (*t.live()).object)
        });
        TqObject::dyn_visit(first.arrow(), this as *mut TqObjectVisitor);
        // Cons strings don't have all of their characters in a contiguous memory
        // region, so it would be confusing to show the user a raw pointer to the
        // character storage for only part of the cons string.
        (*this).raw_characters_address = 0;
        if (*this).done {
            return;
        }
        let first_length = Self::get_or_finish::<i32>(
            this,
            TqString::get_length_value(first.get() as *const TqString, (*this).accessor),
        );
        let second = Self::get_or_finish::<usize>(this, TqConsString::get_second_value(object, (*this).accessor));
        if (*this).done {
            return;
        }
        let _modifier = rt::scoped(IndexModifier::new(this, first_length.wrapping_neg(), first_length.wrapping_neg()));
        {
            rt::temp!(t, TypedObject);
            get_typed_heap_object(t.p(), second, (*this).accessor, std::ptr::null::<i8>(), (*this).heap_addresses);
            TqObject::dyn_visit((*t.live()).object.arrow(), this as *mut TqObjectVisitor);
        }
    }

    #[inline]
    pub unsafe fn visit_sliced_string(this: *mut Self, object: *const TqSlicedString) {
        let parent = Self::get_or_finish::<usize>(this, TqSlicedString::get_parent_value(object, (*this).accessor));
        let length =
            Self::get_or_finish::<i32>(this, TqString::get_length_value(object as *const TqString, (*this).accessor));
        let offset = PlatformSmiTagging::smi_to_int(Self::get_or_finish::<usize>(
            this,
            TqSlicedString::get_offset_value(object, (*this).accessor),
        ));
        if (*this).done {
            return;
        }
        let limit_adjust = offset.wrapping_add(length).wrapping_sub((*this).limit);
        let _modifier = rt::scoped(IndexModifier::new(this, offset, if limit_adjust < 0 { limit_adjust } else { 0 }));
        {
            rt::temp!(t, TypedObject);
            get_typed_heap_object(t.p(), parent, (*this).accessor, std::ptr::null::<i8>(), (*this).heap_addresses);
            TqObject::dyn_visit((*t.live()).object.arrow(), this as *mut TqObjectVisitor);
        }
    }

    #[inline]
    pub unsafe fn visit_thin_string(this: *mut Self, object: *const TqThinString) {
        let actual = Self::get_or_finish::<usize>(this, TqThinString::get_actual_value(object, (*this).accessor));
        if (*this).done {
            return;
        }
        {
            rt::temp!(t, TypedObject);
            get_typed_heap_object(t.p(), actual, (*this).accessor, std::ptr::null::<i8>(), (*this).heap_addresses);
            TqObject::dyn_visit((*t.live()).object.arrow(), this as *mut TqObjectVisitor);
        }
    }

    #[inline]
    pub unsafe fn is_external_string_cached(this: *mut Self, object: *const TqExternalString) -> bool {
        // The safest way to get the instance type is to use known map pointers, in
        // case the map data is not available.
        let map_ptr = TqHeapObject::get_map_value(&raw const (*object).base.base.base.base, (*this).accessor);
        let map = Self::get_or_finish::<usize>(this, map_ptr);
        if (*this).done {
            return false;
        }
        rt::object!(KnownInstanceType, instance_types = find_known_map_instance_types(map, (*this).heap_addresses));
        // Exactly one of the matched instance types should be a string type,
        // because all maps for string types are in the same space (read-only
        // space). The "uncached" flag on that instance type tells us whether it's
        // safe to read the cached data.
        for type_ in rt::each(
            vector::<u16, allocator<u16>>::begin_mut(&raw mut (*instance_types).types).__i,
            vector::<u16, allocator<u16>>::end_mut(&raw mut (*instance_types).types).__i,
        ) {
            if (*type_ as u32 & IS_NOT_STRING_MASK) == STRING_TAG
                && (*type_ as u32 & STRING_REPRESENTATION_MASK) == kExternalStringTag
            {
                return (*type_ as u32 & UNCACHED_EXTERNAL_STRING_MASK) != kUncachedExternalStringTag;
            }
        }
        // If for some reason we can't find an external string type here (maybe the
        // caller provided an external string type as the type hint, but it doesn't
        // actually match the in-memory map pointer), then we can't safely use the
        // cached data.
        false
    }

    #[inline]
    pub unsafe fn visit_external_one_byte_string(this: *mut Self, object: *const TqExternalOneByteString) {
        Self::read_external_string::<i8>(this, object as *const TqExternalString);
    }

    #[inline]
    pub unsafe fn visit_external_two_byte_string(this: *mut Self, object: *const TqExternalTwoByteString) {
        Self::read_external_string::<u16>(this, object as *const TqExternalString);
    }

    #[inline]
    pub unsafe fn visit_object(this: *mut Self, object: *const TqObject) {
        // If we fail to find a specific type for a sub-object within a cons string,
        // sliced string, or thin string, we will end up here.
        Self::add_ellipsis_and_finish(this);
    }

    #[inline]
    pub unsafe fn new(
        accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
        heap_addresses: *const HeapAddresses,
    ) -> Self {
        let mut this = Self {
            base: TqObjectVisitor::new(),
            string: u16string::new(),
            accessor,
            heap_addresses,
            index: 0,
            limit: i32::MAX,
            done: false,
            failed: false,
            raw_characters_address: 0,
            size_per_character: 0,
            num_characters: 0,
        };
        this.base.vptr = rt::table!(READ_STRING_VISITOR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn add_ellipsis_and_finish(this: *mut Self) {
        if !(*this).done {
            (*this).done = true;
            if u16string::empty(&raw const (*this).string) {
                (*this).failed = true;
            } else {
                u16string::add_assign_2(&raw mut (*this).string, (const { &rt::utf16::<4>("...") }).as_ptr());
            }
        }
    }

    #[inline]
    pub unsafe fn add_character(this: *mut Self, c: u16) {
        if u16string::size(&raw const (*this).string) >= Self::MAX_CHARACTERS as usize {
            Self::add_ellipsis_and_finish(this);
        } else {
            u16string::push_back(&raw mut (*this).string, c);
        }
    }

    /// How many characters to print.
    pub const MAX_CHARACTERS: i32 = 80;
}

pub static READ_STRING_VISITOR_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal21debug_helper_internal17ReadStringVisitorE",
        TQ_OBJECT_VISITOR_TYPE_INFO.p(),
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadStringVisitorVtable {
    pub visit_object: unsafe fn(*mut ReadStringVisitor, *const TqObject),
    pub visit_heap_object: unsafe fn(*mut ReadStringVisitor, *const TqHeapObject),
    pub visit_fixed_array_base: unsafe fn(*mut ReadStringVisitor, *const TqFixedArrayBase),
    pub visit_fixed_array: unsafe fn(*mut ReadStringVisitor, *const TqFixedArray),
    pub visit_primitive_heap_object: unsafe fn(*mut ReadStringVisitor, *const TqPrimitiveHeapObject),
    pub visit_heap_number: unsafe fn(*mut ReadStringVisitor, *const TqHeapNumber),
    pub visit_name: unsafe fn(*mut ReadStringVisitor, *const TqName),
    pub visit_string: unsafe fn(*mut ReadStringVisitor, *const TqString),
    pub visit_symbol: unsafe fn(*mut ReadStringVisitor, *const TqSymbol),
    pub visit_oddball: unsafe fn(*mut ReadStringVisitor, *const TqOddball),
    pub visit_boolean: unsafe fn(*mut ReadStringVisitor, *const TqBoolean),
    pub visit_null: unsafe fn(*mut ReadStringVisitor, *const TqNull),
    pub visit_undefined: unsafe fn(*mut ReadStringVisitor, *const TqUndefined),
    pub visit_js_receiver: unsafe fn(*mut ReadStringVisitor, *const TqJSReceiver),
    pub visit_context: unsafe fn(*mut ReadStringVisitor, *const TqContext),
    pub visit_js_object: unsafe fn(*mut ReadStringVisitor, *const TqJSObject),
    pub visit_js_object_with_embedder_slots: unsafe fn(*mut ReadStringVisitor, *const TqJSObjectWithEmbedderSlots),
    pub visit_js_promise: unsafe fn(*mut ReadStringVisitor, *const TqJSPromise),
    pub visit_js_function_or_bound_function_or_wrapped_function:
        unsafe fn(*mut ReadStringVisitor, *const TqJSFunctionOrBoundFunctionOrWrappedFunction),
    pub visit_js_function: unsafe fn(*mut ReadStringVisitor, *const TqJSFunction),
    pub visit_trusted_object: unsafe fn(*mut ReadStringVisitor, *const TqTrustedObject),
    pub visit_weak_fixed_array: unsafe fn(*mut ReadStringVisitor, *const TqWeakFixedArray),
    pub visit_foreign: unsafe fn(*mut ReadStringVisitor, *const TqForeign),
    pub visit_js_proxy: unsafe fn(*mut ReadStringVisitor, *const TqJSProxy),
    pub visit_js_bound_function: unsafe fn(*mut ReadStringVisitor, *const TqJSBoundFunction),
    pub visit_js_wrapped_function: unsafe fn(*mut ReadStringVisitor, *const TqJSWrappedFunction),
    pub visit_jsapi_object_with_embedder_slots:
        unsafe fn(*mut ReadStringVisitor, *const TqJSAPIObjectWithEmbedderSlots),
    pub visit_js_custom_elements_object: unsafe fn(*mut ReadStringVisitor, *const TqJSCustomElementsObject),
    pub visit_js_special_object: unsafe fn(*mut ReadStringVisitor, *const TqJSSpecialObject),
    pub visit_map: unsafe fn(*mut ReadStringVisitor, *const TqMap),
    pub visit_weak_cell: unsafe fn(*mut ReadStringVisitor, *const TqWeakCell),
    pub visit_template_info: unsafe fn(*mut ReadStringVisitor, *const TqTemplateInfo),
    pub visit_template_info_with_properties: unsafe fn(*mut ReadStringVisitor, *const TqTemplateInfoWithProperties),
    pub visit_function_template_info: unsafe fn(*mut ReadStringVisitor, *const TqFunctionTemplateInfo),
    pub visit_wasm_func_ref: unsafe fn(*mut ReadStringVisitor, *const TqWasmFuncRef),
    pub visit_wasm_null: unsafe fn(*mut ReadStringVisitor, *const TqWasmNull),
    pub visit_js_collection: unsafe fn(*mut ReadStringVisitor, *const TqJSCollection),
    pub visit_js_set: unsafe fn(*mut ReadStringVisitor, *const TqJSSet),
    pub visit_js_map: unsafe fn(*mut ReadStringVisitor, *const TqJSMap),
    pub visit_struct: unsafe fn(*mut ReadStringVisitor, *const TqStruct),
    pub visit_promise_capability: unsafe fn(*mut ReadStringVisitor, *const TqPromiseCapability),
    pub visit_js_array_buffer_view: unsafe fn(*mut ReadStringVisitor, *const TqJSArrayBufferView),
    pub visit_js_typed_array: unsafe fn(*mut ReadStringVisitor, *const TqJSTypedArray),
    pub visit_data_handler: unsafe fn(*mut ReadStringVisitor, *const TqDataHandler),
    pub visit_interceptor_info: unsafe fn(*mut ReadStringVisitor, *const TqInterceptorInfo),
    pub visit_access_check_info: unsafe fn(*mut ReadStringVisitor, *const TqAccessCheckInfo),
    pub visit_accessor_info: unsafe fn(*mut ReadStringVisitor, *const TqAccessorInfo),
    pub visit_js_arguments_object: unsafe fn(*mut ReadStringVisitor, *const TqJSArgumentsObject),
    pub visit_js_sloppy_arguments_object: unsafe fn(*mut ReadStringVisitor, *const TqJSSloppyArgumentsObject),
    pub visit_js_strict_arguments_object: unsafe fn(*mut ReadStringVisitor, *const TqJSStrictArgumentsObject),
    pub visit_sloppy_arguments_elements: unsafe fn(*mut ReadStringVisitor, *const TqSloppyArgumentsElements),
    pub visit_aliased_arguments_entry: unsafe fn(*mut ReadStringVisitor, *const TqAliasedArgumentsEntry),
    pub visit_call_site_info: unsafe fn(*mut ReadStringVisitor, *const TqCallSiteInfo),
    pub visit_cell: unsafe fn(*mut ReadStringVisitor, *const TqCell),
    pub visit_weak_array_list: unsafe fn(*mut ReadStringVisitor, *const TqWeakArrayList),
    pub visit_exposed_trusted_object: unsafe fn(*mut ReadStringVisitor, *const TqExposedTrustedObject),
    pub visit_bytecode_array: unsafe fn(*mut ReadStringVisitor, *const TqBytecodeArray),
    pub visit_bytecode_wrapper: unsafe fn(*mut ReadStringVisitor, *const TqBytecodeWrapper),
    pub visit_script_context_table: unsafe fn(*mut ReadStringVisitor, *const TqScriptContextTable),
    pub visit_context_cell: unsafe fn(*mut ReadStringVisitor, *const TqContextCell),
    pub visit_scope_info: unsafe fn(*mut ReadStringVisitor, *const TqScopeInfo),
    pub visit_fixed_double_array: unsafe fn(*mut ReadStringVisitor, *const TqFixedDoubleArray),
    pub visit_byte_array: unsafe fn(*mut ReadStringVisitor, *const TqByteArray),
    pub visit_regexp_match_info: unsafe fn(*mut ReadStringVisitor, *const TqRegExpMatchInfo),
    pub visit_cpp_heap_external_object: unsafe fn(*mut ReadStringVisitor, *const TqCppHeapExternalObject),
    pub visit_break_point: unsafe fn(*mut ReadStringVisitor, *const TqBreakPoint),
    pub visit_break_point_info: unsafe fn(*mut ReadStringVisitor, *const TqBreakPointInfo),
    pub visit_debug_info: unsafe fn(*mut ReadStringVisitor, *const TqDebugInfo),
    pub visit_coverage_info: unsafe fn(*mut ReadStringVisitor, *const TqCoverageInfo),
    pub visit_stack_frame_info: unsafe fn(*mut ReadStringVisitor, *const TqStackFrameInfo),
    pub visit_stack_trace_info: unsafe fn(*mut ReadStringVisitor, *const TqStackTraceInfo),
    pub visit_error_stack_data: unsafe fn(*mut ReadStringVisitor, *const TqErrorStackData),
    pub visit_debug_script_scope_info: unsafe fn(*mut ReadStringVisitor, *const TqDebugScriptScopeInfo),
    pub visit_enum_cache: unsafe fn(*mut ReadStringVisitor, *const TqEnumCache),
    pub visit_descriptor_array: unsafe fn(*mut ReadStringVisitor, *const TqDescriptorArray),
    pub visit_embedder_data_array: unsafe fn(*mut ReadStringVisitor, *const TqEmbedderDataArray),
    pub visit_feedback_cell: unsafe fn(*mut ReadStringVisitor, *const TqFeedbackCell),
    pub visit_closure_feedback_cell_array: unsafe fn(*mut ReadStringVisitor, *const TqClosureFeedbackCellArray),
    pub visit_feedback_vector: unsafe fn(*mut ReadStringVisitor, *const TqFeedbackVector),
    pub visit_feedback_metadata: unsafe fn(*mut ReadStringVisitor, *const TqFeedbackMetadata),
    pub visit_trusted_fixed_array_base: unsafe fn(*mut ReadStringVisitor, *const TqTrustedFixedArrayBase),
    pub visit_trusted_fixed_array: unsafe fn(*mut ReadStringVisitor, *const TqTrustedFixedArray),
    pub visit_protected_fixed_array: unsafe fn(*mut ReadStringVisitor, *const TqProtectedFixedArray),
    pub visit_weak_homomorphic_fixed_array: unsafe fn(*mut ReadStringVisitor, *const TqWeakHomomorphicFixedArray),
    pub visit_trusted_weak_fixed_array: unsafe fn(*mut ReadStringVisitor, *const TqTrustedWeakFixedArray),
    pub visit_protected_weak_fixed_array: unsafe fn(*mut ReadStringVisitor, *const TqProtectedWeakFixedArray),
    pub visit_array_list: unsafe fn(*mut ReadStringVisitor, *const TqArrayList),
    pub visit_trusted_byte_array: unsafe fn(*mut ReadStringVisitor, *const TqTrustedByteArray),
    pub visit_trusted_foreign: unsafe fn(*mut ReadStringVisitor, *const TqTrustedForeign),
    pub visit_uninitialized_heap_number: unsafe fn(*mut ReadStringVisitor, *const TqUninitializedHeapNumber),
    pub visit_js_array_buffer: unsafe fn(*mut ReadStringVisitor, *const TqJSArrayBuffer),
    pub visit_js_detached_typed_array: unsafe fn(*mut ReadStringVisitor, *const TqJSDetachedTypedArray),
    pub visit_js_data_view_or_rab_gsab_data_view:
        unsafe fn(*mut ReadStringVisitor, *const TqJSDataViewOrRabGsabDataView),
    pub visit_js_data_view: unsafe fn(*mut ReadStringVisitor, *const TqJSDataView),
    pub visit_js_rab_gsab_data_view: unsafe fn(*mut ReadStringVisitor, *const TqJSRabGsabDataView),
    pub visit_js_function_with_prototype: unsafe fn(*mut ReadStringVisitor, *const TqJSFunctionWithPrototype),
    pub visit_js_array_iterator: unsafe fn(*mut ReadStringVisitor, *const TqJSArrayIterator),
    pub visit_js_array: unsafe fn(*mut ReadStringVisitor, *const TqJSArray),
    pub visit_template_literal_object: unsafe fn(*mut ReadStringVisitor, *const TqTemplateLiteralObject),
    pub visit_js_collection_iterator: unsafe fn(*mut ReadStringVisitor, *const TqJSCollectionIterator),
    pub visit_js_weak_collection: unsafe fn(*mut ReadStringVisitor, *const TqJSWeakCollection),
    pub visit_js_weak_set: unsafe fn(*mut ReadStringVisitor, *const TqJSWeakSet),
    pub visit_js_weak_map: unsafe fn(*mut ReadStringVisitor, *const TqJSWeakMap),
    pub visit_js_map_iterator: unsafe fn(*mut ReadStringVisitor, *const TqJSMapIterator),
    pub visit_js_set_iterator: unsafe fn(*mut ReadStringVisitor, *const TqJSSetIterator),
    pub visit_js_disposable_stack_base: unsafe fn(*mut ReadStringVisitor, *const TqJSDisposableStackBase),
    pub visit_js_sync_disposable_stack: unsafe fn(*mut ReadStringVisitor, *const TqJSSyncDisposableStack),
    pub visit_js_async_disposable_stack: unsafe fn(*mut ReadStringVisitor, *const TqJSAsyncDisposableStack),
    pub visit_js_function_without_prototype: unsafe fn(*mut ReadStringVisitor, *const TqJSFunctionWithoutPrototype),
    pub visit_js_generator_object: unsafe fn(*mut ReadStringVisitor, *const TqJSGeneratorObject),
    pub visit_js_async_function_object: unsafe fn(*mut ReadStringVisitor, *const TqJSAsyncFunctionObject),
    pub visit_js_async_generator_object: unsafe fn(*mut ReadStringVisitor, *const TqJSAsyncGeneratorObject),
    pub visit_async_generator_request: unsafe fn(*mut ReadStringVisitor, *const TqAsyncGeneratorRequest),
    pub visit_extended_map: unsafe fn(*mut ReadStringVisitor, *const TqExtendedMap),
    pub visit_js_interceptor_map: unsafe fn(*mut ReadStringVisitor, *const TqJSInterceptorMap),
    pub visit_js_iterator_helper: unsafe fn(*mut ReadStringVisitor, *const TqJSIteratorHelper),
    pub visit_js_iterator_helper_simple: unsafe fn(*mut ReadStringVisitor, *const TqJSIteratorHelperSimple),
    pub visit_js_iterator_map_helper: unsafe fn(*mut ReadStringVisitor, *const TqJSIteratorMapHelper),
    pub visit_js_iterator_filter_helper: unsafe fn(*mut ReadStringVisitor, *const TqJSIteratorFilterHelper),
    pub visit_js_iterator_take_helper: unsafe fn(*mut ReadStringVisitor, *const TqJSIteratorTakeHelper),
    pub visit_js_iterator_drop_helper: unsafe fn(*mut ReadStringVisitor, *const TqJSIteratorDropHelper),
    pub visit_js_iterator_flat_map_helper: unsafe fn(*mut ReadStringVisitor, *const TqJSIteratorFlatMapHelper),
    pub visit_js_iterator_concat_helper: unsafe fn(*mut ReadStringVisitor, *const TqJSIteratorConcatHelper),
    pub visit_js_iterator_zip_helper: unsafe fn(*mut ReadStringVisitor, *const TqJSIteratorZipHelper),
    pub visit_js_iterator_zip_keyed_helper: unsafe fn(*mut ReadStringVisitor, *const TqJSIteratorZipKeyedHelper),
    pub visit_js_external_object: unsafe fn(*mut ReadStringVisitor, *const TqJSExternalObject),
    pub visit_js_global_proxy: unsafe fn(*mut ReadStringVisitor, *const TqJSGlobalProxy),
    pub visit_js_global_object: unsafe fn(*mut ReadStringVisitor, *const TqJSGlobalObject),
    pub visit_js_primitive_wrapper: unsafe fn(*mut ReadStringVisitor, *const TqJSPrimitiveWrapper),
    pub visit_js_message_object: unsafe fn(*mut ReadStringVisitor, *const TqJSMessageObject),
    pub visit_js_date: unsafe fn(*mut ReadStringVisitor, *const TqJSDate),
    pub visit_js_async_from_sync_iterator: unsafe fn(*mut ReadStringVisitor, *const TqJSAsyncFromSyncIterator),
    pub visit_js_string_iterator: unsafe fn(*mut ReadStringVisitor, *const TqJSStringIterator),
    pub visit_js_valid_iterator_wrapper: unsafe fn(*mut ReadStringVisitor, *const TqJSValidIteratorWrapper),
    pub visit_js_proxy_revocable_result: unsafe fn(*mut ReadStringVisitor, *const TqJSProxyRevocableResult),
    pub visit_js_raw_json: unsafe fn(*mut ReadStringVisitor, *const TqJSRawJson),
    pub visit_js_regexp_string_iterator: unsafe fn(*mut ReadStringVisitor, *const TqJSRegExpStringIterator),
    pub visit_regexp_data: unsafe fn(*mut ReadStringVisitor, *const TqRegExpData),
    pub visit_atom_regexp_data: unsafe fn(*mut ReadStringVisitor, *const TqAtomRegExpData),
    pub visit_ir_regexp_data: unsafe fn(*mut ReadStringVisitor, *const TqIrRegExpData),
    pub visit_regexp_data_wrapper: unsafe fn(*mut ReadStringVisitor, *const TqRegExpDataWrapper),
    pub visit_js_regexp: unsafe fn(*mut ReadStringVisitor, *const TqJSRegExp),
    pub visit_js_regexp_result: unsafe fn(*mut ReadStringVisitor, *const TqJSRegExpResult),
    pub visit_js_regexp_result_with_indices: unsafe fn(*mut ReadStringVisitor, *const TqJSRegExpResultWithIndices),
    pub visit_js_regexp_result_indices: unsafe fn(*mut ReadStringVisitor, *const TqJSRegExpResultIndices),
    pub visit_js_shadow_realm: unsafe fn(*mut ReadStringVisitor, *const TqJSShadowRealm),
    pub visit_js_finalization_registry: unsafe fn(*mut ReadStringVisitor, *const TqJSFinalizationRegistry),
    pub visit_js_weak_ref: unsafe fn(*mut ReadStringVisitor, *const TqJSWeakRef),
    pub visit_object_boilerplate_description: unsafe fn(*mut ReadStringVisitor, *const TqObjectBoilerplateDescription),
    pub visit_array_boilerplate_description: unsafe fn(*mut ReadStringVisitor, *const TqArrayBoilerplateDescription),
    pub visit_regexp_boilerplate_description: unsafe fn(*mut ReadStringVisitor, *const TqRegExpBoilerplateDescription),
    pub visit_class_boilerplate: unsafe fn(*mut ReadStringVisitor, *const TqClassBoilerplate),
    pub visit_prototype_shared_closure_info: unsafe fn(*mut ReadStringVisitor, *const TqPrototypeSharedClosureInfo),
    pub visit_cpp_gc_managed_base: unsafe fn(*mut ReadStringVisitor, *const TqCppGCManagedBase),
    pub visit_mega_dom_handler: unsafe fn(*mut ReadStringVisitor, *const TqMegaDomHandler),
    pub visit_microtask: unsafe fn(*mut ReadStringVisitor, *const TqMicrotask),
    pub visit_callback_task: unsafe fn(*mut ReadStringVisitor, *const TqCallbackTask),
    pub visit_callable_task: unsafe fn(*mut ReadStringVisitor, *const TqCallableTask),
    pub visit_async_resume_task: unsafe fn(*mut ReadStringVisitor, *const TqAsyncResumeTask),
    pub visit_module: unsafe fn(*mut ReadStringVisitor, *const TqModule),
    pub visit_js_module_namespace: unsafe fn(*mut ReadStringVisitor, *const TqJSModuleNamespace),
    pub visit_js_deferred_module_namespace: unsafe fn(*mut ReadStringVisitor, *const TqJSDeferredModuleNamespace),
    pub visit_script_or_module: unsafe fn(*mut ReadStringVisitor, *const TqScriptOrModule),
    pub visit_true: unsafe fn(*mut ReadStringVisitor, *const TqTrue),
    pub visit_false: unsafe fn(*mut ReadStringVisitor, *const TqFalse),
    pub visit_small_ordered_hash_table: unsafe fn(*mut ReadStringVisitor, *const TqSmallOrderedHashTable),
    pub visit_small_ordered_hash_set: unsafe fn(*mut ReadStringVisitor, *const TqSmallOrderedHashSet),
    pub visit_small_ordered_hash_map: unsafe fn(*mut ReadStringVisitor, *const TqSmallOrderedHashMap),
    pub visit_small_ordered_name_dictionary: unsafe fn(*mut ReadStringVisitor, *const TqSmallOrderedNameDictionary),
    pub visit_promise_reaction: unsafe fn(*mut ReadStringVisitor, *const TqPromiseReaction),
    pub visit_promise_reaction_job_task: unsafe fn(*mut ReadStringVisitor, *const TqPromiseReactionJobTask),
    pub visit_promise_fulfill_reaction_job_task:
        unsafe fn(*mut ReadStringVisitor, *const TqPromiseFulfillReactionJobTask),
    pub visit_promise_reject_reaction_job_task:
        unsafe fn(*mut ReadStringVisitor, *const TqPromiseRejectReactionJobTask),
    pub visit_promise_resolve_thenable_job_task:
        unsafe fn(*mut ReadStringVisitor, *const TqPromiseResolveThenableJobTask),
    pub visit_property_array: unsafe fn(*mut ReadStringVisitor, *const TqPropertyArray),
    pub visit_property_cell: unsafe fn(*mut ReadStringVisitor, *const TqPropertyCell),
    pub visit_property_descriptor_object: unsafe fn(*mut ReadStringVisitor, *const TqPropertyDescriptorObject),
    pub visit_prototype_info: unsafe fn(*mut ReadStringVisitor, *const TqPrototypeInfo),
    pub visit_script: unsafe fn(*mut ReadStringVisitor, *const TqScript),
    pub visit_preparse_data: unsafe fn(*mut ReadStringVisitor, *const TqPreparseData),
    pub visit_interpreter_data: unsafe fn(*mut ReadStringVisitor, *const TqInterpreterData),
    pub visit_shared_function_info: unsafe fn(*mut ReadStringVisitor, *const TqSharedFunctionInfo),
    pub visit_shared_function_info_wrapper: unsafe fn(*mut ReadStringVisitor, *const TqSharedFunctionInfoWrapper),
    pub visit_uncompiled_data: unsafe fn(*mut ReadStringVisitor, *const TqUncompiledData),
    pub visit_uncompiled_data_without_preparse_data:
        unsafe fn(*mut ReadStringVisitor, *const TqUncompiledDataWithoutPreparseData),
    pub visit_uncompiled_data_with_preparse_data:
        unsafe fn(*mut ReadStringVisitor, *const TqUncompiledDataWithPreparseData),
    pub visit_uncompiled_data_without_preparse_data_with_job:
        unsafe fn(*mut ReadStringVisitor, *const TqUncompiledDataWithoutPreparseDataWithJob),
    pub visit_uncompiled_data_with_preparse_data_and_job:
        unsafe fn(*mut ReadStringVisitor, *const TqUncompiledDataWithPreparseDataAndJob),
    pub visit_on_heap_basic_block_profiler_data:
        unsafe fn(*mut ReadStringVisitor, *const TqOnHeapBasicBlockProfilerData),
    pub visit_source_text_module: unsafe fn(*mut ReadStringVisitor, *const TqSourceTextModule),
    pub visit_module_request: unsafe fn(*mut ReadStringVisitor, *const TqModuleRequest),
    pub visit_source_text_module_info_entry: unsafe fn(*mut ReadStringVisitor, *const TqSourceTextModuleInfoEntry),
    pub visit_cons_string: unsafe fn(*mut ReadStringVisitor, *const TqConsString),
    pub visit_external_string: unsafe fn(*mut ReadStringVisitor, *const TqExternalString),
    pub visit_external_one_byte_string: unsafe fn(*mut ReadStringVisitor, *const TqExternalOneByteString),
    pub visit_external_two_byte_string: unsafe fn(*mut ReadStringVisitor, *const TqExternalTwoByteString),
    pub visit_internalized_string: unsafe fn(*mut ReadStringVisitor, *const TqInternalizedString),
    pub visit_seq_string: unsafe fn(*mut ReadStringVisitor, *const TqSeqString),
    pub visit_seq_one_byte_string: unsafe fn(*mut ReadStringVisitor, *const TqSeqOneByteString),
    pub visit_seq_two_byte_string: unsafe fn(*mut ReadStringVisitor, *const TqSeqTwoByteString),
    pub visit_sliced_string: unsafe fn(*mut ReadStringVisitor, *const TqSlicedString),
    pub visit_thin_string: unsafe fn(*mut ReadStringVisitor, *const TqThinString),
    pub visit_for_in_enumerator_holder: unsafe fn(*mut ReadStringVisitor, *const TqForInEnumeratorHolder),
    pub visit_swiss_name_dictionary: unsafe fn(*mut ReadStringVisitor, *const TqSwissNameDictionary),
    pub visit_synthetic_module: unsafe fn(*mut ReadStringVisitor, *const TqSyntheticModule),
    pub visit_template_object_description: unsafe fn(*mut ReadStringVisitor, *const TqTemplateObjectDescription),
    pub visit_function_template_rare_data: unsafe fn(*mut ReadStringVisitor, *const TqFunctionTemplateRareData),
    pub visit_object_template_info: unsafe fn(*mut ReadStringVisitor, *const TqObjectTemplateInfo),
    pub visit_dictionary_template_info: unsafe fn(*mut ReadStringVisitor, *const TqDictionaryTemplateInfo),
    pub visit_turbofan_type: unsafe fn(*mut ReadStringVisitor, *const TqTurbofanType),
    pub visit_turbofan_bitset_type: unsafe fn(*mut ReadStringVisitor, *const TqTurbofanBitsetType),
    pub visit_turbofan_union_type: unsafe fn(*mut ReadStringVisitor, *const TqTurbofanUnionType),
    pub visit_turbofan_range_type: unsafe fn(*mut ReadStringVisitor, *const TqTurbofanRangeType),
    pub visit_turbofan_heap_constant_type: unsafe fn(*mut ReadStringVisitor, *const TqTurbofanHeapConstantType),
    pub visit_turbofan_other_number_constant_type:
        unsafe fn(*mut ReadStringVisitor, *const TqTurbofanOtherNumberConstantType),
    pub visit_turboshaft_type: unsafe fn(*mut ReadStringVisitor, *const TqTurboshaftType),
    pub visit_turboshaft_word32_type: unsafe fn(*mut ReadStringVisitor, *const TqTurboshaftWord32Type),
    pub visit_turboshaft_word32_range_type: unsafe fn(*mut ReadStringVisitor, *const TqTurboshaftWord32RangeType),
    pub visit_turboshaft_word32_set_type: unsafe fn(*mut ReadStringVisitor, *const TqTurboshaftWord32SetType),
    pub visit_turboshaft_word64_type: unsafe fn(*mut ReadStringVisitor, *const TqTurboshaftWord64Type),
    pub visit_turboshaft_word64_range_type: unsafe fn(*mut ReadStringVisitor, *const TqTurboshaftWord64RangeType),
    pub visit_turboshaft_word64_set_type: unsafe fn(*mut ReadStringVisitor, *const TqTurboshaftWord64SetType),
    pub visit_turboshaft_float64_type: unsafe fn(*mut ReadStringVisitor, *const TqTurboshaftFloat64Type),
    pub visit_turboshaft_float64_range_type: unsafe fn(*mut ReadStringVisitor, *const TqTurboshaftFloat64RangeType),
    pub visit_turboshaft_float64_set_type: unsafe fn(*mut ReadStringVisitor, *const TqTurboshaftFloat64SetType),
    pub visit_sort_state: unsafe fn(*mut ReadStringVisitor, *const TqSortState),
    pub visit_jsv8_break_iterator: unsafe fn(*mut ReadStringVisitor, *const TqJSV8BreakIterator),
    pub visit_js_collator: unsafe fn(*mut ReadStringVisitor, *const TqJSCollator),
    pub visit_js_date_time_format: unsafe fn(*mut ReadStringVisitor, *const TqJSDateTimeFormat),
    pub visit_js_display_names: unsafe fn(*mut ReadStringVisitor, *const TqJSDisplayNames),
    pub visit_js_duration_format: unsafe fn(*mut ReadStringVisitor, *const TqJSDurationFormat),
    pub visit_js_list_format: unsafe fn(*mut ReadStringVisitor, *const TqJSListFormat),
    pub visit_js_locale: unsafe fn(*mut ReadStringVisitor, *const TqJSLocale),
    pub visit_js_number_format: unsafe fn(*mut ReadStringVisitor, *const TqJSNumberFormat),
    pub visit_js_plural_rules: unsafe fn(*mut ReadStringVisitor, *const TqJSPluralRules),
    pub visit_js_relative_time_format: unsafe fn(*mut ReadStringVisitor, *const TqJSRelativeTimeFormat),
    pub visit_js_segment_iterator: unsafe fn(*mut ReadStringVisitor, *const TqJSSegmentIterator),
    pub visit_js_segment_data_object: unsafe fn(*mut ReadStringVisitor, *const TqJSSegmentDataObject),
    pub visit_js_segment_data_object_with_is_word_like:
        unsafe fn(*mut ReadStringVisitor, *const TqJSSegmentDataObjectWithIsWordLike),
    pub visit_js_segmenter: unsafe fn(*mut ReadStringVisitor, *const TqJSSegmenter),
    pub visit_js_segments: unsafe fn(*mut ReadStringVisitor, *const TqJSSegments),
    pub visit_js_temporal_duration: unsafe fn(*mut ReadStringVisitor, *const TqJSTemporalDuration),
    pub visit_js_temporal_instant: unsafe fn(*mut ReadStringVisitor, *const TqJSTemporalInstant),
    pub visit_js_temporal_plain_date_time: unsafe fn(*mut ReadStringVisitor, *const TqJSTemporalPlainDateTime),
    pub visit_js_temporal_plain_date: unsafe fn(*mut ReadStringVisitor, *const TqJSTemporalPlainDate),
    pub visit_js_temporal_plain_month_day: unsafe fn(*mut ReadStringVisitor, *const TqJSTemporalPlainMonthDay),
    pub visit_js_temporal_plain_time: unsafe fn(*mut ReadStringVisitor, *const TqJSTemporalPlainTime),
    pub visit_js_temporal_plain_year_month: unsafe fn(*mut ReadStringVisitor, *const TqJSTemporalPlainYearMonth),
    pub visit_js_temporal_zoned_date_time: unsafe fn(*mut ReadStringVisitor, *const TqJSTemporalZonedDateTime),
    pub visit_wasm_import_data: unsafe fn(*mut ReadStringVisitor, *const TqWasmImportData),
    pub visit_wasm_instance_object: unsafe fn(*mut ReadStringVisitor, *const TqWasmInstanceObject),
    pub visit_wasm_fast_api_call_data: unsafe fn(*mut ReadStringVisitor, *const TqWasmFastApiCallData),
    pub visit_wasm_internal_function: unsafe fn(*mut ReadStringVisitor, *const TqWasmInternalFunction),
    pub visit_wasm_function_data: unsafe fn(*mut ReadStringVisitor, *const TqWasmFunctionData),
    pub visit_wasm_exported_function_data: unsafe fn(*mut ReadStringVisitor, *const TqWasmExportedFunctionData),
    pub visit_wasm_capi_function_data: unsafe fn(*mut ReadStringVisitor, *const TqWasmCapiFunctionData),
    pub visit_wasm_resume_data: unsafe fn(*mut ReadStringVisitor, *const TqWasmResumeData),
    pub visit_wasm_suspender_object: unsafe fn(*mut ReadStringVisitor, *const TqWasmSuspenderObject),
    pub visit_wasm_continuation_object: unsafe fn(*mut ReadStringVisitor, *const TqWasmContinuationObject),
    pub visit_wasm_stack_object: unsafe fn(*mut ReadStringVisitor, *const TqWasmStackObject),
    pub visit_wasm_exception_tag: unsafe fn(*mut ReadStringVisitor, *const TqWasmExceptionTag),
    pub visit_wasm_module_object: unsafe fn(*mut ReadStringVisitor, *const TqWasmModuleObject),
    pub visit_wasm_table_object: unsafe fn(*mut ReadStringVisitor, *const TqWasmTableObject),
    pub visit_wasm_memory_object: unsafe fn(*mut ReadStringVisitor, *const TqWasmMemoryObject),
    pub visit_wasm_global_object: unsafe fn(*mut ReadStringVisitor, *const TqWasmGlobalObject),
    pub visit_wasm_tag_object: unsafe fn(*mut ReadStringVisitor, *const TqWasmTagObject),
    pub visit_wasm_type_info: unsafe fn(*mut ReadStringVisitor, *const TqWasmTypeInfo),
    pub visit_wasm_object: unsafe fn(*mut ReadStringVisitor, *const TqWasmObject),
    pub visit_wasm_struct: unsafe fn(*mut ReadStringVisitor, *const TqWasmStruct),
    pub visit_wasm_array: unsafe fn(*mut ReadStringVisitor, *const TqWasmArray),
    pub visit_wasm_custom_map: unsafe fn(*mut ReadStringVisitor, *const TqWasmCustomMap),
    pub visit_wasm_custom_map_wrapper: unsafe fn(*mut ReadStringVisitor, *const TqWasmCustomMapWrapper),
    pub visit_wasm_string_view_iter: unsafe fn(*mut ReadStringVisitor, *const TqWasmStringViewIter),
    pub visit_wasm_suspending_object: unsafe fn(*mut ReadStringVisitor, *const TqWasmSuspendingObject),
}

impl rt::Destroy for ReadStringVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReadStringVisitor) { ReadStringVisitor::destroy(this) }
}

pub static READ_STRING_VISITOR_VTABLE: rt::Const<(rt::VTable<ReadStringVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: READ_STRING_VISITOR_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ReadStringVisitorVtable {
            visit_object: ReadStringVisitor::visit_object,
            visit_heap_object: |p0, p1| unsafe { TqObjectVisitor::visit_heap_object(p0 as *mut TqObjectVisitor, p1) },
            visit_fixed_array_base: |p0, p1| unsafe {
                TqObjectVisitor::visit_fixed_array_base(p0 as *mut TqObjectVisitor, p1)
            },
            visit_fixed_array: |p0, p1| unsafe { TqObjectVisitor::visit_fixed_array(p0 as *mut TqObjectVisitor, p1) },
            visit_primitive_heap_object: |p0, p1| unsafe {
                TqObjectVisitor::visit_primitive_heap_object(p0 as *mut TqObjectVisitor, p1)
            },
            visit_heap_number: |p0, p1| unsafe { TqObjectVisitor::visit_heap_number(p0 as *mut TqObjectVisitor, p1) },
            visit_name: |p0, p1| unsafe { TqObjectVisitor::visit_name(p0 as *mut TqObjectVisitor, p1) },
            visit_string: |p0, p1| unsafe { TqObjectVisitor::visit_string(p0 as *mut TqObjectVisitor, p1) },
            visit_symbol: |p0, p1| unsafe { TqObjectVisitor::visit_symbol(p0 as *mut TqObjectVisitor, p1) },
            visit_oddball: |p0, p1| unsafe { TqObjectVisitor::visit_oddball(p0 as *mut TqObjectVisitor, p1) },
            visit_boolean: |p0, p1| unsafe { TqObjectVisitor::visit_boolean(p0 as *mut TqObjectVisitor, p1) },
            visit_null: |p0, p1| unsafe { TqObjectVisitor::visit_null(p0 as *mut TqObjectVisitor, p1) },
            visit_undefined: |p0, p1| unsafe { TqObjectVisitor::visit_undefined(p0 as *mut TqObjectVisitor, p1) },
            visit_js_receiver: |p0, p1| unsafe { TqObjectVisitor::visit_js_receiver(p0 as *mut TqObjectVisitor, p1) },
            visit_context: |p0, p1| unsafe { TqObjectVisitor::visit_context(p0 as *mut TqObjectVisitor, p1) },
            visit_js_object: |p0, p1| unsafe { TqObjectVisitor::visit_js_object(p0 as *mut TqObjectVisitor, p1) },
            visit_js_object_with_embedder_slots: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_object_with_embedder_slots(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_promise: |p0, p1| unsafe { TqObjectVisitor::visit_js_promise(p0 as *mut TqObjectVisitor, p1) },
            visit_js_function_or_bound_function_or_wrapped_function: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_function_or_bound_function_or_wrapped_function(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_function: |p0, p1| unsafe { TqObjectVisitor::visit_js_function(p0 as *mut TqObjectVisitor, p1) },
            visit_trusted_object: |p0, p1| unsafe {
                TqObjectVisitor::visit_trusted_object(p0 as *mut TqObjectVisitor, p1)
            },
            visit_weak_fixed_array: |p0, p1| unsafe {
                TqObjectVisitor::visit_weak_fixed_array(p0 as *mut TqObjectVisitor, p1)
            },
            visit_foreign: |p0, p1| unsafe { TqObjectVisitor::visit_foreign(p0 as *mut TqObjectVisitor, p1) },
            visit_js_proxy: |p0, p1| unsafe { TqObjectVisitor::visit_js_proxy(p0 as *mut TqObjectVisitor, p1) },
            visit_js_bound_function: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_bound_function(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_wrapped_function: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_wrapped_function(p0 as *mut TqObjectVisitor, p1)
            },
            visit_jsapi_object_with_embedder_slots: |p0, p1| unsafe {
                TqObjectVisitor::visit_jsapi_object_with_embedder_slots(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_custom_elements_object: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_custom_elements_object(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_special_object: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_special_object(p0 as *mut TqObjectVisitor, p1)
            },
            visit_map: |p0, p1| unsafe { TqObjectVisitor::visit_map(p0 as *mut TqObjectVisitor, p1) },
            visit_weak_cell: |p0, p1| unsafe { TqObjectVisitor::visit_weak_cell(p0 as *mut TqObjectVisitor, p1) },
            visit_template_info: |p0, p1| unsafe {
                TqObjectVisitor::visit_template_info(p0 as *mut TqObjectVisitor, p1)
            },
            visit_template_info_with_properties: |p0, p1| unsafe {
                TqObjectVisitor::visit_template_info_with_properties(p0 as *mut TqObjectVisitor, p1)
            },
            visit_function_template_info: |p0, p1| unsafe {
                TqObjectVisitor::visit_function_template_info(p0 as *mut TqObjectVisitor, p1)
            },
            visit_wasm_func_ref: |p0, p1| unsafe {
                TqObjectVisitor::visit_wasm_func_ref(p0 as *mut TqObjectVisitor, p1)
            },
            visit_wasm_null: |p0, p1| unsafe { TqObjectVisitor::visit_wasm_null(p0 as *mut TqObjectVisitor, p1) },
            visit_js_collection: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_collection(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_set: |p0, p1| unsafe { TqObjectVisitor::visit_js_set(p0 as *mut TqObjectVisitor, p1) },
            visit_js_map: |p0, p1| unsafe { TqObjectVisitor::visit_js_map(p0 as *mut TqObjectVisitor, p1) },
            visit_struct: |p0, p1| unsafe { TqObjectVisitor::visit_struct(p0 as *mut TqObjectVisitor, p1) },
            visit_promise_capability: |p0, p1| unsafe {
                TqObjectVisitor::visit_promise_capability(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_array_buffer_view: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_array_buffer_view(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_typed_array: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_typed_array(p0 as *mut TqObjectVisitor, p1)
            },
            visit_data_handler: |p0, p1| unsafe { TqObjectVisitor::visit_data_handler(p0 as *mut TqObjectVisitor, p1) },
            visit_interceptor_info: |p0, p1| unsafe {
                TqObjectVisitor::visit_interceptor_info(p0 as *mut TqObjectVisitor, p1)
            },
            visit_access_check_info: |p0, p1| unsafe {
                TqObjectVisitor::visit_access_check_info(p0 as *mut TqObjectVisitor, p1)
            },
            visit_accessor_info: |p0, p1| unsafe {
                TqObjectVisitor::visit_accessor_info(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_arguments_object: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_arguments_object(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_sloppy_arguments_object: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_sloppy_arguments_object(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_strict_arguments_object: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_strict_arguments_object(p0 as *mut TqObjectVisitor, p1)
            },
            visit_sloppy_arguments_elements: |p0, p1| unsafe {
                TqObjectVisitor::visit_sloppy_arguments_elements(p0 as *mut TqObjectVisitor, p1)
            },
            visit_aliased_arguments_entry: |p0, p1| unsafe {
                TqObjectVisitor::visit_aliased_arguments_entry(p0 as *mut TqObjectVisitor, p1)
            },
            visit_call_site_info: |p0, p1| unsafe {
                TqObjectVisitor::visit_call_site_info(p0 as *mut TqObjectVisitor, p1)
            },
            visit_cell: |p0, p1| unsafe { TqObjectVisitor::visit_cell(p0 as *mut TqObjectVisitor, p1) },
            visit_weak_array_list: |p0, p1| unsafe {
                TqObjectVisitor::visit_weak_array_list(p0 as *mut TqObjectVisitor, p1)
            },
            visit_exposed_trusted_object: |p0, p1| unsafe {
                TqObjectVisitor::visit_exposed_trusted_object(p0 as *mut TqObjectVisitor, p1)
            },
            visit_bytecode_array: |p0, p1| unsafe {
                TqObjectVisitor::visit_bytecode_array(p0 as *mut TqObjectVisitor, p1)
            },
            visit_bytecode_wrapper: |p0, p1| unsafe {
                TqObjectVisitor::visit_bytecode_wrapper(p0 as *mut TqObjectVisitor, p1)
            },
            visit_script_context_table: |p0, p1| unsafe {
                TqObjectVisitor::visit_script_context_table(p0 as *mut TqObjectVisitor, p1)
            },
            visit_context_cell: |p0, p1| unsafe { TqObjectVisitor::visit_context_cell(p0 as *mut TqObjectVisitor, p1) },
            visit_scope_info: |p0, p1| unsafe { TqObjectVisitor::visit_scope_info(p0 as *mut TqObjectVisitor, p1) },
            visit_fixed_double_array: |p0, p1| unsafe {
                TqObjectVisitor::visit_fixed_double_array(p0 as *mut TqObjectVisitor, p1)
            },
            visit_byte_array: |p0, p1| unsafe { TqObjectVisitor::visit_byte_array(p0 as *mut TqObjectVisitor, p1) },
            visit_regexp_match_info: |p0, p1| unsafe {
                TqObjectVisitor::visit_regexp_match_info(p0 as *mut TqObjectVisitor, p1)
            },
            visit_cpp_heap_external_object: |p0, p1| unsafe {
                TqObjectVisitor::visit_cpp_heap_external_object(p0 as *mut TqObjectVisitor, p1)
            },
            visit_break_point: |p0, p1| unsafe { TqObjectVisitor::visit_break_point(p0 as *mut TqObjectVisitor, p1) },
            visit_break_point_info: |p0, p1| unsafe {
                TqObjectVisitor::visit_break_point_info(p0 as *mut TqObjectVisitor, p1)
            },
            visit_debug_info: |p0, p1| unsafe { TqObjectVisitor::visit_debug_info(p0 as *mut TqObjectVisitor, p1) },
            visit_coverage_info: |p0, p1| unsafe {
                TqObjectVisitor::visit_coverage_info(p0 as *mut TqObjectVisitor, p1)
            },
            visit_stack_frame_info: |p0, p1| unsafe {
                TqObjectVisitor::visit_stack_frame_info(p0 as *mut TqObjectVisitor, p1)
            },
            visit_stack_trace_info: |p0, p1| unsafe {
                TqObjectVisitor::visit_stack_trace_info(p0 as *mut TqObjectVisitor, p1)
            },
            visit_error_stack_data: |p0, p1| unsafe {
                TqObjectVisitor::visit_error_stack_data(p0 as *mut TqObjectVisitor, p1)
            },
            visit_debug_script_scope_info: |p0, p1| unsafe {
                TqObjectVisitor::visit_debug_script_scope_info(p0 as *mut TqObjectVisitor, p1)
            },
            visit_enum_cache: |p0, p1| unsafe { TqObjectVisitor::visit_enum_cache(p0 as *mut TqObjectVisitor, p1) },
            visit_descriptor_array: |p0, p1| unsafe {
                TqObjectVisitor::visit_descriptor_array(p0 as *mut TqObjectVisitor, p1)
            },
            visit_embedder_data_array: |p0, p1| unsafe {
                TqObjectVisitor::visit_embedder_data_array(p0 as *mut TqObjectVisitor, p1)
            },
            visit_feedback_cell: |p0, p1| unsafe {
                TqObjectVisitor::visit_feedback_cell(p0 as *mut TqObjectVisitor, p1)
            },
            visit_closure_feedback_cell_array: |p0, p1| unsafe {
                TqObjectVisitor::visit_closure_feedback_cell_array(p0 as *mut TqObjectVisitor, p1)
            },
            visit_feedback_vector: |p0, p1| unsafe {
                TqObjectVisitor::visit_feedback_vector(p0 as *mut TqObjectVisitor, p1)
            },
            visit_feedback_metadata: |p0, p1| unsafe {
                TqObjectVisitor::visit_feedback_metadata(p0 as *mut TqObjectVisitor, p1)
            },
            visit_trusted_fixed_array_base: |p0, p1| unsafe {
                TqObjectVisitor::visit_trusted_fixed_array_base(p0 as *mut TqObjectVisitor, p1)
            },
            visit_trusted_fixed_array: |p0, p1| unsafe {
                TqObjectVisitor::visit_trusted_fixed_array(p0 as *mut TqObjectVisitor, p1)
            },
            visit_protected_fixed_array: |p0, p1| unsafe {
                TqObjectVisitor::visit_protected_fixed_array(p0 as *mut TqObjectVisitor, p1)
            },
            visit_weak_homomorphic_fixed_array: |p0, p1| unsafe {
                TqObjectVisitor::visit_weak_homomorphic_fixed_array(p0 as *mut TqObjectVisitor, p1)
            },
            visit_trusted_weak_fixed_array: |p0, p1| unsafe {
                TqObjectVisitor::visit_trusted_weak_fixed_array(p0 as *mut TqObjectVisitor, p1)
            },
            visit_protected_weak_fixed_array: |p0, p1| unsafe {
                TqObjectVisitor::visit_protected_weak_fixed_array(p0 as *mut TqObjectVisitor, p1)
            },
            visit_array_list: |p0, p1| unsafe { TqObjectVisitor::visit_array_list(p0 as *mut TqObjectVisitor, p1) },
            visit_trusted_byte_array: |p0, p1| unsafe {
                TqObjectVisitor::visit_trusted_byte_array(p0 as *mut TqObjectVisitor, p1)
            },
            visit_trusted_foreign: |p0, p1| unsafe {
                TqObjectVisitor::visit_trusted_foreign(p0 as *mut TqObjectVisitor, p1)
            },
            visit_uninitialized_heap_number: |p0, p1| unsafe {
                TqObjectVisitor::visit_uninitialized_heap_number(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_array_buffer: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_array_buffer(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_detached_typed_array: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_detached_typed_array(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_data_view_or_rab_gsab_data_view: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_data_view_or_rab_gsab_data_view(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_data_view: |p0, p1| unsafe { TqObjectVisitor::visit_js_data_view(p0 as *mut TqObjectVisitor, p1) },
            visit_js_rab_gsab_data_view: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_rab_gsab_data_view(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_function_with_prototype: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_function_with_prototype(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_array_iterator: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_array_iterator(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_array: |p0, p1| unsafe { TqObjectVisitor::visit_js_array(p0 as *mut TqObjectVisitor, p1) },
            visit_template_literal_object: |p0, p1| unsafe {
                TqObjectVisitor::visit_template_literal_object(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_collection_iterator: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_collection_iterator(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_weak_collection: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_weak_collection(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_weak_set: |p0, p1| unsafe { TqObjectVisitor::visit_js_weak_set(p0 as *mut TqObjectVisitor, p1) },
            visit_js_weak_map: |p0, p1| unsafe { TqObjectVisitor::visit_js_weak_map(p0 as *mut TqObjectVisitor, p1) },
            visit_js_map_iterator: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_map_iterator(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_set_iterator: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_set_iterator(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_disposable_stack_base: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_disposable_stack_base(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_sync_disposable_stack: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_sync_disposable_stack(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_async_disposable_stack: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_async_disposable_stack(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_function_without_prototype: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_function_without_prototype(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_generator_object: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_generator_object(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_async_function_object: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_async_function_object(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_async_generator_object: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_async_generator_object(p0 as *mut TqObjectVisitor, p1)
            },
            visit_async_generator_request: |p0, p1| unsafe {
                TqObjectVisitor::visit_async_generator_request(p0 as *mut TqObjectVisitor, p1)
            },
            visit_extended_map: |p0, p1| unsafe { TqObjectVisitor::visit_extended_map(p0 as *mut TqObjectVisitor, p1) },
            visit_js_interceptor_map: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_interceptor_map(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_iterator_helper: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_iterator_helper(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_iterator_helper_simple: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_iterator_helper_simple(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_iterator_map_helper: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_iterator_map_helper(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_iterator_filter_helper: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_iterator_filter_helper(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_iterator_take_helper: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_iterator_take_helper(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_iterator_drop_helper: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_iterator_drop_helper(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_iterator_flat_map_helper: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_iterator_flat_map_helper(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_iterator_concat_helper: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_iterator_concat_helper(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_iterator_zip_helper: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_iterator_zip_helper(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_iterator_zip_keyed_helper: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_iterator_zip_keyed_helper(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_external_object: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_external_object(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_global_proxy: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_global_proxy(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_global_object: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_global_object(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_primitive_wrapper: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_primitive_wrapper(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_message_object: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_message_object(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_date: |p0, p1| unsafe { TqObjectVisitor::visit_js_date(p0 as *mut TqObjectVisitor, p1) },
            visit_js_async_from_sync_iterator: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_async_from_sync_iterator(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_string_iterator: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_string_iterator(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_valid_iterator_wrapper: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_valid_iterator_wrapper(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_proxy_revocable_result: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_proxy_revocable_result(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_raw_json: |p0, p1| unsafe { TqObjectVisitor::visit_js_raw_json(p0 as *mut TqObjectVisitor, p1) },
            visit_js_regexp_string_iterator: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_regexp_string_iterator(p0 as *mut TqObjectVisitor, p1)
            },
            visit_regexp_data: |p0, p1| unsafe { TqObjectVisitor::visit_regexp_data(p0 as *mut TqObjectVisitor, p1) },
            visit_atom_regexp_data: |p0, p1| unsafe {
                TqObjectVisitor::visit_atom_regexp_data(p0 as *mut TqObjectVisitor, p1)
            },
            visit_ir_regexp_data: |p0, p1| unsafe {
                TqObjectVisitor::visit_ir_regexp_data(p0 as *mut TqObjectVisitor, p1)
            },
            visit_regexp_data_wrapper: |p0, p1| unsafe {
                TqObjectVisitor::visit_regexp_data_wrapper(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_regexp: |p0, p1| unsafe { TqObjectVisitor::visit_js_regexp(p0 as *mut TqObjectVisitor, p1) },
            visit_js_regexp_result: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_regexp_result(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_regexp_result_with_indices: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_regexp_result_with_indices(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_regexp_result_indices: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_regexp_result_indices(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_shadow_realm: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_shadow_realm(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_finalization_registry: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_finalization_registry(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_weak_ref: |p0, p1| unsafe { TqObjectVisitor::visit_js_weak_ref(p0 as *mut TqObjectVisitor, p1) },
            visit_object_boilerplate_description: |p0, p1| unsafe {
                TqObjectVisitor::visit_object_boilerplate_description(p0 as *mut TqObjectVisitor, p1)
            },
            visit_array_boilerplate_description: |p0, p1| unsafe {
                TqObjectVisitor::visit_array_boilerplate_description(p0 as *mut TqObjectVisitor, p1)
            },
            visit_regexp_boilerplate_description: |p0, p1| unsafe {
                TqObjectVisitor::visit_regexp_boilerplate_description(p0 as *mut TqObjectVisitor, p1)
            },
            visit_class_boilerplate: |p0, p1| unsafe {
                TqObjectVisitor::visit_class_boilerplate(p0 as *mut TqObjectVisitor, p1)
            },
            visit_prototype_shared_closure_info: |p0, p1| unsafe {
                TqObjectVisitor::visit_prototype_shared_closure_info(p0 as *mut TqObjectVisitor, p1)
            },
            visit_cpp_gc_managed_base: |p0, p1| unsafe {
                TqObjectVisitor::visit_cpp_gc_managed_base(p0 as *mut TqObjectVisitor, p1)
            },
            visit_mega_dom_handler: |p0, p1| unsafe {
                TqObjectVisitor::visit_mega_dom_handler(p0 as *mut TqObjectVisitor, p1)
            },
            visit_microtask: |p0, p1| unsafe { TqObjectVisitor::visit_microtask(p0 as *mut TqObjectVisitor, p1) },
            visit_callback_task: |p0, p1| unsafe {
                TqObjectVisitor::visit_callback_task(p0 as *mut TqObjectVisitor, p1)
            },
            visit_callable_task: |p0, p1| unsafe {
                TqObjectVisitor::visit_callable_task(p0 as *mut TqObjectVisitor, p1)
            },
            visit_async_resume_task: |p0, p1| unsafe {
                TqObjectVisitor::visit_async_resume_task(p0 as *mut TqObjectVisitor, p1)
            },
            visit_module: |p0, p1| unsafe { TqObjectVisitor::visit_module(p0 as *mut TqObjectVisitor, p1) },
            visit_js_module_namespace: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_module_namespace(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_deferred_module_namespace: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_deferred_module_namespace(p0 as *mut TqObjectVisitor, p1)
            },
            visit_script_or_module: |p0, p1| unsafe {
                TqObjectVisitor::visit_script_or_module(p0 as *mut TqObjectVisitor, p1)
            },
            visit_true: |p0, p1| unsafe { TqObjectVisitor::visit_true(p0 as *mut TqObjectVisitor, p1) },
            visit_false: |p0, p1| unsafe { TqObjectVisitor::visit_false(p0 as *mut TqObjectVisitor, p1) },
            visit_small_ordered_hash_table: |p0, p1| unsafe {
                TqObjectVisitor::visit_small_ordered_hash_table(p0 as *mut TqObjectVisitor, p1)
            },
            visit_small_ordered_hash_set: |p0, p1| unsafe {
                TqObjectVisitor::visit_small_ordered_hash_set(p0 as *mut TqObjectVisitor, p1)
            },
            visit_small_ordered_hash_map: |p0, p1| unsafe {
                TqObjectVisitor::visit_small_ordered_hash_map(p0 as *mut TqObjectVisitor, p1)
            },
            visit_small_ordered_name_dictionary: |p0, p1| unsafe {
                TqObjectVisitor::visit_small_ordered_name_dictionary(p0 as *mut TqObjectVisitor, p1)
            },
            visit_promise_reaction: |p0, p1| unsafe {
                TqObjectVisitor::visit_promise_reaction(p0 as *mut TqObjectVisitor, p1)
            },
            visit_promise_reaction_job_task: |p0, p1| unsafe {
                TqObjectVisitor::visit_promise_reaction_job_task(p0 as *mut TqObjectVisitor, p1)
            },
            visit_promise_fulfill_reaction_job_task: |p0, p1| unsafe {
                TqObjectVisitor::visit_promise_fulfill_reaction_job_task(p0 as *mut TqObjectVisitor, p1)
            },
            visit_promise_reject_reaction_job_task: |p0, p1| unsafe {
                TqObjectVisitor::visit_promise_reject_reaction_job_task(p0 as *mut TqObjectVisitor, p1)
            },
            visit_promise_resolve_thenable_job_task: |p0, p1| unsafe {
                TqObjectVisitor::visit_promise_resolve_thenable_job_task(p0 as *mut TqObjectVisitor, p1)
            },
            visit_property_array: |p0, p1| unsafe {
                TqObjectVisitor::visit_property_array(p0 as *mut TqObjectVisitor, p1)
            },
            visit_property_cell: |p0, p1| unsafe {
                TqObjectVisitor::visit_property_cell(p0 as *mut TqObjectVisitor, p1)
            },
            visit_property_descriptor_object: |p0, p1| unsafe {
                TqObjectVisitor::visit_property_descriptor_object(p0 as *mut TqObjectVisitor, p1)
            },
            visit_prototype_info: |p0, p1| unsafe {
                TqObjectVisitor::visit_prototype_info(p0 as *mut TqObjectVisitor, p1)
            },
            visit_script: |p0, p1| unsafe { TqObjectVisitor::visit_script(p0 as *mut TqObjectVisitor, p1) },
            visit_preparse_data: |p0, p1| unsafe {
                TqObjectVisitor::visit_preparse_data(p0 as *mut TqObjectVisitor, p1)
            },
            visit_interpreter_data: |p0, p1| unsafe {
                TqObjectVisitor::visit_interpreter_data(p0 as *mut TqObjectVisitor, p1)
            },
            visit_shared_function_info: |p0, p1| unsafe {
                TqObjectVisitor::visit_shared_function_info(p0 as *mut TqObjectVisitor, p1)
            },
            visit_shared_function_info_wrapper: |p0, p1| unsafe {
                TqObjectVisitor::visit_shared_function_info_wrapper(p0 as *mut TqObjectVisitor, p1)
            },
            visit_uncompiled_data: |p0, p1| unsafe {
                TqObjectVisitor::visit_uncompiled_data(p0 as *mut TqObjectVisitor, p1)
            },
            visit_uncompiled_data_without_preparse_data: |p0, p1| unsafe {
                TqObjectVisitor::visit_uncompiled_data_without_preparse_data(p0 as *mut TqObjectVisitor, p1)
            },
            visit_uncompiled_data_with_preparse_data: |p0, p1| unsafe {
                TqObjectVisitor::visit_uncompiled_data_with_preparse_data(p0 as *mut TqObjectVisitor, p1)
            },
            visit_uncompiled_data_without_preparse_data_with_job: |p0, p1| unsafe {
                TqObjectVisitor::visit_uncompiled_data_without_preparse_data_with_job(p0 as *mut TqObjectVisitor, p1)
            },
            visit_uncompiled_data_with_preparse_data_and_job: |p0, p1| unsafe {
                TqObjectVisitor::visit_uncompiled_data_with_preparse_data_and_job(p0 as *mut TqObjectVisitor, p1)
            },
            visit_on_heap_basic_block_profiler_data: |p0, p1| unsafe {
                TqObjectVisitor::visit_on_heap_basic_block_profiler_data(p0 as *mut TqObjectVisitor, p1)
            },
            visit_source_text_module: |p0, p1| unsafe {
                TqObjectVisitor::visit_source_text_module(p0 as *mut TqObjectVisitor, p1)
            },
            visit_module_request: |p0, p1| unsafe {
                TqObjectVisitor::visit_module_request(p0 as *mut TqObjectVisitor, p1)
            },
            visit_source_text_module_info_entry: |p0, p1| unsafe {
                TqObjectVisitor::visit_source_text_module_info_entry(p0 as *mut TqObjectVisitor, p1)
            },
            visit_cons_string: ReadStringVisitor::visit_cons_string,
            visit_external_string: |p0, p1| unsafe {
                TqObjectVisitor::visit_external_string(p0 as *mut TqObjectVisitor, p1)
            },
            visit_external_one_byte_string: ReadStringVisitor::visit_external_one_byte_string,
            visit_external_two_byte_string: ReadStringVisitor::visit_external_two_byte_string,
            visit_internalized_string: |p0, p1| unsafe {
                TqObjectVisitor::visit_internalized_string(p0 as *mut TqObjectVisitor, p1)
            },
            visit_seq_string: |p0, p1| unsafe { TqObjectVisitor::visit_seq_string(p0 as *mut TqObjectVisitor, p1) },
            visit_seq_one_byte_string: ReadStringVisitor::visit_seq_one_byte_string,
            visit_seq_two_byte_string: ReadStringVisitor::visit_seq_two_byte_string,
            visit_sliced_string: ReadStringVisitor::visit_sliced_string,
            visit_thin_string: ReadStringVisitor::visit_thin_string,
            visit_for_in_enumerator_holder: |p0, p1| unsafe {
                TqObjectVisitor::visit_for_in_enumerator_holder(p0 as *mut TqObjectVisitor, p1)
            },
            visit_swiss_name_dictionary: |p0, p1| unsafe {
                TqObjectVisitor::visit_swiss_name_dictionary(p0 as *mut TqObjectVisitor, p1)
            },
            visit_synthetic_module: |p0, p1| unsafe {
                TqObjectVisitor::visit_synthetic_module(p0 as *mut TqObjectVisitor, p1)
            },
            visit_template_object_description: |p0, p1| unsafe {
                TqObjectVisitor::visit_template_object_description(p0 as *mut TqObjectVisitor, p1)
            },
            visit_function_template_rare_data: |p0, p1| unsafe {
                TqObjectVisitor::visit_function_template_rare_data(p0 as *mut TqObjectVisitor, p1)
            },
            visit_object_template_info: |p0, p1| unsafe {
                TqObjectVisitor::visit_object_template_info(p0 as *mut TqObjectVisitor, p1)
            },
            visit_dictionary_template_info: |p0, p1| unsafe {
                TqObjectVisitor::visit_dictionary_template_info(p0 as *mut TqObjectVisitor, p1)
            },
            visit_turbofan_type: |p0, p1| unsafe {
                TqObjectVisitor::visit_turbofan_type(p0 as *mut TqObjectVisitor, p1)
            },
            visit_turbofan_bitset_type: |p0, p1| unsafe {
                TqObjectVisitor::visit_turbofan_bitset_type(p0 as *mut TqObjectVisitor, p1)
            },
            visit_turbofan_union_type: |p0, p1| unsafe {
                TqObjectVisitor::visit_turbofan_union_type(p0 as *mut TqObjectVisitor, p1)
            },
            visit_turbofan_range_type: |p0, p1| unsafe {
                TqObjectVisitor::visit_turbofan_range_type(p0 as *mut TqObjectVisitor, p1)
            },
            visit_turbofan_heap_constant_type: |p0, p1| unsafe {
                TqObjectVisitor::visit_turbofan_heap_constant_type(p0 as *mut TqObjectVisitor, p1)
            },
            visit_turbofan_other_number_constant_type: |p0, p1| unsafe {
                TqObjectVisitor::visit_turbofan_other_number_constant_type(p0 as *mut TqObjectVisitor, p1)
            },
            visit_turboshaft_type: |p0, p1| unsafe {
                TqObjectVisitor::visit_turboshaft_type(p0 as *mut TqObjectVisitor, p1)
            },
            visit_turboshaft_word32_type: |p0, p1| unsafe {
                TqObjectVisitor::visit_turboshaft_word32_type(p0 as *mut TqObjectVisitor, p1)
            },
            visit_turboshaft_word32_range_type: |p0, p1| unsafe {
                TqObjectVisitor::visit_turboshaft_word32_range_type(p0 as *mut TqObjectVisitor, p1)
            },
            visit_turboshaft_word32_set_type: |p0, p1| unsafe {
                TqObjectVisitor::visit_turboshaft_word32_set_type(p0 as *mut TqObjectVisitor, p1)
            },
            visit_turboshaft_word64_type: |p0, p1| unsafe {
                TqObjectVisitor::visit_turboshaft_word64_type(p0 as *mut TqObjectVisitor, p1)
            },
            visit_turboshaft_word64_range_type: |p0, p1| unsafe {
                TqObjectVisitor::visit_turboshaft_word64_range_type(p0 as *mut TqObjectVisitor, p1)
            },
            visit_turboshaft_word64_set_type: |p0, p1| unsafe {
                TqObjectVisitor::visit_turboshaft_word64_set_type(p0 as *mut TqObjectVisitor, p1)
            },
            visit_turboshaft_float64_type: |p0, p1| unsafe {
                TqObjectVisitor::visit_turboshaft_float64_type(p0 as *mut TqObjectVisitor, p1)
            },
            visit_turboshaft_float64_range_type: |p0, p1| unsafe {
                TqObjectVisitor::visit_turboshaft_float64_range_type(p0 as *mut TqObjectVisitor, p1)
            },
            visit_turboshaft_float64_set_type: |p0, p1| unsafe {
                TqObjectVisitor::visit_turboshaft_float64_set_type(p0 as *mut TqObjectVisitor, p1)
            },
            visit_sort_state: |p0, p1| unsafe { TqObjectVisitor::visit_sort_state(p0 as *mut TqObjectVisitor, p1) },
            visit_jsv8_break_iterator: |p0, p1| unsafe {
                TqObjectVisitor::visit_jsv8_break_iterator(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_collator: |p0, p1| unsafe { TqObjectVisitor::visit_js_collator(p0 as *mut TqObjectVisitor, p1) },
            visit_js_date_time_format: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_date_time_format(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_display_names: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_display_names(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_duration_format: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_duration_format(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_list_format: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_list_format(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_locale: |p0, p1| unsafe { TqObjectVisitor::visit_js_locale(p0 as *mut TqObjectVisitor, p1) },
            visit_js_number_format: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_number_format(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_plural_rules: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_plural_rules(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_relative_time_format: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_relative_time_format(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_segment_iterator: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_segment_iterator(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_segment_data_object: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_segment_data_object(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_segment_data_object_with_is_word_like: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_segment_data_object_with_is_word_like(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_segmenter: |p0, p1| unsafe { TqObjectVisitor::visit_js_segmenter(p0 as *mut TqObjectVisitor, p1) },
            visit_js_segments: |p0, p1| unsafe { TqObjectVisitor::visit_js_segments(p0 as *mut TqObjectVisitor, p1) },
            visit_js_temporal_duration: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_temporal_duration(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_temporal_instant: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_temporal_instant(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_temporal_plain_date_time: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_temporal_plain_date_time(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_temporal_plain_date: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_temporal_plain_date(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_temporal_plain_month_day: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_temporal_plain_month_day(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_temporal_plain_time: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_temporal_plain_time(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_temporal_plain_year_month: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_temporal_plain_year_month(p0 as *mut TqObjectVisitor, p1)
            },
            visit_js_temporal_zoned_date_time: |p0, p1| unsafe {
                TqObjectVisitor::visit_js_temporal_zoned_date_time(p0 as *mut TqObjectVisitor, p1)
            },
            visit_wasm_import_data: |p0, p1| unsafe {
                TqObjectVisitor::visit_wasm_import_data(p0 as *mut TqObjectVisitor, p1)
            },
            visit_wasm_instance_object: |p0, p1| unsafe {
                TqObjectVisitor::visit_wasm_instance_object(p0 as *mut TqObjectVisitor, p1)
            },
            visit_wasm_fast_api_call_data: |p0, p1| unsafe {
                TqObjectVisitor::visit_wasm_fast_api_call_data(p0 as *mut TqObjectVisitor, p1)
            },
            visit_wasm_internal_function: |p0, p1| unsafe {
                TqObjectVisitor::visit_wasm_internal_function(p0 as *mut TqObjectVisitor, p1)
            },
            visit_wasm_function_data: |p0, p1| unsafe {
                TqObjectVisitor::visit_wasm_function_data(p0 as *mut TqObjectVisitor, p1)
            },
            visit_wasm_exported_function_data: |p0, p1| unsafe {
                TqObjectVisitor::visit_wasm_exported_function_data(p0 as *mut TqObjectVisitor, p1)
            },
            visit_wasm_capi_function_data: |p0, p1| unsafe {
                TqObjectVisitor::visit_wasm_capi_function_data(p0 as *mut TqObjectVisitor, p1)
            },
            visit_wasm_resume_data: |p0, p1| unsafe {
                TqObjectVisitor::visit_wasm_resume_data(p0 as *mut TqObjectVisitor, p1)
            },
            visit_wasm_suspender_object: |p0, p1| unsafe {
                TqObjectVisitor::visit_wasm_suspender_object(p0 as *mut TqObjectVisitor, p1)
            },
            visit_wasm_continuation_object: |p0, p1| unsafe {
                TqObjectVisitor::visit_wasm_continuation_object(p0 as *mut TqObjectVisitor, p1)
            },
            visit_wasm_stack_object: |p0, p1| unsafe {
                TqObjectVisitor::visit_wasm_stack_object(p0 as *mut TqObjectVisitor, p1)
            },
            visit_wasm_exception_tag: |p0, p1| unsafe {
                TqObjectVisitor::visit_wasm_exception_tag(p0 as *mut TqObjectVisitor, p1)
            },
            visit_wasm_module_object: |p0, p1| unsafe {
                TqObjectVisitor::visit_wasm_module_object(p0 as *mut TqObjectVisitor, p1)
            },
            visit_wasm_table_object: |p0, p1| unsafe {
                TqObjectVisitor::visit_wasm_table_object(p0 as *mut TqObjectVisitor, p1)
            },
            visit_wasm_memory_object: |p0, p1| unsafe {
                TqObjectVisitor::visit_wasm_memory_object(p0 as *mut TqObjectVisitor, p1)
            },
            visit_wasm_global_object: |p0, p1| unsafe {
                TqObjectVisitor::visit_wasm_global_object(p0 as *mut TqObjectVisitor, p1)
            },
            visit_wasm_tag_object: |p0, p1| unsafe {
                TqObjectVisitor::visit_wasm_tag_object(p0 as *mut TqObjectVisitor, p1)
            },
            visit_wasm_type_info: |p0, p1| unsafe {
                TqObjectVisitor::visit_wasm_type_info(p0 as *mut TqObjectVisitor, p1)
            },
            visit_wasm_object: |p0, p1| unsafe { TqObjectVisitor::visit_wasm_object(p0 as *mut TqObjectVisitor, p1) },
            visit_wasm_struct: |p0, p1| unsafe { TqObjectVisitor::visit_wasm_struct(p0 as *mut TqObjectVisitor, p1) },
            visit_wasm_array: |p0, p1| unsafe { TqObjectVisitor::visit_wasm_array(p0 as *mut TqObjectVisitor, p1) },
            visit_wasm_custom_map: |p0, p1| unsafe {
                TqObjectVisitor::visit_wasm_custom_map(p0 as *mut TqObjectVisitor, p1)
            },
            visit_wasm_custom_map_wrapper: |p0, p1| unsafe {
                TqObjectVisitor::visit_wasm_custom_map_wrapper(p0 as *mut TqObjectVisitor, p1)
            },
            visit_wasm_string_view_iter: |p0, p1| unsafe {
                TqObjectVisitor::visit_wasm_string_view_iter(p0 as *mut TqObjectVisitor, p1)
            },
            visit_wasm_suspending_object: |p0, p1| unsafe {
                TqObjectVisitor::visit_wasm_suspending_object(p0 as *mut TqObjectVisitor, p1)
            },
        },
    },));

rt::forward!(ReadStringVisitor as ReadStringCharacters<u16>: read_string_characters(this: *mut Self, object: *const TqString, data_address: usize) = Self::read_string_characters_u16);
rt::forward!(ReadStringVisitor as ReadStringCharacters<i8>: read_string_characters(this: *mut Self, object: *const TqString, data_address: usize) = Self::read_string_characters_i8);

pub trait GetCharsAddress: Sized {
    unsafe fn get_chars_address(this: *const Self) -> usize;
}

pub trait ReadStringCharacters<TChar>: Sized {
    unsafe fn read_string_characters(this: *mut ReadStringVisitor, object: *const TqString, data_address: usize);
}

/// An object visitor that supplies extra information for some types.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddInfoVisitor {
    pub base: TqObjectVisitor,
    // Inputs used by this visitor:
    pub accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    pub heap_addresses: *const HeapAddresses,
    // Outputs generated by this visitor:
    /// A brief description of the object.
    pub brief: string,
    /// A list of extra properties to append after the automatic ones that are
    /// created for all Torque-defined class fields.
    pub properties: VectorObjectProperty,
}

impl AddInfoVisitor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(ADD_INFO_VISITOR_VTABLE);
        VectorObjectProperty::destroy_5(&raw mut (*this).properties);
        string::destroy(&raw mut (*this).brief);
    }

    /// Returns a descriptive string and a list of properties for the given object.
    /// Both may be empty, and are meant as an addition or a replacement for,
    /// the Torque-generated data about the object.
    #[inline]
    pub unsafe fn visit(
        ret: *mut pair<string, VectorObjectProperty>,
        object: *const TqObject,
        accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
        heap_addresses: *const HeapAddresses,
    ) {
        rt::scoped!(Self, visitor = Self::new(accessor, heap_addresses));
        TqObject::dyn_visit(object, &raw mut visitor as *mut TqObjectVisitor);
        *ret = pair::<string, VectorObjectProperty>::with_u1_move_3::<*mut string>(
            &raw mut visitor.brief,
            &raw mut visitor.properties,
        );
    }

    #[inline]
    pub unsafe fn visit_string_impl(this: *mut Self, object: *const TqString, is_sequential: bool) {
        let mut visit_result = rt::room!(ReadStringVisitorResult);
        ReadStringVisitor::visit(&raw mut visit_result, (*this).accessor, (*this).heap_addresses, object);
        let _visit_result = rt::guard(&raw mut visit_result);
        rt::object!(
            str_ = OptionalStringBasicString::construct_copy_optional(&raw const visit_result.maybe_truncated_string)
        );
        if __optional_storage_base::<string, __optional_destruct_base<string>>::has_value(
            &raw const (*str_).base.base.base.base.base,
        ) {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                add_str_string(
                    t_2.p(),
                    {
                        add_str_copy(t.p(), c"\"".as_ptr(), OptionalStringBasicString::deref_mut(str_));
                        t.live()
                    },
                    c"\"".as_ptr(),
                );
                string::assign_move(&raw mut (*this).brief, t_2.live());
            }
        }
        // Sequential strings already have a "chars" property based on the Torque
        // type definition, so there's no need to duplicate it. Otherwise, it is
        // useful to display a pointer to the flattened character data if possible.
        if !is_sequential && visit_result.maybe_raw_characters_property.to_bool() {
            VectorObjectProperty::push_back(
                &raw mut (*this).properties,
                &raw mut visit_result.maybe_raw_characters_property,
            );
        }
    }

    #[inline]
    pub unsafe fn visit_string(this: *mut Self, object: *const TqString) {
        Self::visit_string_impl(this, object, /* is_sequential= */ false);
    }

    #[inline]
    pub unsafe fn visit_seq_string(this: *mut Self, object: *const TqSeqString) {
        Self::visit_string_impl(this, object as *const TqString, /* is_sequential= */ true);
    }

    #[inline]
    pub unsafe fn visit_js_object(this: *mut Self, object: *const TqJSObject) {
        // JSObject and its subclasses can be followed directly by an array of
        // property values. The start and end offsets of those values are described
        // by a pair of values in its Map.
        let map_ptr = TqHeapObject::get_map_value(&raw const (*object).base.base, (*this).accessor);
        if !matches!(map_ptr.validity, MemoryAccessResult::Ok) {
            // Can't read the JSObject. Nothing useful to do.
            return;
        }
        let map = TqMap::new(map_ptr.value);
        // On JSObject instances, this value is the start of in-object properties.
        // The constructor function index option is only for primitives.
        let start_offset =
            TqMap::get_inobject_properties_start_or_constructor_function_index_value(&raw const map, (*this).accessor);
        // The total size of the object in memory. This may include over-allocated
        // expansion space that doesn't correspond to any user-accessible property.
        let instance_size = TqMap::get_instance_size_in_words_value(&raw const map, (*this).accessor);
        if !matches!(start_offset.validity, MemoryAccessResult::Ok)
            || !matches!(instance_size.validity, MemoryAccessResult::Ok)
        {
            // Can't read the Map. Nothing useful to do.
            return;
        }
        let mut num_properties = instance_size.value as i32 - start_offset.value as i32;
        if num_properties > 0 {
            VectorObjectProperty::push_back(
                &raw mut (*this).properties,
                &mut rt::scoped(make_unique_with_args_i32_2::<21>(
                    rt::literal(b"in-object properties\0"),
                    OBJECT_AS_STORED_IN_HEAP.p(),
                    &mut TqHeapObject::get_map_address(&raw const (*object).base.base)
                        .wrapping_add((start_offset.value as i32 * TAGGED_SIZE) as usize),
                    &raw mut num_properties,
                    TAGGED_SIZE_STATIC.p(),
                    &mut rt::scoped(VectorStructProperty::new()).0,
                    &mut PropertyKind::ArrayOfKnownSize,
                ))
                .0,
            );
        }
    }

    #[inline]
    pub unsafe fn new(
        accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
        heap_addresses: *const HeapAddresses,
    ) -> Self {
        let mut this = Self {
            base: TqObjectVisitor::new(),
            accessor,
            heap_addresses,
            brief: string::new(),
            properties: VectorObjectProperty::new(),
        };
        this.base.vptr = rt::table!(ADD_INFO_VISITOR_VTABLE);
        this
    }
}

pub static ADD_INFO_VISITOR_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal21debug_helper_internal14AddInfoVisitorE", TQ_OBJECT_VISITOR_TYPE_INFO.p()),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddInfoVisitorVtable {
    pub visit_object: unsafe fn(*mut AddInfoVisitor, *const TqObject),
    pub visit_heap_object: unsafe fn(*mut AddInfoVisitor, *const TqHeapObject),
    pub visit_fixed_array_base: unsafe fn(*mut AddInfoVisitor, *const TqFixedArrayBase),
    pub visit_fixed_array: unsafe fn(*mut AddInfoVisitor, *const TqFixedArray),
    pub visit_primitive_heap_object: unsafe fn(*mut AddInfoVisitor, *const TqPrimitiveHeapObject),
    pub visit_heap_number: unsafe fn(*mut AddInfoVisitor, *const TqHeapNumber),
    pub visit_name: unsafe fn(*mut AddInfoVisitor, *const TqName),
    pub visit_string: unsafe fn(*mut AddInfoVisitor, *const TqString),
    pub visit_symbol: unsafe fn(*mut AddInfoVisitor, *const TqSymbol),
    pub visit_oddball: unsafe fn(*mut AddInfoVisitor, *const TqOddball),
    pub visit_boolean: unsafe fn(*mut AddInfoVisitor, *const TqBoolean),
    pub visit_null: unsafe fn(*mut AddInfoVisitor, *const TqNull),
    pub visit_undefined: unsafe fn(*mut AddInfoVisitor, *const TqUndefined),
    pub visit_js_receiver: unsafe fn(*mut AddInfoVisitor, *const TqJSReceiver),
    pub visit_context: unsafe fn(*mut AddInfoVisitor, *const TqContext),
    pub visit_js_object: unsafe fn(*mut AddInfoVisitor, *const TqJSObject),
    pub visit_js_object_with_embedder_slots: unsafe fn(*mut AddInfoVisitor, *const TqJSObjectWithEmbedderSlots),
    pub visit_js_promise: unsafe fn(*mut AddInfoVisitor, *const TqJSPromise),
    pub visit_js_function_or_bound_function_or_wrapped_function:
        unsafe fn(*mut AddInfoVisitor, *const TqJSFunctionOrBoundFunctionOrWrappedFunction),
    pub visit_js_function: unsafe fn(*mut AddInfoVisitor, *const TqJSFunction),
    pub visit_trusted_object: unsafe fn(*mut AddInfoVisitor, *const TqTrustedObject),
    pub visit_weak_fixed_array: unsafe fn(*mut AddInfoVisitor, *const TqWeakFixedArray),
    pub visit_foreign: unsafe fn(*mut AddInfoVisitor, *const TqForeign),
    pub visit_js_proxy: unsafe fn(*mut AddInfoVisitor, *const TqJSProxy),
    pub visit_js_bound_function: unsafe fn(*mut AddInfoVisitor, *const TqJSBoundFunction),
    pub visit_js_wrapped_function: unsafe fn(*mut AddInfoVisitor, *const TqJSWrappedFunction),
    pub visit_jsapi_object_with_embedder_slots: unsafe fn(*mut AddInfoVisitor, *const TqJSAPIObjectWithEmbedderSlots),
    pub visit_js_custom_elements_object: unsafe fn(*mut AddInfoVisitor, *const TqJSCustomElementsObject),
    pub visit_js_special_object: unsafe fn(*mut AddInfoVisitor, *const TqJSSpecialObject),
    pub visit_map: unsafe fn(*mut AddInfoVisitor, *const TqMap),
    pub visit_weak_cell: unsafe fn(*mut AddInfoVisitor, *const TqWeakCell),
    pub visit_template_info: unsafe fn(*mut AddInfoVisitor, *const TqTemplateInfo),
    pub visit_template_info_with_properties: unsafe fn(*mut AddInfoVisitor, *const TqTemplateInfoWithProperties),
    pub visit_function_template_info: unsafe fn(*mut AddInfoVisitor, *const TqFunctionTemplateInfo),
    pub visit_wasm_func_ref: unsafe fn(*mut AddInfoVisitor, *const TqWasmFuncRef),
    pub visit_wasm_null: unsafe fn(*mut AddInfoVisitor, *const TqWasmNull),
    pub visit_js_collection: unsafe fn(*mut AddInfoVisitor, *const TqJSCollection),
    pub visit_js_set: unsafe fn(*mut AddInfoVisitor, *const TqJSSet),
    pub visit_js_map: unsafe fn(*mut AddInfoVisitor, *const TqJSMap),
    pub visit_struct: unsafe fn(*mut AddInfoVisitor, *const TqStruct),
    pub visit_promise_capability: unsafe fn(*mut AddInfoVisitor, *const TqPromiseCapability),
    pub visit_js_array_buffer_view: unsafe fn(*mut AddInfoVisitor, *const TqJSArrayBufferView),
    pub visit_js_typed_array: unsafe fn(*mut AddInfoVisitor, *const TqJSTypedArray),
    pub visit_data_handler: unsafe fn(*mut AddInfoVisitor, *const TqDataHandler),
    pub visit_interceptor_info: unsafe fn(*mut AddInfoVisitor, *const TqInterceptorInfo),
    pub visit_access_check_info: unsafe fn(*mut AddInfoVisitor, *const TqAccessCheckInfo),
    pub visit_accessor_info: unsafe fn(*mut AddInfoVisitor, *const TqAccessorInfo),
    pub visit_js_arguments_object: unsafe fn(*mut AddInfoVisitor, *const TqJSArgumentsObject),
    pub visit_js_sloppy_arguments_object: unsafe fn(*mut AddInfoVisitor, *const TqJSSloppyArgumentsObject),
    pub visit_js_strict_arguments_object: unsafe fn(*mut AddInfoVisitor, *const TqJSStrictArgumentsObject),
    pub visit_sloppy_arguments_elements: unsafe fn(*mut AddInfoVisitor, *const TqSloppyArgumentsElements),
    pub visit_aliased_arguments_entry: unsafe fn(*mut AddInfoVisitor, *const TqAliasedArgumentsEntry),
    pub visit_call_site_info: unsafe fn(*mut AddInfoVisitor, *const TqCallSiteInfo),
    pub visit_cell: unsafe fn(*mut AddInfoVisitor, *const TqCell),
    pub visit_weak_array_list: unsafe fn(*mut AddInfoVisitor, *const TqWeakArrayList),
    pub visit_exposed_trusted_object: unsafe fn(*mut AddInfoVisitor, *const TqExposedTrustedObject),
    pub visit_bytecode_array: unsafe fn(*mut AddInfoVisitor, *const TqBytecodeArray),
    pub visit_bytecode_wrapper: unsafe fn(*mut AddInfoVisitor, *const TqBytecodeWrapper),
    pub visit_script_context_table: unsafe fn(*mut AddInfoVisitor, *const TqScriptContextTable),
    pub visit_context_cell: unsafe fn(*mut AddInfoVisitor, *const TqContextCell),
    pub visit_scope_info: unsafe fn(*mut AddInfoVisitor, *const TqScopeInfo),
    pub visit_fixed_double_array: unsafe fn(*mut AddInfoVisitor, *const TqFixedDoubleArray),
    pub visit_byte_array: unsafe fn(*mut AddInfoVisitor, *const TqByteArray),
    pub visit_regexp_match_info: unsafe fn(*mut AddInfoVisitor, *const TqRegExpMatchInfo),
    pub visit_cpp_heap_external_object: unsafe fn(*mut AddInfoVisitor, *const TqCppHeapExternalObject),
    pub visit_break_point: unsafe fn(*mut AddInfoVisitor, *const TqBreakPoint),
    pub visit_break_point_info: unsafe fn(*mut AddInfoVisitor, *const TqBreakPointInfo),
    pub visit_debug_info: unsafe fn(*mut AddInfoVisitor, *const TqDebugInfo),
    pub visit_coverage_info: unsafe fn(*mut AddInfoVisitor, *const TqCoverageInfo),
    pub visit_stack_frame_info: unsafe fn(*mut AddInfoVisitor, *const TqStackFrameInfo),
    pub visit_stack_trace_info: unsafe fn(*mut AddInfoVisitor, *const TqStackTraceInfo),
    pub visit_error_stack_data: unsafe fn(*mut AddInfoVisitor, *const TqErrorStackData),
    pub visit_debug_script_scope_info: unsafe fn(*mut AddInfoVisitor, *const TqDebugScriptScopeInfo),
    pub visit_enum_cache: unsafe fn(*mut AddInfoVisitor, *const TqEnumCache),
    pub visit_descriptor_array: unsafe fn(*mut AddInfoVisitor, *const TqDescriptorArray),
    pub visit_embedder_data_array: unsafe fn(*mut AddInfoVisitor, *const TqEmbedderDataArray),
    pub visit_feedback_cell: unsafe fn(*mut AddInfoVisitor, *const TqFeedbackCell),
    pub visit_closure_feedback_cell_array: unsafe fn(*mut AddInfoVisitor, *const TqClosureFeedbackCellArray),
    pub visit_feedback_vector: unsafe fn(*mut AddInfoVisitor, *const TqFeedbackVector),
    pub visit_feedback_metadata: unsafe fn(*mut AddInfoVisitor, *const TqFeedbackMetadata),
    pub visit_trusted_fixed_array_base: unsafe fn(*mut AddInfoVisitor, *const TqTrustedFixedArrayBase),
    pub visit_trusted_fixed_array: unsafe fn(*mut AddInfoVisitor, *const TqTrustedFixedArray),
    pub visit_protected_fixed_array: unsafe fn(*mut AddInfoVisitor, *const TqProtectedFixedArray),
    pub visit_weak_homomorphic_fixed_array: unsafe fn(*mut AddInfoVisitor, *const TqWeakHomomorphicFixedArray),
    pub visit_trusted_weak_fixed_array: unsafe fn(*mut AddInfoVisitor, *const TqTrustedWeakFixedArray),
    pub visit_protected_weak_fixed_array: unsafe fn(*mut AddInfoVisitor, *const TqProtectedWeakFixedArray),
    pub visit_array_list: unsafe fn(*mut AddInfoVisitor, *const TqArrayList),
    pub visit_trusted_byte_array: unsafe fn(*mut AddInfoVisitor, *const TqTrustedByteArray),
    pub visit_trusted_foreign: unsafe fn(*mut AddInfoVisitor, *const TqTrustedForeign),
    pub visit_uninitialized_heap_number: unsafe fn(*mut AddInfoVisitor, *const TqUninitializedHeapNumber),
    pub visit_js_array_buffer: unsafe fn(*mut AddInfoVisitor, *const TqJSArrayBuffer),
    pub visit_js_detached_typed_array: unsafe fn(*mut AddInfoVisitor, *const TqJSDetachedTypedArray),
    pub visit_js_data_view_or_rab_gsab_data_view: unsafe fn(*mut AddInfoVisitor, *const TqJSDataViewOrRabGsabDataView),
    pub visit_js_data_view: unsafe fn(*mut AddInfoVisitor, *const TqJSDataView),
    pub visit_js_rab_gsab_data_view: unsafe fn(*mut AddInfoVisitor, *const TqJSRabGsabDataView),
    pub visit_js_function_with_prototype: unsafe fn(*mut AddInfoVisitor, *const TqJSFunctionWithPrototype),
    pub visit_js_array_iterator: unsafe fn(*mut AddInfoVisitor, *const TqJSArrayIterator),
    pub visit_js_array: unsafe fn(*mut AddInfoVisitor, *const TqJSArray),
    pub visit_template_literal_object: unsafe fn(*mut AddInfoVisitor, *const TqTemplateLiteralObject),
    pub visit_js_collection_iterator: unsafe fn(*mut AddInfoVisitor, *const TqJSCollectionIterator),
    pub visit_js_weak_collection: unsafe fn(*mut AddInfoVisitor, *const TqJSWeakCollection),
    pub visit_js_weak_set: unsafe fn(*mut AddInfoVisitor, *const TqJSWeakSet),
    pub visit_js_weak_map: unsafe fn(*mut AddInfoVisitor, *const TqJSWeakMap),
    pub visit_js_map_iterator: unsafe fn(*mut AddInfoVisitor, *const TqJSMapIterator),
    pub visit_js_set_iterator: unsafe fn(*mut AddInfoVisitor, *const TqJSSetIterator),
    pub visit_js_disposable_stack_base: unsafe fn(*mut AddInfoVisitor, *const TqJSDisposableStackBase),
    pub visit_js_sync_disposable_stack: unsafe fn(*mut AddInfoVisitor, *const TqJSSyncDisposableStack),
    pub visit_js_async_disposable_stack: unsafe fn(*mut AddInfoVisitor, *const TqJSAsyncDisposableStack),
    pub visit_js_function_without_prototype: unsafe fn(*mut AddInfoVisitor, *const TqJSFunctionWithoutPrototype),
    pub visit_js_generator_object: unsafe fn(*mut AddInfoVisitor, *const TqJSGeneratorObject),
    pub visit_js_async_function_object: unsafe fn(*mut AddInfoVisitor, *const TqJSAsyncFunctionObject),
    pub visit_js_async_generator_object: unsafe fn(*mut AddInfoVisitor, *const TqJSAsyncGeneratorObject),
    pub visit_async_generator_request: unsafe fn(*mut AddInfoVisitor, *const TqAsyncGeneratorRequest),
    pub visit_extended_map: unsafe fn(*mut AddInfoVisitor, *const TqExtendedMap),
    pub visit_js_interceptor_map: unsafe fn(*mut AddInfoVisitor, *const TqJSInterceptorMap),
    pub visit_js_iterator_helper: unsafe fn(*mut AddInfoVisitor, *const TqJSIteratorHelper),
    pub visit_js_iterator_helper_simple: unsafe fn(*mut AddInfoVisitor, *const TqJSIteratorHelperSimple),
    pub visit_js_iterator_map_helper: unsafe fn(*mut AddInfoVisitor, *const TqJSIteratorMapHelper),
    pub visit_js_iterator_filter_helper: unsafe fn(*mut AddInfoVisitor, *const TqJSIteratorFilterHelper),
    pub visit_js_iterator_take_helper: unsafe fn(*mut AddInfoVisitor, *const TqJSIteratorTakeHelper),
    pub visit_js_iterator_drop_helper: unsafe fn(*mut AddInfoVisitor, *const TqJSIteratorDropHelper),
    pub visit_js_iterator_flat_map_helper: unsafe fn(*mut AddInfoVisitor, *const TqJSIteratorFlatMapHelper),
    pub visit_js_iterator_concat_helper: unsafe fn(*mut AddInfoVisitor, *const TqJSIteratorConcatHelper),
    pub visit_js_iterator_zip_helper: unsafe fn(*mut AddInfoVisitor, *const TqJSIteratorZipHelper),
    pub visit_js_iterator_zip_keyed_helper: unsafe fn(*mut AddInfoVisitor, *const TqJSIteratorZipKeyedHelper),
    pub visit_js_external_object: unsafe fn(*mut AddInfoVisitor, *const TqJSExternalObject),
    pub visit_js_global_proxy: unsafe fn(*mut AddInfoVisitor, *const TqJSGlobalProxy),
    pub visit_js_global_object: unsafe fn(*mut AddInfoVisitor, *const TqJSGlobalObject),
    pub visit_js_primitive_wrapper: unsafe fn(*mut AddInfoVisitor, *const TqJSPrimitiveWrapper),
    pub visit_js_message_object: unsafe fn(*mut AddInfoVisitor, *const TqJSMessageObject),
    pub visit_js_date: unsafe fn(*mut AddInfoVisitor, *const TqJSDate),
    pub visit_js_async_from_sync_iterator: unsafe fn(*mut AddInfoVisitor, *const TqJSAsyncFromSyncIterator),
    pub visit_js_string_iterator: unsafe fn(*mut AddInfoVisitor, *const TqJSStringIterator),
    pub visit_js_valid_iterator_wrapper: unsafe fn(*mut AddInfoVisitor, *const TqJSValidIteratorWrapper),
    pub visit_js_proxy_revocable_result: unsafe fn(*mut AddInfoVisitor, *const TqJSProxyRevocableResult),
    pub visit_js_raw_json: unsafe fn(*mut AddInfoVisitor, *const TqJSRawJson),
    pub visit_js_regexp_string_iterator: unsafe fn(*mut AddInfoVisitor, *const TqJSRegExpStringIterator),
    pub visit_regexp_data: unsafe fn(*mut AddInfoVisitor, *const TqRegExpData),
    pub visit_atom_regexp_data: unsafe fn(*mut AddInfoVisitor, *const TqAtomRegExpData),
    pub visit_ir_regexp_data: unsafe fn(*mut AddInfoVisitor, *const TqIrRegExpData),
    pub visit_regexp_data_wrapper: unsafe fn(*mut AddInfoVisitor, *const TqRegExpDataWrapper),
    pub visit_js_regexp: unsafe fn(*mut AddInfoVisitor, *const TqJSRegExp),
    pub visit_js_regexp_result: unsafe fn(*mut AddInfoVisitor, *const TqJSRegExpResult),
    pub visit_js_regexp_result_with_indices: unsafe fn(*mut AddInfoVisitor, *const TqJSRegExpResultWithIndices),
    pub visit_js_regexp_result_indices: unsafe fn(*mut AddInfoVisitor, *const TqJSRegExpResultIndices),
    pub visit_js_shadow_realm: unsafe fn(*mut AddInfoVisitor, *const TqJSShadowRealm),
    pub visit_js_finalization_registry: unsafe fn(*mut AddInfoVisitor, *const TqJSFinalizationRegistry),
    pub visit_js_weak_ref: unsafe fn(*mut AddInfoVisitor, *const TqJSWeakRef),
    pub visit_object_boilerplate_description: unsafe fn(*mut AddInfoVisitor, *const TqObjectBoilerplateDescription),
    pub visit_array_boilerplate_description: unsafe fn(*mut AddInfoVisitor, *const TqArrayBoilerplateDescription),
    pub visit_regexp_boilerplate_description: unsafe fn(*mut AddInfoVisitor, *const TqRegExpBoilerplateDescription),
    pub visit_class_boilerplate: unsafe fn(*mut AddInfoVisitor, *const TqClassBoilerplate),
    pub visit_prototype_shared_closure_info: unsafe fn(*mut AddInfoVisitor, *const TqPrototypeSharedClosureInfo),
    pub visit_cpp_gc_managed_base: unsafe fn(*mut AddInfoVisitor, *const TqCppGCManagedBase),
    pub visit_mega_dom_handler: unsafe fn(*mut AddInfoVisitor, *const TqMegaDomHandler),
    pub visit_microtask: unsafe fn(*mut AddInfoVisitor, *const TqMicrotask),
    pub visit_callback_task: unsafe fn(*mut AddInfoVisitor, *const TqCallbackTask),
    pub visit_callable_task: unsafe fn(*mut AddInfoVisitor, *const TqCallableTask),
    pub visit_async_resume_task: unsafe fn(*mut AddInfoVisitor, *const TqAsyncResumeTask),
    pub visit_module: unsafe fn(*mut AddInfoVisitor, *const TqModule),
    pub visit_js_module_namespace: unsafe fn(*mut AddInfoVisitor, *const TqJSModuleNamespace),
    pub visit_js_deferred_module_namespace: unsafe fn(*mut AddInfoVisitor, *const TqJSDeferredModuleNamespace),
    pub visit_script_or_module: unsafe fn(*mut AddInfoVisitor, *const TqScriptOrModule),
    pub visit_true: unsafe fn(*mut AddInfoVisitor, *const TqTrue),
    pub visit_false: unsafe fn(*mut AddInfoVisitor, *const TqFalse),
    pub visit_small_ordered_hash_table: unsafe fn(*mut AddInfoVisitor, *const TqSmallOrderedHashTable),
    pub visit_small_ordered_hash_set: unsafe fn(*mut AddInfoVisitor, *const TqSmallOrderedHashSet),
    pub visit_small_ordered_hash_map: unsafe fn(*mut AddInfoVisitor, *const TqSmallOrderedHashMap),
    pub visit_small_ordered_name_dictionary: unsafe fn(*mut AddInfoVisitor, *const TqSmallOrderedNameDictionary),
    pub visit_promise_reaction: unsafe fn(*mut AddInfoVisitor, *const TqPromiseReaction),
    pub visit_promise_reaction_job_task: unsafe fn(*mut AddInfoVisitor, *const TqPromiseReactionJobTask),
    pub visit_promise_fulfill_reaction_job_task: unsafe fn(*mut AddInfoVisitor, *const TqPromiseFulfillReactionJobTask),
    pub visit_promise_reject_reaction_job_task: unsafe fn(*mut AddInfoVisitor, *const TqPromiseRejectReactionJobTask),
    pub visit_promise_resolve_thenable_job_task: unsafe fn(*mut AddInfoVisitor, *const TqPromiseResolveThenableJobTask),
    pub visit_property_array: unsafe fn(*mut AddInfoVisitor, *const TqPropertyArray),
    pub visit_property_cell: unsafe fn(*mut AddInfoVisitor, *const TqPropertyCell),
    pub visit_property_descriptor_object: unsafe fn(*mut AddInfoVisitor, *const TqPropertyDescriptorObject),
    pub visit_prototype_info: unsafe fn(*mut AddInfoVisitor, *const TqPrototypeInfo),
    pub visit_script: unsafe fn(*mut AddInfoVisitor, *const TqScript),
    pub visit_preparse_data: unsafe fn(*mut AddInfoVisitor, *const TqPreparseData),
    pub visit_interpreter_data: unsafe fn(*mut AddInfoVisitor, *const TqInterpreterData),
    pub visit_shared_function_info: unsafe fn(*mut AddInfoVisitor, *const TqSharedFunctionInfo),
    pub visit_shared_function_info_wrapper: unsafe fn(*mut AddInfoVisitor, *const TqSharedFunctionInfoWrapper),
    pub visit_uncompiled_data: unsafe fn(*mut AddInfoVisitor, *const TqUncompiledData),
    pub visit_uncompiled_data_without_preparse_data:
        unsafe fn(*mut AddInfoVisitor, *const TqUncompiledDataWithoutPreparseData),
    pub visit_uncompiled_data_with_preparse_data:
        unsafe fn(*mut AddInfoVisitor, *const TqUncompiledDataWithPreparseData),
    pub visit_uncompiled_data_without_preparse_data_with_job:
        unsafe fn(*mut AddInfoVisitor, *const TqUncompiledDataWithoutPreparseDataWithJob),
    pub visit_uncompiled_data_with_preparse_data_and_job:
        unsafe fn(*mut AddInfoVisitor, *const TqUncompiledDataWithPreparseDataAndJob),
    pub visit_on_heap_basic_block_profiler_data: unsafe fn(*mut AddInfoVisitor, *const TqOnHeapBasicBlockProfilerData),
    pub visit_source_text_module: unsafe fn(*mut AddInfoVisitor, *const TqSourceTextModule),
    pub visit_module_request: unsafe fn(*mut AddInfoVisitor, *const TqModuleRequest),
    pub visit_source_text_module_info_entry: unsafe fn(*mut AddInfoVisitor, *const TqSourceTextModuleInfoEntry),
    pub visit_cons_string: unsafe fn(*mut AddInfoVisitor, *const TqConsString),
    pub visit_external_string: unsafe fn(*mut AddInfoVisitor, *const TqExternalString),
    pub visit_external_one_byte_string: unsafe fn(*mut AddInfoVisitor, *const TqExternalOneByteString),
    pub visit_external_two_byte_string: unsafe fn(*mut AddInfoVisitor, *const TqExternalTwoByteString),
    pub visit_internalized_string: unsafe fn(*mut AddInfoVisitor, *const TqInternalizedString),
    pub visit_seq_string: unsafe fn(*mut AddInfoVisitor, *const TqSeqString),
    pub visit_seq_one_byte_string: unsafe fn(*mut AddInfoVisitor, *const TqSeqOneByteString),
    pub visit_seq_two_byte_string: unsafe fn(*mut AddInfoVisitor, *const TqSeqTwoByteString),
    pub visit_sliced_string: unsafe fn(*mut AddInfoVisitor, *const TqSlicedString),
    pub visit_thin_string: unsafe fn(*mut AddInfoVisitor, *const TqThinString),
    pub visit_for_in_enumerator_holder: unsafe fn(*mut AddInfoVisitor, *const TqForInEnumeratorHolder),
    pub visit_swiss_name_dictionary: unsafe fn(*mut AddInfoVisitor, *const TqSwissNameDictionary),
    pub visit_synthetic_module: unsafe fn(*mut AddInfoVisitor, *const TqSyntheticModule),
    pub visit_template_object_description: unsafe fn(*mut AddInfoVisitor, *const TqTemplateObjectDescription),
    pub visit_function_template_rare_data: unsafe fn(*mut AddInfoVisitor, *const TqFunctionTemplateRareData),
    pub visit_object_template_info: unsafe fn(*mut AddInfoVisitor, *const TqObjectTemplateInfo),
    pub visit_dictionary_template_info: unsafe fn(*mut AddInfoVisitor, *const TqDictionaryTemplateInfo),
    pub visit_turbofan_type: unsafe fn(*mut AddInfoVisitor, *const TqTurbofanType),
    pub visit_turbofan_bitset_type: unsafe fn(*mut AddInfoVisitor, *const TqTurbofanBitsetType),
    pub visit_turbofan_union_type: unsafe fn(*mut AddInfoVisitor, *const TqTurbofanUnionType),
    pub visit_turbofan_range_type: unsafe fn(*mut AddInfoVisitor, *const TqTurbofanRangeType),
    pub visit_turbofan_heap_constant_type: unsafe fn(*mut AddInfoVisitor, *const TqTurbofanHeapConstantType),
    pub visit_turbofan_other_number_constant_type:
        unsafe fn(*mut AddInfoVisitor, *const TqTurbofanOtherNumberConstantType),
    pub visit_turboshaft_type: unsafe fn(*mut AddInfoVisitor, *const TqTurboshaftType),
    pub visit_turboshaft_word32_type: unsafe fn(*mut AddInfoVisitor, *const TqTurboshaftWord32Type),
    pub visit_turboshaft_word32_range_type: unsafe fn(*mut AddInfoVisitor, *const TqTurboshaftWord32RangeType),
    pub visit_turboshaft_word32_set_type: unsafe fn(*mut AddInfoVisitor, *const TqTurboshaftWord32SetType),
    pub visit_turboshaft_word64_type: unsafe fn(*mut AddInfoVisitor, *const TqTurboshaftWord64Type),
    pub visit_turboshaft_word64_range_type: unsafe fn(*mut AddInfoVisitor, *const TqTurboshaftWord64RangeType),
    pub visit_turboshaft_word64_set_type: unsafe fn(*mut AddInfoVisitor, *const TqTurboshaftWord64SetType),
    pub visit_turboshaft_float64_type: unsafe fn(*mut AddInfoVisitor, *const TqTurboshaftFloat64Type),
    pub visit_turboshaft_float64_range_type: unsafe fn(*mut AddInfoVisitor, *const TqTurboshaftFloat64RangeType),
    pub visit_turboshaft_float64_set_type: unsafe fn(*mut AddInfoVisitor, *const TqTurboshaftFloat64SetType),
    pub visit_sort_state: unsafe fn(*mut AddInfoVisitor, *const TqSortState),
    pub visit_jsv8_break_iterator: unsafe fn(*mut AddInfoVisitor, *const TqJSV8BreakIterator),
    pub visit_js_collator: unsafe fn(*mut AddInfoVisitor, *const TqJSCollator),
    pub visit_js_date_time_format: unsafe fn(*mut AddInfoVisitor, *const TqJSDateTimeFormat),
    pub visit_js_display_names: unsafe fn(*mut AddInfoVisitor, *const TqJSDisplayNames),
    pub visit_js_duration_format: unsafe fn(*mut AddInfoVisitor, *const TqJSDurationFormat),
    pub visit_js_list_format: unsafe fn(*mut AddInfoVisitor, *const TqJSListFormat),
    pub visit_js_locale: unsafe fn(*mut AddInfoVisitor, *const TqJSLocale),
    pub visit_js_number_format: unsafe fn(*mut AddInfoVisitor, *const TqJSNumberFormat),
    pub visit_js_plural_rules: unsafe fn(*mut AddInfoVisitor, *const TqJSPluralRules),
    pub visit_js_relative_time_format: unsafe fn(*mut AddInfoVisitor, *const TqJSRelativeTimeFormat),
    pub visit_js_segment_iterator: unsafe fn(*mut AddInfoVisitor, *const TqJSSegmentIterator),
    pub visit_js_segment_data_object: unsafe fn(*mut AddInfoVisitor, *const TqJSSegmentDataObject),
    pub visit_js_segment_data_object_with_is_word_like:
        unsafe fn(*mut AddInfoVisitor, *const TqJSSegmentDataObjectWithIsWordLike),
    pub visit_js_segmenter: unsafe fn(*mut AddInfoVisitor, *const TqJSSegmenter),
    pub visit_js_segments: unsafe fn(*mut AddInfoVisitor, *const TqJSSegments),
    pub visit_js_temporal_duration: unsafe fn(*mut AddInfoVisitor, *const TqJSTemporalDuration),
    pub visit_js_temporal_instant: unsafe fn(*mut AddInfoVisitor, *const TqJSTemporalInstant),
    pub visit_js_temporal_plain_date_time: unsafe fn(*mut AddInfoVisitor, *const TqJSTemporalPlainDateTime),
    pub visit_js_temporal_plain_date: unsafe fn(*mut AddInfoVisitor, *const TqJSTemporalPlainDate),
    pub visit_js_temporal_plain_month_day: unsafe fn(*mut AddInfoVisitor, *const TqJSTemporalPlainMonthDay),
    pub visit_js_temporal_plain_time: unsafe fn(*mut AddInfoVisitor, *const TqJSTemporalPlainTime),
    pub visit_js_temporal_plain_year_month: unsafe fn(*mut AddInfoVisitor, *const TqJSTemporalPlainYearMonth),
    pub visit_js_temporal_zoned_date_time: unsafe fn(*mut AddInfoVisitor, *const TqJSTemporalZonedDateTime),
    pub visit_wasm_import_data: unsafe fn(*mut AddInfoVisitor, *const TqWasmImportData),
    pub visit_wasm_instance_object: unsafe fn(*mut AddInfoVisitor, *const TqWasmInstanceObject),
    pub visit_wasm_fast_api_call_data: unsafe fn(*mut AddInfoVisitor, *const TqWasmFastApiCallData),
    pub visit_wasm_internal_function: unsafe fn(*mut AddInfoVisitor, *const TqWasmInternalFunction),
    pub visit_wasm_function_data: unsafe fn(*mut AddInfoVisitor, *const TqWasmFunctionData),
    pub visit_wasm_exported_function_data: unsafe fn(*mut AddInfoVisitor, *const TqWasmExportedFunctionData),
    pub visit_wasm_capi_function_data: unsafe fn(*mut AddInfoVisitor, *const TqWasmCapiFunctionData),
    pub visit_wasm_resume_data: unsafe fn(*mut AddInfoVisitor, *const TqWasmResumeData),
    pub visit_wasm_suspender_object: unsafe fn(*mut AddInfoVisitor, *const TqWasmSuspenderObject),
    pub visit_wasm_continuation_object: unsafe fn(*mut AddInfoVisitor, *const TqWasmContinuationObject),
    pub visit_wasm_stack_object: unsafe fn(*mut AddInfoVisitor, *const TqWasmStackObject),
    pub visit_wasm_exception_tag: unsafe fn(*mut AddInfoVisitor, *const TqWasmExceptionTag),
    pub visit_wasm_module_object: unsafe fn(*mut AddInfoVisitor, *const TqWasmModuleObject),
    pub visit_wasm_table_object: unsafe fn(*mut AddInfoVisitor, *const TqWasmTableObject),
    pub visit_wasm_memory_object: unsafe fn(*mut AddInfoVisitor, *const TqWasmMemoryObject),
    pub visit_wasm_global_object: unsafe fn(*mut AddInfoVisitor, *const TqWasmGlobalObject),
    pub visit_wasm_tag_object: unsafe fn(*mut AddInfoVisitor, *const TqWasmTagObject),
    pub visit_wasm_type_info: unsafe fn(*mut AddInfoVisitor, *const TqWasmTypeInfo),
    pub visit_wasm_object: unsafe fn(*mut AddInfoVisitor, *const TqWasmObject),
    pub visit_wasm_struct: unsafe fn(*mut AddInfoVisitor, *const TqWasmStruct),
    pub visit_wasm_array: unsafe fn(*mut AddInfoVisitor, *const TqWasmArray),
    pub visit_wasm_custom_map: unsafe fn(*mut AddInfoVisitor, *const TqWasmCustomMap),
    pub visit_wasm_custom_map_wrapper: unsafe fn(*mut AddInfoVisitor, *const TqWasmCustomMapWrapper),
    pub visit_wasm_string_view_iter: unsafe fn(*mut AddInfoVisitor, *const TqWasmStringViewIter),
    pub visit_wasm_suspending_object: unsafe fn(*mut AddInfoVisitor, *const TqWasmSuspendingObject),
}

impl rt::Destroy for AddInfoVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddInfoVisitor) { AddInfoVisitor::destroy(this) }
}

pub static ADD_INFO_VISITOR_VTABLE: rt::Const<(rt::VTable<AddInfoVisitorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ADD_INFO_VISITOR_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: AddInfoVisitorVtable {
        visit_object: |p0, p1| unsafe { TqObjectVisitor::visit_object(p0 as *mut TqObjectVisitor, p1) },
        visit_heap_object: |p0, p1| unsafe { TqObjectVisitor::visit_heap_object(p0 as *mut TqObjectVisitor, p1) },
        visit_fixed_array_base: |p0, p1| unsafe {
            TqObjectVisitor::visit_fixed_array_base(p0 as *mut TqObjectVisitor, p1)
        },
        visit_fixed_array: |p0, p1| unsafe { TqObjectVisitor::visit_fixed_array(p0 as *mut TqObjectVisitor, p1) },
        visit_primitive_heap_object: |p0, p1| unsafe {
            TqObjectVisitor::visit_primitive_heap_object(p0 as *mut TqObjectVisitor, p1)
        },
        visit_heap_number: |p0, p1| unsafe { TqObjectVisitor::visit_heap_number(p0 as *mut TqObjectVisitor, p1) },
        visit_name: |p0, p1| unsafe { TqObjectVisitor::visit_name(p0 as *mut TqObjectVisitor, p1) },
        visit_string: AddInfoVisitor::visit_string,
        visit_symbol: |p0, p1| unsafe { TqObjectVisitor::visit_symbol(p0 as *mut TqObjectVisitor, p1) },
        visit_oddball: |p0, p1| unsafe { TqObjectVisitor::visit_oddball(p0 as *mut TqObjectVisitor, p1) },
        visit_boolean: |p0, p1| unsafe { TqObjectVisitor::visit_boolean(p0 as *mut TqObjectVisitor, p1) },
        visit_null: |p0, p1| unsafe { TqObjectVisitor::visit_null(p0 as *mut TqObjectVisitor, p1) },
        visit_undefined: |p0, p1| unsafe { TqObjectVisitor::visit_undefined(p0 as *mut TqObjectVisitor, p1) },
        visit_js_receiver: |p0, p1| unsafe { TqObjectVisitor::visit_js_receiver(p0 as *mut TqObjectVisitor, p1) },
        visit_context: |p0, p1| unsafe { TqObjectVisitor::visit_context(p0 as *mut TqObjectVisitor, p1) },
        visit_js_object: AddInfoVisitor::visit_js_object,
        visit_js_object_with_embedder_slots: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_object_with_embedder_slots(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_promise: |p0, p1| unsafe { TqObjectVisitor::visit_js_promise(p0 as *mut TqObjectVisitor, p1) },
        visit_js_function_or_bound_function_or_wrapped_function: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_function_or_bound_function_or_wrapped_function(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_function: |p0, p1| unsafe { TqObjectVisitor::visit_js_function(p0 as *mut TqObjectVisitor, p1) },
        visit_trusted_object: |p0, p1| unsafe { TqObjectVisitor::visit_trusted_object(p0 as *mut TqObjectVisitor, p1) },
        visit_weak_fixed_array: |p0, p1| unsafe {
            TqObjectVisitor::visit_weak_fixed_array(p0 as *mut TqObjectVisitor, p1)
        },
        visit_foreign: |p0, p1| unsafe { TqObjectVisitor::visit_foreign(p0 as *mut TqObjectVisitor, p1) },
        visit_js_proxy: |p0, p1| unsafe { TqObjectVisitor::visit_js_proxy(p0 as *mut TqObjectVisitor, p1) },
        visit_js_bound_function: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_bound_function(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_wrapped_function: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_wrapped_function(p0 as *mut TqObjectVisitor, p1)
        },
        visit_jsapi_object_with_embedder_slots: |p0, p1| unsafe {
            TqObjectVisitor::visit_jsapi_object_with_embedder_slots(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_custom_elements_object: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_custom_elements_object(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_special_object: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_special_object(p0 as *mut TqObjectVisitor, p1)
        },
        visit_map: |p0, p1| unsafe { TqObjectVisitor::visit_map(p0 as *mut TqObjectVisitor, p1) },
        visit_weak_cell: |p0, p1| unsafe { TqObjectVisitor::visit_weak_cell(p0 as *mut TqObjectVisitor, p1) },
        visit_template_info: |p0, p1| unsafe { TqObjectVisitor::visit_template_info(p0 as *mut TqObjectVisitor, p1) },
        visit_template_info_with_properties: |p0, p1| unsafe {
            TqObjectVisitor::visit_template_info_with_properties(p0 as *mut TqObjectVisitor, p1)
        },
        visit_function_template_info: |p0, p1| unsafe {
            TqObjectVisitor::visit_function_template_info(p0 as *mut TqObjectVisitor, p1)
        },
        visit_wasm_func_ref: |p0, p1| unsafe { TqObjectVisitor::visit_wasm_func_ref(p0 as *mut TqObjectVisitor, p1) },
        visit_wasm_null: |p0, p1| unsafe { TqObjectVisitor::visit_wasm_null(p0 as *mut TqObjectVisitor, p1) },
        visit_js_collection: |p0, p1| unsafe { TqObjectVisitor::visit_js_collection(p0 as *mut TqObjectVisitor, p1) },
        visit_js_set: |p0, p1| unsafe { TqObjectVisitor::visit_js_set(p0 as *mut TqObjectVisitor, p1) },
        visit_js_map: |p0, p1| unsafe { TqObjectVisitor::visit_js_map(p0 as *mut TqObjectVisitor, p1) },
        visit_struct: |p0, p1| unsafe { TqObjectVisitor::visit_struct(p0 as *mut TqObjectVisitor, p1) },
        visit_promise_capability: |p0, p1| unsafe {
            TqObjectVisitor::visit_promise_capability(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_array_buffer_view: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_array_buffer_view(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_typed_array: |p0, p1| unsafe { TqObjectVisitor::visit_js_typed_array(p0 as *mut TqObjectVisitor, p1) },
        visit_data_handler: |p0, p1| unsafe { TqObjectVisitor::visit_data_handler(p0 as *mut TqObjectVisitor, p1) },
        visit_interceptor_info: |p0, p1| unsafe {
            TqObjectVisitor::visit_interceptor_info(p0 as *mut TqObjectVisitor, p1)
        },
        visit_access_check_info: |p0, p1| unsafe {
            TqObjectVisitor::visit_access_check_info(p0 as *mut TqObjectVisitor, p1)
        },
        visit_accessor_info: |p0, p1| unsafe { TqObjectVisitor::visit_accessor_info(p0 as *mut TqObjectVisitor, p1) },
        visit_js_arguments_object: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_arguments_object(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_sloppy_arguments_object: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_sloppy_arguments_object(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_strict_arguments_object: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_strict_arguments_object(p0 as *mut TqObjectVisitor, p1)
        },
        visit_sloppy_arguments_elements: |p0, p1| unsafe {
            TqObjectVisitor::visit_sloppy_arguments_elements(p0 as *mut TqObjectVisitor, p1)
        },
        visit_aliased_arguments_entry: |p0, p1| unsafe {
            TqObjectVisitor::visit_aliased_arguments_entry(p0 as *mut TqObjectVisitor, p1)
        },
        visit_call_site_info: |p0, p1| unsafe { TqObjectVisitor::visit_call_site_info(p0 as *mut TqObjectVisitor, p1) },
        visit_cell: |p0, p1| unsafe { TqObjectVisitor::visit_cell(p0 as *mut TqObjectVisitor, p1) },
        visit_weak_array_list: |p0, p1| unsafe {
            TqObjectVisitor::visit_weak_array_list(p0 as *mut TqObjectVisitor, p1)
        },
        visit_exposed_trusted_object: |p0, p1| unsafe {
            TqObjectVisitor::visit_exposed_trusted_object(p0 as *mut TqObjectVisitor, p1)
        },
        visit_bytecode_array: |p0, p1| unsafe { TqObjectVisitor::visit_bytecode_array(p0 as *mut TqObjectVisitor, p1) },
        visit_bytecode_wrapper: |p0, p1| unsafe {
            TqObjectVisitor::visit_bytecode_wrapper(p0 as *mut TqObjectVisitor, p1)
        },
        visit_script_context_table: |p0, p1| unsafe {
            TqObjectVisitor::visit_script_context_table(p0 as *mut TqObjectVisitor, p1)
        },
        visit_context_cell: |p0, p1| unsafe { TqObjectVisitor::visit_context_cell(p0 as *mut TqObjectVisitor, p1) },
        visit_scope_info: |p0, p1| unsafe { TqObjectVisitor::visit_scope_info(p0 as *mut TqObjectVisitor, p1) },
        visit_fixed_double_array: |p0, p1| unsafe {
            TqObjectVisitor::visit_fixed_double_array(p0 as *mut TqObjectVisitor, p1)
        },
        visit_byte_array: |p0, p1| unsafe { TqObjectVisitor::visit_byte_array(p0 as *mut TqObjectVisitor, p1) },
        visit_regexp_match_info: |p0, p1| unsafe {
            TqObjectVisitor::visit_regexp_match_info(p0 as *mut TqObjectVisitor, p1)
        },
        visit_cpp_heap_external_object: |p0, p1| unsafe {
            TqObjectVisitor::visit_cpp_heap_external_object(p0 as *mut TqObjectVisitor, p1)
        },
        visit_break_point: |p0, p1| unsafe { TqObjectVisitor::visit_break_point(p0 as *mut TqObjectVisitor, p1) },
        visit_break_point_info: |p0, p1| unsafe {
            TqObjectVisitor::visit_break_point_info(p0 as *mut TqObjectVisitor, p1)
        },
        visit_debug_info: |p0, p1| unsafe { TqObjectVisitor::visit_debug_info(p0 as *mut TqObjectVisitor, p1) },
        visit_coverage_info: |p0, p1| unsafe { TqObjectVisitor::visit_coverage_info(p0 as *mut TqObjectVisitor, p1) },
        visit_stack_frame_info: |p0, p1| unsafe {
            TqObjectVisitor::visit_stack_frame_info(p0 as *mut TqObjectVisitor, p1)
        },
        visit_stack_trace_info: |p0, p1| unsafe {
            TqObjectVisitor::visit_stack_trace_info(p0 as *mut TqObjectVisitor, p1)
        },
        visit_error_stack_data: |p0, p1| unsafe {
            TqObjectVisitor::visit_error_stack_data(p0 as *mut TqObjectVisitor, p1)
        },
        visit_debug_script_scope_info: |p0, p1| unsafe {
            TqObjectVisitor::visit_debug_script_scope_info(p0 as *mut TqObjectVisitor, p1)
        },
        visit_enum_cache: |p0, p1| unsafe { TqObjectVisitor::visit_enum_cache(p0 as *mut TqObjectVisitor, p1) },
        visit_descriptor_array: |p0, p1| unsafe {
            TqObjectVisitor::visit_descriptor_array(p0 as *mut TqObjectVisitor, p1)
        },
        visit_embedder_data_array: |p0, p1| unsafe {
            TqObjectVisitor::visit_embedder_data_array(p0 as *mut TqObjectVisitor, p1)
        },
        visit_feedback_cell: |p0, p1| unsafe { TqObjectVisitor::visit_feedback_cell(p0 as *mut TqObjectVisitor, p1) },
        visit_closure_feedback_cell_array: |p0, p1| unsafe {
            TqObjectVisitor::visit_closure_feedback_cell_array(p0 as *mut TqObjectVisitor, p1)
        },
        visit_feedback_vector: |p0, p1| unsafe {
            TqObjectVisitor::visit_feedback_vector(p0 as *mut TqObjectVisitor, p1)
        },
        visit_feedback_metadata: |p0, p1| unsafe {
            TqObjectVisitor::visit_feedback_metadata(p0 as *mut TqObjectVisitor, p1)
        },
        visit_trusted_fixed_array_base: |p0, p1| unsafe {
            TqObjectVisitor::visit_trusted_fixed_array_base(p0 as *mut TqObjectVisitor, p1)
        },
        visit_trusted_fixed_array: |p0, p1| unsafe {
            TqObjectVisitor::visit_trusted_fixed_array(p0 as *mut TqObjectVisitor, p1)
        },
        visit_protected_fixed_array: |p0, p1| unsafe {
            TqObjectVisitor::visit_protected_fixed_array(p0 as *mut TqObjectVisitor, p1)
        },
        visit_weak_homomorphic_fixed_array: |p0, p1| unsafe {
            TqObjectVisitor::visit_weak_homomorphic_fixed_array(p0 as *mut TqObjectVisitor, p1)
        },
        visit_trusted_weak_fixed_array: |p0, p1| unsafe {
            TqObjectVisitor::visit_trusted_weak_fixed_array(p0 as *mut TqObjectVisitor, p1)
        },
        visit_protected_weak_fixed_array: |p0, p1| unsafe {
            TqObjectVisitor::visit_protected_weak_fixed_array(p0 as *mut TqObjectVisitor, p1)
        },
        visit_array_list: |p0, p1| unsafe { TqObjectVisitor::visit_array_list(p0 as *mut TqObjectVisitor, p1) },
        visit_trusted_byte_array: |p0, p1| unsafe {
            TqObjectVisitor::visit_trusted_byte_array(p0 as *mut TqObjectVisitor, p1)
        },
        visit_trusted_foreign: |p0, p1| unsafe {
            TqObjectVisitor::visit_trusted_foreign(p0 as *mut TqObjectVisitor, p1)
        },
        visit_uninitialized_heap_number: |p0, p1| unsafe {
            TqObjectVisitor::visit_uninitialized_heap_number(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_array_buffer: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_array_buffer(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_detached_typed_array: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_detached_typed_array(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_data_view_or_rab_gsab_data_view: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_data_view_or_rab_gsab_data_view(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_data_view: |p0, p1| unsafe { TqObjectVisitor::visit_js_data_view(p0 as *mut TqObjectVisitor, p1) },
        visit_js_rab_gsab_data_view: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_rab_gsab_data_view(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_function_with_prototype: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_function_with_prototype(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_array_iterator: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_array_iterator(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_array: |p0, p1| unsafe { TqObjectVisitor::visit_js_array(p0 as *mut TqObjectVisitor, p1) },
        visit_template_literal_object: |p0, p1| unsafe {
            TqObjectVisitor::visit_template_literal_object(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_collection_iterator: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_collection_iterator(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_weak_collection: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_weak_collection(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_weak_set: |p0, p1| unsafe { TqObjectVisitor::visit_js_weak_set(p0 as *mut TqObjectVisitor, p1) },
        visit_js_weak_map: |p0, p1| unsafe { TqObjectVisitor::visit_js_weak_map(p0 as *mut TqObjectVisitor, p1) },
        visit_js_map_iterator: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_map_iterator(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_set_iterator: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_set_iterator(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_disposable_stack_base: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_disposable_stack_base(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_sync_disposable_stack: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_sync_disposable_stack(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_async_disposable_stack: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_async_disposable_stack(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_function_without_prototype: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_function_without_prototype(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_generator_object: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_generator_object(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_async_function_object: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_async_function_object(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_async_generator_object: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_async_generator_object(p0 as *mut TqObjectVisitor, p1)
        },
        visit_async_generator_request: |p0, p1| unsafe {
            TqObjectVisitor::visit_async_generator_request(p0 as *mut TqObjectVisitor, p1)
        },
        visit_extended_map: |p0, p1| unsafe { TqObjectVisitor::visit_extended_map(p0 as *mut TqObjectVisitor, p1) },
        visit_js_interceptor_map: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_interceptor_map(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_iterator_helper: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_iterator_helper(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_iterator_helper_simple: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_iterator_helper_simple(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_iterator_map_helper: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_iterator_map_helper(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_iterator_filter_helper: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_iterator_filter_helper(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_iterator_take_helper: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_iterator_take_helper(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_iterator_drop_helper: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_iterator_drop_helper(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_iterator_flat_map_helper: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_iterator_flat_map_helper(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_iterator_concat_helper: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_iterator_concat_helper(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_iterator_zip_helper: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_iterator_zip_helper(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_iterator_zip_keyed_helper: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_iterator_zip_keyed_helper(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_external_object: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_external_object(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_global_proxy: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_global_proxy(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_global_object: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_global_object(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_primitive_wrapper: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_primitive_wrapper(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_message_object: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_message_object(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_date: |p0, p1| unsafe { TqObjectVisitor::visit_js_date(p0 as *mut TqObjectVisitor, p1) },
        visit_js_async_from_sync_iterator: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_async_from_sync_iterator(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_string_iterator: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_string_iterator(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_valid_iterator_wrapper: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_valid_iterator_wrapper(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_proxy_revocable_result: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_proxy_revocable_result(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_raw_json: |p0, p1| unsafe { TqObjectVisitor::visit_js_raw_json(p0 as *mut TqObjectVisitor, p1) },
        visit_js_regexp_string_iterator: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_regexp_string_iterator(p0 as *mut TqObjectVisitor, p1)
        },
        visit_regexp_data: |p0, p1| unsafe { TqObjectVisitor::visit_regexp_data(p0 as *mut TqObjectVisitor, p1) },
        visit_atom_regexp_data: |p0, p1| unsafe {
            TqObjectVisitor::visit_atom_regexp_data(p0 as *mut TqObjectVisitor, p1)
        },
        visit_ir_regexp_data: |p0, p1| unsafe { TqObjectVisitor::visit_ir_regexp_data(p0 as *mut TqObjectVisitor, p1) },
        visit_regexp_data_wrapper: |p0, p1| unsafe {
            TqObjectVisitor::visit_regexp_data_wrapper(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_regexp: |p0, p1| unsafe { TqObjectVisitor::visit_js_regexp(p0 as *mut TqObjectVisitor, p1) },
        visit_js_regexp_result: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_regexp_result(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_regexp_result_with_indices: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_regexp_result_with_indices(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_regexp_result_indices: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_regexp_result_indices(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_shadow_realm: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_shadow_realm(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_finalization_registry: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_finalization_registry(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_weak_ref: |p0, p1| unsafe { TqObjectVisitor::visit_js_weak_ref(p0 as *mut TqObjectVisitor, p1) },
        visit_object_boilerplate_description: |p0, p1| unsafe {
            TqObjectVisitor::visit_object_boilerplate_description(p0 as *mut TqObjectVisitor, p1)
        },
        visit_array_boilerplate_description: |p0, p1| unsafe {
            TqObjectVisitor::visit_array_boilerplate_description(p0 as *mut TqObjectVisitor, p1)
        },
        visit_regexp_boilerplate_description: |p0, p1| unsafe {
            TqObjectVisitor::visit_regexp_boilerplate_description(p0 as *mut TqObjectVisitor, p1)
        },
        visit_class_boilerplate: |p0, p1| unsafe {
            TqObjectVisitor::visit_class_boilerplate(p0 as *mut TqObjectVisitor, p1)
        },
        visit_prototype_shared_closure_info: |p0, p1| unsafe {
            TqObjectVisitor::visit_prototype_shared_closure_info(p0 as *mut TqObjectVisitor, p1)
        },
        visit_cpp_gc_managed_base: |p0, p1| unsafe {
            TqObjectVisitor::visit_cpp_gc_managed_base(p0 as *mut TqObjectVisitor, p1)
        },
        visit_mega_dom_handler: |p0, p1| unsafe {
            TqObjectVisitor::visit_mega_dom_handler(p0 as *mut TqObjectVisitor, p1)
        },
        visit_microtask: |p0, p1| unsafe { TqObjectVisitor::visit_microtask(p0 as *mut TqObjectVisitor, p1) },
        visit_callback_task: |p0, p1| unsafe { TqObjectVisitor::visit_callback_task(p0 as *mut TqObjectVisitor, p1) },
        visit_callable_task: |p0, p1| unsafe { TqObjectVisitor::visit_callable_task(p0 as *mut TqObjectVisitor, p1) },
        visit_async_resume_task: |p0, p1| unsafe {
            TqObjectVisitor::visit_async_resume_task(p0 as *mut TqObjectVisitor, p1)
        },
        visit_module: |p0, p1| unsafe { TqObjectVisitor::visit_module(p0 as *mut TqObjectVisitor, p1) },
        visit_js_module_namespace: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_module_namespace(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_deferred_module_namespace: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_deferred_module_namespace(p0 as *mut TqObjectVisitor, p1)
        },
        visit_script_or_module: |p0, p1| unsafe {
            TqObjectVisitor::visit_script_or_module(p0 as *mut TqObjectVisitor, p1)
        },
        visit_true: |p0, p1| unsafe { TqObjectVisitor::visit_true(p0 as *mut TqObjectVisitor, p1) },
        visit_false: |p0, p1| unsafe { TqObjectVisitor::visit_false(p0 as *mut TqObjectVisitor, p1) },
        visit_small_ordered_hash_table: |p0, p1| unsafe {
            TqObjectVisitor::visit_small_ordered_hash_table(p0 as *mut TqObjectVisitor, p1)
        },
        visit_small_ordered_hash_set: |p0, p1| unsafe {
            TqObjectVisitor::visit_small_ordered_hash_set(p0 as *mut TqObjectVisitor, p1)
        },
        visit_small_ordered_hash_map: |p0, p1| unsafe {
            TqObjectVisitor::visit_small_ordered_hash_map(p0 as *mut TqObjectVisitor, p1)
        },
        visit_small_ordered_name_dictionary: |p0, p1| unsafe {
            TqObjectVisitor::visit_small_ordered_name_dictionary(p0 as *mut TqObjectVisitor, p1)
        },
        visit_promise_reaction: |p0, p1| unsafe {
            TqObjectVisitor::visit_promise_reaction(p0 as *mut TqObjectVisitor, p1)
        },
        visit_promise_reaction_job_task: |p0, p1| unsafe {
            TqObjectVisitor::visit_promise_reaction_job_task(p0 as *mut TqObjectVisitor, p1)
        },
        visit_promise_fulfill_reaction_job_task: |p0, p1| unsafe {
            TqObjectVisitor::visit_promise_fulfill_reaction_job_task(p0 as *mut TqObjectVisitor, p1)
        },
        visit_promise_reject_reaction_job_task: |p0, p1| unsafe {
            TqObjectVisitor::visit_promise_reject_reaction_job_task(p0 as *mut TqObjectVisitor, p1)
        },
        visit_promise_resolve_thenable_job_task: |p0, p1| unsafe {
            TqObjectVisitor::visit_promise_resolve_thenable_job_task(p0 as *mut TqObjectVisitor, p1)
        },
        visit_property_array: |p0, p1| unsafe { TqObjectVisitor::visit_property_array(p0 as *mut TqObjectVisitor, p1) },
        visit_property_cell: |p0, p1| unsafe { TqObjectVisitor::visit_property_cell(p0 as *mut TqObjectVisitor, p1) },
        visit_property_descriptor_object: |p0, p1| unsafe {
            TqObjectVisitor::visit_property_descriptor_object(p0 as *mut TqObjectVisitor, p1)
        },
        visit_prototype_info: |p0, p1| unsafe { TqObjectVisitor::visit_prototype_info(p0 as *mut TqObjectVisitor, p1) },
        visit_script: |p0, p1| unsafe { TqObjectVisitor::visit_script(p0 as *mut TqObjectVisitor, p1) },
        visit_preparse_data: |p0, p1| unsafe { TqObjectVisitor::visit_preparse_data(p0 as *mut TqObjectVisitor, p1) },
        visit_interpreter_data: |p0, p1| unsafe {
            TqObjectVisitor::visit_interpreter_data(p0 as *mut TqObjectVisitor, p1)
        },
        visit_shared_function_info: |p0, p1| unsafe {
            TqObjectVisitor::visit_shared_function_info(p0 as *mut TqObjectVisitor, p1)
        },
        visit_shared_function_info_wrapper: |p0, p1| unsafe {
            TqObjectVisitor::visit_shared_function_info_wrapper(p0 as *mut TqObjectVisitor, p1)
        },
        visit_uncompiled_data: |p0, p1| unsafe {
            TqObjectVisitor::visit_uncompiled_data(p0 as *mut TqObjectVisitor, p1)
        },
        visit_uncompiled_data_without_preparse_data: |p0, p1| unsafe {
            TqObjectVisitor::visit_uncompiled_data_without_preparse_data(p0 as *mut TqObjectVisitor, p1)
        },
        visit_uncompiled_data_with_preparse_data: |p0, p1| unsafe {
            TqObjectVisitor::visit_uncompiled_data_with_preparse_data(p0 as *mut TqObjectVisitor, p1)
        },
        visit_uncompiled_data_without_preparse_data_with_job: |p0, p1| unsafe {
            TqObjectVisitor::visit_uncompiled_data_without_preparse_data_with_job(p0 as *mut TqObjectVisitor, p1)
        },
        visit_uncompiled_data_with_preparse_data_and_job: |p0, p1| unsafe {
            TqObjectVisitor::visit_uncompiled_data_with_preparse_data_and_job(p0 as *mut TqObjectVisitor, p1)
        },
        visit_on_heap_basic_block_profiler_data: |p0, p1| unsafe {
            TqObjectVisitor::visit_on_heap_basic_block_profiler_data(p0 as *mut TqObjectVisitor, p1)
        },
        visit_source_text_module: |p0, p1| unsafe {
            TqObjectVisitor::visit_source_text_module(p0 as *mut TqObjectVisitor, p1)
        },
        visit_module_request: |p0, p1| unsafe { TqObjectVisitor::visit_module_request(p0 as *mut TqObjectVisitor, p1) },
        visit_source_text_module_info_entry: |p0, p1| unsafe {
            TqObjectVisitor::visit_source_text_module_info_entry(p0 as *mut TqObjectVisitor, p1)
        },
        visit_cons_string: |p0, p1| unsafe { TqObjectVisitor::visit_cons_string(p0 as *mut TqObjectVisitor, p1) },
        visit_external_string: |p0, p1| unsafe {
            TqObjectVisitor::visit_external_string(p0 as *mut TqObjectVisitor, p1)
        },
        visit_external_one_byte_string: |p0, p1| unsafe {
            TqObjectVisitor::visit_external_one_byte_string(p0 as *mut TqObjectVisitor, p1)
        },
        visit_external_two_byte_string: |p0, p1| unsafe {
            TqObjectVisitor::visit_external_two_byte_string(p0 as *mut TqObjectVisitor, p1)
        },
        visit_internalized_string: |p0, p1| unsafe {
            TqObjectVisitor::visit_internalized_string(p0 as *mut TqObjectVisitor, p1)
        },
        visit_seq_string: AddInfoVisitor::visit_seq_string,
        visit_seq_one_byte_string: |p0, p1| unsafe {
            TqObjectVisitor::visit_seq_one_byte_string(p0 as *mut TqObjectVisitor, p1)
        },
        visit_seq_two_byte_string: |p0, p1| unsafe {
            TqObjectVisitor::visit_seq_two_byte_string(p0 as *mut TqObjectVisitor, p1)
        },
        visit_sliced_string: |p0, p1| unsafe { TqObjectVisitor::visit_sliced_string(p0 as *mut TqObjectVisitor, p1) },
        visit_thin_string: |p0, p1| unsafe { TqObjectVisitor::visit_thin_string(p0 as *mut TqObjectVisitor, p1) },
        visit_for_in_enumerator_holder: |p0, p1| unsafe {
            TqObjectVisitor::visit_for_in_enumerator_holder(p0 as *mut TqObjectVisitor, p1)
        },
        visit_swiss_name_dictionary: |p0, p1| unsafe {
            TqObjectVisitor::visit_swiss_name_dictionary(p0 as *mut TqObjectVisitor, p1)
        },
        visit_synthetic_module: |p0, p1| unsafe {
            TqObjectVisitor::visit_synthetic_module(p0 as *mut TqObjectVisitor, p1)
        },
        visit_template_object_description: |p0, p1| unsafe {
            TqObjectVisitor::visit_template_object_description(p0 as *mut TqObjectVisitor, p1)
        },
        visit_function_template_rare_data: |p0, p1| unsafe {
            TqObjectVisitor::visit_function_template_rare_data(p0 as *mut TqObjectVisitor, p1)
        },
        visit_object_template_info: |p0, p1| unsafe {
            TqObjectVisitor::visit_object_template_info(p0 as *mut TqObjectVisitor, p1)
        },
        visit_dictionary_template_info: |p0, p1| unsafe {
            TqObjectVisitor::visit_dictionary_template_info(p0 as *mut TqObjectVisitor, p1)
        },
        visit_turbofan_type: |p0, p1| unsafe { TqObjectVisitor::visit_turbofan_type(p0 as *mut TqObjectVisitor, p1) },
        visit_turbofan_bitset_type: |p0, p1| unsafe {
            TqObjectVisitor::visit_turbofan_bitset_type(p0 as *mut TqObjectVisitor, p1)
        },
        visit_turbofan_union_type: |p0, p1| unsafe {
            TqObjectVisitor::visit_turbofan_union_type(p0 as *mut TqObjectVisitor, p1)
        },
        visit_turbofan_range_type: |p0, p1| unsafe {
            TqObjectVisitor::visit_turbofan_range_type(p0 as *mut TqObjectVisitor, p1)
        },
        visit_turbofan_heap_constant_type: |p0, p1| unsafe {
            TqObjectVisitor::visit_turbofan_heap_constant_type(p0 as *mut TqObjectVisitor, p1)
        },
        visit_turbofan_other_number_constant_type: |p0, p1| unsafe {
            TqObjectVisitor::visit_turbofan_other_number_constant_type(p0 as *mut TqObjectVisitor, p1)
        },
        visit_turboshaft_type: |p0, p1| unsafe {
            TqObjectVisitor::visit_turboshaft_type(p0 as *mut TqObjectVisitor, p1)
        },
        visit_turboshaft_word32_type: |p0, p1| unsafe {
            TqObjectVisitor::visit_turboshaft_word32_type(p0 as *mut TqObjectVisitor, p1)
        },
        visit_turboshaft_word32_range_type: |p0, p1| unsafe {
            TqObjectVisitor::visit_turboshaft_word32_range_type(p0 as *mut TqObjectVisitor, p1)
        },
        visit_turboshaft_word32_set_type: |p0, p1| unsafe {
            TqObjectVisitor::visit_turboshaft_word32_set_type(p0 as *mut TqObjectVisitor, p1)
        },
        visit_turboshaft_word64_type: |p0, p1| unsafe {
            TqObjectVisitor::visit_turboshaft_word64_type(p0 as *mut TqObjectVisitor, p1)
        },
        visit_turboshaft_word64_range_type: |p0, p1| unsafe {
            TqObjectVisitor::visit_turboshaft_word64_range_type(p0 as *mut TqObjectVisitor, p1)
        },
        visit_turboshaft_word64_set_type: |p0, p1| unsafe {
            TqObjectVisitor::visit_turboshaft_word64_set_type(p0 as *mut TqObjectVisitor, p1)
        },
        visit_turboshaft_float64_type: |p0, p1| unsafe {
            TqObjectVisitor::visit_turboshaft_float64_type(p0 as *mut TqObjectVisitor, p1)
        },
        visit_turboshaft_float64_range_type: |p0, p1| unsafe {
            TqObjectVisitor::visit_turboshaft_float64_range_type(p0 as *mut TqObjectVisitor, p1)
        },
        visit_turboshaft_float64_set_type: |p0, p1| unsafe {
            TqObjectVisitor::visit_turboshaft_float64_set_type(p0 as *mut TqObjectVisitor, p1)
        },
        visit_sort_state: |p0, p1| unsafe { TqObjectVisitor::visit_sort_state(p0 as *mut TqObjectVisitor, p1) },
        visit_jsv8_break_iterator: |p0, p1| unsafe {
            TqObjectVisitor::visit_jsv8_break_iterator(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_collator: |p0, p1| unsafe { TqObjectVisitor::visit_js_collator(p0 as *mut TqObjectVisitor, p1) },
        visit_js_date_time_format: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_date_time_format(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_display_names: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_display_names(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_duration_format: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_duration_format(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_list_format: |p0, p1| unsafe { TqObjectVisitor::visit_js_list_format(p0 as *mut TqObjectVisitor, p1) },
        visit_js_locale: |p0, p1| unsafe { TqObjectVisitor::visit_js_locale(p0 as *mut TqObjectVisitor, p1) },
        visit_js_number_format: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_number_format(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_plural_rules: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_plural_rules(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_relative_time_format: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_relative_time_format(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_segment_iterator: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_segment_iterator(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_segment_data_object: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_segment_data_object(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_segment_data_object_with_is_word_like: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_segment_data_object_with_is_word_like(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_segmenter: |p0, p1| unsafe { TqObjectVisitor::visit_js_segmenter(p0 as *mut TqObjectVisitor, p1) },
        visit_js_segments: |p0, p1| unsafe { TqObjectVisitor::visit_js_segments(p0 as *mut TqObjectVisitor, p1) },
        visit_js_temporal_duration: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_temporal_duration(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_temporal_instant: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_temporal_instant(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_temporal_plain_date_time: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_temporal_plain_date_time(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_temporal_plain_date: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_temporal_plain_date(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_temporal_plain_month_day: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_temporal_plain_month_day(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_temporal_plain_time: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_temporal_plain_time(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_temporal_plain_year_month: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_temporal_plain_year_month(p0 as *mut TqObjectVisitor, p1)
        },
        visit_js_temporal_zoned_date_time: |p0, p1| unsafe {
            TqObjectVisitor::visit_js_temporal_zoned_date_time(p0 as *mut TqObjectVisitor, p1)
        },
        visit_wasm_import_data: |p0, p1| unsafe {
            TqObjectVisitor::visit_wasm_import_data(p0 as *mut TqObjectVisitor, p1)
        },
        visit_wasm_instance_object: |p0, p1| unsafe {
            TqObjectVisitor::visit_wasm_instance_object(p0 as *mut TqObjectVisitor, p1)
        },
        visit_wasm_fast_api_call_data: |p0, p1| unsafe {
            TqObjectVisitor::visit_wasm_fast_api_call_data(p0 as *mut TqObjectVisitor, p1)
        },
        visit_wasm_internal_function: |p0, p1| unsafe {
            TqObjectVisitor::visit_wasm_internal_function(p0 as *mut TqObjectVisitor, p1)
        },
        visit_wasm_function_data: |p0, p1| unsafe {
            TqObjectVisitor::visit_wasm_function_data(p0 as *mut TqObjectVisitor, p1)
        },
        visit_wasm_exported_function_data: |p0, p1| unsafe {
            TqObjectVisitor::visit_wasm_exported_function_data(p0 as *mut TqObjectVisitor, p1)
        },
        visit_wasm_capi_function_data: |p0, p1| unsafe {
            TqObjectVisitor::visit_wasm_capi_function_data(p0 as *mut TqObjectVisitor, p1)
        },
        visit_wasm_resume_data: |p0, p1| unsafe {
            TqObjectVisitor::visit_wasm_resume_data(p0 as *mut TqObjectVisitor, p1)
        },
        visit_wasm_suspender_object: |p0, p1| unsafe {
            TqObjectVisitor::visit_wasm_suspender_object(p0 as *mut TqObjectVisitor, p1)
        },
        visit_wasm_continuation_object: |p0, p1| unsafe {
            TqObjectVisitor::visit_wasm_continuation_object(p0 as *mut TqObjectVisitor, p1)
        },
        visit_wasm_stack_object: |p0, p1| unsafe {
            TqObjectVisitor::visit_wasm_stack_object(p0 as *mut TqObjectVisitor, p1)
        },
        visit_wasm_exception_tag: |p0, p1| unsafe {
            TqObjectVisitor::visit_wasm_exception_tag(p0 as *mut TqObjectVisitor, p1)
        },
        visit_wasm_module_object: |p0, p1| unsafe {
            TqObjectVisitor::visit_wasm_module_object(p0 as *mut TqObjectVisitor, p1)
        },
        visit_wasm_table_object: |p0, p1| unsafe {
            TqObjectVisitor::visit_wasm_table_object(p0 as *mut TqObjectVisitor, p1)
        },
        visit_wasm_memory_object: |p0, p1| unsafe {
            TqObjectVisitor::visit_wasm_memory_object(p0 as *mut TqObjectVisitor, p1)
        },
        visit_wasm_global_object: |p0, p1| unsafe {
            TqObjectVisitor::visit_wasm_global_object(p0 as *mut TqObjectVisitor, p1)
        },
        visit_wasm_tag_object: |p0, p1| unsafe {
            TqObjectVisitor::visit_wasm_tag_object(p0 as *mut TqObjectVisitor, p1)
        },
        visit_wasm_type_info: |p0, p1| unsafe { TqObjectVisitor::visit_wasm_type_info(p0 as *mut TqObjectVisitor, p1) },
        visit_wasm_object: |p0, p1| unsafe { TqObjectVisitor::visit_wasm_object(p0 as *mut TqObjectVisitor, p1) },
        visit_wasm_struct: |p0, p1| unsafe { TqObjectVisitor::visit_wasm_struct(p0 as *mut TqObjectVisitor, p1) },
        visit_wasm_array: |p0, p1| unsafe { TqObjectVisitor::visit_wasm_array(p0 as *mut TqObjectVisitor, p1) },
        visit_wasm_custom_map: |p0, p1| unsafe {
            TqObjectVisitor::visit_wasm_custom_map(p0 as *mut TqObjectVisitor, p1)
        },
        visit_wasm_custom_map_wrapper: |p0, p1| unsafe {
            TqObjectVisitor::visit_wasm_custom_map_wrapper(p0 as *mut TqObjectVisitor, p1)
        },
        visit_wasm_string_view_iter: |p0, p1| unsafe {
            TqObjectVisitor::visit_wasm_string_view_iter(p0 as *mut TqObjectVisitor, p1)
        },
        visit_wasm_suspending_object: |p0, p1| unsafe {
            TqObjectVisitor::visit_wasm_suspending_object(p0 as *mut TqObjectVisitor, p1)
        },
    },
},));

pub unsafe fn get_heap_object_properties_not_compressed(
    address: usize,
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    type_hint: *const i8,
    heap_addresses: *const HeapAddresses,
) -> unique_ptr<ObjectPropertiesResult, default_delete<ObjectPropertiesResult>> {
    // Regardless of whether we can read the object itself, maybe we can find its
    // pointer in the list of known objects.
    rt::object!(string, brief = find_known_object(address, heap_addresses));
    rt::object!(TypedObject, typed = get_typed_heap_object(address, accessor, type_hint, heap_addresses));
    rt::local!(props, VectorObjectProperty);
    TqObject::dyn_get_properties(props, (*typed).object.arrow(), accessor);
    let _props = rt::guard(props);
    // Use the AddInfoVisitor to get any extra properties or descriptive text that
    // can't be directly derived from Torque class definitions.
    let mut extra_info = rt::room!(pair<string, VectorObjectProperty>);
    AddInfoVisitor::visit(&raw mut extra_info, (*typed).object.get(), accessor, heap_addresses);
    let _extra_info = rt::guard(&raw mut extra_info);
    {
        rt::temp!(t, string);
        join_with_space(t.p(), brief, &raw const extra_info.first);
        string::assign_move(brief, t.live());
    }
    // Overwrite existing properties if they have the same name.
    let mut i: usize = 0;
    while i < VectorObjectProperty::size(&raw const extra_info.second) {
        'next: {
            let mut overwrite = false;
            let mut j: usize = 0;
            while j < VectorObjectProperty::size(props) {
                if strcmp(
                    (*ObjectProperty::get_public_view((*VectorObjectProperty::index_mut(props, j)).arrow())).base.name,
                    (*ObjectProperty::get_public_view(
                        (*VectorObjectProperty::index_mut(&raw mut extra_info.second, i)).arrow(),
                    ))
                    .base
                    .name,
                ) == 0
                {
                    unique_ptr::<ObjectProperty, default_delete<ObjectProperty>>::assign_move_unique_ptr(
                        VectorObjectProperty::index_mut(props, j),
                        VectorObjectProperty::index_mut(&raw mut extra_info.second, i),
                    );
                    overwrite = true;
                    break;
                }
                j += 1;
            }
            if overwrite {
                break 'next;
            }
            VectorObjectProperty::push_back(props, VectorObjectProperty::index_mut(&raw mut extra_info.second, i));
        }
        i += 1;
    }
    {
        rt::temp!(t, string);
        append_address_and_type(t.p(), brief, address, TqObject::dyn_get_name((*typed).object.arrow()));
        string::assign_move(brief, t.live());
    }
    // Convert the low-confidence guessed types to a list of strings as expected
    // for the response.
    rt::scoped!(vector<string, allocator<string>>, guessed_types = vector::<string, allocator<string>>::new());
    for guess in rt::each(
        vector::<TypedObject, allocator<TypedObject>>::begin_mut(&raw mut (*typed).possible_types).__i,
        vector::<TypedObject, allocator<TypedObject>>::end_mut(&raw mut (*typed).possible_types).__i,
    ) {
        vector::<string, allocator<string>>::push_back(
            &raw mut guessed_types,
            &mut rt::scoped(string::with_s(
                TqObject::dyn_get_name((*guess).object.arrow()),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        );
    }
    let p = &raw mut (*typed).type_check_result;
    let mut t = TqObject::dyn_get_name((*typed).object.arrow());
    make_unique_string_ref_ref(*p, brief, &raw mut t, props, &raw mut guessed_types)
}

pub trait Size: Sized {
    unsafe fn value() -> &'static rt::Const<i32>;
}

/// Describes one bitfield of a SmiTagged<...> slot as a struct property. The
/// reported shift includes the Smi encoding, so a consumer can decode the value
/// without untagging:
///
///   untagged value: ...|  field  |...
///                                ^ BitField::kShift
///
///   stored format:  ...|  field  |...                |   0 ... 0      |T|
///                                ^                    SMI_SHIFT_SIZE SMI_TAG_SIZE
///                                BitField::kShift + SMI_SHIFT_SIZE + SMI_TAG_SIZE
///
/// SMI_SHIFT_SIZE is 0 in pointer-compressed builds and 31 otherwise.
pub unsafe fn smi_bit_field_property<T: Copy, const N: i32, const M: i32, const K: i32>(
    name: *const i8,
    mut type_: *const i8,
) -> unique_ptr<StructProperty, default_delete<StructProperty>>
where
    BitField<T, N, M, u32>: Size,
{
    make_unique_str_ref(
        name,
        &raw mut type_,
        &mut 0,
        <BitField<T, N, M, u32> as Size>::value().p(),
        &mut (SMI_TAG_SIZE + SMI_SHIFT_SIZE + K),
    )
}

/// Returns the first page of the given root. If the root cannot be read, or
/// if the generated table at the offset contains a different object, returns
/// zero, and in this case the hint is left as-is.
pub unsafe fn first_page_from_root(
    isolate_address: usize,
    memory_accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    root: RootIndex,
    name: *const i8,
    lookup: Option<unsafe fn(*mut string, usize)>,
) -> usize {
    let slot = isolate_address
        .wrapping_add(Internals::ISOLATE_ROOTS_OFFSET as usize)
        .wrapping_add(root as usize * SYSTEM_POINTER_SIZE as usize);
    let mut address: usize = 0;
    if !matches!(
        MemoryAccessResult::from_raw(rt::known(memory_accessor)(
            slot,
            &raw mut address as *mut rt::c_void,
            size_of::<usize>()
        )),
        MemoryAccessResult::Ok
    ) {
        return 0;
    }
    if {
        rt::temp!(t, string);
        rt::known(lookup)(t.p(), MemoryChunk::address_to_offset(address) as usize);
        !eq_str(t.live(), name)
    } {
        return 0;
    }
    MemoryChunk::address(MemoryChunk::from_address(address))
}

/// Fill heap_addresses with info about first pages using the roots table
/// reached from the provided isolate pointer. The page of each space is located
/// through a root object known to live in it.
///
///   isolate --+ ISOLATE_ROOTS_OFFSET
///             v
///   roots table   [UndefinedValue]  an address in read-only space
///
///   |      page base      | offset |     e.g. 0x34ed0bf40000 | 0x11
///              |
///              '--> read_only_space_first_page, but only if
///                   find_known_object_in_read_only_space(offset) == "UndefinedValue",
///
///   EmptyScript works similarly, but it's known to be in old space.
pub unsafe fn fill_heap_addresses_with_isolate(
    heap_addresses: *mut HeapAddresses,
    memory_accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
) {
    if (*heap_addresses).read_only_space_first_page == 0 {
        (*heap_addresses).read_only_space_first_page = first_page_from_root(
            (*heap_addresses).isolate,
            memory_accessor,
            RootIndex::UndefinedValue,
            c"UndefinedValue".as_ptr(),
            Some(find_known_object_in_read_only_space),
        );
    }
    if (*heap_addresses).old_space_first_page == 0 {
        (*heap_addresses).old_space_first_page = first_page_from_root(
            (*heap_addresses).isolate,
            memory_accessor,
            RootIndex::EmptyScript,
            c"EmptyScript".as_ptr(),
            Some(find_known_object_in_old_space),
        );
    }
}

pub unsafe fn get_heap_object_properties_maybe_compressed(
    mut address: usize,
    memory_accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    mut heap_addresses: HeapAddresses,
    type_hint: *const i8,
) -> unique_ptr<ObjectPropertiesResult, default_delete<ObjectPropertiesResult>> {
    // Try to figure out the heap range, for pointer compression (this is unused
    // if pointer compression is disabled).
    let mut any_uncompressed_ptr: usize = 0;
    if !is_pointer_compressed(address) {
        any_uncompressed_ptr = address;
    }
    if any_uncompressed_ptr == 0 {
        any_uncompressed_ptr = heap_addresses.any_heap_pointer;
    }
    if any_uncompressed_ptr == 0 {
        any_uncompressed_ptr = heap_addresses.map_space_first_page;
    }
    if any_uncompressed_ptr == 0 {
        any_uncompressed_ptr = heap_addresses.old_space_first_page;
    }
    if any_uncompressed_ptr == 0 {
        any_uncompressed_ptr = heap_addresses.read_only_space_first_page;
    }
    let base = V8HeapCompressionScheme::get_ptr_compr_cage_base_address(any_uncompressed_ptr);
    if base != V8HeapCompressionScheme::base() {
        V8HeapCompressionScheme::init_base(base);
    }
    fill_in_unknown_heap_addresses(&raw mut heap_addresses, any_uncompressed_ptr);
    if heap_addresses.isolate != 0 {
        fill_heap_addresses_with_isolate(&raw mut heap_addresses, memory_accessor);
    }
    if any_uncompressed_ptr == 0 {
        // We can't figure out the heap range. Just check for known objects.
        rt::object!(string, brief = find_known_object(address, &raw const heap_addresses));
        {
            rt::temp!(t, string);
            append_address_and_type(t.p(), brief, address, TAGGED_VALUE.p() as *const i8);
            string::assign_move(brief, t.live());
        }
        return make_unique_string_ref(TypeCheckResult::UnableToDecompress, brief, TAGGED_VALUE.p());
    }
    address = ensure_decompressed(address, any_uncompressed_ptr);
    get_heap_object_properties_not_compressed(address, memory_accessor, type_hint, &raw const heap_addresses)
}

pub unsafe fn get_object_properties(
    mut address: usize,
    memory_accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    heap_addresses: *const HeapAddresses,
    type_hint: *const i8,
) -> unique_ptr<ObjectPropertiesResult, default_delete<ObjectPropertiesResult>> {
    if address as u32 == CLEARED_WEAK_HEAP_OBJECT_LOWER32 {
        return make_unique_i8_object_properties_result(
            TypeCheckResult::WeakRef,
            rt::literal(b"cleared weak ref\0"),
            HEAP_OBJECT.p(),
        );
    }
    let is_weak = (address & HEAP_OBJECT_TAG_MASK as usize) == WEAK_HEAP_OBJECT_TAG as usize;
    if is_weak {
        address &= !WEAK_HEAP_OBJECT_MASK;
    }
    if Internals::has_heap_object_tag(address) {
        let mut result =
            get_heap_object_properties_maybe_compressed(address, memory_accessor, *heap_addresses, type_hint);
        let _result = rt::guard(&raw mut result);
        if is_weak {
            ObjectPropertiesResult::prepend(result.arrow(), c"weak ref to ".as_ptr());
        }
        core::mem::forget(_result);
        return result;
    }
    // For smi values, construct a response with a description representing the
    // untagged value.
    let value = PlatformSmiTagging::smi_to_int(address);
    rt::object!(stream = stringstream::construct());
    print_str(
        ostream::shl_2(
            ostream::shl_i32(
                ostream::shl_2(
                    print_str(
                        ostream::shl_i32(
                            (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            value,
                        ),
                        c" (0x".as_ptr(),
                    ),
                    Some(hex),
                ),
                value,
            ),
            Some(dec),
        ),
        c")".as_ptr(),
    );
    {
        rt::temp!(t, string);
        stringstream::str(t.p(), stream);
        make_unique_string_basic_string(TypeCheckResult::Smi, t.live(), SMI.p())
    }
}

pub unsafe fn get_stack_frame(
    frame_pointer: usize,
    memory_accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
) -> unique_ptr<StackFrameResult, default_delete<StackFrameResult>> {
    // Read the data at frame_pointer + CONTEXT_OR_FRAME_TYPE_OFFSET.
    let mut context_or_frame_type: isize = 0;
    let mut validity = MemoryAccessResult::from_raw(rt::known(memory_accessor)(
        frame_pointer.wrapping_add(CommonFrameConstants::CONTEXT_OR_FRAME_TYPE_OFFSET as usize),
        &raw mut context_or_frame_type as *mut rt::c_void,
        size_of::<isize>(),
    ));
    rt::scoped!(VectorObjectProperty, props = VectorObjectProperty::new());
    if matches!(validity, MemoryAccessResult::Ok) {
        // If it is context, not frame marker then add new property
        // "currently_executing_function".
        if !StackFrame::is_type_marker(context_or_frame_type as usize) {
            VectorObjectProperty::push_back(
                &raw mut props,
                &mut rt::scoped(make_unique_str_i32(
                    rt::literal(b"currently_executing_jsfunction\0"),
                    &mut c"v8::internal::Tagged<v8::internal::JSFunction>".as_ptr(),
                    &mut frame_pointer.wrapping_add(StandardFrameConstants::FUNCTION_OFFSET as usize),
                    &mut 1,
                    &mut size_of::<JSFunction>(),
                    &mut rt::scoped(VectorStructProperty::new()).0,
                    &mut PropertyKind::Single,
                ))
                .0,
            );
            // Add more items in the Locals pane representing the JS function name,
            // source file name, and line & column numbers within the source file, so
            // that the user doesn’t need to dig through the shared_function_info to
            // find them.
            let mut js_function_ptr: isize = 0;
            validity = MemoryAccessResult::from_raw(rt::known(memory_accessor)(
                frame_pointer.wrapping_add(StandardFrameConstants::FUNCTION_OFFSET as usize),
                &raw mut js_function_ptr as *mut rt::c_void,
                size_of::<isize>(),
            ));
            if matches!(validity, MemoryAccessResult::Ok) {
                let js_function = TqJSFunction::new(js_function_ptr as usize);
                let shared_function_info_ptr =
                    TqJSFunction::get_shared_function_info_value(&raw const js_function, memory_accessor);
                if matches!(shared_function_info_ptr.validity, MemoryAccessResult::Ok) {
                    let shared_function_info = TqSharedFunctionInfo::new(shared_function_info_ptr.value);
                    let script_ptr =
                        TqSharedFunctionInfo::get_script_value(&raw const shared_function_info, memory_accessor);
                    if matches!(script_ptr.validity, MemoryAccessResult::Ok) {
                        // Make sure script_ptr is script.
                        let address = script_ptr.value;
                        if is_typed_heap_object_instance_type_of(address, memory_accessor, instance_types::SCRIPT_TYPE)
                        {
                            let script = TqScript::new(script_ptr.value);
                            VectorObjectProperty::push_back(
                                &raw mut props,
                                &mut rt::scoped(make_unique_with_args_i32_2::<12>(
                                    rt::literal(b"script_name\0"),
                                    OBJECT_AS_STORED_IN_HEAP.p(),
                                    &mut TqScript::get_name_address(&raw const script),
                                    &mut 1,
                                    TAGGED_SIZE_STATIC.p(),
                                    &mut rt::scoped(VectorStructProperty::new()).0,
                                    &mut PropertyKind::Single,
                                ))
                                .0,
                            );
                            VectorObjectProperty::push_back(
                                &raw mut props,
                                &mut rt::scoped(make_unique_with_args_i32_2::<14>(
                                    rt::literal(b"script_source\0"),
                                    OBJECT_AS_STORED_IN_HEAP.p(),
                                    &mut TqScript::get_source_address(&raw const script),
                                    &mut 1,
                                    TAGGED_SIZE_STATIC.p(),
                                    &mut rt::scoped(VectorStructProperty::new()).0,
                                    &mut PropertyKind::Single,
                                ))
                                .0,
                            );
                        }
                    }
                    let name_or_scope_info_ptr = TqSharedFunctionInfo::get_name_or_scope_info_value(
                        &raw const shared_function_info,
                        memory_accessor,
                    );
                    if matches!(name_or_scope_info_ptr.validity, MemoryAccessResult::Ok) {
                        let scope_info_address = name_or_scope_info_ptr.value;
                        // Make sure name_or_scope_info_ptr is scope info.
                        if is_typed_heap_object_instance_type_of(
                            scope_info_address,
                            memory_accessor,
                            instance_types::SCOPE_INFO_TYPE,
                        ) {
                            let scope_info = TqScopeInfo::new(scope_info_address);
                            // Torque only models the fixed ScopeInfo header; locate the tail
                            // sections by hand, mirroring the offset accessors in
                            // scope-info-inl.h.
                            let flags = TqScopeInfo::get_flags_value(&raw const scope_info, memory_accessor);
                            let context_local_count =
                                TqScopeInfo::get_context_local_count_value(&raw const scope_info, memory_accessor);
                            if matches!(flags.validity, MemoryAccessResult::Ok)
                                && matches!(context_local_count.validity, MemoryAccessResult::Ok)
                            {
                                let local_count = PlatformSmiTagging::smi_to_int(context_local_count.value);
                                let is_module =
                                    matches!(<BitField<ScopeType, 0, 4>>::decode(flags.value), ScopeType::MODULE_SCOPE);
                                let has_hashtable = local_count >= SCOPE_INFO_MAX_INLINED_LOCAL_NAMES_SIZE;
                                let has_saved_class_variable = <BitField<bool, 10, 1>>::decode::<
                                    { <BitField<bool, 10, 1>>::MASK_BOOL },
                                >(flags.value);
                                let has_function_variable = !matches!(
                                    <BitField<VariableAllocationInfo, 12, 2>>::decode::<
                                        { <BitField<VariableAllocationInfo, 12, 2>>::MASK_VARIABLE_ALLOCATION_INFO },
                                        { BIT_FIELD_SHIFT_12 },
                                    >(flags.value),
                                    VariableAllocationInfo::NONE
                                );
                                let context_local_names_offset = ScopeInfo::offset_of_data_start()
                                    .wrapping_add(if is_module { TAGGED_SIZE } else { 0 })
                                    as usize;
                                let context_local_infos_offset = context_local_names_offset.wrapping_add(
                                    (if has_hashtable { 1i32 } else { local_count }).wrapping_mul(TAGGED_SIZE) as usize,
                                );
                                let function_variable_info_offset = context_local_infos_offset.wrapping_add(
                                    local_count
                                        .wrapping_add(if has_saved_class_variable { 1 } else { 0 })
                                        .wrapping_mul(TAGGED_SIZE) as usize,
                                );
                                VectorObjectProperty::push_back(
                                    &raw mut props,
                                    &mut rt::scoped(make_unique_with_args_i32_2::<14>(
                                        rt::literal(b"function_name\0"),
                                        OBJECT_AS_STORED_IN_HEAP.p(),
                                        &mut scope_info_address
                                            .wrapping_sub(HEAP_OBJECT_TAG as usize)
                                            .wrapping_add(function_variable_info_offset),
                                        &mut if has_function_variable { 1 } else { 0 },
                                        TAGGED_SIZE_STATIC.p(),
                                        &mut rt::scoped(VectorStructProperty::new()).0,
                                        &mut PropertyKind::Single,
                                    ))
                                    .0,
                                );
                                // Pass the context local info to consumers to recover the
                                // context-allocated (closure-captured) parameter names.
                                VectorObjectProperty::push_back(
                                    &raw mut props,
                                    &mut rt::scoped(make_unique_with_args_i32_i32::<20>(
                                        rt::literal(b"context_local_names\0"),
                                        &mut c"v8::internal::TaggedMember<v8::internal::String>".as_ptr(),
                                        &mut scope_info_address
                                            .wrapping_sub(HEAP_OBJECT_TAG as usize)
                                            .wrapping_add(context_local_names_offset),
                                        &mut if has_hashtable { 0 } else { local_count },
                                        TAGGED_SIZE_STATIC.p(),
                                        &mut rt::scoped(VectorStructProperty::new()).0,
                                        &mut PropertyKind::ArrayOfKnownSize,
                                    ))
                                    .0,
                                );
                                rt::scoped!(VectorStructProperty, info_fields = VectorStructProperty::new());
                                VectorStructProperty::push_back(
                                    &raw mut info_fields,
                                    &mut rt::scoped(
                                        smi_bit_field_property::<VariableMode, 0, 4, { BIT_FIELD_SHIFT_0 }>(
                                            c"variable_mode".as_ptr(),
                                            c"VariableMode".as_ptr(),
                                        ),
                                    )
                                    .0,
                                );
                                VectorStructProperty::push_back(
                                    &raw mut info_fields,
                                    &mut rt::scoped(smi_bit_field_property::<
                                        InitializationFlag,
                                        4,
                                        1,
                                        { BIT_FIELD_SHIFT_4 },
                                    >(
                                        c"init_flag".as_ptr(), c"InitializationFlag".as_ptr()
                                    ))
                                    .0,
                                );
                                VectorStructProperty::push_back(
                                    &raw mut info_fields,
                                    &mut rt::scoped(smi_bit_field_property::<
                                        MaybeAssignedFlag,
                                        5,
                                        1,
                                        { BIT_FIELD_SHIFT_5 },
                                    >(
                                        c"maybe_assigned_flag".as_ptr(), c"MaybeAssignedFlag".as_ptr()
                                    ))
                                    .0,
                                );
                                VectorStructProperty::push_back(
                                    &raw mut info_fields,
                                    &mut rt::scoped(smi_bit_field_property::<bool, 6, 1, { BIT_FIELD_SHIFT_6 }>(
                                        c"is_parameter".as_ptr(),
                                        c"bool".as_ptr(),
                                    ))
                                    .0,
                                );
                                VectorStructProperty::push_back(
                                    &raw mut info_fields,
                                    &mut rt::scoped(smi_bit_field_property::<u32, 7, 16, { BIT_FIELD_SHIFT_7 }>(
                                        c"parameter_number_or_position".as_ptr(),
                                        c"uint32_t".as_ptr(),
                                    ))
                                    .0,
                                );
                                VectorStructProperty::push_back(
                                    &raw mut info_fields,
                                    &mut rt::scoped(smi_bit_field_property::<
                                        IsStaticFlag,
                                        23,
                                        1,
                                        { BIT_FIELD_SHIFT_23 },
                                    >(
                                        c"is_static_flag".as_ptr(), c"IsStaticFlag".as_ptr()
                                    ))
                                    .0,
                                );
                                VectorObjectProperty::push_back(
                                    &raw mut props,
                                    &mut rt::scoped(make_unique_i8_object_property(
                                        rt::literal(b"context_local_infos\0"),
                                        OBJECT_AS_STORED_IN_HEAP.p(),
                                        &mut scope_info_address
                                            .wrapping_sub(HEAP_OBJECT_TAG as usize)
                                            .wrapping_add(context_local_infos_offset),
                                        &raw const local_count,
                                        TAGGED_SIZE_STATIC.p(),
                                        &raw mut info_fields,
                                        &mut PropertyKind::ArrayOfKnownSize,
                                    ))
                                    .0,
                                );
                            }
                            rt::scoped!(
                                VectorStructProperty,
                                position_info_struct_field_list = VectorStructProperty::new()
                            );
                            VectorStructProperty::push_back(
                                &raw mut position_info_struct_field_list,
                                &mut rt::scoped(make_unique_with_args_i32_i8::<6, 49>(
                                    rt::literal(b"start\0"),
                                    OBJECT_AS_STORED_IN_HEAP.p(),
                                    &mut 0,
                                    &mut 0,
                                    &mut 0,
                                ))
                                .0,
                            );
                            VectorStructProperty::push_back(
                                &raw mut position_info_struct_field_list,
                                &mut rt::scoped(make_unique_with_args_i32_i8::<4, 49>(
                                    rt::literal(b"end\0"),
                                    OBJECT_AS_STORED_IN_HEAP.p(),
                                    &mut 4,
                                    &mut 0,
                                    &mut 0,
                                ))
                                .0,
                            );
                            VectorObjectProperty::push_back(
                                &raw mut props,
                                &mut rt::scoped(make_unique_with_args::<26, 1>(
                                    rt::literal(b"function_character_offset\0"),
                                    rt::EMPTY.as_ptr() as *const [i8; 1],
                                    &mut TqScopeInfo::get_position_info_address(&raw const scope_info),
                                    &mut 1,
                                    &mut (2 * TAGGED_SIZE),
                                    &raw mut position_info_struct_field_list,
                                    &mut PropertyKind::Single,
                                ))
                                .0,
                            );
                        }
                    }
                }
            }
            // The receiver and the arguments are the caller's outgoing stack slots
            // right above the return address. The slots hold uncompressed pointers
            // even on pointer-compressed builds, so report them as Tagged values
            // with the system pointer size.
            VectorObjectProperty::push_back(
                &raw mut props,
                &mut rt::scoped(make_unique_with_args_i32_i32::<9>(
                    rt::literal(b"receiver\0"),
                    &mut c"v8::internal::Tagged<v8::internal::Object>".as_ptr(),
                    &mut frame_pointer.wrapping_add(CommonFrameConstants::CALLER_SP_OFFSET as usize),
                    &mut 1,
                    SYSTEM_POINTER_SIZE_STATIC.p(),
                    &mut rt::scoped(VectorStructProperty::new()).0,
                    &mut PropertyKind::Single,
                ))
                .0,
            );
            // The argc slot counts the receiver. Report the user-visible arguments
            // as an array. If the slot is unreadable or the count is out of range,
            // report an array of unknown size so debug tools can still show the
            // base address.
            let mut argc: isize = 0;
            let mut argument_count: usize = 0;
            let mut arguments_kind = PropertyKind::ArrayOfUnknownSizeDueToInvalidMemory;
            let argc_validity = MemoryAccessResult::from_raw(rt::known(memory_accessor)(
                frame_pointer.wrapping_add(StandardFrameConstants::ARG_C_OFFSET as usize),
                &raw mut argc as *mut rt::c_void,
                size_of::<isize>(),
            ));
            if matches!(argc_validity, MemoryAccessResult::Ok) {
                let user_argc = argc.wrapping_sub(kJSArgcReceiverSlots as isize);
                if user_argc >= 0 && user_argc <= Code::MAX_ARGUMENTS as isize {
                    argument_count = user_argc as usize;
                    arguments_kind = PropertyKind::ArrayOfKnownSize;
                }
            } else if matches!(argc_validity, MemoryAccessResult::AddressValidButInaccessible) {
                arguments_kind = PropertyKind::ArrayOfUnknownSizeDueToValidButInaccessibleMemory;
            }
            VectorObjectProperty::push_back(
                &raw mut props,
                &mut rt::scoped(make_unique_str_usize(
                    rt::literal(b"arguments\0"),
                    &mut c"v8::internal::Tagged<v8::internal::Object>".as_ptr(),
                    &mut frame_pointer
                        .wrapping_add(CommonFrameConstants::CALLER_SP_OFFSET as usize)
                        .wrapping_add(SYSTEM_POINTER_SIZE as usize),
                    &raw mut argument_count,
                    SYSTEM_POINTER_SIZE_STATIC.p(),
                    &mut rt::scoped(VectorStructProperty::new()).0,
                    &raw mut arguments_kind,
                ))
                .0,
            );
        }
    }
    make_unique_0(&raw mut props)
}

#[unsafe(export_name = "_v8_debug_helper_GetObjectProperties")]
pub unsafe extern "C" fn _v8_debug_helper_get_object_properties_c(
    p0: usize,
    p1: Option<unsafe extern "C" fn(usize, *mut rt::c_void, usize) -> i32>,
    p2: *const HeapAddresses,
    p3: *const i8,
) -> *mut debug_helper::ObjectPropertiesResult {
    _v8_debug_helper_get_object_properties(p0, rt::plain_callback(p1), p2, p3)
}

/// Raw library interface. If possible, use functions in v8::debug_helper
/// namespace instead because they use smart pointers to prevent leaks.
pub unsafe fn _v8_debug_helper_get_object_properties(
    object: usize,
    memory_accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    heap_addresses: *const HeapAddresses,
    type_hint: *const i8,
) -> *mut debug_helper::ObjectPropertiesResult {
    ObjectPropertiesResult::get_public_view(
        unique_ptr::<ObjectPropertiesResult, default_delete<ObjectPropertiesResult>>::release(
            &mut rt::scoped(get_object_properties(object, memory_accessor, heap_addresses, type_hint)).0,
        ),
    )
}

#[unsafe(export_name = "_v8_debug_helper_Free_ObjectPropertiesResult")]
pub unsafe extern "C" fn _v8_debug_helper_free_object_properties_result_c(
    p0: *mut debug_helper::ObjectPropertiesResult,
) {
    _v8_debug_helper_free_object_properties_result(p0)
}

pub unsafe fn _v8_debug_helper_free_object_properties_result(result: *mut debug_helper::ObjectPropertiesResult) {
    let _ptr = rt::scoped(unique_ptr::<ObjectPropertiesResult, default_delete<ObjectPropertiesResult>>::with_p(
        (*(result as *mut ObjectPropertiesResultExtended)).base,
    ));
}

#[unsafe(export_name = "_v8_debug_helper_GetStackFrame")]
pub unsafe extern "C" fn _v8_debug_helper_get_stack_frame_c(
    p0: usize,
    p1: Option<unsafe extern "C" fn(usize, *mut rt::c_void, usize) -> i32>,
) -> *mut debug_helper::StackFrameResult {
    _v8_debug_helper_get_stack_frame(p0, rt::plain_callback(p1))
}

pub unsafe fn _v8_debug_helper_get_stack_frame(
    frame_pointer: usize,
    memory_accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
) -> *mut debug_helper::StackFrameResult {
    StackFrameResult::get_public_view(unique_ptr::<StackFrameResult, default_delete<StackFrameResult>>::release(
        &mut rt::scoped(get_stack_frame(frame_pointer, memory_accessor)).0,
    ))
}

#[unsafe(export_name = "_v8_debug_helper_Free_StackFrameResult")]
pub unsafe extern "C" fn _v8_debug_helper_free_stack_frame_result_c(p0: *mut debug_helper::StackFrameResult) {
    _v8_debug_helper_free_stack_frame_result(p0)
}

pub unsafe fn _v8_debug_helper_free_stack_frame_result(result: *mut debug_helper::StackFrameResult) {
    let _ptr = rt::scoped(unique_ptr::<StackFrameResult, default_delete<StackFrameResult>>::with_p(
        (*(result as *mut StackFrameResultExtended)).base,
    ));
}
