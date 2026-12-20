// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From tools/debug_helper/get-object-properties.cc

use crate::instance_types;
use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::gen_::tools::debug_helper::heap_constants_gen::{
    FillInUnknownHeapAddresses, FindKnownObjectInOldSpace, FindKnownObjectInReadOnlySpace,
};
use crate::gen_::torque_generated::class_debug_readers::{
    TqAccessCheckInfo, TqAccessorInfo, TqAliasedArgumentsEntry, TqArrayBoilerplateDescription, TqArrayList,
    TqAsyncGeneratorRequest, TqAsyncResumeTask, TqAtomRegExpData, TqBoolean, TqBreakPoint, TqBreakPointInfo,
    TqByteArray, TqBytecodeArray, TqBytecodeWrapper, TqCallSiteInfo, TqCallableTask, TqCallbackTask, TqCell,
    TqClassBoilerplate, TqClosureFeedbackCellArray, TqConsString, TqContext, TqContextCell, TqCoverageInfo,
    TqCppGCManagedBase, TqCppHeapExternalObject, TqDataHandler, TqDebugInfo, TqDebugScriptScopeInfo, TqDescriptorArray,
    TqDictionaryTemplateInfo, TqEmbedderDataArray, TqEnumCache, TqErrorStackData, TqExposedTrustedObject,
    TqExtendedMap, TqExternalOneByteString, TqExternalString, TqExternalTwoByteString, TqFalse, TqFeedbackCell,
    TqFeedbackMetadata, TqFeedbackVector, TqFixedArray, TqFixedArrayBase, TqFixedDoubleArray, TqForInEnumeratorHolder,
    TqForeign, TqFunctionTemplateInfo, TqFunctionTemplateRareData, TqHeapNumber, TqHeapObject, TqInterceptorInfo,
    TqInternalizedString, TqInterpreterData, TqIrRegExpData, TqJSAPIObjectWithEmbedderSlots, TqJSArgumentsObject,
    TqJSArray, TqJSArrayBuffer, TqJSArrayBufferView, TqJSArrayIterator, TqJSAsyncDisposableStack,
    TqJSAsyncFromSyncIterator, TqJSAsyncFunctionObject, TqJSAsyncGeneratorObject, TqJSBoundFunction, TqJSCollator,
    TqJSCollection, TqJSCollectionIterator, TqJSCustomElementsObject, TqJSDataView, TqJSDataViewOrRabGsabDataView,
    TqJSDate, TqJSDateTimeFormat, TqJSDeferredModuleNamespace, TqJSDetachedTypedArray, TqJSDisplayNames,
    TqJSDisposableStackBase, TqJSDurationFormat, TqJSExternalObject, TqJSFinalizationRegistry, TqJSFunction,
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
    TqModuleRequest, TqName, TqNull, TqObjectBoilerplateDescription, TqObjectTemplateInfo, TqObjectVisitor,
    TqObjectVisitor_TYPE_INFO, TqOddball, TqOnHeapBasicBlockProfilerData, TqPreparseData, TqPrimitiveHeapObject,
    TqPromiseCapability, TqPromiseFulfillReactionJobTask, TqPromiseReaction, TqPromiseReactionJobTask,
    TqPromiseRejectReactionJobTask, TqPromiseResolveThenableJobTask, TqPropertyArray, TqPropertyCell,
    TqPropertyDescriptorObject, TqProtectedFixedArray, TqProtectedWeakFixedArray, TqPrototypeInfo,
    TqPrototypeSharedClosureInfo, TqRegExpBoilerplateDescription, TqRegExpData, TqRegExpDataWrapper, TqRegExpMatchInfo,
    TqScopeInfo, TqScript, TqScriptContextTable, TqScriptOrModule, TqSeqOneByteString, TqSeqString, TqSeqTwoByteString,
    TqSharedFunctionInfo, TqSharedFunctionInfoWrapper, TqSlicedString, TqSloppyArgumentsElements,
    TqSmallOrderedHashMap, TqSmallOrderedHashSet, TqSmallOrderedHashTable, TqSmallOrderedNameDictionary, TqSortState,
    TqSourceTextModule, TqSourceTextModuleInfoEntry, TqStackFrameInfo, TqStackTraceInfo, TqString, TqString_vtable,
    TqStruct, TqSwissNameDictionary, TqSymbol, TqSyntheticModule, TqTemplateInfo, TqTemplateInfoWithProperties,
    TqTemplateLiteralObject, TqTemplateObjectDescription, TqThinString, TqTrue, TqTrustedByteArray,
    TqTrustedFixedArray, TqTrustedFixedArrayBase, TqTrustedForeign, TqTrustedObject, TqTrustedWeakFixedArray,
    TqTurbofanBitsetType, TqTurbofanHeapConstantType, TqTurbofanOtherNumberConstantType, TqTurbofanRangeType,
    TqTurbofanType, TqTurbofanUnionType, TqTurboshaftFloat64RangeType, TqTurboshaftFloat64SetType,
    TqTurboshaftFloat64Type, TqTurboshaftType, TqTurboshaftWord32RangeType, TqTurboshaftWord32SetType,
    TqTurboshaftWord32Type, TqTurboshaftWord64RangeType, TqTurboshaftWord64SetType, TqTurboshaftWord64Type,
    TqUncompiledData, TqUncompiledDataWithPreparseData, TqUncompiledDataWithPreparseDataAndJob,
    TqUncompiledDataWithoutPreparseData, TqUncompiledDataWithoutPreparseDataWithJob, TqUndefined,
    TqUninitializedHeapNumber, TqWasmArray, TqWasmCapiFunctionData, TqWasmContinuationObject, TqWasmCustomMap,
    TqWasmCustomMapWrapper, TqWasmExceptionTag, TqWasmExportedFunctionData, TqWasmFastApiCallData, TqWasmFuncRef,
    TqWasmFunctionData, TqWasmGlobalObject, TqWasmImportData, TqWasmInstanceObject, TqWasmInternalFunction,
    TqWasmMemoryObject, TqWasmModuleObject, TqWasmNull, TqWasmObject, TqWasmResumeData, TqWasmStackObject,
    TqWasmStringViewIter, TqWasmStruct, TqWasmSuspenderObject, TqWasmSuspendingObject, TqWasmTableObject,
    TqWasmTagObject, TqWasmTypeInfo, TqWeakArrayList, TqWeakCell, TqWeakFixedArray, TqWeakHomomorphicFixedArray,
};
use crate::imports::strcmp;
use crate::include::v8_internal::{
    Internals, PlatformSmiTagging, kExternalPointerIndexShift, kExternalPointerPayloadMask, kHeapObjectTag,
    kHeapObjectTagMask, kSmiShiftSize, kSmiTagSize, kWeakHeapObjectTag,
};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_make_unique_i8_array_ref_i8_array_ref_usize_ref_i32_ref_i32_5a97f,
    __Cr_make_unique_i8_array_ref_i8_array_ref_usize_ref_i32_ref_i32_df1f7,
    __Cr_make_unique_i8_array_ref_i8_ptr_ref_usize_ref_i32_ref_i32_r_4dd9b,
    __Cr_make_unique_i8_array_ref_i8_ptr_ref_usize_ref_i32_ref_i32_r_b53a1, make_unique_T_712,
    make_unique_i8_array_ref_i8_array_ref_i32_ref_i32_ref_i32_r, unique_ptr_ObjectPropertiesResult,
    unique_ptr_ObjectProperty, unique_ptr_StackFrameResult, unique_ptr_StructProperty, unique_ptr_TqObject,
};
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_string_0, __optional_storage_base_string};
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::{
    vector_TypedObject, vector_i8, vector_string, vector_u16, vector_unique_ptr_ObjectProperty,
    vector_unique_ptr_StructProperty,
};
use crate::lib::ios::{dec, hex};
use crate::lib::sstream::stringstream;
use crate::lib::string::{
    op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3667,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734, op_eq_i8_char_traits_i8_allocator_i8, string,
    u16string,
};
use crate::src::base::bit_field::{
    BitField_CodeKind_0_4, BitField_VariableAllocationInfo_12_2, BitField_bool_10_1, base_kShift_0b8df,
    base_kShift_148a0, base_kShift_185f4, base_kShift_1b599, base_kShift_46c08, base_kShift_aba77, base_kShift_ac8b2,
};
use crate::src::common::globals::{
    MODULE_SCOPE, kClearedWeakHeapObjectLower32, kJSArgcReceiverSlots, kScopeInfoMaxInlinedLocalNamesSize,
    kSystemPointerSize, kSystemPointerSize_, kTaggedSize, kTaggedSize_, kWeakHeapObjectMask, variable_allocation_info,
};
use crate::src::common::ptr_compr::{MainCage, V8HeapCompressionSchemeImpl};
use crate::src::execution::frame_constants::{CommonFrameConstants, StandardFrameConstants};
use crate::src::execution::frames::StackFrame;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::heap::Heap;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::init::isolate_group::IsolateGroup_BasePageTableEntry;
use crate::src::objects::code::Code;
use crate::src::objects::instance_type::{
    InstanceType, LAST_STRING_TYPE, kExternalStringTag, kIsNotStringMask, kStringRepresentationMask, kStringTag,
    kUncachedExternalStringMask, kUncachedExternalStringTag,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::string::String_;
use crate::src::roots::roots::{RootIndex, root_index};
use crate::src::strings::unicode::{Utf16, Utf8};
use crate::tools::debug_helper::copies::lib::__memory::unique_ptr::{
    make_unique_53ed, make_unique_7e32, make_unique_ObjectProperty_9ade, make_unique_ObjectProperty_b0f5,
    make_unique_ObjectProperty_ceb9, make_unique_StackFrameResult_1066, make_unique_StructProperty_4d63,
    make_unique_a6cb, make_unique_d8d8,
};
use crate::tools::debug_helper::copies::src::base::bit_field::{
    BitField_InitializationFlag_4_1_kSize_, BitField_IsStaticFlag_23_1_kSize_, BitField_MaybeAssignedFlag_5_1_kSize_,
    BitField_VariableMode_0_4_kSize_, BitField_bool_6_1_kSize_, BitField_u32_7_16_kSize_,
};
use crate::tools::debug_helper::debug_helper::{
    HeapAddresses, MemoryAccessResult, StackFrameResult, TypeCheckResult, memory_access_result, property_kind,
    type_check_result,
};
use crate::tools::debug_helper::debug_helper_internal::{
    EnsureDecompressed, IsPointerCompressed, ObjectPropertiesResult, ObjectPropertiesResultExtended, ObjectProperty,
    StackFrameResultExtended, TqObject, TqObject_vtable, Value,
};
use crate::tools::debug_helper::heap_constants::{
    FindKnownMapInstanceTypes, FindKnownObject, KnownInstanceType, known_instance_type_confidence,
};

pub static kTaggedValue: rt::Const<[i8; 26]> = rt::Const::new(rt::chars(b"v8::internal::TaggedValue"));

pub static kSmi: rt::Const<[i8; 18]> = rt::Const::new(rt::chars(b"v8::internal::Smi"));

pub static kHeapObject: rt::Const<[i8; 25]> = rt::Const::new(rt::chars(b"v8::internal::HeapObject"));

pub static kObjectAsStoredInHeap: rt::Const<[i8; 49]> =
    rt::Const::new(rt::chars(b"v8::internal::TaggedMember<v8::internal::Object>"));

pub unsafe fn AppendAddressAndType(ret: *mut string, brief: *const string, address: usize, type_: *const i8) {
    rt::local!(brief_stream, stringstream);
    stringstream::ctor(brief_stream);
    let _brief_stream = rt::guard(brief_stream);
    op_shl_char_traits_i8_i8_ptr(
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                ostream::__Cr_op_shl_fn_912af(
                    ostream::op_shl_usize(
                        ostream::__Cr_op_shl_fn_912af(
                            op_shl_char_traits_i8_i8_ptr(
                                (brief_stream as *mut u8).add(16) as *mut ostream,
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
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        rt::temp!(t_1, string);
        if string::__Cr_empty_const_672c8(brief) {
            stringstream::str__const(ret, brief_stream);
        } else {
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(t_2.p(), brief, c" (".as_ptr());
                    t_2.live()
                },
                {
                    stringstream::str__const(t_3.p(), brief_stream);
                    t_3.live()
                },
            );
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(ret, t_1.live(), c")".as_ptr());
        }
    }
}

pub unsafe fn JoinWithSpace(ret: *mut string, a: *const string, b: *const string) {
    {
        rt::temp!(t_1, string);
        if string::__Cr_empty_const_672c8(a) || string::__Cr_empty_const_672c8(b) {
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3667(ret, a, b);
        } else {
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(t_1.p(), a, c" ".as_ptr());
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(ret, t_1.live(), b);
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
    pub object: unique_ptr_TqObject,
    /// Collection of other guesses at more specific types than the one represented
    /// by |object|.
    pub possible_types: vector_TypedObject,
}

impl rt::Destroy for TypedObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypedObject) { TypedObject::dtor(this) }
}

impl TypedObject {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            type_check_result: (*p1).type_check_result,
            object: unique_ptr_TqObject::new(&raw mut (*p1).object),
            possible_types: vector_TypedObject::__Cr_new_T_8c437(&raw mut (*p1).possible_types),
        }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).type_check_result = (*p1).type_check_result;
        unique_ptr_TqObject::op_assign_unique_ptr_TqObject_ref(&raw mut (*this).object, &raw mut (*p1).object);
        vector_TypedObject::op_assign_vector_TypedObject_ref(
            &raw mut (*this).possible_types,
            &raw mut (*p1).possible_types,
        );
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_TypedObject::__Cr_dtor_b54a6(&raw mut (*this).possible_types);
        unique_ptr_TqObject::__Cr_dtor_4779c(&raw mut (*this).object);
    }

    #[inline]
    pub unsafe fn new_TypeCheckResult(type_check_result: TypeCheckResult, mut object: unique_ptr_TqObject) -> Self {
        let _object = rt::guard(&raw mut object);
        Self {
            type_check_result,
            object: unique_ptr_TqObject::new(&raw mut object),
            possible_types: vector_TypedObject::new(),
        }
    }
}

pub unsafe fn GetTypedObjectByHint(ret: *mut TypedObject, address: usize, type_hint_string: *mut string) {
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::Symbol".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqSymbol_3fd3(
                    &mut rt::scoped(make_unique_T_712::<TqSymbol>(TqSymbol::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::HeapNumber".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqHeapNumber_999a(
                    &mut rt::scoped(make_unique_T_712::<TqHeapNumber>(TqHeapNumber::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::Oddball".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqOddball_688a(
                    &mut rt::scoped(make_unique_T_712::<TqOddball>(TqOddball::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::PromiseFulfillReactionJobTask".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_43b1(
                    &mut rt::scoped(make_unique_T_712::<TqPromiseFulfillReactionJobTask>(
                        TqPromiseFulfillReactionJobTask::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::PromiseRejectReactionJobTask".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_0329(
                    &mut rt::scoped(make_unique_T_712::<TqPromiseRejectReactionJobTask>(
                        TqPromiseRejectReactionJobTask::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::AsyncResumeTask".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_01a3(
                    &mut rt::scoped(make_unique_T_712::<TqAsyncResumeTask>(TqAsyncResumeTask::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::CallableTask".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqCallableTask_31a7(
                    &mut rt::scoped(make_unique_T_712::<TqCallableTask>(TqCallableTask::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::CallbackTask".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqCallbackTask_fbcd(
                    &mut rt::scoped(make_unique_T_712::<TqCallbackTask>(TqCallbackTask::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::PromiseResolveThenableJobTask".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_e687(
                    &mut rt::scoped(make_unique_T_712::<TqPromiseResolveThenableJobTask>(
                        TqPromiseResolveThenableJobTask::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::AccessCheckInfo".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_0aa7(
                    &mut rt::scoped(make_unique_T_712::<TqAccessCheckInfo>(TqAccessCheckInfo::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::AliasedArgumentsEntry".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_7b15(
                    &mut rt::scoped(make_unique_T_712::<TqAliasedArgumentsEntry>(TqAliasedArgumentsEntry::new(
                        address,
                    )))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::ArrayBoilerplateDescription".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_f112(
                    &mut rt::scoped(make_unique_T_712::<TqArrayBoilerplateDescription>(
                        TqArrayBoilerplateDescription::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::AsyncGeneratorRequest".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_f9e3(
                    &mut rt::scoped(make_unique_T_712::<TqAsyncGeneratorRequest>(TqAsyncGeneratorRequest::new(
                        address,
                    )))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::BreakPoint".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqBreakPoint_7e2a(
                    &mut rt::scoped(make_unique_T_712::<TqBreakPoint>(TqBreakPoint::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::BreakPointInfo".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqBreakPointInfo_9198(
                    &mut rt::scoped(make_unique_T_712::<TqBreakPointInfo>(TqBreakPointInfo::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::BytecodeWrapper".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_c341(
                    &mut rt::scoped(make_unique_T_712::<TqBytecodeWrapper>(TqBytecodeWrapper::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::CallSiteInfo".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqCallSiteInfo_38a0(
                    &mut rt::scoped(make_unique_T_712::<TqCallSiteInfo>(TqCallSiteInfo::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::ClassBoilerplate".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_7194(
                    &mut rt::scoped(make_unique_T_712::<TqClassBoilerplate>(TqClassBoilerplate::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::DebugScriptScopeInfo".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_4681(
                    &mut rt::scoped(make_unique_T_712::<TqDebugScriptScopeInfo>(TqDebugScriptScopeInfo::new(address)))
                        .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::EnumCache".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqEnumCache_cd6d(
                    &mut rt::scoped(make_unique_T_712::<TqEnumCache>(TqEnumCache::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::ErrorStackData".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqErrorStackData_47ef(
                    &mut rt::scoped(make_unique_T_712::<TqErrorStackData>(TqErrorStackData::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::FeedbackCell".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqFeedbackCell_bde4(
                    &mut rt::scoped(make_unique_T_712::<TqFeedbackCell>(TqFeedbackCell::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::ForInEnumeratorHolder".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_cc40(
                    &mut rt::scoped(make_unique_T_712::<TqForInEnumeratorHolder>(TqForInEnumeratorHolder::new(
                        address,
                    )))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::FunctionTemplateRareData".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_f17d(
                    &mut rt::scoped(make_unique_T_712::<TqFunctionTemplateRareData>(TqFunctionTemplateRareData::new(
                        address,
                    )))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::ModuleRequest".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqModuleRequest_1963(
                    &mut rt::scoped(make_unique_T_712::<TqModuleRequest>(TqModuleRequest::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::PromiseCapability".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_c1ea(
                    &mut rt::scoped(make_unique_T_712::<TqPromiseCapability>(TqPromiseCapability::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::PromiseReaction".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_0011(
                    &mut rt::scoped(make_unique_T_712::<TqPromiseReaction>(TqPromiseReaction::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::PropertyDescriptorObject".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_3477(
                    &mut rt::scoped(make_unique_T_712::<TqPropertyDescriptorObject>(TqPropertyDescriptorObject::new(
                        address,
                    )))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::PrototypeInfo".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqPrototypeInfo_2b56(
                    &mut rt::scoped(make_unique_T_712::<TqPrototypeInfo>(TqPrototypeInfo::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::PrototypeSharedClosureInfo".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_0922(
                    &mut rt::scoped(make_unique_T_712::<TqPrototypeSharedClosureInfo>(
                        TqPrototypeSharedClosureInfo::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::RegExpBoilerplateDescription".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_670c(
                    &mut rt::scoped(make_unique_T_712::<TqRegExpBoilerplateDescription>(
                        TqRegExpBoilerplateDescription::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::RegExpDataWrapper".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_eb9e(
                    &mut rt::scoped(make_unique_T_712::<TqRegExpDataWrapper>(TqRegExpDataWrapper::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::Script".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqScript_654d(
                    &mut rt::scoped(make_unique_T_712::<TqScript>(TqScript::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::ScriptOrModule".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqScriptOrModule_f32f(
                    &mut rt::scoped(make_unique_T_712::<TqScriptOrModule>(TqScriptOrModule::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::SourceTextModuleInfoEntry".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_1165(
                    &mut rt::scoped(make_unique_T_712::<TqSourceTextModuleInfoEntry>(
                        TqSourceTextModuleInfoEntry::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::StackFrameInfo".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqStackFrameInfo_77bf(
                    &mut rt::scoped(make_unique_T_712::<TqStackFrameInfo>(TqStackFrameInfo::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::StackTraceInfo".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqStackTraceInfo_defa(
                    &mut rt::scoped(make_unique_T_712::<TqStackTraceInfo>(TqStackTraceInfo::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::TemplateObjectDescription".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_4820(
                    &mut rt::scoped(make_unique_T_712::<TqTemplateObjectDescription>(
                        TqTemplateObjectDescription::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::WasmExceptionTag".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_c3ab(
                    &mut rt::scoped(make_unique_T_712::<TqWasmExceptionTag>(TqWasmExceptionTag::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(
        type_hint_string,
        c"v8::internal::UncompiledDataWithPreparseDataAndJob".as_ptr(),
    ) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_173c(
                    &mut rt::scoped(make_unique_T_712::<TqUncompiledDataWithPreparseDataAndJob>(
                        TqUncompiledDataWithPreparseDataAndJob::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(
        type_hint_string,
        c"v8::internal::UncompiledDataWithoutPreparseDataWithJob".as_ptr(),
    ) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_e33e(
                    &mut rt::scoped(make_unique_T_712::<TqUncompiledDataWithoutPreparseDataWithJob>(
                        TqUncompiledDataWithoutPreparseDataWithJob::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::AtomRegExpData".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqAtomRegExpData_6281(
                    &mut rt::scoped(make_unique_T_712::<TqAtomRegExpData>(TqAtomRegExpData::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::IrRegExpData".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqIrRegExpData_6acc(
                    &mut rt::scoped(make_unique_T_712::<TqIrRegExpData>(TqIrRegExpData::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::WasmCapiFunctionData".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_38cd(
                    &mut rt::scoped(make_unique_T_712::<TqWasmCapiFunctionData>(TqWasmCapiFunctionData::new(address)))
                        .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::WasmExportedFunctionData".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_7fad(
                    &mut rt::scoped(make_unique_T_712::<TqWasmExportedFunctionData>(TqWasmExportedFunctionData::new(
                        address,
                    )))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::BytecodeArray".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqBytecodeArray_0acc(
                    &mut rt::scoped(make_unique_T_712::<TqBytecodeArray>(TqBytecodeArray::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::DebugInfo".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqDebugInfo_e24a(
                    &mut rt::scoped(make_unique_T_712::<TqDebugInfo>(TqDebugInfo::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::InterpreterData".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_31d3(
                    &mut rt::scoped(make_unique_T_712::<TqInterpreterData>(TqInterpreterData::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::WasmInternalFunction".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_e47e(
                    &mut rt::scoped(make_unique_T_712::<TqWasmInternalFunction>(TqWasmInternalFunction::new(address)))
                        .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::WasmSuspenderObject".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_fbb0(
                    &mut rt::scoped(make_unique_T_712::<TqWasmSuspenderObject>(TqWasmSuspenderObject::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::ProtectedFixedArray".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_5b8a(
                    &mut rt::scoped(make_unique_T_712::<TqProtectedFixedArray>(TqProtectedFixedArray::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::ProtectedWeakFixedArray".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_4488(
                    &mut rt::scoped(make_unique_T_712::<TqProtectedWeakFixedArray>(TqProtectedWeakFixedArray::new(
                        address,
                    )))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::TrustedByteArray".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_af51(
                    &mut rt::scoped(make_unique_T_712::<TqTrustedByteArray>(TqTrustedByteArray::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::TrustedFixedArray".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_92c8(
                    &mut rt::scoped(make_unique_T_712::<TqTrustedFixedArray>(TqTrustedFixedArray::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::TrustedWeakFixedArray".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_1fe1(
                    &mut rt::scoped(make_unique_T_712::<TqTrustedWeakFixedArray>(TqTrustedWeakFixedArray::new(
                        address,
                    )))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::SharedFunctionInfoWrapper".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_b163(
                    &mut rt::scoped(make_unique_T_712::<TqSharedFunctionInfoWrapper>(
                        TqSharedFunctionInfoWrapper::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::TrustedForeign".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqTrustedForeign_2e6c(
                    &mut rt::scoped(make_unique_T_712::<TqTrustedForeign>(TqTrustedForeign::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::WasmImportData".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqWasmImportData_1516(
                    &mut rt::scoped(make_unique_T_712::<TqWasmImportData>(TqWasmImportData::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::WasmCustomMap".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqWasmCustomMap_f081(
                    &mut rt::scoped(make_unique_T_712::<TqWasmCustomMap>(TqWasmCustomMap::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::Foreign".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqForeign_cb88(
                    &mut rt::scoped(make_unique_T_712::<TqForeign>(TqForeign::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::ByteArray".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqByteArray_46ed(
                    &mut rt::scoped(make_unique_T_712::<TqByteArray>(TqByteArray::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::ClosureFeedbackCellArray".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_3948(
                    &mut rt::scoped(make_unique_T_712::<TqClosureFeedbackCellArray>(TqClosureFeedbackCellArray::new(
                        address,
                    )))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::FixedDoubleArray".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_a175(
                    &mut rt::scoped(make_unique_T_712::<TqFixedDoubleArray>(TqFixedDoubleArray::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::ObjectBoilerplateDescription".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_138a(
                    &mut rt::scoped(make_unique_T_712::<TqObjectBoilerplateDescription>(
                        TqObjectBoilerplateDescription::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::RegExpMatchInfo".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_4863(
                    &mut rt::scoped(make_unique_T_712::<TqRegExpMatchInfo>(TqRegExpMatchInfo::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::SloppyArgumentsElements".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_0585(
                    &mut rt::scoped(make_unique_T_712::<TqSloppyArgumentsElements>(TqSloppyArgumentsElements::new(
                        address,
                    )))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::WeakHomomorphicFixedArray".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_3180(
                    &mut rt::scoped(make_unique_T_712::<TqWeakHomomorphicFixedArray>(
                        TqWeakHomomorphicFixedArray::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::TurboshaftFloat64RangeType".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_d6c1(
                    &mut rt::scoped(make_unique_T_712::<TqTurboshaftFloat64RangeType>(
                        TqTurboshaftFloat64RangeType::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::TurboshaftFloat64SetType".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_8c67(
                    &mut rt::scoped(make_unique_T_712::<TqTurboshaftFloat64SetType>(TqTurboshaftFloat64SetType::new(
                        address,
                    )))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::TurboshaftWord32RangeType".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_352f(
                    &mut rt::scoped(make_unique_T_712::<TqTurboshaftWord32RangeType>(
                        TqTurboshaftWord32RangeType::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::TurboshaftWord32SetType".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_04a6(
                    &mut rt::scoped(make_unique_T_712::<TqTurboshaftWord32SetType>(TqTurboshaftWord32SetType::new(
                        address,
                    )))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::TurboshaftWord64RangeType".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_148f(
                    &mut rt::scoped(make_unique_T_712::<TqTurboshaftWord64RangeType>(
                        TqTurboshaftWord64RangeType::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::TurboshaftWord64SetType".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_fb70(
                    &mut rt::scoped(make_unique_T_712::<TqTurboshaftWord64SetType>(TqTurboshaftWord64SetType::new(
                        address,
                    )))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::TurbofanBitsetType".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_f20a(
                    &mut rt::scoped(make_unique_T_712::<TqTurbofanBitsetType>(TqTurbofanBitsetType::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::TurbofanHeapConstantType".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_fd5a(
                    &mut rt::scoped(make_unique_T_712::<TqTurbofanHeapConstantType>(TqTurbofanHeapConstantType::new(
                        address,
                    )))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::TurbofanOtherNumberConstantType".as_ptr())
    {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_dad0(
                    &mut rt::scoped(make_unique_T_712::<TqTurbofanOtherNumberConstantType>(
                        TqTurbofanOtherNumberConstantType::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::TurbofanRangeType".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_b56a(
                    &mut rt::scoped(make_unique_T_712::<TqTurbofanRangeType>(TqTurbofanRangeType::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::TurbofanUnionType".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_d1ff(
                    &mut rt::scoped(make_unique_T_712::<TqTurbofanUnionType>(TqTurbofanUnionType::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::SmallOrderedHashMap".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_9b6d(
                    &mut rt::scoped(make_unique_T_712::<TqSmallOrderedHashMap>(TqSmallOrderedHashMap::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::SmallOrderedHashSet".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_8b93(
                    &mut rt::scoped(make_unique_T_712::<TqSmallOrderedHashSet>(TqSmallOrderedHashSet::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::SmallOrderedNameDictionary".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_4dc9(
                    &mut rt::scoped(make_unique_T_712::<TqSmallOrderedNameDictionary>(
                        TqSmallOrderedNameDictionary::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::FunctionTemplateInfo".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_4e0f(
                    &mut rt::scoped(make_unique_T_712::<TqFunctionTemplateInfo>(TqFunctionTemplateInfo::new(address)))
                        .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::ObjectTemplateInfo".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_c83b(
                    &mut rt::scoped(make_unique_T_712::<TqObjectTemplateInfo>(TqObjectTemplateInfo::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::DictionaryTemplateInfo".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_4905(
                    &mut rt::scoped(make_unique_T_712::<TqDictionaryTemplateInfo>(TqDictionaryTemplateInfo::new(
                        address,
                    )))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::SourceTextModule".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_06ff(
                    &mut rt::scoped(make_unique_T_712::<TqSourceTextModule>(TqSourceTextModule::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::SyntheticModule".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_1b06(
                    &mut rt::scoped(make_unique_T_712::<TqSyntheticModule>(TqSyntheticModule::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::AccessorInfo".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqAccessorInfo_295c(
                    &mut rt::scoped(make_unique_T_712::<TqAccessorInfo>(TqAccessorInfo::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::ArrayList".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqArrayList_00a2(
                    &mut rt::scoped(make_unique_T_712::<TqArrayList>(TqArrayList::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::Cell".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqCell_18d8(
                    &mut rt::scoped(make_unique_T_712::<TqCell>(TqCell::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::ContextCell".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqContextCell_de91(
                    &mut rt::scoped(make_unique_T_712::<TqContextCell>(TqContextCell::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::CoverageInfo".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqCoverageInfo_5813(
                    &mut rt::scoped(make_unique_T_712::<TqCoverageInfo>(TqCoverageInfo::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::CppGCManagedBase".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_209e(
                    &mut rt::scoped(make_unique_T_712::<TqCppGCManagedBase>(TqCppGCManagedBase::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::CppHeapExternalObject".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_11e9(
                    &mut rt::scoped(make_unique_T_712::<TqCppHeapExternalObject>(TqCppHeapExternalObject::new(
                        address,
                    )))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::DescriptorArray".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_d400(
                    &mut rt::scoped(make_unique_T_712::<TqDescriptorArray>(TqDescriptorArray::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::EmbedderDataArray".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_5818(
                    &mut rt::scoped(make_unique_T_712::<TqEmbedderDataArray>(TqEmbedderDataArray::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::FeedbackMetadata".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_6632(
                    &mut rt::scoped(make_unique_T_712::<TqFeedbackMetadata>(TqFeedbackMetadata::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::FeedbackVector".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqFeedbackVector_be85(
                    &mut rt::scoped(make_unique_T_712::<TqFeedbackVector>(TqFeedbackVector::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::InterceptorInfo".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_fd4f(
                    &mut rt::scoped(make_unique_T_712::<TqInterceptorInfo>(TqInterceptorInfo::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::MegaDomHandler".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqMegaDomHandler_abdf(
                    &mut rt::scoped(make_unique_T_712::<TqMegaDomHandler>(TqMegaDomHandler::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::OnHeapBasicBlockProfilerData".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_fecd(
                    &mut rt::scoped(make_unique_T_712::<TqOnHeapBasicBlockProfilerData>(
                        TqOnHeapBasicBlockProfilerData::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::PreparseData".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqPreparseData_f440(
                    &mut rt::scoped(make_unique_T_712::<TqPreparseData>(TqPreparseData::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::PropertyArray".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqPropertyArray_7088(
                    &mut rt::scoped(make_unique_T_712::<TqPropertyArray>(TqPropertyArray::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::PropertyCell".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqPropertyCell_5ffc(
                    &mut rt::scoped(make_unique_T_712::<TqPropertyCell>(TqPropertyCell::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::ScopeInfo".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqScopeInfo_0db9(
                    &mut rt::scoped(make_unique_T_712::<TqScopeInfo>(TqScopeInfo::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::ScriptContextTable".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_a7aa(
                    &mut rt::scoped(make_unique_T_712::<TqScriptContextTable>(TqScriptContextTable::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::SharedFunctionInfo".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_09ff(
                    &mut rt::scoped(make_unique_T_712::<TqSharedFunctionInfo>(TqSharedFunctionInfo::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::SortState".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqSortState_912b(
                    &mut rt::scoped(make_unique_T_712::<TqSortState>(TqSortState::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::SwissNameDictionary".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_2de6(
                    &mut rt::scoped(make_unique_T_712::<TqSwissNameDictionary>(TqSwissNameDictionary::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::UninitializedHeapNumber".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_0ec7(
                    &mut rt::scoped(make_unique_T_712::<TqUninitializedHeapNumber>(TqUninitializedHeapNumber::new(
                        address,
                    )))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::WasmContinuationObject".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_987b(
                    &mut rt::scoped(make_unique_T_712::<TqWasmContinuationObject>(TqWasmContinuationObject::new(
                        address,
                    )))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::WasmFastApiCallData".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_9c05(
                    &mut rt::scoped(make_unique_T_712::<TqWasmFastApiCallData>(TqWasmFastApiCallData::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::WasmFuncRef".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqWasmFuncRef_1507(
                    &mut rt::scoped(make_unique_T_712::<TqWasmFuncRef>(TqWasmFuncRef::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::WasmResumeData".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqWasmResumeData_fbfe(
                    &mut rt::scoped(make_unique_T_712::<TqWasmResumeData>(TqWasmResumeData::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::WasmStackObject".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_e63b(
                    &mut rt::scoped(make_unique_T_712::<TqWasmStackObject>(TqWasmStackObject::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::WasmStringViewIter".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_b100(
                    &mut rt::scoped(make_unique_T_712::<TqWasmStringViewIter>(TqWasmStringViewIter::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::WasmTypeInfo".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqWasmTypeInfo_3414(
                    &mut rt::scoped(make_unique_T_712::<TqWasmTypeInfo>(TqWasmTypeInfo::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::WeakArrayList".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqWeakArrayList_f670(
                    &mut rt::scoped(make_unique_T_712::<TqWeakArrayList>(TqWeakArrayList::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::WeakCell".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqWeakCell_f92d(
                    &mut rt::scoped(make_unique_T_712::<TqWeakCell>(TqWeakCell::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::WasmArray".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqWasmArray_6183(
                    &mut rt::scoped(make_unique_T_712::<TqWasmArray>(TqWasmArray::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::WasmStruct".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqWasmStruct_9f50(
                    &mut rt::scoped(make_unique_T_712::<TqWasmStruct>(TqWasmStruct::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSProxy".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqJSProxy_9692(
                    &mut rt::scoped(make_unique_T_712::<TqJSProxy>(TqJSProxy::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSDeferredModuleNamespace".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_d998(
                    &mut rt::scoped(make_unique_T_712::<TqJSDeferredModuleNamespace>(
                        TqJSDeferredModuleNamespace::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSGlobalObject".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqJSGlobalObject_e28c(
                    &mut rt::scoped(make_unique_T_712::<TqJSGlobalObject>(TqJSGlobalObject::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSGlobalProxy".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqJSGlobalProxy_eee3(
                    &mut rt::scoped(make_unique_T_712::<TqJSGlobalProxy>(TqJSGlobalProxy::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSPrimitiveWrapper".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_4f5a(
                    &mut rt::scoped(make_unique_T_712::<TqJSPrimitiveWrapper>(TqJSPrimitiveWrapper::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSDataView".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqJSDataView_7cff(
                    &mut rt::scoped(make_unique_T_712::<TqJSDataView>(TqJSDataView::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSRabGsabDataView".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_5a24(
                    &mut rt::scoped(make_unique_T_712::<TqJSRabGsabDataView>(TqJSRabGsabDataView::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSDetachedTypedArray".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_ca57(
                    &mut rt::scoped(make_unique_T_712::<TqJSDetachedTypedArray>(TqJSDetachedTypedArray::new(address)))
                        .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSArrayBuffer".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqJSArrayBuffer_fd6a(
                    &mut rt::scoped(make_unique_T_712::<TqJSArrayBuffer>(TqJSArrayBuffer::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSFunctionWithoutPrototype".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_4a48(
                    &mut rt::scoped(make_unique_T_712::<TqJSFunctionWithoutPrototype>(
                        TqJSFunctionWithoutPrototype::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSBoundFunction".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_18c8(
                    &mut rt::scoped(make_unique_T_712::<TqJSBoundFunction>(TqJSBoundFunction::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSWrappedFunction".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_e2a3(
                    &mut rt::scoped(make_unique_T_712::<TqJSWrappedFunction>(TqJSWrappedFunction::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSIteratorConcatHelper".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_d4d5(
                    &mut rt::scoped(make_unique_T_712::<TqJSIteratorConcatHelper>(TqJSIteratorConcatHelper::new(
                        address,
                    )))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSIteratorDropHelper".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_f2cf(
                    &mut rt::scoped(make_unique_T_712::<TqJSIteratorDropHelper>(TqJSIteratorDropHelper::new(address)))
                        .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSIteratorFilterHelper".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_a5bd(
                    &mut rt::scoped(make_unique_T_712::<TqJSIteratorFilterHelper>(TqJSIteratorFilterHelper::new(
                        address,
                    )))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSIteratorFlatMapHelper".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_96f1(
                    &mut rt::scoped(make_unique_T_712::<TqJSIteratorFlatMapHelper>(TqJSIteratorFlatMapHelper::new(
                        address,
                    )))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSIteratorMapHelper".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_ec4e(
                    &mut rt::scoped(make_unique_T_712::<TqJSIteratorMapHelper>(TqJSIteratorMapHelper::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSIteratorTakeHelper".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_03af(
                    &mut rt::scoped(make_unique_T_712::<TqJSIteratorTakeHelper>(TqJSIteratorTakeHelper::new(address)))
                        .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSIteratorZipKeyedHelper".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_3c72(
                    &mut rt::scoped(make_unique_T_712::<TqJSIteratorZipKeyedHelper>(TqJSIteratorZipKeyedHelper::new(
                        address,
                    )))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSAsyncDisposableStack".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_0e31(
                    &mut rt::scoped(make_unique_T_712::<TqJSAsyncDisposableStack>(TqJSAsyncDisposableStack::new(
                        address,
                    )))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSSyncDisposableStack".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_5316(
                    &mut rt::scoped(make_unique_T_712::<TqJSSyncDisposableStack>(TqJSSyncDisposableStack::new(
                        address,
                    )))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSAsyncFunctionObject".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_cc3c(
                    &mut rt::scoped(make_unique_T_712::<TqJSAsyncFunctionObject>(TqJSAsyncFunctionObject::new(
                        address,
                    )))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSAsyncGeneratorObject".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_48cf(
                    &mut rt::scoped(make_unique_T_712::<TqJSAsyncGeneratorObject>(TqJSAsyncGeneratorObject::new(
                        address,
                    )))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSMap".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqJSMap_179f(
                    &mut rt::scoped(make_unique_T_712::<TqJSMap>(TqJSMap::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSSet".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqJSSet_2090(
                    &mut rt::scoped(make_unique_T_712::<TqJSSet>(TqJSSet::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSPromise".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqJSPromise_c86c(
                    &mut rt::scoped(make_unique_T_712::<TqJSPromise>(TqJSPromise::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSWeakMap".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqJSWeakMap_bbd2(
                    &mut rt::scoped(make_unique_T_712::<TqJSWeakMap>(TqJSWeakMap::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSWeakSet".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqJSWeakSet_e2b4(
                    &mut rt::scoped(make_unique_T_712::<TqJSWeakSet>(TqJSWeakSet::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSArgumentsObject".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_3369(
                    &mut rt::scoped(make_unique_T_712::<TqJSArgumentsObject>(TqJSArgumentsObject::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSArray".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqJSArray_5487(
                    &mut rt::scoped(make_unique_T_712::<TqJSArray>(TqJSArray::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSArrayIterator".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_2162(
                    &mut rt::scoped(make_unique_T_712::<TqJSArrayIterator>(TqJSArrayIterator::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSAsyncFromSyncIterator".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_d6bd(
                    &mut rt::scoped(make_unique_T_712::<TqJSAsyncFromSyncIterator>(TqJSAsyncFromSyncIterator::new(
                        address,
                    )))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSCollator".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqJSCollator_3fcb(
                    &mut rt::scoped(make_unique_T_712::<TqJSCollator>(TqJSCollator::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSDate".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqJSDate_f771(
                    &mut rt::scoped(make_unique_T_712::<TqJSDate>(TqJSDate::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSDateTimeFormat".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_dde7(
                    &mut rt::scoped(make_unique_T_712::<TqJSDateTimeFormat>(TqJSDateTimeFormat::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSDisplayNames".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqJSDisplayNames_fa95(
                    &mut rt::scoped(make_unique_T_712::<TqJSDisplayNames>(TqJSDisplayNames::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSDurationFormat".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_e702(
                    &mut rt::scoped(make_unique_T_712::<TqJSDurationFormat>(TqJSDurationFormat::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSExternalObject".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_fc99(
                    &mut rt::scoped(make_unique_T_712::<TqJSExternalObject>(TqJSExternalObject::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSFinalizationRegistry".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_a6e6(
                    &mut rt::scoped(make_unique_T_712::<TqJSFinalizationRegistry>(TqJSFinalizationRegistry::new(
                        address,
                    )))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSListFormat".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqJSListFormat_a889(
                    &mut rt::scoped(make_unique_T_712::<TqJSListFormat>(TqJSListFormat::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSLocale".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqJSLocale_2840(
                    &mut rt::scoped(make_unique_T_712::<TqJSLocale>(TqJSLocale::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSMessageObject".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_7576(
                    &mut rt::scoped(make_unique_T_712::<TqJSMessageObject>(TqJSMessageObject::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSNumberFormat".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqJSNumberFormat_7416(
                    &mut rt::scoped(make_unique_T_712::<TqJSNumberFormat>(TqJSNumberFormat::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSPluralRules".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqJSPluralRules_5c02(
                    &mut rt::scoped(make_unique_T_712::<TqJSPluralRules>(TqJSPluralRules::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSRawJson".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqJSRawJson_9df6(
                    &mut rt::scoped(make_unique_T_712::<TqJSRawJson>(TqJSRawJson::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSRegExp".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqJSRegExp_b3b7(
                    &mut rt::scoped(make_unique_T_712::<TqJSRegExp>(TqJSRegExp::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSRegExpStringIterator".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_e098(
                    &mut rt::scoped(make_unique_T_712::<TqJSRegExpStringIterator>(TqJSRegExpStringIterator::new(
                        address,
                    )))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSRelativeTimeFormat".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_c8ae(
                    &mut rt::scoped(make_unique_T_712::<TqJSRelativeTimeFormat>(TqJSRelativeTimeFormat::new(address)))
                        .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSSegmentIterator".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_4dc2(
                    &mut rt::scoped(make_unique_T_712::<TqJSSegmentIterator>(TqJSSegmentIterator::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSSegmenter".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqJSSegmenter_dfc8(
                    &mut rt::scoped(make_unique_T_712::<TqJSSegmenter>(TqJSSegmenter::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSSegments".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqJSSegments_ac52(
                    &mut rt::scoped(make_unique_T_712::<TqJSSegments>(TqJSSegments::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSShadowRealm".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqJSShadowRealm_1959(
                    &mut rt::scoped(make_unique_T_712::<TqJSShadowRealm>(TqJSShadowRealm::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSStringIterator".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_6df2(
                    &mut rt::scoped(make_unique_T_712::<TqJSStringIterator>(TqJSStringIterator::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSTemporalDuration".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_4186(
                    &mut rt::scoped(make_unique_T_712::<TqJSTemporalDuration>(TqJSTemporalDuration::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSTemporalInstant".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_3a60(
                    &mut rt::scoped(make_unique_T_712::<TqJSTemporalInstant>(TqJSTemporalInstant::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSTemporalPlainDate".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_3025(
                    &mut rt::scoped(make_unique_T_712::<TqJSTemporalPlainDate>(TqJSTemporalPlainDate::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSTemporalPlainDateTime".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_bb5a(
                    &mut rt::scoped(make_unique_T_712::<TqJSTemporalPlainDateTime>(TqJSTemporalPlainDateTime::new(
                        address,
                    )))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSTemporalPlainMonthDay".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_b3e1(
                    &mut rt::scoped(make_unique_T_712::<TqJSTemporalPlainMonthDay>(TqJSTemporalPlainMonthDay::new(
                        address,
                    )))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSTemporalPlainTime".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_0dcc(
                    &mut rt::scoped(make_unique_T_712::<TqJSTemporalPlainTime>(TqJSTemporalPlainTime::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSTemporalPlainYearMonth".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_83bd(
                    &mut rt::scoped(make_unique_T_712::<TqJSTemporalPlainYearMonth>(TqJSTemporalPlainYearMonth::new(
                        address,
                    )))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSTemporalZonedDateTime".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_52b3(
                    &mut rt::scoped(make_unique_T_712::<TqJSTemporalZonedDateTime>(TqJSTemporalZonedDateTime::new(
                        address,
                    )))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSV8BreakIterator".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_0299(
                    &mut rt::scoped(make_unique_T_712::<TqJSV8BreakIterator>(TqJSV8BreakIterator::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSValidIteratorWrapper".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_cc19(
                    &mut rt::scoped(make_unique_T_712::<TqJSValidIteratorWrapper>(TqJSValidIteratorWrapper::new(
                        address,
                    )))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSWeakRef".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqJSWeakRef_3c97(
                    &mut rt::scoped(make_unique_T_712::<TqJSWeakRef>(TqJSWeakRef::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::WasmCustomMapWrapper".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_fbfd(
                    &mut rt::scoped(make_unique_T_712::<TqWasmCustomMapWrapper>(TqWasmCustomMapWrapper::new(address)))
                        .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::WasmGlobalObject".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_510b(
                    &mut rt::scoped(make_unique_T_712::<TqWasmGlobalObject>(TqWasmGlobalObject::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::WasmInstanceObject".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_5c86(
                    &mut rt::scoped(make_unique_T_712::<TqWasmInstanceObject>(TqWasmInstanceObject::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::WasmMemoryObject".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_cb1e(
                    &mut rt::scoped(make_unique_T_712::<TqWasmMemoryObject>(TqWasmMemoryObject::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::WasmModuleObject".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_58c6(
                    &mut rt::scoped(make_unique_T_712::<TqWasmModuleObject>(TqWasmModuleObject::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::WasmSuspendingObject".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_37d0(
                    &mut rt::scoped(make_unique_T_712::<TqWasmSuspendingObject>(TqWasmSuspendingObject::new(address)))
                        .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::WasmTableObject".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_a75d(
                    &mut rt::scoped(make_unique_T_712::<TqWasmTableObject>(TqWasmTableObject::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::WasmTagObject".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqWasmTagObject_7043(
                    &mut rt::scoped(make_unique_T_712::<TqWasmTagObject>(TqWasmTagObject::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::String".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqString_438d(
                    &mut rt::scoped(make_unique_T_712::<TqString>(TqString::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::Name".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqName_7bed(
                    &mut rt::scoped(make_unique_T_712::<TqName>(TqName::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::PrimitiveHeapObject".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_0992(
                    &mut rt::scoped(make_unique_T_712::<TqPrimitiveHeapObject>(TqPrimitiveHeapObject::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::PromiseReactionJobTask".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_3e3b(
                    &mut rt::scoped(make_unique_T_712::<TqPromiseReactionJobTask>(TqPromiseReactionJobTask::new(
                        address,
                    )))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::Microtask".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqMicrotask_54e7(
                    &mut rt::scoped(make_unique_T_712::<TqMicrotask>(TqMicrotask::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::DataHandler".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqDataHandler_77cf(
                    &mut rt::scoped(make_unique_T_712::<TqDataHandler>(TqDataHandler::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::Struct".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqStruct_ff40(
                    &mut rt::scoped(make_unique_T_712::<TqStruct>(TqStruct::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::UncompiledDataWithPreparseData".as_ptr())
    {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_1d70(
                    &mut rt::scoped(make_unique_T_712::<TqUncompiledDataWithPreparseData>(
                        TqUncompiledDataWithPreparseData::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(
        type_hint_string,
        c"v8::internal::UncompiledDataWithoutPreparseData".as_ptr(),
    ) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_76aa(
                    &mut rt::scoped(make_unique_T_712::<TqUncompiledDataWithoutPreparseData>(
                        TqUncompiledDataWithoutPreparseData::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::UncompiledData".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqUncompiledData_bde5(
                    &mut rt::scoped(make_unique_T_712::<TqUncompiledData>(TqUncompiledData::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::RegExpData".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqRegExpData_5f50(
                    &mut rt::scoped(make_unique_T_712::<TqRegExpData>(TqRegExpData::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::WasmFunctionData".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_9270(
                    &mut rt::scoped(make_unique_T_712::<TqWasmFunctionData>(TqWasmFunctionData::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::ExposedTrustedObject".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_85f7(
                    &mut rt::scoped(make_unique_T_712::<TqExposedTrustedObject>(TqExposedTrustedObject::new(address)))
                        .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::TrustedFixedArrayBase".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_6cc6(
                    &mut rt::scoped(make_unique_T_712::<TqTrustedFixedArrayBase>(TqTrustedFixedArrayBase::new(
                        address,
                    )))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::TrustedObject".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqTrustedObject_88f2(
                    &mut rt::scoped(make_unique_T_712::<TqTrustedObject>(TqTrustedObject::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::Map".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqMap_095d(&mut rt::scoped(make_unique_T_712::<TqMap>(TqMap::new(address))).0),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::FixedArray".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqFixedArray_0d7c(
                    &mut rt::scoped(make_unique_T_712::<TqFixedArray>(TqFixedArray::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::WeakFixedArray".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqWeakFixedArray_b505(
                    &mut rt::scoped(make_unique_T_712::<TqWeakFixedArray>(TqWeakFixedArray::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::FixedArrayBase".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqFixedArrayBase_8fe9(
                    &mut rt::scoped(make_unique_T_712::<TqFixedArrayBase>(TqFixedArrayBase::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::Context".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqContext_b663(
                    &mut rt::scoped(make_unique_T_712::<TqContext>(TqContext::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::TurboshaftFloat64Type".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_7107(
                    &mut rt::scoped(make_unique_T_712::<TqTurboshaftFloat64Type>(TqTurboshaftFloat64Type::new(
                        address,
                    )))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::TurboshaftWord32Type".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_96d1(
                    &mut rt::scoped(make_unique_T_712::<TqTurboshaftWord32Type>(TqTurboshaftWord32Type::new(address)))
                        .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::TurboshaftWord64Type".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_81c3(
                    &mut rt::scoped(make_unique_T_712::<TqTurboshaftWord64Type>(TqTurboshaftWord64Type::new(address)))
                        .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::TurboshaftType".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqTurboshaftType_307a(
                    &mut rt::scoped(make_unique_T_712::<TqTurboshaftType>(TqTurboshaftType::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::TurbofanType".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqTurbofanType_d0f9(
                    &mut rt::scoped(make_unique_T_712::<TqTurbofanType>(TqTurbofanType::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::SmallOrderedHashTable".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_b5c2(
                    &mut rt::scoped(make_unique_T_712::<TqSmallOrderedHashTable>(TqSmallOrderedHashTable::new(
                        address,
                    )))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::TemplateInfoWithProperties".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_1e77(
                    &mut rt::scoped(make_unique_T_712::<TqTemplateInfoWithProperties>(
                        TqTemplateInfoWithProperties::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::TemplateInfo".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqTemplateInfo_6836(
                    &mut rt::scoped(make_unique_T_712::<TqTemplateInfo>(TqTemplateInfo::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::Module".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqModule_0031(
                    &mut rt::scoped(make_unique_T_712::<TqModule>(TqModule::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::WasmObject".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqWasmObject_0863(
                    &mut rt::scoped(make_unique_T_712::<TqWasmObject>(TqWasmObject::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSModuleNamespace".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_a465(
                    &mut rt::scoped(make_unique_T_712::<TqJSModuleNamespace>(TqJSModuleNamespace::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSSpecialObject".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_d2e1(
                    &mut rt::scoped(make_unique_T_712::<TqJSSpecialObject>(TqJSSpecialObject::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSCustomElementsObject".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_6d8c(
                    &mut rt::scoped(make_unique_T_712::<TqJSCustomElementsObject>(TqJSCustomElementsObject::new(
                        address,
                    )))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSDataViewOrRabGsabDataView".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_6573(
                    &mut rt::scoped(make_unique_T_712::<TqJSDataViewOrRabGsabDataView>(
                        TqJSDataViewOrRabGsabDataView::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSTypedArray".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqJSTypedArray_cc9e(
                    &mut rt::scoped(make_unique_T_712::<TqJSTypedArray>(TqJSTypedArray::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSArrayBufferView".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_2875(
                    &mut rt::scoped(make_unique_T_712::<TqJSArrayBufferView>(TqJSArrayBufferView::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSAPIObjectWithEmbedderSlots".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_41c5(
                    &mut rt::scoped(make_unique_T_712::<TqJSAPIObjectWithEmbedderSlots>(
                        TqJSAPIObjectWithEmbedderSlots::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSFunctionWithPrototype".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_4adb(
                    &mut rt::scoped(make_unique_T_712::<TqJSFunctionWithPrototype>(TqJSFunctionWithPrototype::new(
                        address,
                    )))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSFunction".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqJSFunction_aa99(
                    &mut rt::scoped(make_unique_T_712::<TqJSFunction>(TqJSFunction::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(
        type_hint_string,
        c"v8::internal::JSFunctionOrBoundFunctionOrWrappedFunction".as_ptr(),
    ) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_f642(
                    &mut rt::scoped(make_unique_T_712::<TqJSFunctionOrBoundFunctionOrWrappedFunction>(
                        TqJSFunctionOrBoundFunctionOrWrappedFunction::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSIteratorHelperSimple".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_f92d(
                    &mut rt::scoped(make_unique_T_712::<TqJSIteratorHelperSimple>(TqJSIteratorHelperSimple::new(
                        address,
                    )))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSIteratorZipHelper".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_b74a(
                    &mut rt::scoped(make_unique_T_712::<TqJSIteratorZipHelper>(TqJSIteratorZipHelper::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSIteratorHelper".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_4d66(
                    &mut rt::scoped(make_unique_T_712::<TqJSIteratorHelper>(TqJSIteratorHelper::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSMapIterator".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqJSMapIterator_b33b(
                    &mut rt::scoped(make_unique_T_712::<TqJSMapIterator>(TqJSMapIterator::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSSetIterator".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqJSSetIterator_ecc4(
                    &mut rt::scoped(make_unique_T_712::<TqJSSetIterator>(TqJSSetIterator::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSCollectionIterator".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_a0cd(
                    &mut rt::scoped(make_unique_T_712::<TqJSCollectionIterator>(TqJSCollectionIterator::new(address)))
                        .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSDisposableStackBase".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_f6fd(
                    &mut rt::scoped(make_unique_T_712::<TqJSDisposableStackBase>(TqJSDisposableStackBase::new(
                        address,
                    )))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSGeneratorObject".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_62b6(
                    &mut rt::scoped(make_unique_T_712::<TqJSGeneratorObject>(TqJSGeneratorObject::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSCollection".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqJSCollection_8078(
                    &mut rt::scoped(make_unique_T_712::<TqJSCollection>(TqJSCollection::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSObjectWithEmbedderSlots".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_8dde(
                    &mut rt::scoped(make_unique_T_712::<TqJSObjectWithEmbedderSlots>(
                        TqJSObjectWithEmbedderSlots::new(address),
                    ))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSWeakCollection".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_cf52(
                    &mut rt::scoped(make_unique_T_712::<TqJSWeakCollection>(TqJSWeakCollection::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSObject".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqJSObject_5ce8(
                    &mut rt::scoped(make_unique_T_712::<TqJSObject>(TqJSObject::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::JSReceiver".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqJSReceiver_f18b(
                    &mut rt::scoped(make_unique_T_712::<TqJSReceiver>(TqJSReceiver::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::SeqOneByteString".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_0257(
                    &mut rt::scoped(make_unique_T_712::<TqSeqOneByteString>(TqSeqOneByteString::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::SeqTwoByteString".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_7e81(
                    &mut rt::scoped(make_unique_T_712::<TqSeqTwoByteString>(TqSeqTwoByteString::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::ConsString".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqConsString_7b4d(
                    &mut rt::scoped(make_unique_T_712::<TqConsString>(TqConsString::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::ExternalOneByteString".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_514f(
                    &mut rt::scoped(make_unique_T_712::<TqExternalOneByteString>(TqExternalOneByteString::new(
                        address,
                    )))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::ExternalTwoByteString".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_6427(
                    &mut rt::scoped(make_unique_T_712::<TqExternalTwoByteString>(TqExternalTwoByteString::new(
                        address,
                    )))
                    .0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::SlicedString".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqSlicedString_b0cd(
                    &mut rt::scoped(make_unique_T_712::<TqSlicedString>(TqSlicedString::new(address))).0,
                ),
            )
        };
        return;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(type_hint_string, c"v8::internal::ThinString".as_ptr()) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUsedTypeHint,
                unique_ptr_TqObject::new_TqThinString_7f68(
                    &mut rt::scoped(make_unique_T_712::<TqThinString>(TqThinString::new(address))).0,
                ),
            )
        };
        return;
    }
    *ret = {
        TypedObject::new_TypeCheckResult(
            type_check_result::kUnknownTypeHint,
            unique_ptr_TqObject::__Cr_new_T_192_5224d::<TqHeapObject>(
                &mut rt::scoped(make_unique_T_712::<TqHeapObject>(TqHeapObject::new(address))).0,
            ),
        )
    };
}

pub unsafe fn GetTypedObjectForString(
    ret: *mut TypedObject,
    mut address: usize,
    type_: InstanceType,
    mut type_source: TypeCheckResult,
) {
    String_::DispatchToSpecificTypeWithoutCast_224d(ret, type_, &raw mut address, &raw mut type_source);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetTypedObjectForString_StringGetDispatcher {
    pub _empty: u8,
}

impl GetTypedObjectForString_StringGetDispatcher {
    #[inline]
    pub unsafe fn HandleConsString(ret: *mut TypedObject, address: usize, type_source: TypeCheckResult) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_source,
                unique_ptr_TqObject::new_TqConsString_7b4d(
                    &mut rt::scoped(make_unique_T_712::<TqConsString>(TqConsString::new(address))).0,
                ),
            )
        };
    }

    #[inline]
    pub unsafe fn HandleExternalOneByteString(ret: *mut TypedObject, address: usize, type_source: TypeCheckResult) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_source,
                unique_ptr_TqObject::new_514f(
                    &mut rt::scoped(make_unique_T_712::<TqExternalOneByteString>(TqExternalOneByteString::new(
                        address,
                    )))
                    .0,
                ),
            )
        };
    }

    #[inline]
    pub unsafe fn HandleExternalTwoByteString(ret: *mut TypedObject, address: usize, type_source: TypeCheckResult) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_source,
                unique_ptr_TqObject::new_6427(
                    &mut rt::scoped(make_unique_T_712::<TqExternalTwoByteString>(TqExternalTwoByteString::new(
                        address,
                    )))
                    .0,
                ),
            )
        };
    }

    #[inline]
    pub unsafe fn HandleSeqOneByteString(ret: *mut TypedObject, address: usize, type_source: TypeCheckResult) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_source,
                unique_ptr_TqObject::new_0257(
                    &mut rt::scoped(make_unique_T_712::<TqSeqOneByteString>(TqSeqOneByteString::new(address))).0,
                ),
            )
        };
    }

    #[inline]
    pub unsafe fn HandleSeqTwoByteString(ret: *mut TypedObject, address: usize, type_source: TypeCheckResult) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_source,
                unique_ptr_TqObject::new_7e81(
                    &mut rt::scoped(make_unique_T_712::<TqSeqTwoByteString>(TqSeqTwoByteString::new(address))).0,
                ),
            )
        };
    }

    #[inline]
    pub unsafe fn HandleSlicedString(ret: *mut TypedObject, address: usize, type_source: TypeCheckResult) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_source,
                unique_ptr_TqObject::new_TqSlicedString_b0cd(
                    &mut rt::scoped(make_unique_T_712::<TqSlicedString>(TqSlicedString::new(address))).0,
                ),
            )
        };
    }

    #[inline]
    pub unsafe fn HandleThinString(ret: *mut TypedObject, address: usize, type_source: TypeCheckResult) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_source,
                unique_ptr_TqObject::new_TqThinString_7f68(
                    &mut rt::scoped(make_unique_T_712::<TqThinString>(TqThinString::new(address))).0,
                ),
            )
        };
    }

    #[inline]
    pub unsafe fn HandleInvalidString(ret: *mut TypedObject, address: usize, type_source: TypeCheckResult) {
        *ret = {
            TypedObject::new_TypeCheckResult(
                type_check_result::kUnknownInstanceType,
                unique_ptr_TqObject::new_TqString_438d(
                    &mut rt::scoped(make_unique_T_712::<TqString>(TqString::new(address))).0,
                ),
            )
        };
    }
}

pub unsafe fn GetTypedObjectByInstanceType(
    ret: *mut TypedObject,
    address: usize,
    type_: InstanceType,
    type_source: TypeCheckResult,
) {
    match type_ {
        instance_types::SYMBOL_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqSymbol_3fd3(
                        &mut rt::scoped(make_unique_T_712::<TqSymbol>(TqSymbol::new(address))).0,
                    ),
                )
            };
        }
        instance_types::HEAP_NUMBER_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqHeapNumber_999a(
                        &mut rt::scoped(make_unique_T_712::<TqHeapNumber>(TqHeapNumber::new(address))).0,
                    ),
                )
            };
        }
        instance_types::ODDBALL_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqOddball_688a(
                        &mut rt::scoped(make_unique_T_712::<TqOddball>(TqOddball::new(address))).0,
                    ),
                )
            };
        }
        instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_43b1(
                        &mut rt::scoped(make_unique_T_712::<TqPromiseFulfillReactionJobTask>(
                            TqPromiseFulfillReactionJobTask::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_0329(
                        &mut rt::scoped(make_unique_T_712::<TqPromiseRejectReactionJobTask>(
                            TqPromiseRejectReactionJobTask::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::ASYNC_RESUME_TASK_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_01a3(
                        &mut rt::scoped(make_unique_T_712::<TqAsyncResumeTask>(TqAsyncResumeTask::new(address))).0,
                    ),
                )
            };
        }
        instance_types::CALLABLE_TASK_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqCallableTask_31a7(
                        &mut rt::scoped(make_unique_T_712::<TqCallableTask>(TqCallableTask::new(address))).0,
                    ),
                )
            };
        }
        instance_types::CALLBACK_TASK_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqCallbackTask_fbcd(
                        &mut rt::scoped(make_unique_T_712::<TqCallbackTask>(TqCallbackTask::new(address))).0,
                    ),
                )
            };
        }
        instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_e687(
                        &mut rt::scoped(make_unique_T_712::<TqPromiseResolveThenableJobTask>(
                            TqPromiseResolveThenableJobTask::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::ACCESS_CHECK_INFO_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_0aa7(
                        &mut rt::scoped(make_unique_T_712::<TqAccessCheckInfo>(TqAccessCheckInfo::new(address))).0,
                    ),
                )
            };
        }
        instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_7b15(
                        &mut rt::scoped(make_unique_T_712::<TqAliasedArgumentsEntry>(TqAliasedArgumentsEntry::new(
                            address,
                        )))
                        .0,
                    ),
                )
            };
        }
        instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_f112(
                        &mut rt::scoped(make_unique_T_712::<TqArrayBoilerplateDescription>(
                            TqArrayBoilerplateDescription::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::ASYNC_GENERATOR_REQUEST_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_f9e3(
                        &mut rt::scoped(make_unique_T_712::<TqAsyncGeneratorRequest>(TqAsyncGeneratorRequest::new(
                            address,
                        )))
                        .0,
                    ),
                )
            };
        }
        instance_types::BREAK_POINT_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqBreakPoint_7e2a(
                        &mut rt::scoped(make_unique_T_712::<TqBreakPoint>(TqBreakPoint::new(address))).0,
                    ),
                )
            };
        }
        instance_types::BREAK_POINT_INFO_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqBreakPointInfo_9198(
                        &mut rt::scoped(make_unique_T_712::<TqBreakPointInfo>(TqBreakPointInfo::new(address))).0,
                    ),
                )
            };
        }
        instance_types::BYTECODE_WRAPPER_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_c341(
                        &mut rt::scoped(make_unique_T_712::<TqBytecodeWrapper>(TqBytecodeWrapper::new(address))).0,
                    ),
                )
            };
        }
        instance_types::CALL_SITE_INFO_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqCallSiteInfo_38a0(
                        &mut rt::scoped(make_unique_T_712::<TqCallSiteInfo>(TqCallSiteInfo::new(address))).0,
                    ),
                )
            };
        }
        instance_types::CLASS_BOILERPLATE_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_7194(
                        &mut rt::scoped(make_unique_T_712::<TqClassBoilerplate>(TqClassBoilerplate::new(address))).0,
                    ),
                )
            };
        }
        instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_4681(
                        &mut rt::scoped(make_unique_T_712::<TqDebugScriptScopeInfo>(TqDebugScriptScopeInfo::new(
                            address,
                        )))
                        .0,
                    ),
                )
            };
        }
        instance_types::ENUM_CACHE_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqEnumCache_cd6d(
                        &mut rt::scoped(make_unique_T_712::<TqEnumCache>(TqEnumCache::new(address))).0,
                    ),
                )
            };
        }
        instance_types::ERROR_STACK_DATA_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqErrorStackData_47ef(
                        &mut rt::scoped(make_unique_T_712::<TqErrorStackData>(TqErrorStackData::new(address))).0,
                    ),
                )
            };
        }
        instance_types::FEEDBACK_CELL_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqFeedbackCell_bde4(
                        &mut rt::scoped(make_unique_T_712::<TqFeedbackCell>(TqFeedbackCell::new(address))).0,
                    ),
                )
            };
        }
        instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_cc40(
                        &mut rt::scoped(make_unique_T_712::<TqForInEnumeratorHolder>(TqForInEnumeratorHolder::new(
                            address,
                        )))
                        .0,
                    ),
                )
            };
        }
        instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_f17d(
                        &mut rt::scoped(make_unique_T_712::<TqFunctionTemplateRareData>(
                            TqFunctionTemplateRareData::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::MODULE_REQUEST_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqModuleRequest_1963(
                        &mut rt::scoped(make_unique_T_712::<TqModuleRequest>(TqModuleRequest::new(address))).0,
                    ),
                )
            };
        }
        instance_types::PROMISE_CAPABILITY_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_c1ea(
                        &mut rt::scoped(make_unique_T_712::<TqPromiseCapability>(TqPromiseCapability::new(address))).0,
                    ),
                )
            };
        }
        instance_types::PROMISE_REACTION_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_0011(
                        &mut rt::scoped(make_unique_T_712::<TqPromiseReaction>(TqPromiseReaction::new(address))).0,
                    ),
                )
            };
        }
        instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_3477(
                        &mut rt::scoped(make_unique_T_712::<TqPropertyDescriptorObject>(
                            TqPropertyDescriptorObject::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::PROTOTYPE_INFO_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqPrototypeInfo_2b56(
                        &mut rt::scoped(make_unique_T_712::<TqPrototypeInfo>(TqPrototypeInfo::new(address))).0,
                    ),
                )
            };
        }
        instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_0922(
                        &mut rt::scoped(make_unique_T_712::<TqPrototypeSharedClosureInfo>(
                            TqPrototypeSharedClosureInfo::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_670c(
                        &mut rt::scoped(make_unique_T_712::<TqRegExpBoilerplateDescription>(
                            TqRegExpBoilerplateDescription::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::REG_EXP_DATA_WRAPPER_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_eb9e(
                        &mut rt::scoped(make_unique_T_712::<TqRegExpDataWrapper>(TqRegExpDataWrapper::new(address))).0,
                    ),
                )
            };
        }
        instance_types::SCRIPT_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqScript_654d(
                        &mut rt::scoped(make_unique_T_712::<TqScript>(TqScript::new(address))).0,
                    ),
                )
            };
        }
        instance_types::SCRIPT_OR_MODULE_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqScriptOrModule_f32f(
                        &mut rt::scoped(make_unique_T_712::<TqScriptOrModule>(TqScriptOrModule::new(address))).0,
                    ),
                )
            };
        }
        instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_1165(
                        &mut rt::scoped(make_unique_T_712::<TqSourceTextModuleInfoEntry>(
                            TqSourceTextModuleInfoEntry::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::STACK_FRAME_INFO_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqStackFrameInfo_77bf(
                        &mut rt::scoped(make_unique_T_712::<TqStackFrameInfo>(TqStackFrameInfo::new(address))).0,
                    ),
                )
            };
        }
        instance_types::STACK_TRACE_INFO_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqStackTraceInfo_defa(
                        &mut rt::scoped(make_unique_T_712::<TqStackTraceInfo>(TqStackTraceInfo::new(address))).0,
                    ),
                )
            };
        }
        instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_4820(
                        &mut rt::scoped(make_unique_T_712::<TqTemplateObjectDescription>(
                            TqTemplateObjectDescription::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::WASM_EXCEPTION_TAG_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_c3ab(
                        &mut rt::scoped(make_unique_T_712::<TqWasmExceptionTag>(TqWasmExceptionTag::new(address))).0,
                    ),
                )
            };
        }
        instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_173c(
                        &mut rt::scoped(make_unique_T_712::<TqUncompiledDataWithPreparseDataAndJob>(
                            TqUncompiledDataWithPreparseDataAndJob::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_e33e(
                        &mut rt::scoped(make_unique_T_712::<TqUncompiledDataWithoutPreparseDataWithJob>(
                            TqUncompiledDataWithoutPreparseDataWithJob::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::ATOM_REG_EXP_DATA_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqAtomRegExpData_6281(
                        &mut rt::scoped(make_unique_T_712::<TqAtomRegExpData>(TqAtomRegExpData::new(address))).0,
                    ),
                )
            };
        }
        instance_types::IR_REG_EXP_DATA_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqIrRegExpData_6acc(
                        &mut rt::scoped(make_unique_T_712::<TqIrRegExpData>(TqIrRegExpData::new(address))).0,
                    ),
                )
            };
        }
        instance_types::WASM_CAPI_FUNCTION_DATA_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_38cd(
                        &mut rt::scoped(make_unique_T_712::<TqWasmCapiFunctionData>(TqWasmCapiFunctionData::new(
                            address,
                        )))
                        .0,
                    ),
                )
            };
        }
        instance_types::WASM_EXPORTED_FUNCTION_DATA_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_7fad(
                        &mut rt::scoped(make_unique_T_712::<TqWasmExportedFunctionData>(
                            TqWasmExportedFunctionData::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::BYTECODE_ARRAY_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqBytecodeArray_0acc(
                        &mut rt::scoped(make_unique_T_712::<TqBytecodeArray>(TqBytecodeArray::new(address))).0,
                    ),
                )
            };
        }
        instance_types::DEBUG_INFO_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqDebugInfo_e24a(
                        &mut rt::scoped(make_unique_T_712::<TqDebugInfo>(TqDebugInfo::new(address))).0,
                    ),
                )
            };
        }
        instance_types::INTERPRETER_DATA_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_31d3(
                        &mut rt::scoped(make_unique_T_712::<TqInterpreterData>(TqInterpreterData::new(address))).0,
                    ),
                )
            };
        }
        instance_types::WASM_INTERNAL_FUNCTION_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_e47e(
                        &mut rt::scoped(make_unique_T_712::<TqWasmInternalFunction>(TqWasmInternalFunction::new(
                            address,
                        )))
                        .0,
                    ),
                )
            };
        }
        instance_types::WASM_SUSPENDER_OBJECT_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_fbb0(
                        &mut rt::scoped(make_unique_T_712::<TqWasmSuspenderObject>(TqWasmSuspenderObject::new(
                            address,
                        )))
                        .0,
                    ),
                )
            };
        }
        instance_types::PROTECTED_FIXED_ARRAY_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_5b8a(
                        &mut rt::scoped(make_unique_T_712::<TqProtectedFixedArray>(TqProtectedFixedArray::new(
                            address,
                        )))
                        .0,
                    ),
                )
            };
        }
        instance_types::PROTECTED_WEAK_FIXED_ARRAY_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_4488(
                        &mut rt::scoped(make_unique_T_712::<TqProtectedWeakFixedArray>(
                            TqProtectedWeakFixedArray::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::TRUSTED_BYTE_ARRAY_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_af51(
                        &mut rt::scoped(make_unique_T_712::<TqTrustedByteArray>(TqTrustedByteArray::new(address))).0,
                    ),
                )
            };
        }
        instance_types::TRUSTED_FIXED_ARRAY_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_92c8(
                        &mut rt::scoped(make_unique_T_712::<TqTrustedFixedArray>(TqTrustedFixedArray::new(address))).0,
                    ),
                )
            };
        }
        instance_types::TRUSTED_WEAK_FIXED_ARRAY_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_1fe1(
                        &mut rt::scoped(make_unique_T_712::<TqTrustedWeakFixedArray>(TqTrustedWeakFixedArray::new(
                            address,
                        )))
                        .0,
                    ),
                )
            };
        }
        instance_types::SHARED_FUNCTION_INFO_WRAPPER_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_b163(
                        &mut rt::scoped(make_unique_T_712::<TqSharedFunctionInfoWrapper>(
                            TqSharedFunctionInfoWrapper::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::TRUSTED_FOREIGN_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqTrustedForeign_2e6c(
                        &mut rt::scoped(make_unique_T_712::<TqTrustedForeign>(TqTrustedForeign::new(address))).0,
                    ),
                )
            };
        }
        instance_types::WASM_IMPORT_DATA_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqWasmImportData_1516(
                        &mut rt::scoped(make_unique_T_712::<TqWasmImportData>(TqWasmImportData::new(address))).0,
                    ),
                )
            };
        }
        instance_types::WASM_CUSTOM_MAP_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqWasmCustomMap_f081(
                        &mut rt::scoped(make_unique_T_712::<TqWasmCustomMap>(TqWasmCustomMap::new(address))).0,
                    ),
                )
            };
        }
        instance_types::FOREIGN_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqForeign_cb88(
                        &mut rt::scoped(make_unique_T_712::<TqForeign>(TqForeign::new(address))).0,
                    ),
                )
            };
        }
        instance_types::BYTE_ARRAY_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqByteArray_46ed(
                        &mut rt::scoped(make_unique_T_712::<TqByteArray>(TqByteArray::new(address))).0,
                    ),
                )
            };
        }
        instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_3948(
                        &mut rt::scoped(make_unique_T_712::<TqClosureFeedbackCellArray>(
                            TqClosureFeedbackCellArray::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::FIXED_DOUBLE_ARRAY_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_a175(
                        &mut rt::scoped(make_unique_T_712::<TqFixedDoubleArray>(TqFixedDoubleArray::new(address))).0,
                    ),
                )
            };
        }
        instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_138a(
                        &mut rt::scoped(make_unique_T_712::<TqObjectBoilerplateDescription>(
                            TqObjectBoilerplateDescription::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::REG_EXP_MATCH_INFO_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_4863(
                        &mut rt::scoped(make_unique_T_712::<TqRegExpMatchInfo>(TqRegExpMatchInfo::new(address))).0,
                    ),
                )
            };
        }
        instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_0585(
                        &mut rt::scoped(make_unique_T_712::<TqSloppyArgumentsElements>(
                            TqSloppyArgumentsElements::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_3180(
                        &mut rt::scoped(make_unique_T_712::<TqWeakHomomorphicFixedArray>(
                            TqWeakHomomorphicFixedArray::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_d6c1(
                        &mut rt::scoped(make_unique_T_712::<TqTurboshaftFloat64RangeType>(
                            TqTurboshaftFloat64RangeType::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::TURBOSHAFT_FLOAT64_SET_TYPE_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_8c67(
                        &mut rt::scoped(make_unique_T_712::<TqTurboshaftFloat64SetType>(
                            TqTurboshaftFloat64SetType::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::TURBOSHAFT_WORD32_RANGE_TYPE_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_352f(
                        &mut rt::scoped(make_unique_T_712::<TqTurboshaftWord32RangeType>(
                            TqTurboshaftWord32RangeType::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::TURBOSHAFT_WORD32_SET_TYPE_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_04a6(
                        &mut rt::scoped(make_unique_T_712::<TqTurboshaftWord32SetType>(
                            TqTurboshaftWord32SetType::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::TURBOSHAFT_WORD64_RANGE_TYPE_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_148f(
                        &mut rt::scoped(make_unique_T_712::<TqTurboshaftWord64RangeType>(
                            TqTurboshaftWord64RangeType::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::TURBOSHAFT_WORD64_SET_TYPE_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_fb70(
                        &mut rt::scoped(make_unique_T_712::<TqTurboshaftWord64SetType>(
                            TqTurboshaftWord64SetType::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::TURBOFAN_BITSET_TYPE_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_f20a(
                        &mut rt::scoped(make_unique_T_712::<TqTurbofanBitsetType>(TqTurbofanBitsetType::new(address)))
                            .0,
                    ),
                )
            };
        }
        instance_types::TURBOFAN_HEAP_CONSTANT_TYPE_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_fd5a(
                        &mut rt::scoped(make_unique_T_712::<TqTurbofanHeapConstantType>(
                            TqTurbofanHeapConstantType::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_dad0(
                        &mut rt::scoped(make_unique_T_712::<TqTurbofanOtherNumberConstantType>(
                            TqTurbofanOtherNumberConstantType::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::TURBOFAN_RANGE_TYPE_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_b56a(
                        &mut rt::scoped(make_unique_T_712::<TqTurbofanRangeType>(TqTurbofanRangeType::new(address))).0,
                    ),
                )
            };
        }
        instance_types::TURBOFAN_UNION_TYPE_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_d1ff(
                        &mut rt::scoped(make_unique_T_712::<TqTurbofanUnionType>(TqTurbofanUnionType::new(address))).0,
                    ),
                )
            };
        }
        instance_types::SMALL_ORDERED_HASH_MAP_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_9b6d(
                        &mut rt::scoped(make_unique_T_712::<TqSmallOrderedHashMap>(TqSmallOrderedHashMap::new(
                            address,
                        )))
                        .0,
                    ),
                )
            };
        }
        instance_types::SMALL_ORDERED_HASH_SET_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_8b93(
                        &mut rt::scoped(make_unique_T_712::<TqSmallOrderedHashSet>(TqSmallOrderedHashSet::new(
                            address,
                        )))
                        .0,
                    ),
                )
            };
        }
        instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_4dc9(
                        &mut rt::scoped(make_unique_T_712::<TqSmallOrderedNameDictionary>(
                            TqSmallOrderedNameDictionary::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::FUNCTION_TEMPLATE_INFO_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_4e0f(
                        &mut rt::scoped(make_unique_T_712::<TqFunctionTemplateInfo>(TqFunctionTemplateInfo::new(
                            address,
                        )))
                        .0,
                    ),
                )
            };
        }
        instance_types::OBJECT_TEMPLATE_INFO_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_c83b(
                        &mut rt::scoped(make_unique_T_712::<TqObjectTemplateInfo>(TqObjectTemplateInfo::new(address)))
                            .0,
                    ),
                )
            };
        }
        instance_types::DICTIONARY_TEMPLATE_INFO_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_4905(
                        &mut rt::scoped(make_unique_T_712::<TqDictionaryTemplateInfo>(TqDictionaryTemplateInfo::new(
                            address,
                        )))
                        .0,
                    ),
                )
            };
        }
        instance_types::SOURCE_TEXT_MODULE_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_06ff(
                        &mut rt::scoped(make_unique_T_712::<TqSourceTextModule>(TqSourceTextModule::new(address))).0,
                    ),
                )
            };
        }
        instance_types::SYNTHETIC_MODULE_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_1b06(
                        &mut rt::scoped(make_unique_T_712::<TqSyntheticModule>(TqSyntheticModule::new(address))).0,
                    ),
                )
            };
        }
        instance_types::ACCESSOR_INFO_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqAccessorInfo_295c(
                        &mut rt::scoped(make_unique_T_712::<TqAccessorInfo>(TqAccessorInfo::new(address))).0,
                    ),
                )
            };
        }
        instance_types::ARRAY_LIST_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqArrayList_00a2(
                        &mut rt::scoped(make_unique_T_712::<TqArrayList>(TqArrayList::new(address))).0,
                    ),
                )
            };
        }
        instance_types::CELL_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqCell_18d8(
                        &mut rt::scoped(make_unique_T_712::<TqCell>(TqCell::new(address))).0,
                    ),
                )
            };
        }
        instance_types::CONTEXT_CELL_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqContextCell_de91(
                        &mut rt::scoped(make_unique_T_712::<TqContextCell>(TqContextCell::new(address))).0,
                    ),
                )
            };
        }
        instance_types::COVERAGE_INFO_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqCoverageInfo_5813(
                        &mut rt::scoped(make_unique_T_712::<TqCoverageInfo>(TqCoverageInfo::new(address))).0,
                    ),
                )
            };
        }
        instance_types::CPP_GCMANAGED_BASE_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_209e(
                        &mut rt::scoped(make_unique_T_712::<TqCppGCManagedBase>(TqCppGCManagedBase::new(address))).0,
                    ),
                )
            };
        }
        instance_types::CPP_HEAP_EXTERNAL_OBJECT_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_11e9(
                        &mut rt::scoped(make_unique_T_712::<TqCppHeapExternalObject>(TqCppHeapExternalObject::new(
                            address,
                        )))
                        .0,
                    ),
                )
            };
        }
        instance_types::DESCRIPTOR_ARRAY_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_d400(
                        &mut rt::scoped(make_unique_T_712::<TqDescriptorArray>(TqDescriptorArray::new(address))).0,
                    ),
                )
            };
        }
        instance_types::EMBEDDER_DATA_ARRAY_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_5818(
                        &mut rt::scoped(make_unique_T_712::<TqEmbedderDataArray>(TqEmbedderDataArray::new(address))).0,
                    ),
                )
            };
        }
        instance_types::FEEDBACK_METADATA_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_6632(
                        &mut rt::scoped(make_unique_T_712::<TqFeedbackMetadata>(TqFeedbackMetadata::new(address))).0,
                    ),
                )
            };
        }
        instance_types::FEEDBACK_VECTOR_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqFeedbackVector_be85(
                        &mut rt::scoped(make_unique_T_712::<TqFeedbackVector>(TqFeedbackVector::new(address))).0,
                    ),
                )
            };
        }
        instance_types::INTERCEPTOR_INFO_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_fd4f(
                        &mut rt::scoped(make_unique_T_712::<TqInterceptorInfo>(TqInterceptorInfo::new(address))).0,
                    ),
                )
            };
        }
        instance_types::MEGA_DOM_HANDLER_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqMegaDomHandler_abdf(
                        &mut rt::scoped(make_unique_T_712::<TqMegaDomHandler>(TqMegaDomHandler::new(address))).0,
                    ),
                )
            };
        }
        instance_types::ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_fecd(
                        &mut rt::scoped(make_unique_T_712::<TqOnHeapBasicBlockProfilerData>(
                            TqOnHeapBasicBlockProfilerData::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::PREPARSE_DATA_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqPreparseData_f440(
                        &mut rt::scoped(make_unique_T_712::<TqPreparseData>(TqPreparseData::new(address))).0,
                    ),
                )
            };
        }
        instance_types::PROPERTY_ARRAY_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqPropertyArray_7088(
                        &mut rt::scoped(make_unique_T_712::<TqPropertyArray>(TqPropertyArray::new(address))).0,
                    ),
                )
            };
        }
        instance_types::PROPERTY_CELL_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqPropertyCell_5ffc(
                        &mut rt::scoped(make_unique_T_712::<TqPropertyCell>(TqPropertyCell::new(address))).0,
                    ),
                )
            };
        }
        instance_types::SCOPE_INFO_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqScopeInfo_0db9(
                        &mut rt::scoped(make_unique_T_712::<TqScopeInfo>(TqScopeInfo::new(address))).0,
                    ),
                )
            };
        }
        instance_types::SCRIPT_CONTEXT_TABLE_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_a7aa(
                        &mut rt::scoped(make_unique_T_712::<TqScriptContextTable>(TqScriptContextTable::new(address)))
                            .0,
                    ),
                )
            };
        }
        instance_types::SHARED_FUNCTION_INFO_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_09ff(
                        &mut rt::scoped(make_unique_T_712::<TqSharedFunctionInfo>(TqSharedFunctionInfo::new(address)))
                            .0,
                    ),
                )
            };
        }
        instance_types::SORT_STATE_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqSortState_912b(
                        &mut rt::scoped(make_unique_T_712::<TqSortState>(TqSortState::new(address))).0,
                    ),
                )
            };
        }
        instance_types::SWISS_NAME_DICTIONARY_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_2de6(
                        &mut rt::scoped(make_unique_T_712::<TqSwissNameDictionary>(TqSwissNameDictionary::new(
                            address,
                        )))
                        .0,
                    ),
                )
            };
        }
        instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_0ec7(
                        &mut rt::scoped(make_unique_T_712::<TqUninitializedHeapNumber>(
                            TqUninitializedHeapNumber::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::WASM_CONTINUATION_OBJECT_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_987b(
                        &mut rt::scoped(make_unique_T_712::<TqWasmContinuationObject>(TqWasmContinuationObject::new(
                            address,
                        )))
                        .0,
                    ),
                )
            };
        }
        instance_types::WASM_FAST_API_CALL_DATA_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_9c05(
                        &mut rt::scoped(make_unique_T_712::<TqWasmFastApiCallData>(TqWasmFastApiCallData::new(
                            address,
                        )))
                        .0,
                    ),
                )
            };
        }
        instance_types::WASM_FUNC_REF_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqWasmFuncRef_1507(
                        &mut rt::scoped(make_unique_T_712::<TqWasmFuncRef>(TqWasmFuncRef::new(address))).0,
                    ),
                )
            };
        }
        instance_types::WASM_RESUME_DATA_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqWasmResumeData_fbfe(
                        &mut rt::scoped(make_unique_T_712::<TqWasmResumeData>(TqWasmResumeData::new(address))).0,
                    ),
                )
            };
        }
        instance_types::WASM_STACK_OBJECT_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_e63b(
                        &mut rt::scoped(make_unique_T_712::<TqWasmStackObject>(TqWasmStackObject::new(address))).0,
                    ),
                )
            };
        }
        instance_types::WASM_STRING_VIEW_ITER_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_b100(
                        &mut rt::scoped(make_unique_T_712::<TqWasmStringViewIter>(TqWasmStringViewIter::new(address)))
                            .0,
                    ),
                )
            };
        }
        instance_types::WASM_TYPE_INFO_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqWasmTypeInfo_3414(
                        &mut rt::scoped(make_unique_T_712::<TqWasmTypeInfo>(TqWasmTypeInfo::new(address))).0,
                    ),
                )
            };
        }
        instance_types::WEAK_ARRAY_LIST_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqWeakArrayList_f670(
                        &mut rt::scoped(make_unique_T_712::<TqWeakArrayList>(TqWeakArrayList::new(address))).0,
                    ),
                )
            };
        }
        instance_types::WEAK_CELL_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqWeakCell_f92d(
                        &mut rt::scoped(make_unique_T_712::<TqWeakCell>(TqWeakCell::new(address))).0,
                    ),
                )
            };
        }
        instance_types::WASM_ARRAY_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqWasmArray_6183(
                        &mut rt::scoped(make_unique_T_712::<TqWasmArray>(TqWasmArray::new(address))).0,
                    ),
                )
            };
        }
        instance_types::WASM_STRUCT_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqWasmStruct_9f50(
                        &mut rt::scoped(make_unique_T_712::<TqWasmStruct>(TqWasmStruct::new(address))).0,
                    ),
                )
            };
        }
        instance_types::JS_PROXY_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqJSProxy_9692(
                        &mut rt::scoped(make_unique_T_712::<TqJSProxy>(TqJSProxy::new(address))).0,
                    ),
                )
            };
        }
        instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_d998(
                        &mut rt::scoped(make_unique_T_712::<TqJSDeferredModuleNamespace>(
                            TqJSDeferredModuleNamespace::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_GLOBAL_OBJECT_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqJSGlobalObject_e28c(
                        &mut rt::scoped(make_unique_T_712::<TqJSGlobalObject>(TqJSGlobalObject::new(address))).0,
                    ),
                )
            };
        }
        instance_types::JS_GLOBAL_PROXY_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqJSGlobalProxy_eee3(
                        &mut rt::scoped(make_unique_T_712::<TqJSGlobalProxy>(TqJSGlobalProxy::new(address))).0,
                    ),
                )
            };
        }
        instance_types::JS_PRIMITIVE_WRAPPER_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_4f5a(
                        &mut rt::scoped(make_unique_T_712::<TqJSPrimitiveWrapper>(TqJSPrimitiveWrapper::new(address)))
                            .0,
                    ),
                )
            };
        }
        instance_types::JS_DATA_VIEW_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqJSDataView_7cff(
                        &mut rt::scoped(make_unique_T_712::<TqJSDataView>(TqJSDataView::new(address))).0,
                    ),
                )
            };
        }
        instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_5a24(
                        &mut rt::scoped(make_unique_T_712::<TqJSRabGsabDataView>(TqJSRabGsabDataView::new(address))).0,
                    ),
                )
            };
        }
        instance_types::JS_DETACHED_TYPED_ARRAY_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_ca57(
                        &mut rt::scoped(make_unique_T_712::<TqJSDetachedTypedArray>(TqJSDetachedTypedArray::new(
                            address,
                        )))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_ARRAY_BUFFER_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqJSArrayBuffer_fd6a(
                        &mut rt::scoped(make_unique_T_712::<TqJSArrayBuffer>(TqJSArrayBuffer::new(address))).0,
                    ),
                )
            };
        }
        instance_types::JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_4a48(
                        &mut rt::scoped(make_unique_T_712::<TqJSFunctionWithoutPrototype>(
                            TqJSFunctionWithoutPrototype::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_BOUND_FUNCTION_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_18c8(
                        &mut rt::scoped(make_unique_T_712::<TqJSBoundFunction>(TqJSBoundFunction::new(address))).0,
                    ),
                )
            };
        }
        instance_types::JS_WRAPPED_FUNCTION_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_e2a3(
                        &mut rt::scoped(make_unique_T_712::<TqJSWrappedFunction>(TqJSWrappedFunction::new(address))).0,
                    ),
                )
            };
        }
        instance_types::JS_ITERATOR_CONCAT_HELPER_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_d4d5(
                        &mut rt::scoped(make_unique_T_712::<TqJSIteratorConcatHelper>(TqJSIteratorConcatHelper::new(
                            address,
                        )))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_ITERATOR_DROP_HELPER_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_f2cf(
                        &mut rt::scoped(make_unique_T_712::<TqJSIteratorDropHelper>(TqJSIteratorDropHelper::new(
                            address,
                        )))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_ITERATOR_FILTER_HELPER_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_a5bd(
                        &mut rt::scoped(make_unique_T_712::<TqJSIteratorFilterHelper>(TqJSIteratorFilterHelper::new(
                            address,
                        )))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_ITERATOR_FLAT_MAP_HELPER_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_96f1(
                        &mut rt::scoped(make_unique_T_712::<TqJSIteratorFlatMapHelper>(
                            TqJSIteratorFlatMapHelper::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_ITERATOR_MAP_HELPER_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_ec4e(
                        &mut rt::scoped(make_unique_T_712::<TqJSIteratorMapHelper>(TqJSIteratorMapHelper::new(
                            address,
                        )))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_ITERATOR_TAKE_HELPER_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_03af(
                        &mut rt::scoped(make_unique_T_712::<TqJSIteratorTakeHelper>(TqJSIteratorTakeHelper::new(
                            address,
                        )))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_ITERATOR_ZIP_KEYED_HELPER_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_3c72(
                        &mut rt::scoped(make_unique_T_712::<TqJSIteratorZipKeyedHelper>(
                            TqJSIteratorZipKeyedHelper::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_ASYNC_DISPOSABLE_STACK_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_0e31(
                        &mut rt::scoped(make_unique_T_712::<TqJSAsyncDisposableStack>(TqJSAsyncDisposableStack::new(
                            address,
                        )))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_SYNC_DISPOSABLE_STACK_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_5316(
                        &mut rt::scoped(make_unique_T_712::<TqJSSyncDisposableStack>(TqJSSyncDisposableStack::new(
                            address,
                        )))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_cc3c(
                        &mut rt::scoped(make_unique_T_712::<TqJSAsyncFunctionObject>(TqJSAsyncFunctionObject::new(
                            address,
                        )))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_48cf(
                        &mut rt::scoped(make_unique_T_712::<TqJSAsyncGeneratorObject>(TqJSAsyncGeneratorObject::new(
                            address,
                        )))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_MAP_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqJSMap_179f(
                        &mut rt::scoped(make_unique_T_712::<TqJSMap>(TqJSMap::new(address))).0,
                    ),
                )
            };
        }
        instance_types::JS_SET_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqJSSet_2090(
                        &mut rt::scoped(make_unique_T_712::<TqJSSet>(TqJSSet::new(address))).0,
                    ),
                )
            };
        }
        instance_types::JS_PROMISE_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqJSPromise_c86c(
                        &mut rt::scoped(make_unique_T_712::<TqJSPromise>(TqJSPromise::new(address))).0,
                    ),
                )
            };
        }
        instance_types::JS_WEAK_MAP_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqJSWeakMap_bbd2(
                        &mut rt::scoped(make_unique_T_712::<TqJSWeakMap>(TqJSWeakMap::new(address))).0,
                    ),
                )
            };
        }
        instance_types::JS_WEAK_SET_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqJSWeakSet_e2b4(
                        &mut rt::scoped(make_unique_T_712::<TqJSWeakSet>(TqJSWeakSet::new(address))).0,
                    ),
                )
            };
        }
        instance_types::JS_ARGUMENTS_OBJECT_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_3369(
                        &mut rt::scoped(make_unique_T_712::<TqJSArgumentsObject>(TqJSArgumentsObject::new(address))).0,
                    ),
                )
            };
        }
        instance_types::JS_ARRAY_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqJSArray_5487(
                        &mut rt::scoped(make_unique_T_712::<TqJSArray>(TqJSArray::new(address))).0,
                    ),
                )
            };
        }
        instance_types::JS_ARRAY_ITERATOR_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_2162(
                        &mut rt::scoped(make_unique_T_712::<TqJSArrayIterator>(TqJSArrayIterator::new(address))).0,
                    ),
                )
            };
        }
        instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_d6bd(
                        &mut rt::scoped(make_unique_T_712::<TqJSAsyncFromSyncIterator>(
                            TqJSAsyncFromSyncIterator::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_COLLATOR_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqJSCollator_3fcb(
                        &mut rt::scoped(make_unique_T_712::<TqJSCollator>(TqJSCollator::new(address))).0,
                    ),
                )
            };
        }
        instance_types::JS_DATE_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqJSDate_f771(
                        &mut rt::scoped(make_unique_T_712::<TqJSDate>(TqJSDate::new(address))).0,
                    ),
                )
            };
        }
        instance_types::JS_DATE_TIME_FORMAT_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_dde7(
                        &mut rt::scoped(make_unique_T_712::<TqJSDateTimeFormat>(TqJSDateTimeFormat::new(address))).0,
                    ),
                )
            };
        }
        instance_types::JS_DISPLAY_NAMES_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqJSDisplayNames_fa95(
                        &mut rt::scoped(make_unique_T_712::<TqJSDisplayNames>(TqJSDisplayNames::new(address))).0,
                    ),
                )
            };
        }
        instance_types::JS_DURATION_FORMAT_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_e702(
                        &mut rt::scoped(make_unique_T_712::<TqJSDurationFormat>(TqJSDurationFormat::new(address))).0,
                    ),
                )
            };
        }
        instance_types::JS_EXTERNAL_OBJECT_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_fc99(
                        &mut rt::scoped(make_unique_T_712::<TqJSExternalObject>(TqJSExternalObject::new(address))).0,
                    ),
                )
            };
        }
        instance_types::JS_FINALIZATION_REGISTRY_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_a6e6(
                        &mut rt::scoped(make_unique_T_712::<TqJSFinalizationRegistry>(TqJSFinalizationRegistry::new(
                            address,
                        )))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_LIST_FORMAT_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqJSListFormat_a889(
                        &mut rt::scoped(make_unique_T_712::<TqJSListFormat>(TqJSListFormat::new(address))).0,
                    ),
                )
            };
        }
        instance_types::JS_LOCALE_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqJSLocale_2840(
                        &mut rt::scoped(make_unique_T_712::<TqJSLocale>(TqJSLocale::new(address))).0,
                    ),
                )
            };
        }
        instance_types::JS_MESSAGE_OBJECT_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_7576(
                        &mut rt::scoped(make_unique_T_712::<TqJSMessageObject>(TqJSMessageObject::new(address))).0,
                    ),
                )
            };
        }
        instance_types::JS_NUMBER_FORMAT_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqJSNumberFormat_7416(
                        &mut rt::scoped(make_unique_T_712::<TqJSNumberFormat>(TqJSNumberFormat::new(address))).0,
                    ),
                )
            };
        }
        instance_types::JS_PLURAL_RULES_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqJSPluralRules_5c02(
                        &mut rt::scoped(make_unique_T_712::<TqJSPluralRules>(TqJSPluralRules::new(address))).0,
                    ),
                )
            };
        }
        instance_types::JS_RAW_JSON_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqJSRawJson_9df6(
                        &mut rt::scoped(make_unique_T_712::<TqJSRawJson>(TqJSRawJson::new(address))).0,
                    ),
                )
            };
        }
        instance_types::JS_REG_EXP_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqJSRegExp_b3b7(
                        &mut rt::scoped(make_unique_T_712::<TqJSRegExp>(TqJSRegExp::new(address))).0,
                    ),
                )
            };
        }
        instance_types::JS_REG_EXP_STRING_ITERATOR_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_e098(
                        &mut rt::scoped(make_unique_T_712::<TqJSRegExpStringIterator>(TqJSRegExpStringIterator::new(
                            address,
                        )))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_RELATIVE_TIME_FORMAT_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_c8ae(
                        &mut rt::scoped(make_unique_T_712::<TqJSRelativeTimeFormat>(TqJSRelativeTimeFormat::new(
                            address,
                        )))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_SEGMENT_ITERATOR_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_4dc2(
                        &mut rt::scoped(make_unique_T_712::<TqJSSegmentIterator>(TqJSSegmentIterator::new(address))).0,
                    ),
                )
            };
        }
        instance_types::JS_SEGMENTER_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqJSSegmenter_dfc8(
                        &mut rt::scoped(make_unique_T_712::<TqJSSegmenter>(TqJSSegmenter::new(address))).0,
                    ),
                )
            };
        }
        instance_types::JS_SEGMENTS_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqJSSegments_ac52(
                        &mut rt::scoped(make_unique_T_712::<TqJSSegments>(TqJSSegments::new(address))).0,
                    ),
                )
            };
        }
        instance_types::JS_SHADOW_REALM_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqJSShadowRealm_1959(
                        &mut rt::scoped(make_unique_T_712::<TqJSShadowRealm>(TqJSShadowRealm::new(address))).0,
                    ),
                )
            };
        }
        instance_types::JS_STRING_ITERATOR_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_6df2(
                        &mut rt::scoped(make_unique_T_712::<TqJSStringIterator>(TqJSStringIterator::new(address))).0,
                    ),
                )
            };
        }
        instance_types::JS_TEMPORAL_DURATION_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_4186(
                        &mut rt::scoped(make_unique_T_712::<TqJSTemporalDuration>(TqJSTemporalDuration::new(address)))
                            .0,
                    ),
                )
            };
        }
        instance_types::JS_TEMPORAL_INSTANT_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_3a60(
                        &mut rt::scoped(make_unique_T_712::<TqJSTemporalInstant>(TqJSTemporalInstant::new(address))).0,
                    ),
                )
            };
        }
        instance_types::JS_TEMPORAL_PLAIN_DATE_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_3025(
                        &mut rt::scoped(make_unique_T_712::<TqJSTemporalPlainDate>(TqJSTemporalPlainDate::new(
                            address,
                        )))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_TEMPORAL_PLAIN_DATE_TIME_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_bb5a(
                        &mut rt::scoped(make_unique_T_712::<TqJSTemporalPlainDateTime>(
                            TqJSTemporalPlainDateTime::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_b3e1(
                        &mut rt::scoped(make_unique_T_712::<TqJSTemporalPlainMonthDay>(
                            TqJSTemporalPlainMonthDay::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_TEMPORAL_PLAIN_TIME_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_0dcc(
                        &mut rt::scoped(make_unique_T_712::<TqJSTemporalPlainTime>(TqJSTemporalPlainTime::new(
                            address,
                        )))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_83bd(
                        &mut rt::scoped(make_unique_T_712::<TqJSTemporalPlainYearMonth>(
                            TqJSTemporalPlainYearMonth::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_TEMPORAL_ZONED_DATE_TIME_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_52b3(
                        &mut rt::scoped(make_unique_T_712::<TqJSTemporalZonedDateTime>(
                            TqJSTemporalZonedDateTime::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_V8_BREAK_ITERATOR_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_0299(
                        &mut rt::scoped(make_unique_T_712::<TqJSV8BreakIterator>(TqJSV8BreakIterator::new(address))).0,
                    ),
                )
            };
        }
        instance_types::JS_VALID_ITERATOR_WRAPPER_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_cc19(
                        &mut rt::scoped(make_unique_T_712::<TqJSValidIteratorWrapper>(TqJSValidIteratorWrapper::new(
                            address,
                        )))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_WEAK_REF_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqJSWeakRef_3c97(
                        &mut rt::scoped(make_unique_T_712::<TqJSWeakRef>(TqJSWeakRef::new(address))).0,
                    ),
                )
            };
        }
        instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_fbfd(
                        &mut rt::scoped(make_unique_T_712::<TqWasmCustomMapWrapper>(TqWasmCustomMapWrapper::new(
                            address,
                        )))
                        .0,
                    ),
                )
            };
        }
        instance_types::WASM_GLOBAL_OBJECT_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_510b(
                        &mut rt::scoped(make_unique_T_712::<TqWasmGlobalObject>(TqWasmGlobalObject::new(address))).0,
                    ),
                )
            };
        }
        instance_types::WASM_INSTANCE_OBJECT_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_5c86(
                        &mut rt::scoped(make_unique_T_712::<TqWasmInstanceObject>(TqWasmInstanceObject::new(address)))
                            .0,
                    ),
                )
            };
        }
        instance_types::WASM_MEMORY_OBJECT_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_cb1e(
                        &mut rt::scoped(make_unique_T_712::<TqWasmMemoryObject>(TqWasmMemoryObject::new(address))).0,
                    ),
                )
            };
        }
        instance_types::WASM_MODULE_OBJECT_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_58c6(
                        &mut rt::scoped(make_unique_T_712::<TqWasmModuleObject>(TqWasmModuleObject::new(address))).0,
                    ),
                )
            };
        }
        instance_types::WASM_SUSPENDING_OBJECT_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_37d0(
                        &mut rt::scoped(make_unique_T_712::<TqWasmSuspendingObject>(TqWasmSuspendingObject::new(
                            address,
                        )))
                        .0,
                    ),
                )
            };
        }
        instance_types::WASM_TABLE_OBJECT_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_a75d(
                        &mut rt::scoped(make_unique_T_712::<TqWasmTableObject>(TqWasmTableObject::new(address))).0,
                    ),
                )
            };
        }
        instance_types::WASM_TAG_OBJECT_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqWasmTagObject_7043(
                        &mut rt::scoped(make_unique_T_712::<TqWasmTagObject>(TqWasmTagObject::new(address))).0,
                    ),
                )
            };
        }
        instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_1d70(
                        &mut rt::scoped(make_unique_T_712::<TqUncompiledDataWithPreparseData>(
                            TqUncompiledDataWithPreparseData::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_76aa(
                        &mut rt::scoped(make_unique_T_712::<TqUncompiledDataWithoutPreparseData>(
                            TqUncompiledDataWithoutPreparseData::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::REG_EXP_DATA_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqRegExpData_5f50(
                        &mut rt::scoped(make_unique_T_712::<TqRegExpData>(TqRegExpData::new(address))).0,
                    ),
                )
            };
        }
        instance_types::WASM_FUNCTION_DATA_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_9270(
                        &mut rt::scoped(make_unique_T_712::<TqWasmFunctionData>(TqWasmFunctionData::new(address))).0,
                    ),
                )
            };
        }
        instance_types::MAP_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqMap_095d(
                        &mut rt::scoped(make_unique_T_712::<TqMap>(TqMap::new(address))).0,
                    ),
                )
            };
        }
        instance_types::FIXED_ARRAY_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqFixedArray_0d7c(
                        &mut rt::scoped(make_unique_T_712::<TqFixedArray>(TqFixedArray::new(address))).0,
                    ),
                )
            };
        }
        instance_types::WEAK_FIXED_ARRAY_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqWeakFixedArray_b505(
                        &mut rt::scoped(make_unique_T_712::<TqWeakFixedArray>(TqWeakFixedArray::new(address))).0,
                    ),
                )
            };
        }
        instance_types::JS_OBJECT_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqJSObject_5ce8(
                        &mut rt::scoped(make_unique_T_712::<TqJSObject>(TqJSObject::new(address))).0,
                    ),
                )
            };
        }
        instance_types::JS_MODULE_NAMESPACE_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_a465(
                        &mut rt::scoped(make_unique_T_712::<TqJSModuleNamespace>(TqJSModuleNamespace::new(address))).0,
                    ),
                )
            };
        }
        instance_types::JS_TYPED_ARRAY_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_TqJSTypedArray_cc9e(
                        &mut rt::scoped(make_unique_T_712::<TqJSTypedArray>(TqJSTypedArray::new(address))).0,
                    ),
                )
            };
        }
        instance_types::JS_FUNCTION_WITH_PROTOTYPE_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_4adb(
                        &mut rt::scoped(make_unique_T_712::<TqJSFunctionWithPrototype>(
                            TqJSFunctionWithPrototype::new(address),
                        ))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_ITERATOR_ZIP_HELPER_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_b74a(
                        &mut rt::scoped(make_unique_T_712::<TqJSIteratorZipHelper>(TqJSIteratorZipHelper::new(
                            address,
                        )))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_DISPOSABLE_STACK_BASE_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_f6fd(
                        &mut rt::scoped(make_unique_T_712::<TqJSDisposableStackBase>(TqJSDisposableStackBase::new(
                            address,
                        )))
                        .0,
                    ),
                )
            };
        }
        instance_types::JS_GENERATOR_OBJECT_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_62b6(
                        &mut rt::scoped(make_unique_T_712::<TqJSGeneratorObject>(TqJSGeneratorObject::new(address))).0,
                    ),
                )
            };
        }
        instance_types::JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE => {
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_source,
                    unique_ptr_TqObject::new_8dde(
                        &mut rt::scoped(make_unique_T_712::<TqJSObjectWithEmbedderSlots>(
                            TqJSObjectWithEmbedderSlots::new(address),
                        ))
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
                GetTypedObjectForString(ret, address, type_, type_source);
                return;
            }
            if type_ >= instance_types::FIRST_STRING_TYPE && type_ <= LAST_STRING_TYPE {
                *ret = {
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_TqString_438d(
                            &mut rt::scoped(make_unique_T_712::<TqString>(TqString::new(address))).0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_NAME_TYPE && type_ <= instance_types::LAST_NAME_TYPE {
                *ret = {
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_TqName_7bed(
                            &mut rt::scoped(make_unique_T_712::<TqName>(TqName::new(address))).0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_PRIMITIVE_HEAP_OBJECT_TYPE
                && type_ <= instance_types::LAST_PRIMITIVE_HEAP_OBJECT_TYPE
            {
                *ret = {
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_0992(
                            &mut rt::scoped(make_unique_T_712::<TqPrimitiveHeapObject>(TqPrimitiveHeapObject::new(
                                address,
                            )))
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
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_3e3b(
                            &mut rt::scoped(make_unique_T_712::<TqPromiseReactionJobTask>(
                                TqPromiseReactionJobTask::new(address),
                            ))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_MICROTASK_TYPE && type_ <= instance_types::LAST_MICROTASK_TYPE {
                *ret = {
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_TqMicrotask_54e7(
                            &mut rt::scoped(make_unique_T_712::<TqMicrotask>(TqMicrotask::new(address))).0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_DATA_HANDLER_TYPE && type_ <= instance_types::LAST_DATA_HANDLER_TYPE {
                *ret = {
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_TqDataHandler_77cf(
                            &mut rt::scoped(make_unique_T_712::<TqDataHandler>(TqDataHandler::new(address))).0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_STRUCT_TYPE && type_ <= instance_types::LAST_STRUCT_TYPE {
                *ret = {
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_TqStruct_ff40(
                            &mut rt::scoped(make_unique_T_712::<TqStruct>(TqStruct::new(address))).0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE
                && type_ <= instance_types::LAST_UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE
            {
                *ret = {
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_1d70(
                            &mut rt::scoped(make_unique_T_712::<TqUncompiledDataWithPreparseData>(
                                TqUncompiledDataWithPreparseData::new(address),
                            ))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE
                && type_ <= instance_types::LAST_UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE
            {
                *ret = {
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_76aa(
                            &mut rt::scoped(make_unique_T_712::<TqUncompiledDataWithoutPreparseData>(
                                TqUncompiledDataWithoutPreparseData::new(address),
                            ))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_UNCOMPILED_DATA_TYPE && type_ <= instance_types::LAST_UNCOMPILED_DATA_TYPE
            {
                *ret = {
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_TqUncompiledData_bde5(
                            &mut rt::scoped(make_unique_T_712::<TqUncompiledData>(TqUncompiledData::new(address))).0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_REG_EXP_DATA_TYPE && type_ <= instance_types::LAST_REG_EXP_DATA_TYPE {
                *ret = {
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_TqRegExpData_5f50(
                            &mut rt::scoped(make_unique_T_712::<TqRegExpData>(TqRegExpData::new(address))).0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_WASM_FUNCTION_DATA_TYPE
                && type_ <= instance_types::LAST_WASM_FUNCTION_DATA_TYPE
            {
                *ret = {
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_9270(
                            &mut rt::scoped(make_unique_T_712::<TqWasmFunctionData>(TqWasmFunctionData::new(address)))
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
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_85f7(
                            &mut rt::scoped(make_unique_T_712::<TqExposedTrustedObject>(TqExposedTrustedObject::new(
                                address,
                            )))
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
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_6cc6(
                            &mut rt::scoped(make_unique_T_712::<TqTrustedFixedArrayBase>(
                                TqTrustedFixedArrayBase::new(address),
                            ))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_TRUSTED_OBJECT_TYPE && type_ <= instance_types::LAST_TRUSTED_OBJECT_TYPE {
                *ret = {
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_TqTrustedObject_88f2(
                            &mut rt::scoped(make_unique_T_712::<TqTrustedObject>(TqTrustedObject::new(address))).0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_MAP_TYPE && type_ <= instance_types::LAST_MAP_TYPE {
                *ret = {
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_TqMap_095d(
                            &mut rt::scoped(make_unique_T_712::<TqMap>(TqMap::new(address))).0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_FIXED_ARRAY_TYPE && type_ <= instance_types::LAST_FIXED_ARRAY_TYPE {
                *ret = {
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_TqFixedArray_0d7c(
                            &mut rt::scoped(make_unique_T_712::<TqFixedArray>(TqFixedArray::new(address))).0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_WEAK_FIXED_ARRAY_TYPE
                && type_ <= instance_types::LAST_WEAK_FIXED_ARRAY_TYPE
            {
                *ret = {
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_TqWeakFixedArray_b505(
                            &mut rt::scoped(make_unique_T_712::<TqWeakFixedArray>(TqWeakFixedArray::new(address))).0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_FIXED_ARRAY_BASE_TYPE
                && type_ <= instance_types::LAST_FIXED_ARRAY_BASE_TYPE
            {
                *ret = {
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_TqFixedArrayBase_8fe9(
                            &mut rt::scoped(make_unique_T_712::<TqFixedArrayBase>(TqFixedArrayBase::new(address))).0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_CONTEXT_TYPE && type_ <= instance_types::LAST_CONTEXT_TYPE {
                *ret = {
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_TqContext_b663(
                            &mut rt::scoped(make_unique_T_712::<TqContext>(TqContext::new(address))).0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_TURBOSHAFT_FLOAT64_TYPE_TYPE
                && type_ <= instance_types::LAST_TURBOSHAFT_FLOAT64_TYPE_TYPE
            {
                *ret = {
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_7107(
                            &mut rt::scoped(make_unique_T_712::<TqTurboshaftFloat64Type>(
                                TqTurboshaftFloat64Type::new(address),
                            ))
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
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_96d1(
                            &mut rt::scoped(make_unique_T_712::<TqTurboshaftWord32Type>(TqTurboshaftWord32Type::new(
                                address,
                            )))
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
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_81c3(
                            &mut rt::scoped(make_unique_T_712::<TqTurboshaftWord64Type>(TqTurboshaftWord64Type::new(
                                address,
                            )))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_TURBOSHAFT_TYPE_TYPE && type_ <= instance_types::LAST_TURBOSHAFT_TYPE_TYPE
            {
                *ret = {
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_TqTurboshaftType_307a(
                            &mut rt::scoped(make_unique_T_712::<TqTurboshaftType>(TqTurboshaftType::new(address))).0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_TURBOFAN_TYPE_TYPE && type_ <= instance_types::LAST_TURBOFAN_TYPE_TYPE {
                *ret = {
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_TqTurbofanType_d0f9(
                            &mut rt::scoped(make_unique_T_712::<TqTurbofanType>(TqTurbofanType::new(address))).0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_SMALL_ORDERED_HASH_TABLE_TYPE
                && type_ <= instance_types::LAST_SMALL_ORDERED_HASH_TABLE_TYPE
            {
                *ret = {
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_b5c2(
                            &mut rt::scoped(make_unique_T_712::<TqSmallOrderedHashTable>(
                                TqSmallOrderedHashTable::new(address),
                            ))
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
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_1e77(
                            &mut rt::scoped(make_unique_T_712::<TqTemplateInfoWithProperties>(
                                TqTemplateInfoWithProperties::new(address),
                            ))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_TEMPLATE_INFO_TYPE && type_ <= instance_types::LAST_TEMPLATE_INFO_TYPE {
                *ret = {
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_TqTemplateInfo_6836(
                            &mut rt::scoped(make_unique_T_712::<TqTemplateInfo>(TqTemplateInfo::new(address))).0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_MODULE_TYPE && type_ <= instance_types::LAST_MODULE_TYPE {
                *ret = {
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_TqModule_0031(
                            &mut rt::scoped(make_unique_T_712::<TqModule>(TqModule::new(address))).0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_WASM_OBJECT_TYPE && type_ <= instance_types::LAST_WASM_OBJECT_TYPE {
                *ret = {
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_TqWasmObject_0863(
                            &mut rt::scoped(make_unique_T_712::<TqWasmObject>(TqWasmObject::new(address))).0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_JS_MODULE_NAMESPACE_TYPE
                && type_ <= instance_types::LAST_JS_MODULE_NAMESPACE_TYPE
            {
                *ret = {
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_a465(
                            &mut rt::scoped(make_unique_T_712::<TqJSModuleNamespace>(TqJSModuleNamespace::new(
                                address,
                            )))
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
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_d2e1(
                            &mut rt::scoped(make_unique_T_712::<TqJSSpecialObject>(TqJSSpecialObject::new(address))).0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_JS_CUSTOM_ELEMENTS_OBJECT_TYPE
                && type_ <= instance_types::LAST_JS_CUSTOM_ELEMENTS_OBJECT_TYPE
            {
                *ret = {
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_6d8c(
                            &mut rt::scoped(make_unique_T_712::<TqJSCustomElementsObject>(
                                TqJSCustomElementsObject::new(address),
                            ))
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
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_6573(
                            &mut rt::scoped(make_unique_T_712::<TqJSDataViewOrRabGsabDataView>(
                                TqJSDataViewOrRabGsabDataView::new(address),
                            ))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_JS_TYPED_ARRAY_TYPE && type_ <= instance_types::LAST_JS_TYPED_ARRAY_TYPE {
                *ret = {
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_TqJSTypedArray_cc9e(
                            &mut rt::scoped(make_unique_T_712::<TqJSTypedArray>(TqJSTypedArray::new(address))).0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_JS_ARRAY_BUFFER_VIEW_TYPE
                && type_ <= instance_types::LAST_JS_ARRAY_BUFFER_VIEW_TYPE
            {
                *ret = {
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_2875(
                            &mut rt::scoped(make_unique_T_712::<TqJSArrayBufferView>(TqJSArrayBufferView::new(
                                address,
                            )))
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
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_41c5(
                            &mut rt::scoped(make_unique_T_712::<TqJSAPIObjectWithEmbedderSlots>(
                                TqJSAPIObjectWithEmbedderSlots::new(address),
                            ))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_JS_FUNCTION_WITH_PROTOTYPE_TYPE
                && type_ <= instance_types::LAST_JS_FUNCTION_WITH_PROTOTYPE_TYPE
            {
                *ret = {
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_4adb(
                            &mut rt::scoped(make_unique_T_712::<TqJSFunctionWithPrototype>(
                                TqJSFunctionWithPrototype::new(address),
                            ))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_JS_FUNCTION_TYPE && type_ <= instance_types::LAST_JS_FUNCTION_TYPE {
                *ret = {
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_TqJSFunction_aa99(
                            &mut rt::scoped(make_unique_T_712::<TqJSFunction>(TqJSFunction::new(address))).0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_JS_FUNCTION_OR_BOUND_FUNCTION_OR_WRAPPED_FUNCTION_TYPE
                && type_ <= instance_types::LAST_JS_FUNCTION_OR_BOUND_FUNCTION_OR_WRAPPED_FUNCTION_TYPE
            {
                *ret = {
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_f642(
                            &mut rt::scoped(make_unique_T_712::<TqJSFunctionOrBoundFunctionOrWrappedFunction>(
                                TqJSFunctionOrBoundFunctionOrWrappedFunction::new(address),
                            ))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_JS_ITERATOR_HELPER_SIMPLE_TYPE
                && type_ <= instance_types::LAST_JS_ITERATOR_HELPER_SIMPLE_TYPE
            {
                *ret = {
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_f92d(
                            &mut rt::scoped(make_unique_T_712::<TqJSIteratorHelperSimple>(
                                TqJSIteratorHelperSimple::new(address),
                            ))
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
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_b74a(
                            &mut rt::scoped(make_unique_T_712::<TqJSIteratorZipHelper>(TqJSIteratorZipHelper::new(
                                address,
                            )))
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
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_4d66(
                            &mut rt::scoped(make_unique_T_712::<TqJSIteratorHelper>(TqJSIteratorHelper::new(address)))
                                .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_JS_MAP_ITERATOR_TYPE && type_ <= instance_types::LAST_JS_MAP_ITERATOR_TYPE
            {
                *ret = {
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_TqJSMapIterator_b33b(
                            &mut rt::scoped(make_unique_T_712::<TqJSMapIterator>(TqJSMapIterator::new(address))).0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_JS_SET_ITERATOR_TYPE && type_ <= instance_types::LAST_JS_SET_ITERATOR_TYPE
            {
                *ret = {
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_TqJSSetIterator_ecc4(
                            &mut rt::scoped(make_unique_T_712::<TqJSSetIterator>(TqJSSetIterator::new(address))).0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_JS_COLLECTION_ITERATOR_TYPE
                && type_ <= instance_types::LAST_JS_COLLECTION_ITERATOR_TYPE
            {
                *ret = {
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_a0cd(
                            &mut rt::scoped(make_unique_T_712::<TqJSCollectionIterator>(TqJSCollectionIterator::new(
                                address,
                            )))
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
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_f6fd(
                            &mut rt::scoped(make_unique_T_712::<TqJSDisposableStackBase>(
                                TqJSDisposableStackBase::new(address),
                            ))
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
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_62b6(
                            &mut rt::scoped(make_unique_T_712::<TqJSGeneratorObject>(TqJSGeneratorObject::new(
                                address,
                            )))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_JS_COLLECTION_TYPE && type_ <= instance_types::LAST_JS_COLLECTION_TYPE {
                *ret = {
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_TqJSCollection_8078(
                            &mut rt::scoped(make_unique_T_712::<TqJSCollection>(TqJSCollection::new(address))).0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE
                && type_ <= instance_types::LAST_JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE
            {
                *ret = {
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_8dde(
                            &mut rt::scoped(make_unique_T_712::<TqJSObjectWithEmbedderSlots>(
                                TqJSObjectWithEmbedderSlots::new(address),
                            ))
                            .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_JS_WEAK_COLLECTION_TYPE
                && type_ <= instance_types::LAST_JS_WEAK_COLLECTION_TYPE
            {
                *ret = {
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_cf52(
                            &mut rt::scoped(make_unique_T_712::<TqJSWeakCollection>(TqJSWeakCollection::new(address)))
                                .0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_JS_OBJECT_TYPE && type_ <= instance_types::LAST_JS_OBJECT_TYPE {
                *ret = {
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_TqJSObject_5ce8(
                            &mut rt::scoped(make_unique_T_712::<TqJSObject>(TqJSObject::new(address))).0,
                        ),
                    )
                };
                return;
            }
            if type_ >= instance_types::FIRST_JS_RECEIVER_TYPE && type_ <= instance_types::LAST_JS_RECEIVER_TYPE {
                *ret = {
                    TypedObject::new_TypeCheckResult(
                        type_source,
                        unique_ptr_TqObject::new_TqJSReceiver_f18b(
                            &mut rt::scoped(make_unique_T_712::<TqJSReceiver>(TqJSReceiver::new(address))).0,
                        ),
                    )
                };
                return;
            }
            *ret = {
                TypedObject::new_TypeCheckResult(
                    type_check_result::kUnknownInstanceType,
                    unique_ptr_TqObject::__Cr_new_T_192_5224d::<TqHeapObject>(
                        &mut rt::scoped(make_unique_T_712::<TqHeapObject>(TqHeapObject::new(address))).0,
                    ),
                )
            };
        }
    }
}

pub unsafe fn IsTypedHeapObjectInstanceTypeOf(
    address: usize,
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    instance_type: InstanceType,
) -> bool {
    let mut heap_object = make_unique_T_712::<TqHeapObject>(TqHeapObject::new(address));
    let _heap_object = rt::guard(&raw mut heap_object);
    let map_ptr = TqHeapObject::GetMapValue(heap_object.op_arrow(), accessor);
    if map_ptr.validity == memory_access_result::kOk {
        let type_ = TqMap::GetInstanceTypeValue(&rt::scoped(TqMap::new(map_ptr.value)).0, accessor);
        if type_.validity == memory_access_result::kOk {
            return instance_type == type_.value;
        }
    }
    false
}

pub unsafe fn GetTypedHeapObject(
    ret: *mut TypedObject,
    address: usize,
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    type_hint: *const i8,
    heap_addresses: *const HeapAddresses,
) {
    let mut heap_object = make_unique_T_712::<TqHeapObject>(TqHeapObject::new(address));
    let _heap_object = rt::guard(&raw mut heap_object);
    let map_ptr = TqHeapObject::GetMapValue(heap_object.op_arrow(), accessor);
    if map_ptr.validity != memory_access_result::kOk {
        // If we can't read the Map pointer from the object, then we likely can't
        // read anything else, so there's not any point in attempting to use the
        // type hint. Just return a failure.
        *ret = TypedObject::new_TypeCheckResult(
            if map_ptr.validity == memory_access_result::kAddressNotValid {
                type_check_result::kObjectPointerInvalid
            } else {
                type_check_result::kObjectPointerValidButInaccessible
            },
            unique_ptr_TqObject::__Cr_new_T_192_5224d::<TqHeapObject>(&raw mut heap_object),
        );
        return;
    }
    let type_ = TqMap::GetInstanceTypeValue(&rt::scoped(TqMap::new(map_ptr.value)).0, accessor);
    if type_.validity == memory_access_result::kOk {
        GetTypedObjectByInstanceType(ret, address, type_.value, type_check_result::kUsedMap);
        return;
    }
    // We can't read the Map, so check whether it is in the list of known Maps,
    // as another way to get its instance type.
    rt::local!(known_map_type, KnownInstanceType);
    FindKnownMapInstanceTypes(known_map_type, map_ptr.value, heap_addresses);
    let _known_map_type = rt::guard(known_map_type);
    if (*known_map_type).confidence == known_instance_type_confidence::kHigh {
        GetTypedObjectByInstanceType(
            ret,
            address,
            *vector_u16::op_index(&raw mut (*known_map_type).types, 0),
            type_check_result::kKnownMapPointer,
        );
        return;
    }
    // Create a basic result that says that the object is a HeapObject and we
    // couldn't read its Map.
    *ret = TypedObject::new_TypeCheckResult(
        if type_.validity == memory_access_result::kAddressNotValid {
            type_check_result::kMapPointerInvalid
        } else {
            type_check_result::kMapPointerValidButInaccessible
        },
        unique_ptr_TqObject::__Cr_new_T_192_5224d::<TqHeapObject>(&raw mut heap_object),
    );
    let _result = rt::guard(ret);
    // If a type hint is available, it may give us something more specific than
    // HeapObject. However, a type hint of Object would be even less specific, so
    // we'll only use the type hint if it's a subclass of HeapObject.
    if !type_hint.is_null() {
        rt::local!(hint_result, TypedObject);
        {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), type_hint, rt::zeroed!(allocator<i8>));
            GetTypedObjectByHint(hint_result, address, t_1.live());
        }
        let _hint_result = rt::guard(hint_result);
        let this_2 = (*ret).object.op_arrow() as *const TqObject;
        if ((**(this_2 as *const *const TqObject_vtable)).IsSuperclassOf)(this_2, (*hint_result).object.get()) {
            TypedObject::op_assign(ret, hint_result);
        }
    }
    // If low-confidence results are available from known Maps, include them only
    // if they don't contradict the primary type and would provide some additional
    // specificity.
    for type_guess in rt::values(
        vector_u16::begin(&raw mut (*known_map_type).types).__i_,
        vector_u16::end(&raw mut (*known_map_type).types).__i_,
    ) {
        rt::local!(guess_result, TypedObject);
        GetTypedObjectByInstanceType(guess_result, address, type_guess, type_check_result::kKnownMapPointer);
        let _guess_result = rt::guard(guess_result);
        let this_3 = (*ret).object.op_arrow() as *const TqObject;
        if ((**(this_3 as *const *const TqObject_vtable)).IsSuperclassOf)(this_3, (*guess_result).object.get()) {
            vector_TypedObject::push_back_TypedObject_ref(&raw mut (*ret).possible_types, guess_result);
        }
    }
    core::mem::forget(_result);
}

pub static ReadStringVisitor_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal21debug_helper_internal17ReadStringVisitorE", TqObjectVisitor_TYPE_INFO.p()),
);

/// An object visitor that accumulates the first few characters of a string.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadStringVisitor_vtable {
    pub VisitObject: unsafe fn(*mut ReadStringVisitor, *const TqObject),
    pub VisitHeapObject: unsafe fn(*mut ReadStringVisitor, *const TqHeapObject),
    pub VisitFixedArrayBase: unsafe fn(*mut ReadStringVisitor, *const TqFixedArrayBase),
    pub VisitFixedArray: unsafe fn(*mut ReadStringVisitor, *const TqFixedArray),
    pub VisitPrimitiveHeapObject: unsafe fn(*mut ReadStringVisitor, *const TqPrimitiveHeapObject),
    pub VisitHeapNumber: unsafe fn(*mut ReadStringVisitor, *const TqHeapNumber),
    pub VisitName: unsafe fn(*mut ReadStringVisitor, *const TqName),
    pub VisitString: unsafe fn(*mut ReadStringVisitor, *const TqString),
    pub VisitSymbol: unsafe fn(*mut ReadStringVisitor, *const TqSymbol),
    pub VisitOddball: unsafe fn(*mut ReadStringVisitor, *const TqOddball),
    pub VisitBoolean: unsafe fn(*mut ReadStringVisitor, *const TqBoolean),
    pub VisitNull: unsafe fn(*mut ReadStringVisitor, *const TqNull),
    pub VisitUndefined: unsafe fn(*mut ReadStringVisitor, *const TqUndefined),
    pub VisitJSReceiver: unsafe fn(*mut ReadStringVisitor, *const TqJSReceiver),
    pub VisitContext: unsafe fn(*mut ReadStringVisitor, *const TqContext),
    pub VisitJSObject: unsafe fn(*mut ReadStringVisitor, *const TqJSObject),
    pub VisitJSObjectWithEmbedderSlots: unsafe fn(*mut ReadStringVisitor, *const TqJSObjectWithEmbedderSlots),
    pub VisitJSPromise: unsafe fn(*mut ReadStringVisitor, *const TqJSPromise),
    pub VisitJSFunctionOrBoundFunctionOrWrappedFunction:
        unsafe fn(*mut ReadStringVisitor, *const TqJSFunctionOrBoundFunctionOrWrappedFunction),
    pub VisitJSFunction: unsafe fn(*mut ReadStringVisitor, *const TqJSFunction),
    pub VisitTrustedObject: unsafe fn(*mut ReadStringVisitor, *const TqTrustedObject),
    pub VisitWeakFixedArray: unsafe fn(*mut ReadStringVisitor, *const TqWeakFixedArray),
    pub VisitForeign: unsafe fn(*mut ReadStringVisitor, *const TqForeign),
    pub VisitJSProxy: unsafe fn(*mut ReadStringVisitor, *const TqJSProxy),
    pub VisitJSBoundFunction: unsafe fn(*mut ReadStringVisitor, *const TqJSBoundFunction),
    pub VisitJSWrappedFunction: unsafe fn(*mut ReadStringVisitor, *const TqJSWrappedFunction),
    pub VisitJSAPIObjectWithEmbedderSlots: unsafe fn(*mut ReadStringVisitor, *const TqJSAPIObjectWithEmbedderSlots),
    pub VisitJSCustomElementsObject: unsafe fn(*mut ReadStringVisitor, *const TqJSCustomElementsObject),
    pub VisitJSSpecialObject: unsafe fn(*mut ReadStringVisitor, *const TqJSSpecialObject),
    pub VisitMap: unsafe fn(*mut ReadStringVisitor, *const TqMap),
    pub VisitWeakCell: unsafe fn(*mut ReadStringVisitor, *const TqWeakCell),
    pub VisitTemplateInfo: unsafe fn(*mut ReadStringVisitor, *const TqTemplateInfo),
    pub VisitTemplateInfoWithProperties: unsafe fn(*mut ReadStringVisitor, *const TqTemplateInfoWithProperties),
    pub VisitFunctionTemplateInfo: unsafe fn(*mut ReadStringVisitor, *const TqFunctionTemplateInfo),
    pub VisitWasmFuncRef: unsafe fn(*mut ReadStringVisitor, *const TqWasmFuncRef),
    pub VisitWasmNull: unsafe fn(*mut ReadStringVisitor, *const TqWasmNull),
    pub VisitJSCollection: unsafe fn(*mut ReadStringVisitor, *const TqJSCollection),
    pub VisitJSSet: unsafe fn(*mut ReadStringVisitor, *const TqJSSet),
    pub VisitJSMap: unsafe fn(*mut ReadStringVisitor, *const TqJSMap),
    pub VisitStruct: unsafe fn(*mut ReadStringVisitor, *const TqStruct),
    pub VisitPromiseCapability: unsafe fn(*mut ReadStringVisitor, *const TqPromiseCapability),
    pub VisitJSArrayBufferView: unsafe fn(*mut ReadStringVisitor, *const TqJSArrayBufferView),
    pub VisitJSTypedArray: unsafe fn(*mut ReadStringVisitor, *const TqJSTypedArray),
    pub VisitDataHandler: unsafe fn(*mut ReadStringVisitor, *const TqDataHandler),
    pub VisitInterceptorInfo: unsafe fn(*mut ReadStringVisitor, *const TqInterceptorInfo),
    pub VisitAccessCheckInfo: unsafe fn(*mut ReadStringVisitor, *const TqAccessCheckInfo),
    pub VisitAccessorInfo: unsafe fn(*mut ReadStringVisitor, *const TqAccessorInfo),
    pub VisitJSArgumentsObject: unsafe fn(*mut ReadStringVisitor, *const TqJSArgumentsObject),
    pub VisitJSSloppyArgumentsObject: unsafe fn(*mut ReadStringVisitor, *const TqJSSloppyArgumentsObject),
    pub VisitJSStrictArgumentsObject: unsafe fn(*mut ReadStringVisitor, *const TqJSStrictArgumentsObject),
    pub VisitSloppyArgumentsElements: unsafe fn(*mut ReadStringVisitor, *const TqSloppyArgumentsElements),
    pub VisitAliasedArgumentsEntry: unsafe fn(*mut ReadStringVisitor, *const TqAliasedArgumentsEntry),
    pub VisitCallSiteInfo: unsafe fn(*mut ReadStringVisitor, *const TqCallSiteInfo),
    pub VisitCell: unsafe fn(*mut ReadStringVisitor, *const TqCell),
    pub VisitWeakArrayList: unsafe fn(*mut ReadStringVisitor, *const TqWeakArrayList),
    pub VisitExposedTrustedObject: unsafe fn(*mut ReadStringVisitor, *const TqExposedTrustedObject),
    pub VisitBytecodeArray: unsafe fn(*mut ReadStringVisitor, *const TqBytecodeArray),
    pub VisitBytecodeWrapper: unsafe fn(*mut ReadStringVisitor, *const TqBytecodeWrapper),
    pub VisitScriptContextTable: unsafe fn(*mut ReadStringVisitor, *const TqScriptContextTable),
    pub VisitContextCell: unsafe fn(*mut ReadStringVisitor, *const TqContextCell),
    pub VisitScopeInfo: unsafe fn(*mut ReadStringVisitor, *const TqScopeInfo),
    pub VisitFixedDoubleArray: unsafe fn(*mut ReadStringVisitor, *const TqFixedDoubleArray),
    pub VisitByteArray: unsafe fn(*mut ReadStringVisitor, *const TqByteArray),
    pub VisitRegExpMatchInfo: unsafe fn(*mut ReadStringVisitor, *const TqRegExpMatchInfo),
    pub VisitCppHeapExternalObject: unsafe fn(*mut ReadStringVisitor, *const TqCppHeapExternalObject),
    pub VisitBreakPoint: unsafe fn(*mut ReadStringVisitor, *const TqBreakPoint),
    pub VisitBreakPointInfo: unsafe fn(*mut ReadStringVisitor, *const TqBreakPointInfo),
    pub VisitDebugInfo: unsafe fn(*mut ReadStringVisitor, *const TqDebugInfo),
    pub VisitCoverageInfo: unsafe fn(*mut ReadStringVisitor, *const TqCoverageInfo),
    pub VisitStackFrameInfo: unsafe fn(*mut ReadStringVisitor, *const TqStackFrameInfo),
    pub VisitStackTraceInfo: unsafe fn(*mut ReadStringVisitor, *const TqStackTraceInfo),
    pub VisitErrorStackData: unsafe fn(*mut ReadStringVisitor, *const TqErrorStackData),
    pub VisitDebugScriptScopeInfo: unsafe fn(*mut ReadStringVisitor, *const TqDebugScriptScopeInfo),
    pub VisitEnumCache: unsafe fn(*mut ReadStringVisitor, *const TqEnumCache),
    pub VisitDescriptorArray: unsafe fn(*mut ReadStringVisitor, *const TqDescriptorArray),
    pub VisitEmbedderDataArray: unsafe fn(*mut ReadStringVisitor, *const TqEmbedderDataArray),
    pub VisitFeedbackCell: unsafe fn(*mut ReadStringVisitor, *const TqFeedbackCell),
    pub VisitClosureFeedbackCellArray: unsafe fn(*mut ReadStringVisitor, *const TqClosureFeedbackCellArray),
    pub VisitFeedbackVector: unsafe fn(*mut ReadStringVisitor, *const TqFeedbackVector),
    pub VisitFeedbackMetadata: unsafe fn(*mut ReadStringVisitor, *const TqFeedbackMetadata),
    pub VisitTrustedFixedArrayBase: unsafe fn(*mut ReadStringVisitor, *const TqTrustedFixedArrayBase),
    pub VisitTrustedFixedArray: unsafe fn(*mut ReadStringVisitor, *const TqTrustedFixedArray),
    pub VisitProtectedFixedArray: unsafe fn(*mut ReadStringVisitor, *const TqProtectedFixedArray),
    pub VisitWeakHomomorphicFixedArray: unsafe fn(*mut ReadStringVisitor, *const TqWeakHomomorphicFixedArray),
    pub VisitTrustedWeakFixedArray: unsafe fn(*mut ReadStringVisitor, *const TqTrustedWeakFixedArray),
    pub VisitProtectedWeakFixedArray: unsafe fn(*mut ReadStringVisitor, *const TqProtectedWeakFixedArray),
    pub VisitArrayList: unsafe fn(*mut ReadStringVisitor, *const TqArrayList),
    pub VisitTrustedByteArray: unsafe fn(*mut ReadStringVisitor, *const TqTrustedByteArray),
    pub VisitTrustedForeign: unsafe fn(*mut ReadStringVisitor, *const TqTrustedForeign),
    pub VisitUninitializedHeapNumber: unsafe fn(*mut ReadStringVisitor, *const TqUninitializedHeapNumber),
    pub VisitJSArrayBuffer: unsafe fn(*mut ReadStringVisitor, *const TqJSArrayBuffer),
    pub VisitJSDetachedTypedArray: unsafe fn(*mut ReadStringVisitor, *const TqJSDetachedTypedArray),
    pub VisitJSDataViewOrRabGsabDataView: unsafe fn(*mut ReadStringVisitor, *const TqJSDataViewOrRabGsabDataView),
    pub VisitJSDataView: unsafe fn(*mut ReadStringVisitor, *const TqJSDataView),
    pub VisitJSRabGsabDataView: unsafe fn(*mut ReadStringVisitor, *const TqJSRabGsabDataView),
    pub VisitJSFunctionWithPrototype: unsafe fn(*mut ReadStringVisitor, *const TqJSFunctionWithPrototype),
    pub VisitJSArrayIterator: unsafe fn(*mut ReadStringVisitor, *const TqJSArrayIterator),
    pub VisitJSArray: unsafe fn(*mut ReadStringVisitor, *const TqJSArray),
    pub VisitTemplateLiteralObject: unsafe fn(*mut ReadStringVisitor, *const TqTemplateLiteralObject),
    pub VisitJSCollectionIterator: unsafe fn(*mut ReadStringVisitor, *const TqJSCollectionIterator),
    pub VisitJSWeakCollection: unsafe fn(*mut ReadStringVisitor, *const TqJSWeakCollection),
    pub VisitJSWeakSet: unsafe fn(*mut ReadStringVisitor, *const TqJSWeakSet),
    pub VisitJSWeakMap: unsafe fn(*mut ReadStringVisitor, *const TqJSWeakMap),
    pub VisitJSMapIterator: unsafe fn(*mut ReadStringVisitor, *const TqJSMapIterator),
    pub VisitJSSetIterator: unsafe fn(*mut ReadStringVisitor, *const TqJSSetIterator),
    pub VisitJSDisposableStackBase: unsafe fn(*mut ReadStringVisitor, *const TqJSDisposableStackBase),
    pub VisitJSSyncDisposableStack: unsafe fn(*mut ReadStringVisitor, *const TqJSSyncDisposableStack),
    pub VisitJSAsyncDisposableStack: unsafe fn(*mut ReadStringVisitor, *const TqJSAsyncDisposableStack),
    pub VisitJSFunctionWithoutPrototype: unsafe fn(*mut ReadStringVisitor, *const TqJSFunctionWithoutPrototype),
    pub VisitJSGeneratorObject: unsafe fn(*mut ReadStringVisitor, *const TqJSGeneratorObject),
    pub VisitJSAsyncFunctionObject: unsafe fn(*mut ReadStringVisitor, *const TqJSAsyncFunctionObject),
    pub VisitJSAsyncGeneratorObject: unsafe fn(*mut ReadStringVisitor, *const TqJSAsyncGeneratorObject),
    pub VisitAsyncGeneratorRequest: unsafe fn(*mut ReadStringVisitor, *const TqAsyncGeneratorRequest),
    pub VisitExtendedMap: unsafe fn(*mut ReadStringVisitor, *const TqExtendedMap),
    pub VisitJSInterceptorMap: unsafe fn(*mut ReadStringVisitor, *const TqJSInterceptorMap),
    pub VisitJSIteratorHelper: unsafe fn(*mut ReadStringVisitor, *const TqJSIteratorHelper),
    pub VisitJSIteratorHelperSimple: unsafe fn(*mut ReadStringVisitor, *const TqJSIteratorHelperSimple),
    pub VisitJSIteratorMapHelper: unsafe fn(*mut ReadStringVisitor, *const TqJSIteratorMapHelper),
    pub VisitJSIteratorFilterHelper: unsafe fn(*mut ReadStringVisitor, *const TqJSIteratorFilterHelper),
    pub VisitJSIteratorTakeHelper: unsafe fn(*mut ReadStringVisitor, *const TqJSIteratorTakeHelper),
    pub VisitJSIteratorDropHelper: unsafe fn(*mut ReadStringVisitor, *const TqJSIteratorDropHelper),
    pub VisitJSIteratorFlatMapHelper: unsafe fn(*mut ReadStringVisitor, *const TqJSIteratorFlatMapHelper),
    pub VisitJSIteratorConcatHelper: unsafe fn(*mut ReadStringVisitor, *const TqJSIteratorConcatHelper),
    pub VisitJSIteratorZipHelper: unsafe fn(*mut ReadStringVisitor, *const TqJSIteratorZipHelper),
    pub VisitJSIteratorZipKeyedHelper: unsafe fn(*mut ReadStringVisitor, *const TqJSIteratorZipKeyedHelper),
    pub VisitJSExternalObject: unsafe fn(*mut ReadStringVisitor, *const TqJSExternalObject),
    pub VisitJSGlobalProxy: unsafe fn(*mut ReadStringVisitor, *const TqJSGlobalProxy),
    pub VisitJSGlobalObject: unsafe fn(*mut ReadStringVisitor, *const TqJSGlobalObject),
    pub VisitJSPrimitiveWrapper: unsafe fn(*mut ReadStringVisitor, *const TqJSPrimitiveWrapper),
    pub VisitJSMessageObject: unsafe fn(*mut ReadStringVisitor, *const TqJSMessageObject),
    pub VisitJSDate: unsafe fn(*mut ReadStringVisitor, *const TqJSDate),
    pub VisitJSAsyncFromSyncIterator: unsafe fn(*mut ReadStringVisitor, *const TqJSAsyncFromSyncIterator),
    pub VisitJSStringIterator: unsafe fn(*mut ReadStringVisitor, *const TqJSStringIterator),
    pub VisitJSValidIteratorWrapper: unsafe fn(*mut ReadStringVisitor, *const TqJSValidIteratorWrapper),
    pub VisitJSProxyRevocableResult: unsafe fn(*mut ReadStringVisitor, *const TqJSProxyRevocableResult),
    pub VisitJSRawJson: unsafe fn(*mut ReadStringVisitor, *const TqJSRawJson),
    pub VisitJSRegExpStringIterator: unsafe fn(*mut ReadStringVisitor, *const TqJSRegExpStringIterator),
    pub VisitRegExpData: unsafe fn(*mut ReadStringVisitor, *const TqRegExpData),
    pub VisitAtomRegExpData: unsafe fn(*mut ReadStringVisitor, *const TqAtomRegExpData),
    pub VisitIrRegExpData: unsafe fn(*mut ReadStringVisitor, *const TqIrRegExpData),
    pub VisitRegExpDataWrapper: unsafe fn(*mut ReadStringVisitor, *const TqRegExpDataWrapper),
    pub VisitJSRegExp: unsafe fn(*mut ReadStringVisitor, *const TqJSRegExp),
    pub VisitJSRegExpResult: unsafe fn(*mut ReadStringVisitor, *const TqJSRegExpResult),
    pub VisitJSRegExpResultWithIndices: unsafe fn(*mut ReadStringVisitor, *const TqJSRegExpResultWithIndices),
    pub VisitJSRegExpResultIndices: unsafe fn(*mut ReadStringVisitor, *const TqJSRegExpResultIndices),
    pub VisitJSShadowRealm: unsafe fn(*mut ReadStringVisitor, *const TqJSShadowRealm),
    pub VisitJSFinalizationRegistry: unsafe fn(*mut ReadStringVisitor, *const TqJSFinalizationRegistry),
    pub VisitJSWeakRef: unsafe fn(*mut ReadStringVisitor, *const TqJSWeakRef),
    pub VisitObjectBoilerplateDescription: unsafe fn(*mut ReadStringVisitor, *const TqObjectBoilerplateDescription),
    pub VisitArrayBoilerplateDescription: unsafe fn(*mut ReadStringVisitor, *const TqArrayBoilerplateDescription),
    pub VisitRegExpBoilerplateDescription: unsafe fn(*mut ReadStringVisitor, *const TqRegExpBoilerplateDescription),
    pub VisitClassBoilerplate: unsafe fn(*mut ReadStringVisitor, *const TqClassBoilerplate),
    pub VisitPrototypeSharedClosureInfo: unsafe fn(*mut ReadStringVisitor, *const TqPrototypeSharedClosureInfo),
    pub VisitCppGCManagedBase: unsafe fn(*mut ReadStringVisitor, *const TqCppGCManagedBase),
    pub VisitMegaDomHandler: unsafe fn(*mut ReadStringVisitor, *const TqMegaDomHandler),
    pub VisitMicrotask: unsafe fn(*mut ReadStringVisitor, *const TqMicrotask),
    pub VisitCallbackTask: unsafe fn(*mut ReadStringVisitor, *const TqCallbackTask),
    pub VisitCallableTask: unsafe fn(*mut ReadStringVisitor, *const TqCallableTask),
    pub VisitAsyncResumeTask: unsafe fn(*mut ReadStringVisitor, *const TqAsyncResumeTask),
    pub VisitModule: unsafe fn(*mut ReadStringVisitor, *const TqModule),
    pub VisitJSModuleNamespace: unsafe fn(*mut ReadStringVisitor, *const TqJSModuleNamespace),
    pub VisitJSDeferredModuleNamespace: unsafe fn(*mut ReadStringVisitor, *const TqJSDeferredModuleNamespace),
    pub VisitScriptOrModule: unsafe fn(*mut ReadStringVisitor, *const TqScriptOrModule),
    pub VisitTrue: unsafe fn(*mut ReadStringVisitor, *const TqTrue),
    pub VisitFalse: unsafe fn(*mut ReadStringVisitor, *const TqFalse),
    pub VisitSmallOrderedHashTable: unsafe fn(*mut ReadStringVisitor, *const TqSmallOrderedHashTable),
    pub VisitSmallOrderedHashSet: unsafe fn(*mut ReadStringVisitor, *const TqSmallOrderedHashSet),
    pub VisitSmallOrderedHashMap: unsafe fn(*mut ReadStringVisitor, *const TqSmallOrderedHashMap),
    pub VisitSmallOrderedNameDictionary: unsafe fn(*mut ReadStringVisitor, *const TqSmallOrderedNameDictionary),
    pub VisitPromiseReaction: unsafe fn(*mut ReadStringVisitor, *const TqPromiseReaction),
    pub VisitPromiseReactionJobTask: unsafe fn(*mut ReadStringVisitor, *const TqPromiseReactionJobTask),
    pub VisitPromiseFulfillReactionJobTask: unsafe fn(*mut ReadStringVisitor, *const TqPromiseFulfillReactionJobTask),
    pub VisitPromiseRejectReactionJobTask: unsafe fn(*mut ReadStringVisitor, *const TqPromiseRejectReactionJobTask),
    pub VisitPromiseResolveThenableJobTask: unsafe fn(*mut ReadStringVisitor, *const TqPromiseResolveThenableJobTask),
    pub VisitPropertyArray: unsafe fn(*mut ReadStringVisitor, *const TqPropertyArray),
    pub VisitPropertyCell: unsafe fn(*mut ReadStringVisitor, *const TqPropertyCell),
    pub VisitPropertyDescriptorObject: unsafe fn(*mut ReadStringVisitor, *const TqPropertyDescriptorObject),
    pub VisitPrototypeInfo: unsafe fn(*mut ReadStringVisitor, *const TqPrototypeInfo),
    pub VisitScript: unsafe fn(*mut ReadStringVisitor, *const TqScript),
    pub VisitPreparseData: unsafe fn(*mut ReadStringVisitor, *const TqPreparseData),
    pub VisitInterpreterData: unsafe fn(*mut ReadStringVisitor, *const TqInterpreterData),
    pub VisitSharedFunctionInfo: unsafe fn(*mut ReadStringVisitor, *const TqSharedFunctionInfo),
    pub VisitSharedFunctionInfoWrapper: unsafe fn(*mut ReadStringVisitor, *const TqSharedFunctionInfoWrapper),
    pub VisitUncompiledData: unsafe fn(*mut ReadStringVisitor, *const TqUncompiledData),
    pub VisitUncompiledDataWithoutPreparseData:
        unsafe fn(*mut ReadStringVisitor, *const TqUncompiledDataWithoutPreparseData),
    pub VisitUncompiledDataWithPreparseData: unsafe fn(*mut ReadStringVisitor, *const TqUncompiledDataWithPreparseData),
    pub VisitUncompiledDataWithoutPreparseDataWithJob:
        unsafe fn(*mut ReadStringVisitor, *const TqUncompiledDataWithoutPreparseDataWithJob),
    pub VisitUncompiledDataWithPreparseDataAndJob:
        unsafe fn(*mut ReadStringVisitor, *const TqUncompiledDataWithPreparseDataAndJob),
    pub VisitOnHeapBasicBlockProfilerData: unsafe fn(*mut ReadStringVisitor, *const TqOnHeapBasicBlockProfilerData),
    pub VisitSourceTextModule: unsafe fn(*mut ReadStringVisitor, *const TqSourceTextModule),
    pub VisitModuleRequest: unsafe fn(*mut ReadStringVisitor, *const TqModuleRequest),
    pub VisitSourceTextModuleInfoEntry: unsafe fn(*mut ReadStringVisitor, *const TqSourceTextModuleInfoEntry),
    pub VisitConsString: unsafe fn(*mut ReadStringVisitor, *const TqConsString),
    pub VisitExternalString: unsafe fn(*mut ReadStringVisitor, *const TqExternalString),
    pub VisitExternalOneByteString: unsafe fn(*mut ReadStringVisitor, *const TqExternalOneByteString),
    pub VisitExternalTwoByteString: unsafe fn(*mut ReadStringVisitor, *const TqExternalTwoByteString),
    pub VisitInternalizedString: unsafe fn(*mut ReadStringVisitor, *const TqInternalizedString),
    pub VisitSeqString: unsafe fn(*mut ReadStringVisitor, *const TqSeqString),
    pub VisitSeqOneByteString: unsafe fn(*mut ReadStringVisitor, *const TqSeqOneByteString),
    pub VisitSeqTwoByteString: unsafe fn(*mut ReadStringVisitor, *const TqSeqTwoByteString),
    pub VisitSlicedString: unsafe fn(*mut ReadStringVisitor, *const TqSlicedString),
    pub VisitThinString: unsafe fn(*mut ReadStringVisitor, *const TqThinString),
    pub VisitForInEnumeratorHolder: unsafe fn(*mut ReadStringVisitor, *const TqForInEnumeratorHolder),
    pub VisitSwissNameDictionary: unsafe fn(*mut ReadStringVisitor, *const TqSwissNameDictionary),
    pub VisitSyntheticModule: unsafe fn(*mut ReadStringVisitor, *const TqSyntheticModule),
    pub VisitTemplateObjectDescription: unsafe fn(*mut ReadStringVisitor, *const TqTemplateObjectDescription),
    pub VisitFunctionTemplateRareData: unsafe fn(*mut ReadStringVisitor, *const TqFunctionTemplateRareData),
    pub VisitObjectTemplateInfo: unsafe fn(*mut ReadStringVisitor, *const TqObjectTemplateInfo),
    pub VisitDictionaryTemplateInfo: unsafe fn(*mut ReadStringVisitor, *const TqDictionaryTemplateInfo),
    pub VisitTurbofanType: unsafe fn(*mut ReadStringVisitor, *const TqTurbofanType),
    pub VisitTurbofanBitsetType: unsafe fn(*mut ReadStringVisitor, *const TqTurbofanBitsetType),
    pub VisitTurbofanUnionType: unsafe fn(*mut ReadStringVisitor, *const TqTurbofanUnionType),
    pub VisitTurbofanRangeType: unsafe fn(*mut ReadStringVisitor, *const TqTurbofanRangeType),
    pub VisitTurbofanHeapConstantType: unsafe fn(*mut ReadStringVisitor, *const TqTurbofanHeapConstantType),
    pub VisitTurbofanOtherNumberConstantType:
        unsafe fn(*mut ReadStringVisitor, *const TqTurbofanOtherNumberConstantType),
    pub VisitTurboshaftType: unsafe fn(*mut ReadStringVisitor, *const TqTurboshaftType),
    pub VisitTurboshaftWord32Type: unsafe fn(*mut ReadStringVisitor, *const TqTurboshaftWord32Type),
    pub VisitTurboshaftWord32RangeType: unsafe fn(*mut ReadStringVisitor, *const TqTurboshaftWord32RangeType),
    pub VisitTurboshaftWord32SetType: unsafe fn(*mut ReadStringVisitor, *const TqTurboshaftWord32SetType),
    pub VisitTurboshaftWord64Type: unsafe fn(*mut ReadStringVisitor, *const TqTurboshaftWord64Type),
    pub VisitTurboshaftWord64RangeType: unsafe fn(*mut ReadStringVisitor, *const TqTurboshaftWord64RangeType),
    pub VisitTurboshaftWord64SetType: unsafe fn(*mut ReadStringVisitor, *const TqTurboshaftWord64SetType),
    pub VisitTurboshaftFloat64Type: unsafe fn(*mut ReadStringVisitor, *const TqTurboshaftFloat64Type),
    pub VisitTurboshaftFloat64RangeType: unsafe fn(*mut ReadStringVisitor, *const TqTurboshaftFloat64RangeType),
    pub VisitTurboshaftFloat64SetType: unsafe fn(*mut ReadStringVisitor, *const TqTurboshaftFloat64SetType),
    pub VisitSortState: unsafe fn(*mut ReadStringVisitor, *const TqSortState),
    pub VisitJSV8BreakIterator: unsafe fn(*mut ReadStringVisitor, *const TqJSV8BreakIterator),
    pub VisitJSCollator: unsafe fn(*mut ReadStringVisitor, *const TqJSCollator),
    pub VisitJSDateTimeFormat: unsafe fn(*mut ReadStringVisitor, *const TqJSDateTimeFormat),
    pub VisitJSDisplayNames: unsafe fn(*mut ReadStringVisitor, *const TqJSDisplayNames),
    pub VisitJSDurationFormat: unsafe fn(*mut ReadStringVisitor, *const TqJSDurationFormat),
    pub VisitJSListFormat: unsafe fn(*mut ReadStringVisitor, *const TqJSListFormat),
    pub VisitJSLocale: unsafe fn(*mut ReadStringVisitor, *const TqJSLocale),
    pub VisitJSNumberFormat: unsafe fn(*mut ReadStringVisitor, *const TqJSNumberFormat),
    pub VisitJSPluralRules: unsafe fn(*mut ReadStringVisitor, *const TqJSPluralRules),
    pub VisitJSRelativeTimeFormat: unsafe fn(*mut ReadStringVisitor, *const TqJSRelativeTimeFormat),
    pub VisitJSSegmentIterator: unsafe fn(*mut ReadStringVisitor, *const TqJSSegmentIterator),
    pub VisitJSSegmentDataObject: unsafe fn(*mut ReadStringVisitor, *const TqJSSegmentDataObject),
    pub VisitJSSegmentDataObjectWithIsWordLike:
        unsafe fn(*mut ReadStringVisitor, *const TqJSSegmentDataObjectWithIsWordLike),
    pub VisitJSSegmenter: unsafe fn(*mut ReadStringVisitor, *const TqJSSegmenter),
    pub VisitJSSegments: unsafe fn(*mut ReadStringVisitor, *const TqJSSegments),
    pub VisitJSTemporalDuration: unsafe fn(*mut ReadStringVisitor, *const TqJSTemporalDuration),
    pub VisitJSTemporalInstant: unsafe fn(*mut ReadStringVisitor, *const TqJSTemporalInstant),
    pub VisitJSTemporalPlainDateTime: unsafe fn(*mut ReadStringVisitor, *const TqJSTemporalPlainDateTime),
    pub VisitJSTemporalPlainDate: unsafe fn(*mut ReadStringVisitor, *const TqJSTemporalPlainDate),
    pub VisitJSTemporalPlainMonthDay: unsafe fn(*mut ReadStringVisitor, *const TqJSTemporalPlainMonthDay),
    pub VisitJSTemporalPlainTime: unsafe fn(*mut ReadStringVisitor, *const TqJSTemporalPlainTime),
    pub VisitJSTemporalPlainYearMonth: unsafe fn(*mut ReadStringVisitor, *const TqJSTemporalPlainYearMonth),
    pub VisitJSTemporalZonedDateTime: unsafe fn(*mut ReadStringVisitor, *const TqJSTemporalZonedDateTime),
    pub VisitWasmImportData: unsafe fn(*mut ReadStringVisitor, *const TqWasmImportData),
    pub VisitWasmInstanceObject: unsafe fn(*mut ReadStringVisitor, *const TqWasmInstanceObject),
    pub VisitWasmFastApiCallData: unsafe fn(*mut ReadStringVisitor, *const TqWasmFastApiCallData),
    pub VisitWasmInternalFunction: unsafe fn(*mut ReadStringVisitor, *const TqWasmInternalFunction),
    pub VisitWasmFunctionData: unsafe fn(*mut ReadStringVisitor, *const TqWasmFunctionData),
    pub VisitWasmExportedFunctionData: unsafe fn(*mut ReadStringVisitor, *const TqWasmExportedFunctionData),
    pub VisitWasmCapiFunctionData: unsafe fn(*mut ReadStringVisitor, *const TqWasmCapiFunctionData),
    pub VisitWasmResumeData: unsafe fn(*mut ReadStringVisitor, *const TqWasmResumeData),
    pub VisitWasmSuspenderObject: unsafe fn(*mut ReadStringVisitor, *const TqWasmSuspenderObject),
    pub VisitWasmContinuationObject: unsafe fn(*mut ReadStringVisitor, *const TqWasmContinuationObject),
    pub VisitWasmStackObject: unsafe fn(*mut ReadStringVisitor, *const TqWasmStackObject),
    pub VisitWasmExceptionTag: unsafe fn(*mut ReadStringVisitor, *const TqWasmExceptionTag),
    pub VisitWasmModuleObject: unsafe fn(*mut ReadStringVisitor, *const TqWasmModuleObject),
    pub VisitWasmTableObject: unsafe fn(*mut ReadStringVisitor, *const TqWasmTableObject),
    pub VisitWasmMemoryObject: unsafe fn(*mut ReadStringVisitor, *const TqWasmMemoryObject),
    pub VisitWasmGlobalObject: unsafe fn(*mut ReadStringVisitor, *const TqWasmGlobalObject),
    pub VisitWasmTagObject: unsafe fn(*mut ReadStringVisitor, *const TqWasmTagObject),
    pub VisitWasmTypeInfo: unsafe fn(*mut ReadStringVisitor, *const TqWasmTypeInfo),
    pub VisitWasmObject: unsafe fn(*mut ReadStringVisitor, *const TqWasmObject),
    pub VisitWasmStruct: unsafe fn(*mut ReadStringVisitor, *const TqWasmStruct),
    pub VisitWasmArray: unsafe fn(*mut ReadStringVisitor, *const TqWasmArray),
    pub VisitWasmCustomMap: unsafe fn(*mut ReadStringVisitor, *const TqWasmCustomMap),
    pub VisitWasmCustomMapWrapper: unsafe fn(*mut ReadStringVisitor, *const TqWasmCustomMapWrapper),
    pub VisitWasmStringViewIter: unsafe fn(*mut ReadStringVisitor, *const TqWasmStringViewIter),
    pub VisitWasmSuspendingObject: unsafe fn(*mut ReadStringVisitor, *const TqWasmSuspendingObject),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadStringVisitor {
    pub base: TqObjectVisitor,
    /// Result string.
    pub string_: u16string,
    pub accessor_: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    pub heap_addresses_: *const HeapAddresses,
    /// Index of next char to read.
    pub index_: i32,
    /// Don't read past this index (set by SlicedString).
    pub limit_: i32,
    /// Whether to stop further work.
    pub done_: bool,
    /// Whether an error was encountered before any valid data.
    pub failed_: bool,
    /// If the string's characters are in a contiguous block of memory (including
    /// sequential strings, external strings where we could determine the raw data
    /// location, and thin or sliced strings pointing to either of those), then
    /// after this visitor has run, the character data's address, size per
    /// character, and number of characters will be present in the following
    /// fields.
    pub raw_characters_address_: usize,
    pub size_per_character_: i32,
    pub num_characters_: i32,
}

impl rt::Destroy for ReadStringVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReadStringVisitor) { ReadStringVisitor::dtor(this) }
}

pub static ReadStringVisitor_VTABLE: rt::Const<(rt::VTable<ReadStringVisitor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ReadStringVisitor_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ReadStringVisitor_vtable {
            VisitObject: ReadStringVisitor::VisitObject,
            VisitHeapObject: |p0, p1| unsafe { TqObjectVisitor::VisitHeapObject(p0 as *mut TqObjectVisitor, p1) },
            VisitFixedArrayBase: |p0, p1| unsafe {
                TqObjectVisitor::VisitFixedArrayBase(p0 as *mut TqObjectVisitor, p1)
            },
            VisitFixedArray: |p0, p1| unsafe { TqObjectVisitor::VisitFixedArray(p0 as *mut TqObjectVisitor, p1) },
            VisitPrimitiveHeapObject: |p0, p1| unsafe {
                TqObjectVisitor::VisitPrimitiveHeapObject(p0 as *mut TqObjectVisitor, p1)
            },
            VisitHeapNumber: |p0, p1| unsafe { TqObjectVisitor::VisitHeapNumber(p0 as *mut TqObjectVisitor, p1) },
            VisitName: |p0, p1| unsafe { TqObjectVisitor::VisitName(p0 as *mut TqObjectVisitor, p1) },
            VisitString: |p0, p1| unsafe { TqObjectVisitor::VisitString(p0 as *mut TqObjectVisitor, p1) },
            VisitSymbol: |p0, p1| unsafe { TqObjectVisitor::VisitSymbol(p0 as *mut TqObjectVisitor, p1) },
            VisitOddball: |p0, p1| unsafe { TqObjectVisitor::VisitOddball(p0 as *mut TqObjectVisitor, p1) },
            VisitBoolean: |p0, p1| unsafe { TqObjectVisitor::VisitBoolean(p0 as *mut TqObjectVisitor, p1) },
            VisitNull: |p0, p1| unsafe { TqObjectVisitor::VisitNull(p0 as *mut TqObjectVisitor, p1) },
            VisitUndefined: |p0, p1| unsafe { TqObjectVisitor::VisitUndefined(p0 as *mut TqObjectVisitor, p1) },
            VisitJSReceiver: |p0, p1| unsafe { TqObjectVisitor::VisitJSReceiver(p0 as *mut TqObjectVisitor, p1) },
            VisitContext: |p0, p1| unsafe { TqObjectVisitor::VisitContext(p0 as *mut TqObjectVisitor, p1) },
            VisitJSObject: |p0, p1| unsafe { TqObjectVisitor::VisitJSObject(p0 as *mut TqObjectVisitor, p1) },
            VisitJSObjectWithEmbedderSlots: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSObjectWithEmbedderSlots(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSPromise: |p0, p1| unsafe { TqObjectVisitor::VisitJSPromise(p0 as *mut TqObjectVisitor, p1) },
            VisitJSFunctionOrBoundFunctionOrWrappedFunction: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSFunctionOrBoundFunctionOrWrappedFunction(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSFunction: |p0, p1| unsafe { TqObjectVisitor::VisitJSFunction(p0 as *mut TqObjectVisitor, p1) },
            VisitTrustedObject: |p0, p1| unsafe { TqObjectVisitor::VisitTrustedObject(p0 as *mut TqObjectVisitor, p1) },
            VisitWeakFixedArray: |p0, p1| unsafe {
                TqObjectVisitor::VisitWeakFixedArray(p0 as *mut TqObjectVisitor, p1)
            },
            VisitForeign: |p0, p1| unsafe { TqObjectVisitor::VisitForeign(p0 as *mut TqObjectVisitor, p1) },
            VisitJSProxy: |p0, p1| unsafe { TqObjectVisitor::VisitJSProxy(p0 as *mut TqObjectVisitor, p1) },
            VisitJSBoundFunction: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSBoundFunction(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSWrappedFunction: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSWrappedFunction(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSAPIObjectWithEmbedderSlots: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSAPIObjectWithEmbedderSlots(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSCustomElementsObject: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSCustomElementsObject(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSSpecialObject: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSSpecialObject(p0 as *mut TqObjectVisitor, p1)
            },
            VisitMap: |p0, p1| unsafe { TqObjectVisitor::VisitMap(p0 as *mut TqObjectVisitor, p1) },
            VisitWeakCell: |p0, p1| unsafe { TqObjectVisitor::VisitWeakCell(p0 as *mut TqObjectVisitor, p1) },
            VisitTemplateInfo: |p0, p1| unsafe { TqObjectVisitor::VisitTemplateInfo(p0 as *mut TqObjectVisitor, p1) },
            VisitTemplateInfoWithProperties: |p0, p1| unsafe {
                TqObjectVisitor::VisitTemplateInfoWithProperties(p0 as *mut TqObjectVisitor, p1)
            },
            VisitFunctionTemplateInfo: |p0, p1| unsafe {
                TqObjectVisitor::VisitFunctionTemplateInfo(p0 as *mut TqObjectVisitor, p1)
            },
            VisitWasmFuncRef: |p0, p1| unsafe { TqObjectVisitor::VisitWasmFuncRef(p0 as *mut TqObjectVisitor, p1) },
            VisitWasmNull: |p0, p1| unsafe { TqObjectVisitor::VisitWasmNull(p0 as *mut TqObjectVisitor, p1) },
            VisitJSCollection: |p0, p1| unsafe { TqObjectVisitor::VisitJSCollection(p0 as *mut TqObjectVisitor, p1) },
            VisitJSSet: |p0, p1| unsafe { TqObjectVisitor::VisitJSSet(p0 as *mut TqObjectVisitor, p1) },
            VisitJSMap: |p0, p1| unsafe { TqObjectVisitor::VisitJSMap(p0 as *mut TqObjectVisitor, p1) },
            VisitStruct: |p0, p1| unsafe { TqObjectVisitor::VisitStruct(p0 as *mut TqObjectVisitor, p1) },
            VisitPromiseCapability: |p0, p1| unsafe {
                TqObjectVisitor::VisitPromiseCapability(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSArrayBufferView: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSArrayBufferView(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSTypedArray: |p0, p1| unsafe { TqObjectVisitor::VisitJSTypedArray(p0 as *mut TqObjectVisitor, p1) },
            VisitDataHandler: |p0, p1| unsafe { TqObjectVisitor::VisitDataHandler(p0 as *mut TqObjectVisitor, p1) },
            VisitInterceptorInfo: |p0, p1| unsafe {
                TqObjectVisitor::VisitInterceptorInfo(p0 as *mut TqObjectVisitor, p1)
            },
            VisitAccessCheckInfo: |p0, p1| unsafe {
                TqObjectVisitor::VisitAccessCheckInfo(p0 as *mut TqObjectVisitor, p1)
            },
            VisitAccessorInfo: |p0, p1| unsafe { TqObjectVisitor::VisitAccessorInfo(p0 as *mut TqObjectVisitor, p1) },
            VisitJSArgumentsObject: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSArgumentsObject(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSSloppyArgumentsObject: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSSloppyArgumentsObject(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSStrictArgumentsObject: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSStrictArgumentsObject(p0 as *mut TqObjectVisitor, p1)
            },
            VisitSloppyArgumentsElements: |p0, p1| unsafe {
                TqObjectVisitor::VisitSloppyArgumentsElements(p0 as *mut TqObjectVisitor, p1)
            },
            VisitAliasedArgumentsEntry: |p0, p1| unsafe {
                TqObjectVisitor::VisitAliasedArgumentsEntry(p0 as *mut TqObjectVisitor, p1)
            },
            VisitCallSiteInfo: |p0, p1| unsafe { TqObjectVisitor::VisitCallSiteInfo(p0 as *mut TqObjectVisitor, p1) },
            VisitCell: |p0, p1| unsafe { TqObjectVisitor::VisitCell(p0 as *mut TqObjectVisitor, p1) },
            VisitWeakArrayList: |p0, p1| unsafe { TqObjectVisitor::VisitWeakArrayList(p0 as *mut TqObjectVisitor, p1) },
            VisitExposedTrustedObject: |p0, p1| unsafe {
                TqObjectVisitor::VisitExposedTrustedObject(p0 as *mut TqObjectVisitor, p1)
            },
            VisitBytecodeArray: |p0, p1| unsafe { TqObjectVisitor::VisitBytecodeArray(p0 as *mut TqObjectVisitor, p1) },
            VisitBytecodeWrapper: |p0, p1| unsafe {
                TqObjectVisitor::VisitBytecodeWrapper(p0 as *mut TqObjectVisitor, p1)
            },
            VisitScriptContextTable: |p0, p1| unsafe {
                TqObjectVisitor::VisitScriptContextTable(p0 as *mut TqObjectVisitor, p1)
            },
            VisitContextCell: |p0, p1| unsafe { TqObjectVisitor::VisitContextCell(p0 as *mut TqObjectVisitor, p1) },
            VisitScopeInfo: |p0, p1| unsafe { TqObjectVisitor::VisitScopeInfo(p0 as *mut TqObjectVisitor, p1) },
            VisitFixedDoubleArray: |p0, p1| unsafe {
                TqObjectVisitor::VisitFixedDoubleArray(p0 as *mut TqObjectVisitor, p1)
            },
            VisitByteArray: |p0, p1| unsafe { TqObjectVisitor::VisitByteArray(p0 as *mut TqObjectVisitor, p1) },
            VisitRegExpMatchInfo: |p0, p1| unsafe {
                TqObjectVisitor::VisitRegExpMatchInfo(p0 as *mut TqObjectVisitor, p1)
            },
            VisitCppHeapExternalObject: |p0, p1| unsafe {
                TqObjectVisitor::VisitCppHeapExternalObject(p0 as *mut TqObjectVisitor, p1)
            },
            VisitBreakPoint: |p0, p1| unsafe { TqObjectVisitor::VisitBreakPoint(p0 as *mut TqObjectVisitor, p1) },
            VisitBreakPointInfo: |p0, p1| unsafe {
                TqObjectVisitor::VisitBreakPointInfo(p0 as *mut TqObjectVisitor, p1)
            },
            VisitDebugInfo: |p0, p1| unsafe { TqObjectVisitor::VisitDebugInfo(p0 as *mut TqObjectVisitor, p1) },
            VisitCoverageInfo: |p0, p1| unsafe { TqObjectVisitor::VisitCoverageInfo(p0 as *mut TqObjectVisitor, p1) },
            VisitStackFrameInfo: |p0, p1| unsafe {
                TqObjectVisitor::VisitStackFrameInfo(p0 as *mut TqObjectVisitor, p1)
            },
            VisitStackTraceInfo: |p0, p1| unsafe {
                TqObjectVisitor::VisitStackTraceInfo(p0 as *mut TqObjectVisitor, p1)
            },
            VisitErrorStackData: |p0, p1| unsafe {
                TqObjectVisitor::VisitErrorStackData(p0 as *mut TqObjectVisitor, p1)
            },
            VisitDebugScriptScopeInfo: |p0, p1| unsafe {
                TqObjectVisitor::VisitDebugScriptScopeInfo(p0 as *mut TqObjectVisitor, p1)
            },
            VisitEnumCache: |p0, p1| unsafe { TqObjectVisitor::VisitEnumCache(p0 as *mut TqObjectVisitor, p1) },
            VisitDescriptorArray: |p0, p1| unsafe {
                TqObjectVisitor::VisitDescriptorArray(p0 as *mut TqObjectVisitor, p1)
            },
            VisitEmbedderDataArray: |p0, p1| unsafe {
                TqObjectVisitor::VisitEmbedderDataArray(p0 as *mut TqObjectVisitor, p1)
            },
            VisitFeedbackCell: |p0, p1| unsafe { TqObjectVisitor::VisitFeedbackCell(p0 as *mut TqObjectVisitor, p1) },
            VisitClosureFeedbackCellArray: |p0, p1| unsafe {
                TqObjectVisitor::VisitClosureFeedbackCellArray(p0 as *mut TqObjectVisitor, p1)
            },
            VisitFeedbackVector: |p0, p1| unsafe {
                TqObjectVisitor::VisitFeedbackVector(p0 as *mut TqObjectVisitor, p1)
            },
            VisitFeedbackMetadata: |p0, p1| unsafe {
                TqObjectVisitor::VisitFeedbackMetadata(p0 as *mut TqObjectVisitor, p1)
            },
            VisitTrustedFixedArrayBase: |p0, p1| unsafe {
                TqObjectVisitor::VisitTrustedFixedArrayBase(p0 as *mut TqObjectVisitor, p1)
            },
            VisitTrustedFixedArray: |p0, p1| unsafe {
                TqObjectVisitor::VisitTrustedFixedArray(p0 as *mut TqObjectVisitor, p1)
            },
            VisitProtectedFixedArray: |p0, p1| unsafe {
                TqObjectVisitor::VisitProtectedFixedArray(p0 as *mut TqObjectVisitor, p1)
            },
            VisitWeakHomomorphicFixedArray: |p0, p1| unsafe {
                TqObjectVisitor::VisitWeakHomomorphicFixedArray(p0 as *mut TqObjectVisitor, p1)
            },
            VisitTrustedWeakFixedArray: |p0, p1| unsafe {
                TqObjectVisitor::VisitTrustedWeakFixedArray(p0 as *mut TqObjectVisitor, p1)
            },
            VisitProtectedWeakFixedArray: |p0, p1| unsafe {
                TqObjectVisitor::VisitProtectedWeakFixedArray(p0 as *mut TqObjectVisitor, p1)
            },
            VisitArrayList: |p0, p1| unsafe { TqObjectVisitor::VisitArrayList(p0 as *mut TqObjectVisitor, p1) },
            VisitTrustedByteArray: |p0, p1| unsafe {
                TqObjectVisitor::VisitTrustedByteArray(p0 as *mut TqObjectVisitor, p1)
            },
            VisitTrustedForeign: |p0, p1| unsafe {
                TqObjectVisitor::VisitTrustedForeign(p0 as *mut TqObjectVisitor, p1)
            },
            VisitUninitializedHeapNumber: |p0, p1| unsafe {
                TqObjectVisitor::VisitUninitializedHeapNumber(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSArrayBuffer: |p0, p1| unsafe { TqObjectVisitor::VisitJSArrayBuffer(p0 as *mut TqObjectVisitor, p1) },
            VisitJSDetachedTypedArray: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSDetachedTypedArray(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSDataViewOrRabGsabDataView: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSDataViewOrRabGsabDataView(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSDataView: |p0, p1| unsafe { TqObjectVisitor::VisitJSDataView(p0 as *mut TqObjectVisitor, p1) },
            VisitJSRabGsabDataView: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSRabGsabDataView(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSFunctionWithPrototype: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSFunctionWithPrototype(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSArrayIterator: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSArrayIterator(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSArray: |p0, p1| unsafe { TqObjectVisitor::VisitJSArray(p0 as *mut TqObjectVisitor, p1) },
            VisitTemplateLiteralObject: |p0, p1| unsafe {
                TqObjectVisitor::VisitTemplateLiteralObject(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSCollectionIterator: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSCollectionIterator(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSWeakCollection: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSWeakCollection(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSWeakSet: |p0, p1| unsafe { TqObjectVisitor::VisitJSWeakSet(p0 as *mut TqObjectVisitor, p1) },
            VisitJSWeakMap: |p0, p1| unsafe { TqObjectVisitor::VisitJSWeakMap(p0 as *mut TqObjectVisitor, p1) },
            VisitJSMapIterator: |p0, p1| unsafe { TqObjectVisitor::VisitJSMapIterator(p0 as *mut TqObjectVisitor, p1) },
            VisitJSSetIterator: |p0, p1| unsafe { TqObjectVisitor::VisitJSSetIterator(p0 as *mut TqObjectVisitor, p1) },
            VisitJSDisposableStackBase: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSDisposableStackBase(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSSyncDisposableStack: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSSyncDisposableStack(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSAsyncDisposableStack: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSAsyncDisposableStack(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSFunctionWithoutPrototype: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSFunctionWithoutPrototype(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSGeneratorObject: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSGeneratorObject(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSAsyncFunctionObject: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSAsyncFunctionObject(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSAsyncGeneratorObject: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSAsyncGeneratorObject(p0 as *mut TqObjectVisitor, p1)
            },
            VisitAsyncGeneratorRequest: |p0, p1| unsafe {
                TqObjectVisitor::VisitAsyncGeneratorRequest(p0 as *mut TqObjectVisitor, p1)
            },
            VisitExtendedMap: |p0, p1| unsafe { TqObjectVisitor::VisitExtendedMap(p0 as *mut TqObjectVisitor, p1) },
            VisitJSInterceptorMap: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSInterceptorMap(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSIteratorHelper: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSIteratorHelper(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSIteratorHelperSimple: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSIteratorHelperSimple(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSIteratorMapHelper: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSIteratorMapHelper(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSIteratorFilterHelper: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSIteratorFilterHelper(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSIteratorTakeHelper: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSIteratorTakeHelper(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSIteratorDropHelper: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSIteratorDropHelper(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSIteratorFlatMapHelper: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSIteratorFlatMapHelper(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSIteratorConcatHelper: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSIteratorConcatHelper(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSIteratorZipHelper: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSIteratorZipHelper(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSIteratorZipKeyedHelper: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSIteratorZipKeyedHelper(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSExternalObject: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSExternalObject(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSGlobalProxy: |p0, p1| unsafe { TqObjectVisitor::VisitJSGlobalProxy(p0 as *mut TqObjectVisitor, p1) },
            VisitJSGlobalObject: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSGlobalObject(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSPrimitiveWrapper: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSPrimitiveWrapper(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSMessageObject: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSMessageObject(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSDate: |p0, p1| unsafe { TqObjectVisitor::VisitJSDate(p0 as *mut TqObjectVisitor, p1) },
            VisitJSAsyncFromSyncIterator: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSAsyncFromSyncIterator(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSStringIterator: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSStringIterator(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSValidIteratorWrapper: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSValidIteratorWrapper(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSProxyRevocableResult: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSProxyRevocableResult(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSRawJson: |p0, p1| unsafe { TqObjectVisitor::VisitJSRawJson(p0 as *mut TqObjectVisitor, p1) },
            VisitJSRegExpStringIterator: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSRegExpStringIterator(p0 as *mut TqObjectVisitor, p1)
            },
            VisitRegExpData: |p0, p1| unsafe { TqObjectVisitor::VisitRegExpData(p0 as *mut TqObjectVisitor, p1) },
            VisitAtomRegExpData: |p0, p1| unsafe {
                TqObjectVisitor::VisitAtomRegExpData(p0 as *mut TqObjectVisitor, p1)
            },
            VisitIrRegExpData: |p0, p1| unsafe { TqObjectVisitor::VisitIrRegExpData(p0 as *mut TqObjectVisitor, p1) },
            VisitRegExpDataWrapper: |p0, p1| unsafe {
                TqObjectVisitor::VisitRegExpDataWrapper(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSRegExp: |p0, p1| unsafe { TqObjectVisitor::VisitJSRegExp(p0 as *mut TqObjectVisitor, p1) },
            VisitJSRegExpResult: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSRegExpResult(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSRegExpResultWithIndices: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSRegExpResultWithIndices(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSRegExpResultIndices: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSRegExpResultIndices(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSShadowRealm: |p0, p1| unsafe { TqObjectVisitor::VisitJSShadowRealm(p0 as *mut TqObjectVisitor, p1) },
            VisitJSFinalizationRegistry: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSFinalizationRegistry(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSWeakRef: |p0, p1| unsafe { TqObjectVisitor::VisitJSWeakRef(p0 as *mut TqObjectVisitor, p1) },
            VisitObjectBoilerplateDescription: |p0, p1| unsafe {
                TqObjectVisitor::VisitObjectBoilerplateDescription(p0 as *mut TqObjectVisitor, p1)
            },
            VisitArrayBoilerplateDescription: |p0, p1| unsafe {
                TqObjectVisitor::VisitArrayBoilerplateDescription(p0 as *mut TqObjectVisitor, p1)
            },
            VisitRegExpBoilerplateDescription: |p0, p1| unsafe {
                TqObjectVisitor::VisitRegExpBoilerplateDescription(p0 as *mut TqObjectVisitor, p1)
            },
            VisitClassBoilerplate: |p0, p1| unsafe {
                TqObjectVisitor::VisitClassBoilerplate(p0 as *mut TqObjectVisitor, p1)
            },
            VisitPrototypeSharedClosureInfo: |p0, p1| unsafe {
                TqObjectVisitor::VisitPrototypeSharedClosureInfo(p0 as *mut TqObjectVisitor, p1)
            },
            VisitCppGCManagedBase: |p0, p1| unsafe {
                TqObjectVisitor::VisitCppGCManagedBase(p0 as *mut TqObjectVisitor, p1)
            },
            VisitMegaDomHandler: |p0, p1| unsafe {
                TqObjectVisitor::VisitMegaDomHandler(p0 as *mut TqObjectVisitor, p1)
            },
            VisitMicrotask: |p0, p1| unsafe { TqObjectVisitor::VisitMicrotask(p0 as *mut TqObjectVisitor, p1) },
            VisitCallbackTask: |p0, p1| unsafe { TqObjectVisitor::VisitCallbackTask(p0 as *mut TqObjectVisitor, p1) },
            VisitCallableTask: |p0, p1| unsafe { TqObjectVisitor::VisitCallableTask(p0 as *mut TqObjectVisitor, p1) },
            VisitAsyncResumeTask: |p0, p1| unsafe {
                TqObjectVisitor::VisitAsyncResumeTask(p0 as *mut TqObjectVisitor, p1)
            },
            VisitModule: |p0, p1| unsafe { TqObjectVisitor::VisitModule(p0 as *mut TqObjectVisitor, p1) },
            VisitJSModuleNamespace: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSModuleNamespace(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSDeferredModuleNamespace: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSDeferredModuleNamespace(p0 as *mut TqObjectVisitor, p1)
            },
            VisitScriptOrModule: |p0, p1| unsafe {
                TqObjectVisitor::VisitScriptOrModule(p0 as *mut TqObjectVisitor, p1)
            },
            VisitTrue: |p0, p1| unsafe { TqObjectVisitor::VisitTrue(p0 as *mut TqObjectVisitor, p1) },
            VisitFalse: |p0, p1| unsafe { TqObjectVisitor::VisitFalse(p0 as *mut TqObjectVisitor, p1) },
            VisitSmallOrderedHashTable: |p0, p1| unsafe {
                TqObjectVisitor::VisitSmallOrderedHashTable(p0 as *mut TqObjectVisitor, p1)
            },
            VisitSmallOrderedHashSet: |p0, p1| unsafe {
                TqObjectVisitor::VisitSmallOrderedHashSet(p0 as *mut TqObjectVisitor, p1)
            },
            VisitSmallOrderedHashMap: |p0, p1| unsafe {
                TqObjectVisitor::VisitSmallOrderedHashMap(p0 as *mut TqObjectVisitor, p1)
            },
            VisitSmallOrderedNameDictionary: |p0, p1| unsafe {
                TqObjectVisitor::VisitSmallOrderedNameDictionary(p0 as *mut TqObjectVisitor, p1)
            },
            VisitPromiseReaction: |p0, p1| unsafe {
                TqObjectVisitor::VisitPromiseReaction(p0 as *mut TqObjectVisitor, p1)
            },
            VisitPromiseReactionJobTask: |p0, p1| unsafe {
                TqObjectVisitor::VisitPromiseReactionJobTask(p0 as *mut TqObjectVisitor, p1)
            },
            VisitPromiseFulfillReactionJobTask: |p0, p1| unsafe {
                TqObjectVisitor::VisitPromiseFulfillReactionJobTask(p0 as *mut TqObjectVisitor, p1)
            },
            VisitPromiseRejectReactionJobTask: |p0, p1| unsafe {
                TqObjectVisitor::VisitPromiseRejectReactionJobTask(p0 as *mut TqObjectVisitor, p1)
            },
            VisitPromiseResolveThenableJobTask: |p0, p1| unsafe {
                TqObjectVisitor::VisitPromiseResolveThenableJobTask(p0 as *mut TqObjectVisitor, p1)
            },
            VisitPropertyArray: |p0, p1| unsafe { TqObjectVisitor::VisitPropertyArray(p0 as *mut TqObjectVisitor, p1) },
            VisitPropertyCell: |p0, p1| unsafe { TqObjectVisitor::VisitPropertyCell(p0 as *mut TqObjectVisitor, p1) },
            VisitPropertyDescriptorObject: |p0, p1| unsafe {
                TqObjectVisitor::VisitPropertyDescriptorObject(p0 as *mut TqObjectVisitor, p1)
            },
            VisitPrototypeInfo: |p0, p1| unsafe { TqObjectVisitor::VisitPrototypeInfo(p0 as *mut TqObjectVisitor, p1) },
            VisitScript: |p0, p1| unsafe { TqObjectVisitor::VisitScript(p0 as *mut TqObjectVisitor, p1) },
            VisitPreparseData: |p0, p1| unsafe { TqObjectVisitor::VisitPreparseData(p0 as *mut TqObjectVisitor, p1) },
            VisitInterpreterData: |p0, p1| unsafe {
                TqObjectVisitor::VisitInterpreterData(p0 as *mut TqObjectVisitor, p1)
            },
            VisitSharedFunctionInfo: |p0, p1| unsafe {
                TqObjectVisitor::VisitSharedFunctionInfo(p0 as *mut TqObjectVisitor, p1)
            },
            VisitSharedFunctionInfoWrapper: |p0, p1| unsafe {
                TqObjectVisitor::VisitSharedFunctionInfoWrapper(p0 as *mut TqObjectVisitor, p1)
            },
            VisitUncompiledData: |p0, p1| unsafe {
                TqObjectVisitor::VisitUncompiledData(p0 as *mut TqObjectVisitor, p1)
            },
            VisitUncompiledDataWithoutPreparseData: |p0, p1| unsafe {
                TqObjectVisitor::VisitUncompiledDataWithoutPreparseData(p0 as *mut TqObjectVisitor, p1)
            },
            VisitUncompiledDataWithPreparseData: |p0, p1| unsafe {
                TqObjectVisitor::VisitUncompiledDataWithPreparseData(p0 as *mut TqObjectVisitor, p1)
            },
            VisitUncompiledDataWithoutPreparseDataWithJob: |p0, p1| unsafe {
                TqObjectVisitor::VisitUncompiledDataWithoutPreparseDataWithJob(p0 as *mut TqObjectVisitor, p1)
            },
            VisitUncompiledDataWithPreparseDataAndJob: |p0, p1| unsafe {
                TqObjectVisitor::VisitUncompiledDataWithPreparseDataAndJob(p0 as *mut TqObjectVisitor, p1)
            },
            VisitOnHeapBasicBlockProfilerData: |p0, p1| unsafe {
                TqObjectVisitor::VisitOnHeapBasicBlockProfilerData(p0 as *mut TqObjectVisitor, p1)
            },
            VisitSourceTextModule: |p0, p1| unsafe {
                TqObjectVisitor::VisitSourceTextModule(p0 as *mut TqObjectVisitor, p1)
            },
            VisitModuleRequest: |p0, p1| unsafe { TqObjectVisitor::VisitModuleRequest(p0 as *mut TqObjectVisitor, p1) },
            VisitSourceTextModuleInfoEntry: |p0, p1| unsafe {
                TqObjectVisitor::VisitSourceTextModuleInfoEntry(p0 as *mut TqObjectVisitor, p1)
            },
            VisitConsString: ReadStringVisitor::VisitConsString,
            VisitExternalString: |p0, p1| unsafe {
                TqObjectVisitor::VisitExternalString(p0 as *mut TqObjectVisitor, p1)
            },
            VisitExternalOneByteString: ReadStringVisitor::VisitExternalOneByteString,
            VisitExternalTwoByteString: ReadStringVisitor::VisitExternalTwoByteString,
            VisitInternalizedString: |p0, p1| unsafe {
                TqObjectVisitor::VisitInternalizedString(p0 as *mut TqObjectVisitor, p1)
            },
            VisitSeqString: |p0, p1| unsafe { TqObjectVisitor::VisitSeqString(p0 as *mut TqObjectVisitor, p1) },
            VisitSeqOneByteString: ReadStringVisitor::VisitSeqOneByteString,
            VisitSeqTwoByteString: ReadStringVisitor::VisitSeqTwoByteString,
            VisitSlicedString: ReadStringVisitor::VisitSlicedString,
            VisitThinString: ReadStringVisitor::VisitThinString,
            VisitForInEnumeratorHolder: |p0, p1| unsafe {
                TqObjectVisitor::VisitForInEnumeratorHolder(p0 as *mut TqObjectVisitor, p1)
            },
            VisitSwissNameDictionary: |p0, p1| unsafe {
                TqObjectVisitor::VisitSwissNameDictionary(p0 as *mut TqObjectVisitor, p1)
            },
            VisitSyntheticModule: |p0, p1| unsafe {
                TqObjectVisitor::VisitSyntheticModule(p0 as *mut TqObjectVisitor, p1)
            },
            VisitTemplateObjectDescription: |p0, p1| unsafe {
                TqObjectVisitor::VisitTemplateObjectDescription(p0 as *mut TqObjectVisitor, p1)
            },
            VisitFunctionTemplateRareData: |p0, p1| unsafe {
                TqObjectVisitor::VisitFunctionTemplateRareData(p0 as *mut TqObjectVisitor, p1)
            },
            VisitObjectTemplateInfo: |p0, p1| unsafe {
                TqObjectVisitor::VisitObjectTemplateInfo(p0 as *mut TqObjectVisitor, p1)
            },
            VisitDictionaryTemplateInfo: |p0, p1| unsafe {
                TqObjectVisitor::VisitDictionaryTemplateInfo(p0 as *mut TqObjectVisitor, p1)
            },
            VisitTurbofanType: |p0, p1| unsafe { TqObjectVisitor::VisitTurbofanType(p0 as *mut TqObjectVisitor, p1) },
            VisitTurbofanBitsetType: |p0, p1| unsafe {
                TqObjectVisitor::VisitTurbofanBitsetType(p0 as *mut TqObjectVisitor, p1)
            },
            VisitTurbofanUnionType: |p0, p1| unsafe {
                TqObjectVisitor::VisitTurbofanUnionType(p0 as *mut TqObjectVisitor, p1)
            },
            VisitTurbofanRangeType: |p0, p1| unsafe {
                TqObjectVisitor::VisitTurbofanRangeType(p0 as *mut TqObjectVisitor, p1)
            },
            VisitTurbofanHeapConstantType: |p0, p1| unsafe {
                TqObjectVisitor::VisitTurbofanHeapConstantType(p0 as *mut TqObjectVisitor, p1)
            },
            VisitTurbofanOtherNumberConstantType: |p0, p1| unsafe {
                TqObjectVisitor::VisitTurbofanOtherNumberConstantType(p0 as *mut TqObjectVisitor, p1)
            },
            VisitTurboshaftType: |p0, p1| unsafe {
                TqObjectVisitor::VisitTurboshaftType(p0 as *mut TqObjectVisitor, p1)
            },
            VisitTurboshaftWord32Type: |p0, p1| unsafe {
                TqObjectVisitor::VisitTurboshaftWord32Type(p0 as *mut TqObjectVisitor, p1)
            },
            VisitTurboshaftWord32RangeType: |p0, p1| unsafe {
                TqObjectVisitor::VisitTurboshaftWord32RangeType(p0 as *mut TqObjectVisitor, p1)
            },
            VisitTurboshaftWord32SetType: |p0, p1| unsafe {
                TqObjectVisitor::VisitTurboshaftWord32SetType(p0 as *mut TqObjectVisitor, p1)
            },
            VisitTurboshaftWord64Type: |p0, p1| unsafe {
                TqObjectVisitor::VisitTurboshaftWord64Type(p0 as *mut TqObjectVisitor, p1)
            },
            VisitTurboshaftWord64RangeType: |p0, p1| unsafe {
                TqObjectVisitor::VisitTurboshaftWord64RangeType(p0 as *mut TqObjectVisitor, p1)
            },
            VisitTurboshaftWord64SetType: |p0, p1| unsafe {
                TqObjectVisitor::VisitTurboshaftWord64SetType(p0 as *mut TqObjectVisitor, p1)
            },
            VisitTurboshaftFloat64Type: |p0, p1| unsafe {
                TqObjectVisitor::VisitTurboshaftFloat64Type(p0 as *mut TqObjectVisitor, p1)
            },
            VisitTurboshaftFloat64RangeType: |p0, p1| unsafe {
                TqObjectVisitor::VisitTurboshaftFloat64RangeType(p0 as *mut TqObjectVisitor, p1)
            },
            VisitTurboshaftFloat64SetType: |p0, p1| unsafe {
                TqObjectVisitor::VisitTurboshaftFloat64SetType(p0 as *mut TqObjectVisitor, p1)
            },
            VisitSortState: |p0, p1| unsafe { TqObjectVisitor::VisitSortState(p0 as *mut TqObjectVisitor, p1) },
            VisitJSV8BreakIterator: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSV8BreakIterator(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSCollator: |p0, p1| unsafe { TqObjectVisitor::VisitJSCollator(p0 as *mut TqObjectVisitor, p1) },
            VisitJSDateTimeFormat: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSDateTimeFormat(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSDisplayNames: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSDisplayNames(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSDurationFormat: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSDurationFormat(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSListFormat: |p0, p1| unsafe { TqObjectVisitor::VisitJSListFormat(p0 as *mut TqObjectVisitor, p1) },
            VisitJSLocale: |p0, p1| unsafe { TqObjectVisitor::VisitJSLocale(p0 as *mut TqObjectVisitor, p1) },
            VisitJSNumberFormat: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSNumberFormat(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSPluralRules: |p0, p1| unsafe { TqObjectVisitor::VisitJSPluralRules(p0 as *mut TqObjectVisitor, p1) },
            VisitJSRelativeTimeFormat: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSRelativeTimeFormat(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSSegmentIterator: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSSegmentIterator(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSSegmentDataObject: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSSegmentDataObject(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSSegmentDataObjectWithIsWordLike: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSSegmentDataObjectWithIsWordLike(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSSegmenter: |p0, p1| unsafe { TqObjectVisitor::VisitJSSegmenter(p0 as *mut TqObjectVisitor, p1) },
            VisitJSSegments: |p0, p1| unsafe { TqObjectVisitor::VisitJSSegments(p0 as *mut TqObjectVisitor, p1) },
            VisitJSTemporalDuration: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSTemporalDuration(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSTemporalInstant: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSTemporalInstant(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSTemporalPlainDateTime: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSTemporalPlainDateTime(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSTemporalPlainDate: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSTemporalPlainDate(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSTemporalPlainMonthDay: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSTemporalPlainMonthDay(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSTemporalPlainTime: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSTemporalPlainTime(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSTemporalPlainYearMonth: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSTemporalPlainYearMonth(p0 as *mut TqObjectVisitor, p1)
            },
            VisitJSTemporalZonedDateTime: |p0, p1| unsafe {
                TqObjectVisitor::VisitJSTemporalZonedDateTime(p0 as *mut TqObjectVisitor, p1)
            },
            VisitWasmImportData: |p0, p1| unsafe {
                TqObjectVisitor::VisitWasmImportData(p0 as *mut TqObjectVisitor, p1)
            },
            VisitWasmInstanceObject: |p0, p1| unsafe {
                TqObjectVisitor::VisitWasmInstanceObject(p0 as *mut TqObjectVisitor, p1)
            },
            VisitWasmFastApiCallData: |p0, p1| unsafe {
                TqObjectVisitor::VisitWasmFastApiCallData(p0 as *mut TqObjectVisitor, p1)
            },
            VisitWasmInternalFunction: |p0, p1| unsafe {
                TqObjectVisitor::VisitWasmInternalFunction(p0 as *mut TqObjectVisitor, p1)
            },
            VisitWasmFunctionData: |p0, p1| unsafe {
                TqObjectVisitor::VisitWasmFunctionData(p0 as *mut TqObjectVisitor, p1)
            },
            VisitWasmExportedFunctionData: |p0, p1| unsafe {
                TqObjectVisitor::VisitWasmExportedFunctionData(p0 as *mut TqObjectVisitor, p1)
            },
            VisitWasmCapiFunctionData: |p0, p1| unsafe {
                TqObjectVisitor::VisitWasmCapiFunctionData(p0 as *mut TqObjectVisitor, p1)
            },
            VisitWasmResumeData: |p0, p1| unsafe {
                TqObjectVisitor::VisitWasmResumeData(p0 as *mut TqObjectVisitor, p1)
            },
            VisitWasmSuspenderObject: |p0, p1| unsafe {
                TqObjectVisitor::VisitWasmSuspenderObject(p0 as *mut TqObjectVisitor, p1)
            },
            VisitWasmContinuationObject: |p0, p1| unsafe {
                TqObjectVisitor::VisitWasmContinuationObject(p0 as *mut TqObjectVisitor, p1)
            },
            VisitWasmStackObject: |p0, p1| unsafe {
                TqObjectVisitor::VisitWasmStackObject(p0 as *mut TqObjectVisitor, p1)
            },
            VisitWasmExceptionTag: |p0, p1| unsafe {
                TqObjectVisitor::VisitWasmExceptionTag(p0 as *mut TqObjectVisitor, p1)
            },
            VisitWasmModuleObject: |p0, p1| unsafe {
                TqObjectVisitor::VisitWasmModuleObject(p0 as *mut TqObjectVisitor, p1)
            },
            VisitWasmTableObject: |p0, p1| unsafe {
                TqObjectVisitor::VisitWasmTableObject(p0 as *mut TqObjectVisitor, p1)
            },
            VisitWasmMemoryObject: |p0, p1| unsafe {
                TqObjectVisitor::VisitWasmMemoryObject(p0 as *mut TqObjectVisitor, p1)
            },
            VisitWasmGlobalObject: |p0, p1| unsafe {
                TqObjectVisitor::VisitWasmGlobalObject(p0 as *mut TqObjectVisitor, p1)
            },
            VisitWasmTagObject: |p0, p1| unsafe { TqObjectVisitor::VisitWasmTagObject(p0 as *mut TqObjectVisitor, p1) },
            VisitWasmTypeInfo: |p0, p1| unsafe { TqObjectVisitor::VisitWasmTypeInfo(p0 as *mut TqObjectVisitor, p1) },
            VisitWasmObject: |p0, p1| unsafe { TqObjectVisitor::VisitWasmObject(p0 as *mut TqObjectVisitor, p1) },
            VisitWasmStruct: |p0, p1| unsafe { TqObjectVisitor::VisitWasmStruct(p0 as *mut TqObjectVisitor, p1) },
            VisitWasmArray: |p0, p1| unsafe { TqObjectVisitor::VisitWasmArray(p0 as *mut TqObjectVisitor, p1) },
            VisitWasmCustomMap: |p0, p1| unsafe { TqObjectVisitor::VisitWasmCustomMap(p0 as *mut TqObjectVisitor, p1) },
            VisitWasmCustomMapWrapper: |p0, p1| unsafe {
                TqObjectVisitor::VisitWasmCustomMapWrapper(p0 as *mut TqObjectVisitor, p1)
            },
            VisitWasmStringViewIter: |p0, p1| unsafe {
                TqObjectVisitor::VisitWasmStringViewIter(p0 as *mut TqObjectVisitor, p1)
            },
            VisitWasmSuspendingObject: |p0, p1| unsafe {
                TqObjectVisitor::VisitWasmSuspendingObject(p0 as *mut TqObjectVisitor, p1)
            },
        },
    },));

impl ReadStringVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const ReadStringVisitor_VTABLE.0.0.slots as *const rt::Table;
        u16string::__Cr_dtor_c3130(&raw mut (*this).string_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadStringVisitor_Result_ {
    pub maybe_truncated_string: __Cr_optional_695cf<string, __optional_move_base_string_0>,
    pub maybe_raw_characters_property: unique_ptr_ObjectProperty,
}

impl rt::Destroy for ReadStringVisitor_Result_ {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReadStringVisitor_Result_) { ReadStringVisitor_Result_::dtor(this) }
}

impl ReadStringVisitor_Result_ {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_ObjectProperty::__Cr_dtor_6b4ec(&raw mut (*this).maybe_raw_characters_property);
        __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_dtor_32709(
            &raw mut (*this).maybe_truncated_string,
        );
    }
}

impl ReadStringVisitor {
    #[inline]
    pub unsafe fn Visit(
        ret: *mut ReadStringVisitor_Result_,
        accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
        heap_addresses: *const HeapAddresses,
        object: *const TqString,
    ) {
        rt::local!(visitor, Self);
        Self::ctor(visitor, accessor, heap_addresses);
        let _visitor = rt::guard(visitor);
        ((**(object as *const *const TqString_vtable)).Visit)(object, visitor as *mut TqObjectVisitor);
        Self::GetString(&raw mut (*ret).maybe_truncated_string, visitor);
        (*ret).maybe_raw_characters_property = Self::GetRawCharactersProperty(visitor);
    }

    /// Returns the result as UTF-8 once visiting is complete.
    #[inline]
    pub unsafe fn GetString(ret: *mut __Cr_optional_695cf<string, __optional_move_base_string_0>, this: *mut Self) {
        if (*this).failed_ {
            *ret = __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_new_5e35f();
            return;
        }
        rt::local!(result, vector_i8);
        vector_i8::__Cr_ctor_usize_791fc(
            result,
            u16string::__Cr_size_const_46945(&raw const (*this).string_)
                .wrapping_mul(Utf16::kMaxExtraUtf8BytesForOneUtf16CodeUnit as usize),
        );
        let _result = rt::guard(result);
        let mut write_index: u32 = 0;
        let mut prev_char = Utf16::kNoPreviousCharacter;
        let mut read_index: usize = 0;
        while read_index < u16string::__Cr_size_const_46945(&raw const (*this).string_) {
            let character = *u16string::__Cr_op_index_usize_e82ef(&raw mut (*this).string_, read_index);
            write_index = write_index.wrapping_add(Utf8::Encode(
                vector_i8::data(result).offset(write_index as isize),
                character as u32,
                prev_char,
                /* replace_invalid= */ true,
            ));
            prev_char = character as i32;
            read_index = read_index.wrapping_add(1);
        }
        {
            rt::temp!(t_1, string);
            string::ctor_i8_ptr(t_1.p(), vector_i8::data(result), write_index as usize, rt::zeroed!(allocator<i8>));
            __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_string_ref_389_f6363(
                ret,
                t_1.live(),
            );
        }
    }

    /// Returns a property referring to the address of the flattened character
    /// array, if possible, once visiting is complete.
    #[inline]
    pub unsafe fn GetRawCharactersProperty(this: *mut Self) -> unique_ptr_ObjectProperty {
        if (*this).failed_ || (*this).raw_characters_address_ == 0 {
            return unique_ptr_ObjectProperty::new_157();
        }
        let mut type_: *const i8 =
            if (*this).size_per_character_ == 1 { c"char".as_ptr() } else { c"char16_t".as_ptr() };
        __Cr_make_unique_i8_array_ref_i8_ptr_ref_usize_ref_i32_ref_i32_r_b53a1::<15>(
            c"raw_characters".as_ptr() as *const [i8; 15],
            &raw mut type_,
            &raw mut (*this).raw_characters_address_,
            &raw mut (*this).num_characters_,
            &raw mut (*this).size_per_character_,
            &mut rt::scoped(vector_unique_ptr_StructProperty::new()).0,
            &mut property_kind::kArrayOfKnownSize,
        )
    }

    #[inline]
    pub unsafe fn ReadValue_u16(this: *mut Self, data_address: usize, index: i32) -> Value<u16> {
        let mut value: u16 = 0;
        let validity: MemoryAccessResult = rt::known((*this).accessor_)(
            data_address.wrapping_add((index as usize).wrapping_mul(size_of::<u16>())),
            &raw mut value as *mut rt::c_void,
            size_of::<u16>(),
        );
        Value::<u16> { validity, value }
    }

    #[inline]
    pub unsafe fn ReadValue_i8(this: *mut Self, data_address: usize, index: i32) -> Value<i8> {
        let mut value: i8 = 0;
        let validity: MemoryAccessResult = rt::known((*this).accessor_)(
            data_address.wrapping_add((index as usize).wrapping_mul(size_of::<i8>())),
            &raw mut value as *mut rt::c_void,
            size_of::<i8>(),
        );
        Value::<i8> { validity, value }
    }

    #[inline]
    pub unsafe fn ReadValue_u32(this: *mut Self, data_address: usize, index: i32) -> Value<u32> {
        let mut value: u32 = 0;
        let validity: MemoryAccessResult = rt::known((*this).accessor_)(
            data_address.wrapping_add((index as usize).wrapping_mul(size_of::<u32>())),
            &raw mut value as *mut rt::c_void,
            size_of::<u32>(),
        );
        Value::<u32> { validity, value }
    }

    #[inline]
    pub unsafe fn ReadValue_usize(this: *mut Self, data_address: usize, index: i32) -> Value<usize> {
        let mut value: usize = 0;
        let validity: MemoryAccessResult = rt::known((*this).accessor_)(
            data_address.wrapping_add((index as usize).wrapping_mul(size_of::<usize>())),
            &raw mut value as *mut rt::c_void,
            size_of::<usize>(),
        );
        Value::<usize> { validity, value }
    }

    #[inline]
    pub unsafe fn ReadValue_BasePageTableEntry(
        this: *mut Self,
        data_address: usize,
        index: i32,
    ) -> Value<IsolateGroup_BasePageTableEntry> {
        let mut value = IsolateGroup_BasePageTableEntry::new();
        let validity: MemoryAccessResult = rt::known((*this).accessor_)(
            data_address.wrapping_add((index as usize).wrapping_mul(size_of::<IsolateGroup_BasePageTableEntry>())),
            &raw mut value as *mut rt::c_void,
            size_of::<IsolateGroup_BasePageTableEntry>(),
        );
        Value::<IsolateGroup_BasePageTableEntry> { validity, value }
    }

    #[inline]
    pub unsafe fn ReadStringCharacters_u16(this: *mut Self, object: *const TqString, data_address: usize) {
        let length = Self::GetOrFinish::<i32>(this, TqString::GetLengthValue(object, (*this).accessor_));
        if u16string::__Cr_size_const_46945(&raw const (*this).string_) == 0 {
            (*this).raw_characters_address_ =
                data_address.wrapping_add(((*this).index_ as usize).wrapping_mul(size_of::<u16>()));
            (*this).size_per_character_ = size_of::<u16>() as i32;
            (*this).num_characters_ = length.min((*this).limit_).wrapping_sub((*this).index_);
        }
        while (*this).index_ < length && (*this).index_ < (*this).limit_ && !(*this).done_ {
            let c = Self::GetOrFinish::<u16>(this, Self::ReadValue_u16(this, data_address, (*this).index_));
            if !(*this).done_ {
                Self::AddCharacter(this, c);
            }
            (*this).index_ = (*this).index_.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn ReadStringCharacters_i8(this: *mut Self, object: *const TqString, data_address: usize) {
        let length = Self::GetOrFinish::<i32>(this, TqString::GetLengthValue(object, (*this).accessor_));
        if u16string::__Cr_size_const_46945(&raw const (*this).string_) == 0 {
            (*this).raw_characters_address_ =
                data_address.wrapping_add(((*this).index_ as usize).wrapping_mul(size_of::<i8>()));
            (*this).size_per_character_ = size_of::<i8>() as i32;
            (*this).num_characters_ = length.min((*this).limit_).wrapping_sub((*this).index_);
        }
        while (*this).index_ < length && (*this).index_ < (*this).limit_ && !(*this).done_ {
            let c = Self::GetOrFinish::<i8>(this, Self::ReadValue_i8(this, data_address, (*this).index_)) as u16;
            if !(*this).done_ {
                Self::AddCharacter(this, c);
            }
            (*this).index_ = (*this).index_.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn ReadSeqString_i8_TqSeqOneByteString(this: *mut Self, object: *const TqSeqOneByteString) {
        Self::ReadStringCharacters_i8(this, object as *const TqString, TqSeqOneByteString::GetCharsAddress(object));
    }

    #[inline]
    pub unsafe fn ReadSeqString_u16_TqSeqTwoByteString(this: *mut Self, object: *const TqSeqTwoByteString) {
        Self::ReadStringCharacters_u16(this, object as *const TqString, TqSeqTwoByteString::GetCharsAddress(object));
    }

    #[inline]
    pub unsafe fn VisitSeqOneByteString(this: *mut Self, object: *const TqSeqOneByteString) {
        Self::ReadSeqString_i8_TqSeqOneByteString(this, object);
    }

    #[inline]
    pub unsafe fn VisitSeqTwoByteString(this: *mut Self, object: *const TqSeqTwoByteString) {
        Self::ReadSeqString_u16_TqSeqTwoByteString(this, object);
    }

    #[inline]
    pub unsafe fn VisitConsString(this: *mut Self, object: *const TqConsString) {
        let first_address = Self::GetOrFinish::<usize>(this, TqConsString::GetFirstValue(object, (*this).accessor_));
        if (*this).done_ {
            return;
        }
        let mut first: unique_ptr_TqObject = {
            rt::temp!(t_1, TypedObject);
            GetTypedHeapObject(
                t_1.p(),
                first_address,
                (*this).accessor_,
                std::ptr::null::<i8>(),
                (*this).heap_addresses_,
            );
            unique_ptr_TqObject::new(&raw mut (*t_1.live()).object)
        };
        let _first = rt::guard(&raw mut first);
        let this_2 = first.op_arrow() as *const TqObject;
        ((**(this_2 as *const *const TqObject_vtable)).Visit)(this_2, this as *mut TqObjectVisitor);
        // Cons strings don't have all of their characters in a contiguous memory
        // region, so it would be confusing to show the user a raw pointer to the
        // character storage for only part of the cons string.
        (*this).raw_characters_address_ = 0;
        if (*this).done_ {
            return;
        }
        let first_length =
            Self::GetOrFinish::<i32>(this, TqString::GetLengthValue(first.get() as *const TqString, (*this).accessor_));
        let second = Self::GetOrFinish::<usize>(this, TqConsString::GetSecondValue(object, (*this).accessor_));
        if (*this).done_ {
            return;
        }
        let _modifier = rt::scoped(ReadStringVisitor_IndexModifier::new(
            this,
            first_length.wrapping_neg(),
            first_length.wrapping_neg(),
        ));
        {
            rt::temp!(t_3, TypedObject);
            GetTypedHeapObject(t_3.p(), second, (*this).accessor_, std::ptr::null::<i8>(), (*this).heap_addresses_);
            let this_4 = (*t_3.live()).object.op_arrow() as *const TqObject;
            ((**(this_4 as *const *const TqObject_vtable)).Visit)(this_4, this as *mut TqObjectVisitor);
        }
    }

    #[inline]
    pub unsafe fn VisitSlicedString(this: *mut Self, object: *const TqSlicedString) {
        let parent = Self::GetOrFinish::<usize>(this, TqSlicedString::GetParentValue(object, (*this).accessor_));
        let length =
            Self::GetOrFinish::<i32>(this, TqString::GetLengthValue(object as *const TqString, (*this).accessor_));
        let offset = PlatformSmiTagging::SmiToInt(Self::GetOrFinish::<usize>(
            this,
            TqSlicedString::GetOffsetValue(object, (*this).accessor_),
        ));
        if (*this).done_ {
            return;
        }
        let limit_adjust = offset.wrapping_add(length).wrapping_sub((*this).limit_);
        let _modifier = rt::scoped(ReadStringVisitor_IndexModifier::new(
            this,
            offset,
            if limit_adjust < 0 { limit_adjust } else { 0 },
        ));
        {
            rt::temp!(t_1, TypedObject);
            GetTypedHeapObject(t_1.p(), parent, (*this).accessor_, std::ptr::null::<i8>(), (*this).heap_addresses_);
            let this_2 = (*t_1.live()).object.op_arrow() as *const TqObject;
            ((**(this_2 as *const *const TqObject_vtable)).Visit)(this_2, this as *mut TqObjectVisitor);
        }
    }

    #[inline]
    pub unsafe fn VisitThinString(this: *mut Self, object: *const TqThinString) {
        let actual = Self::GetOrFinish::<usize>(this, TqThinString::GetActualValue(object, (*this).accessor_));
        if (*this).done_ {
            return;
        }
        {
            rt::temp!(t_1, TypedObject);
            GetTypedHeapObject(t_1.p(), actual, (*this).accessor_, std::ptr::null::<i8>(), (*this).heap_addresses_);
            let this_2 = (*t_1.live()).object.op_arrow() as *const TqObject;
            ((**(this_2 as *const *const TqObject_vtable)).Visit)(this_2, this as *mut TqObjectVisitor);
        }
    }

    #[inline]
    pub unsafe fn IsExternalStringCached(this: *mut Self, object: *const TqExternalString) -> bool {
        // The safest way to get the instance type is to use known map pointers, in
        // case the map data is not available.
        let map_ptr = TqHeapObject::GetMapValue(&raw const (*object).base.base.base.base, (*this).accessor_);
        let map = Self::GetOrFinish::<usize>(this, map_ptr);
        if (*this).done_ {
            return false;
        }
        rt::local!(instance_types, KnownInstanceType);
        FindKnownMapInstanceTypes(instance_types, map, (*this).heap_addresses_);
        let _instance_types = rt::guard(instance_types);
        // Exactly one of the matched instance types should be a string type,
        // because all maps for string types are in the same space (read-only
        // space). The "uncached" flag on that instance type tells us whether it's
        // safe to read the cached data.
        for type_ in rt::each(
            vector_u16::begin(&raw mut (*instance_types).types).__i_,
            vector_u16::end(&raw mut (*instance_types).types).__i_,
        ) {
            if (*type_ as u32 & kIsNotStringMask) == kStringTag
                && (*type_ as u32 & kStringRepresentationMask) == kExternalStringTag
            {
                return (*type_ as u32 & kUncachedExternalStringMask) != kUncachedExternalStringTag;
            }
        }
        // If for some reason we can't find an external string type here (maybe the
        // caller provided an external string type as the type hint, but it doesn't
        // actually match the in-memory map pointer), then we can't safely use the
        // cached data.
        false
    }

    #[inline]
    pub unsafe fn ReadExternalString_u16(this: *mut Self, object: *const TqExternalString) {
        // Uncached external strings require knowledge of the embedder. For now, we
        // only read cached external strings.
        if Self::IsExternalStringCached(this, object) {
            let resource_data =
                Self::GetOrFinish::<u32>(this, TqExternalString::GetResourceDataValue(object, (*this).accessor_));
            let memory_chunk = MemoryChunk::address(MemoryChunk::FromAddress(TqHeapObject::GetMapAddress(
                &raw const (*object).base.base.base.base,
            )));
            let metadata_index = Self::GetOrFinish::<u32>(
                this,
                Self::ReadValue_u32(this, memory_chunk.wrapping_add(MemoryChunk::MetadataIndexOffset() as usize), 0),
            );
            let metadata_entry = Self::GetOrFinish::<IsolateGroup_BasePageTableEntry>(
                this,
                Self::ReadValue_BasePageTableEntry(
                    this,
                    (*(*this).heap_addresses_).metadata_pointer_table,
                    metadata_index as i32,
                ),
            );
            let metadata_address = metadata_entry.metadata() as usize;
            let heap = Self::GetOrFinish::<usize>(
                this,
                Self::ReadValue_usize(this, metadata_address.wrapping_add(BasePage::HeapOffset() as usize), 0),
            );
            // Get the Isolate pointer from the Heap object. The Heap class has a
            // field "Isolate* isolate_" that points to the owning Isolate. The offset
            // of this field is provided by the debugger (from PDB symbols). If the
            // offset is not available (zero), fall back to using Isolate::FromHeap()
            // which may fail if the offset differs between builds.
            let isolate: *mut Isolate = if (*(*this).heap_addresses_).isolate_heap_member_offset != 0 {
                // Read the Isolate* pointer from Heap::isolate_ field.
                let isolate_address = Self::GetOrFinish::<usize>(
                    this,
                    Self::ReadValue_usize(
                        this,
                        heap.wrapping_add((*(*this).heap_addresses_).isolate_heap_member_offset),
                        0,
                    ),
                );
                isolate_address as *mut Isolate
            } else {
                Isolate::FromHeap(heap as *mut Heap)
            };
            let external_pointer_table_address_address =
                Isolate::shared_external_pointer_table_address_address(isolate);
            let external_pointer_table_address = Self::GetOrFinish::<usize>(
                this,
                Self::ReadValue_usize(this, external_pointer_table_address_address, 0),
            );
            let external_pointer_table =
                Self::GetOrFinish::<usize>(this, Self::ReadValue_usize(this, external_pointer_table_address, 0));
            let index = resource_data.wrapping_shr(kExternalPointerIndexShift) as i32;
            let tagged_data =
                Self::GetOrFinish::<usize>(this, Self::ReadValue_usize(this, external_pointer_table, index));
            // We don't really need to perform the type check here.
            let data_address = tagged_data & kExternalPointerPayloadMask;
            if (*this).done_ {
                return;
            }
            Self::ReadStringCharacters_u16(this, object as *const TqString, data_address);
        } else {
            // TODO(v8:9376): Come up with some way that a caller with full knowledge
            // of a particular embedder could provide a callback function for getting
            // uncached string data.
            Self::AddEllipsisAndFinish(this);
        }
    }

    #[inline]
    pub unsafe fn ReadExternalString_i8(this: *mut Self, object: *const TqExternalString) {
        // Uncached external strings require knowledge of the embedder. For now, we
        // only read cached external strings.
        if Self::IsExternalStringCached(this, object) {
            let resource_data =
                Self::GetOrFinish::<u32>(this, TqExternalString::GetResourceDataValue(object, (*this).accessor_));
            let memory_chunk = MemoryChunk::address(MemoryChunk::FromAddress(TqHeapObject::GetMapAddress(
                &raw const (*object).base.base.base.base,
            )));
            let metadata_index = Self::GetOrFinish::<u32>(
                this,
                Self::ReadValue_u32(this, memory_chunk.wrapping_add(MemoryChunk::MetadataIndexOffset() as usize), 0),
            );
            let metadata_entry = Self::GetOrFinish::<IsolateGroup_BasePageTableEntry>(
                this,
                Self::ReadValue_BasePageTableEntry(
                    this,
                    (*(*this).heap_addresses_).metadata_pointer_table,
                    metadata_index as i32,
                ),
            );
            let metadata_address = metadata_entry.metadata() as usize;
            let heap = Self::GetOrFinish::<usize>(
                this,
                Self::ReadValue_usize(this, metadata_address.wrapping_add(BasePage::HeapOffset() as usize), 0),
            );
            // Get the Isolate pointer from the Heap object. The Heap class has a
            // field "Isolate* isolate_" that points to the owning Isolate. The offset
            // of this field is provided by the debugger (from PDB symbols). If the
            // offset is not available (zero), fall back to using Isolate::FromHeap()
            // which may fail if the offset differs between builds.
            let isolate: *mut Isolate = if (*(*this).heap_addresses_).isolate_heap_member_offset != 0 {
                // Read the Isolate* pointer from Heap::isolate_ field.
                let isolate_address = Self::GetOrFinish::<usize>(
                    this,
                    Self::ReadValue_usize(
                        this,
                        heap.wrapping_add((*(*this).heap_addresses_).isolate_heap_member_offset),
                        0,
                    ),
                );
                isolate_address as *mut Isolate
            } else {
                Isolate::FromHeap(heap as *mut Heap)
            };
            let external_pointer_table_address_address =
                Isolate::shared_external_pointer_table_address_address(isolate);
            let external_pointer_table_address = Self::GetOrFinish::<usize>(
                this,
                Self::ReadValue_usize(this, external_pointer_table_address_address, 0),
            );
            let external_pointer_table =
                Self::GetOrFinish::<usize>(this, Self::ReadValue_usize(this, external_pointer_table_address, 0));
            let index = resource_data.wrapping_shr(kExternalPointerIndexShift) as i32;
            let tagged_data =
                Self::GetOrFinish::<usize>(this, Self::ReadValue_usize(this, external_pointer_table, index));
            // We don't really need to perform the type check here.
            let data_address = tagged_data & kExternalPointerPayloadMask;
            if (*this).done_ {
                return;
            }
            Self::ReadStringCharacters_i8(this, object as *const TqString, data_address);
        } else {
            // TODO(v8:9376): Come up with some way that a caller with full knowledge
            // of a particular embedder could provide a callback function for getting
            // uncached string data.
            Self::AddEllipsisAndFinish(this);
        }
    }

    #[inline]
    pub unsafe fn VisitExternalOneByteString(this: *mut Self, object: *const TqExternalOneByteString) {
        Self::ReadExternalString_i8(this, object as *const TqExternalString);
    }

    #[inline]
    pub unsafe fn VisitExternalTwoByteString(this: *mut Self, object: *const TqExternalTwoByteString) {
        Self::ReadExternalString_u16(this, object as *const TqExternalString);
    }

    #[inline]
    pub unsafe fn VisitObject(this: *mut Self, object: *const TqObject) {
        // If we fail to find a specific type for a sub-object within a cons string,
        // sliced string, or thin string, we will end up here.
        Self::AddEllipsisAndFinish(this);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
        heap_addresses: *const HeapAddresses,
    ) {
        *(this as *mut TqObjectVisitor) = TqObjectVisitor::new();
        (*this).base.vptr = &raw const ReadStringVisitor_VTABLE.0.0.slots as *const rt::Table;
        u16string::ctor(&raw mut (*this).string_);
        (*this).accessor_ = accessor;
        (*this).heap_addresses_ = heap_addresses;
        (*this).index_ = 0;
        (*this).limit_ = i32::MAX;
        (*this).done_ = false;
        (*this).failed_ = false;
        (*this).raw_characters_address_ = 0;
        (*this).size_per_character_ = 0;
        (*this).num_characters_ = 0;
    }

    /// Unpacks a value that was fetched from the debuggee. If the value indicates
    /// that it couldn't successfully fetch memory, then prevents further work.
    #[inline]
    pub unsafe fn GetOrFinish<T: Copy>(this: *mut Self, value: Value<T>) -> T {
        if value.validity != memory_access_result::kOk {
            Self::AddEllipsisAndFinish(this);
        }
        value.value
    }

    #[inline]
    pub unsafe fn AddEllipsisAndFinish(this: *mut Self) {
        if !(*this).done_ {
            (*this).done_ = true;
            if u16string::__Cr_empty_const_f4e16(&raw const (*this).string_) {
                (*this).failed_ = true;
            } else {
                u16string::op_add_assign_u16_ptr(&raw mut (*this).string_, (const { &rt::utf16::<4>("...") }).as_ptr());
            }
        }
    }

    #[inline]
    pub unsafe fn AddCharacter(this: *mut Self, c: u16) {
        if u16string::__Cr_size_const_46945(&raw const (*this).string_) >= Self::kMaxCharacters as usize {
            Self::AddEllipsisAndFinish(this);
        } else {
            u16string::push_back_u16(&raw mut (*this).string_, c);
        }
    }
}

/// Temporarily adds offsets to both index_ and limit_, to handle ConsString
/// and SlicedString.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadStringVisitor_IndexModifier {
    pub that_: *mut ReadStringVisitor,
    pub index_adjust_: i32,
    pub limit_adjust_: i32,
}

impl rt::Destroy for ReadStringVisitor_IndexModifier {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReadStringVisitor_IndexModifier) { ReadStringVisitor_IndexModifier::dtor(this) }
}

impl ReadStringVisitor_IndexModifier {
    #[inline]
    pub unsafe fn new(that: *mut ReadStringVisitor, index_adjust: i32, limit_adjust: i32) -> Self {
        let this = Self { that_: that, index_adjust_: index_adjust, limit_adjust_: limit_adjust };
        (*this.that_).index_ = (*this.that_).index_.wrapping_add(this.index_adjust_);
        (*this.that_).limit_ = (*this.that_).limit_.wrapping_add(this.limit_adjust_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*(*this).that_).index_ = (*(*this).that_).index_.wrapping_sub((*this).index_adjust_);
        (*(*this).that_).limit_ = (*(*this).that_).limit_.wrapping_sub((*this).limit_adjust_);
    }
}

impl ReadStringVisitor {
    /// How many characters to print.
    pub const kMaxCharacters: i32 = 80;
}

pub static AddInfoVisitor_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal21debug_helper_internal14AddInfoVisitorE", TqObjectVisitor_TYPE_INFO.p()),
);

/// An object visitor that supplies extra information for some types.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddInfoVisitor_vtable {
    pub VisitObject: unsafe fn(*mut AddInfoVisitor, *const TqObject),
    pub VisitHeapObject: unsafe fn(*mut AddInfoVisitor, *const TqHeapObject),
    pub VisitFixedArrayBase: unsafe fn(*mut AddInfoVisitor, *const TqFixedArrayBase),
    pub VisitFixedArray: unsafe fn(*mut AddInfoVisitor, *const TqFixedArray),
    pub VisitPrimitiveHeapObject: unsafe fn(*mut AddInfoVisitor, *const TqPrimitiveHeapObject),
    pub VisitHeapNumber: unsafe fn(*mut AddInfoVisitor, *const TqHeapNumber),
    pub VisitName: unsafe fn(*mut AddInfoVisitor, *const TqName),
    pub VisitString: unsafe fn(*mut AddInfoVisitor, *const TqString),
    pub VisitSymbol: unsafe fn(*mut AddInfoVisitor, *const TqSymbol),
    pub VisitOddball: unsafe fn(*mut AddInfoVisitor, *const TqOddball),
    pub VisitBoolean: unsafe fn(*mut AddInfoVisitor, *const TqBoolean),
    pub VisitNull: unsafe fn(*mut AddInfoVisitor, *const TqNull),
    pub VisitUndefined: unsafe fn(*mut AddInfoVisitor, *const TqUndefined),
    pub VisitJSReceiver: unsafe fn(*mut AddInfoVisitor, *const TqJSReceiver),
    pub VisitContext: unsafe fn(*mut AddInfoVisitor, *const TqContext),
    pub VisitJSObject: unsafe fn(*mut AddInfoVisitor, *const TqJSObject),
    pub VisitJSObjectWithEmbedderSlots: unsafe fn(*mut AddInfoVisitor, *const TqJSObjectWithEmbedderSlots),
    pub VisitJSPromise: unsafe fn(*mut AddInfoVisitor, *const TqJSPromise),
    pub VisitJSFunctionOrBoundFunctionOrWrappedFunction:
        unsafe fn(*mut AddInfoVisitor, *const TqJSFunctionOrBoundFunctionOrWrappedFunction),
    pub VisitJSFunction: unsafe fn(*mut AddInfoVisitor, *const TqJSFunction),
    pub VisitTrustedObject: unsafe fn(*mut AddInfoVisitor, *const TqTrustedObject),
    pub VisitWeakFixedArray: unsafe fn(*mut AddInfoVisitor, *const TqWeakFixedArray),
    pub VisitForeign: unsafe fn(*mut AddInfoVisitor, *const TqForeign),
    pub VisitJSProxy: unsafe fn(*mut AddInfoVisitor, *const TqJSProxy),
    pub VisitJSBoundFunction: unsafe fn(*mut AddInfoVisitor, *const TqJSBoundFunction),
    pub VisitJSWrappedFunction: unsafe fn(*mut AddInfoVisitor, *const TqJSWrappedFunction),
    pub VisitJSAPIObjectWithEmbedderSlots: unsafe fn(*mut AddInfoVisitor, *const TqJSAPIObjectWithEmbedderSlots),
    pub VisitJSCustomElementsObject: unsafe fn(*mut AddInfoVisitor, *const TqJSCustomElementsObject),
    pub VisitJSSpecialObject: unsafe fn(*mut AddInfoVisitor, *const TqJSSpecialObject),
    pub VisitMap: unsafe fn(*mut AddInfoVisitor, *const TqMap),
    pub VisitWeakCell: unsafe fn(*mut AddInfoVisitor, *const TqWeakCell),
    pub VisitTemplateInfo: unsafe fn(*mut AddInfoVisitor, *const TqTemplateInfo),
    pub VisitTemplateInfoWithProperties: unsafe fn(*mut AddInfoVisitor, *const TqTemplateInfoWithProperties),
    pub VisitFunctionTemplateInfo: unsafe fn(*mut AddInfoVisitor, *const TqFunctionTemplateInfo),
    pub VisitWasmFuncRef: unsafe fn(*mut AddInfoVisitor, *const TqWasmFuncRef),
    pub VisitWasmNull: unsafe fn(*mut AddInfoVisitor, *const TqWasmNull),
    pub VisitJSCollection: unsafe fn(*mut AddInfoVisitor, *const TqJSCollection),
    pub VisitJSSet: unsafe fn(*mut AddInfoVisitor, *const TqJSSet),
    pub VisitJSMap: unsafe fn(*mut AddInfoVisitor, *const TqJSMap),
    pub VisitStruct: unsafe fn(*mut AddInfoVisitor, *const TqStruct),
    pub VisitPromiseCapability: unsafe fn(*mut AddInfoVisitor, *const TqPromiseCapability),
    pub VisitJSArrayBufferView: unsafe fn(*mut AddInfoVisitor, *const TqJSArrayBufferView),
    pub VisitJSTypedArray: unsafe fn(*mut AddInfoVisitor, *const TqJSTypedArray),
    pub VisitDataHandler: unsafe fn(*mut AddInfoVisitor, *const TqDataHandler),
    pub VisitInterceptorInfo: unsafe fn(*mut AddInfoVisitor, *const TqInterceptorInfo),
    pub VisitAccessCheckInfo: unsafe fn(*mut AddInfoVisitor, *const TqAccessCheckInfo),
    pub VisitAccessorInfo: unsafe fn(*mut AddInfoVisitor, *const TqAccessorInfo),
    pub VisitJSArgumentsObject: unsafe fn(*mut AddInfoVisitor, *const TqJSArgumentsObject),
    pub VisitJSSloppyArgumentsObject: unsafe fn(*mut AddInfoVisitor, *const TqJSSloppyArgumentsObject),
    pub VisitJSStrictArgumentsObject: unsafe fn(*mut AddInfoVisitor, *const TqJSStrictArgumentsObject),
    pub VisitSloppyArgumentsElements: unsafe fn(*mut AddInfoVisitor, *const TqSloppyArgumentsElements),
    pub VisitAliasedArgumentsEntry: unsafe fn(*mut AddInfoVisitor, *const TqAliasedArgumentsEntry),
    pub VisitCallSiteInfo: unsafe fn(*mut AddInfoVisitor, *const TqCallSiteInfo),
    pub VisitCell: unsafe fn(*mut AddInfoVisitor, *const TqCell),
    pub VisitWeakArrayList: unsafe fn(*mut AddInfoVisitor, *const TqWeakArrayList),
    pub VisitExposedTrustedObject: unsafe fn(*mut AddInfoVisitor, *const TqExposedTrustedObject),
    pub VisitBytecodeArray: unsafe fn(*mut AddInfoVisitor, *const TqBytecodeArray),
    pub VisitBytecodeWrapper: unsafe fn(*mut AddInfoVisitor, *const TqBytecodeWrapper),
    pub VisitScriptContextTable: unsafe fn(*mut AddInfoVisitor, *const TqScriptContextTable),
    pub VisitContextCell: unsafe fn(*mut AddInfoVisitor, *const TqContextCell),
    pub VisitScopeInfo: unsafe fn(*mut AddInfoVisitor, *const TqScopeInfo),
    pub VisitFixedDoubleArray: unsafe fn(*mut AddInfoVisitor, *const TqFixedDoubleArray),
    pub VisitByteArray: unsafe fn(*mut AddInfoVisitor, *const TqByteArray),
    pub VisitRegExpMatchInfo: unsafe fn(*mut AddInfoVisitor, *const TqRegExpMatchInfo),
    pub VisitCppHeapExternalObject: unsafe fn(*mut AddInfoVisitor, *const TqCppHeapExternalObject),
    pub VisitBreakPoint: unsafe fn(*mut AddInfoVisitor, *const TqBreakPoint),
    pub VisitBreakPointInfo: unsafe fn(*mut AddInfoVisitor, *const TqBreakPointInfo),
    pub VisitDebugInfo: unsafe fn(*mut AddInfoVisitor, *const TqDebugInfo),
    pub VisitCoverageInfo: unsafe fn(*mut AddInfoVisitor, *const TqCoverageInfo),
    pub VisitStackFrameInfo: unsafe fn(*mut AddInfoVisitor, *const TqStackFrameInfo),
    pub VisitStackTraceInfo: unsafe fn(*mut AddInfoVisitor, *const TqStackTraceInfo),
    pub VisitErrorStackData: unsafe fn(*mut AddInfoVisitor, *const TqErrorStackData),
    pub VisitDebugScriptScopeInfo: unsafe fn(*mut AddInfoVisitor, *const TqDebugScriptScopeInfo),
    pub VisitEnumCache: unsafe fn(*mut AddInfoVisitor, *const TqEnumCache),
    pub VisitDescriptorArray: unsafe fn(*mut AddInfoVisitor, *const TqDescriptorArray),
    pub VisitEmbedderDataArray: unsafe fn(*mut AddInfoVisitor, *const TqEmbedderDataArray),
    pub VisitFeedbackCell: unsafe fn(*mut AddInfoVisitor, *const TqFeedbackCell),
    pub VisitClosureFeedbackCellArray: unsafe fn(*mut AddInfoVisitor, *const TqClosureFeedbackCellArray),
    pub VisitFeedbackVector: unsafe fn(*mut AddInfoVisitor, *const TqFeedbackVector),
    pub VisitFeedbackMetadata: unsafe fn(*mut AddInfoVisitor, *const TqFeedbackMetadata),
    pub VisitTrustedFixedArrayBase: unsafe fn(*mut AddInfoVisitor, *const TqTrustedFixedArrayBase),
    pub VisitTrustedFixedArray: unsafe fn(*mut AddInfoVisitor, *const TqTrustedFixedArray),
    pub VisitProtectedFixedArray: unsafe fn(*mut AddInfoVisitor, *const TqProtectedFixedArray),
    pub VisitWeakHomomorphicFixedArray: unsafe fn(*mut AddInfoVisitor, *const TqWeakHomomorphicFixedArray),
    pub VisitTrustedWeakFixedArray: unsafe fn(*mut AddInfoVisitor, *const TqTrustedWeakFixedArray),
    pub VisitProtectedWeakFixedArray: unsafe fn(*mut AddInfoVisitor, *const TqProtectedWeakFixedArray),
    pub VisitArrayList: unsafe fn(*mut AddInfoVisitor, *const TqArrayList),
    pub VisitTrustedByteArray: unsafe fn(*mut AddInfoVisitor, *const TqTrustedByteArray),
    pub VisitTrustedForeign: unsafe fn(*mut AddInfoVisitor, *const TqTrustedForeign),
    pub VisitUninitializedHeapNumber: unsafe fn(*mut AddInfoVisitor, *const TqUninitializedHeapNumber),
    pub VisitJSArrayBuffer: unsafe fn(*mut AddInfoVisitor, *const TqJSArrayBuffer),
    pub VisitJSDetachedTypedArray: unsafe fn(*mut AddInfoVisitor, *const TqJSDetachedTypedArray),
    pub VisitJSDataViewOrRabGsabDataView: unsafe fn(*mut AddInfoVisitor, *const TqJSDataViewOrRabGsabDataView),
    pub VisitJSDataView: unsafe fn(*mut AddInfoVisitor, *const TqJSDataView),
    pub VisitJSRabGsabDataView: unsafe fn(*mut AddInfoVisitor, *const TqJSRabGsabDataView),
    pub VisitJSFunctionWithPrototype: unsafe fn(*mut AddInfoVisitor, *const TqJSFunctionWithPrototype),
    pub VisitJSArrayIterator: unsafe fn(*mut AddInfoVisitor, *const TqJSArrayIterator),
    pub VisitJSArray: unsafe fn(*mut AddInfoVisitor, *const TqJSArray),
    pub VisitTemplateLiteralObject: unsafe fn(*mut AddInfoVisitor, *const TqTemplateLiteralObject),
    pub VisitJSCollectionIterator: unsafe fn(*mut AddInfoVisitor, *const TqJSCollectionIterator),
    pub VisitJSWeakCollection: unsafe fn(*mut AddInfoVisitor, *const TqJSWeakCollection),
    pub VisitJSWeakSet: unsafe fn(*mut AddInfoVisitor, *const TqJSWeakSet),
    pub VisitJSWeakMap: unsafe fn(*mut AddInfoVisitor, *const TqJSWeakMap),
    pub VisitJSMapIterator: unsafe fn(*mut AddInfoVisitor, *const TqJSMapIterator),
    pub VisitJSSetIterator: unsafe fn(*mut AddInfoVisitor, *const TqJSSetIterator),
    pub VisitJSDisposableStackBase: unsafe fn(*mut AddInfoVisitor, *const TqJSDisposableStackBase),
    pub VisitJSSyncDisposableStack: unsafe fn(*mut AddInfoVisitor, *const TqJSSyncDisposableStack),
    pub VisitJSAsyncDisposableStack: unsafe fn(*mut AddInfoVisitor, *const TqJSAsyncDisposableStack),
    pub VisitJSFunctionWithoutPrototype: unsafe fn(*mut AddInfoVisitor, *const TqJSFunctionWithoutPrototype),
    pub VisitJSGeneratorObject: unsafe fn(*mut AddInfoVisitor, *const TqJSGeneratorObject),
    pub VisitJSAsyncFunctionObject: unsafe fn(*mut AddInfoVisitor, *const TqJSAsyncFunctionObject),
    pub VisitJSAsyncGeneratorObject: unsafe fn(*mut AddInfoVisitor, *const TqJSAsyncGeneratorObject),
    pub VisitAsyncGeneratorRequest: unsafe fn(*mut AddInfoVisitor, *const TqAsyncGeneratorRequest),
    pub VisitExtendedMap: unsafe fn(*mut AddInfoVisitor, *const TqExtendedMap),
    pub VisitJSInterceptorMap: unsafe fn(*mut AddInfoVisitor, *const TqJSInterceptorMap),
    pub VisitJSIteratorHelper: unsafe fn(*mut AddInfoVisitor, *const TqJSIteratorHelper),
    pub VisitJSIteratorHelperSimple: unsafe fn(*mut AddInfoVisitor, *const TqJSIteratorHelperSimple),
    pub VisitJSIteratorMapHelper: unsafe fn(*mut AddInfoVisitor, *const TqJSIteratorMapHelper),
    pub VisitJSIteratorFilterHelper: unsafe fn(*mut AddInfoVisitor, *const TqJSIteratorFilterHelper),
    pub VisitJSIteratorTakeHelper: unsafe fn(*mut AddInfoVisitor, *const TqJSIteratorTakeHelper),
    pub VisitJSIteratorDropHelper: unsafe fn(*mut AddInfoVisitor, *const TqJSIteratorDropHelper),
    pub VisitJSIteratorFlatMapHelper: unsafe fn(*mut AddInfoVisitor, *const TqJSIteratorFlatMapHelper),
    pub VisitJSIteratorConcatHelper: unsafe fn(*mut AddInfoVisitor, *const TqJSIteratorConcatHelper),
    pub VisitJSIteratorZipHelper: unsafe fn(*mut AddInfoVisitor, *const TqJSIteratorZipHelper),
    pub VisitJSIteratorZipKeyedHelper: unsafe fn(*mut AddInfoVisitor, *const TqJSIteratorZipKeyedHelper),
    pub VisitJSExternalObject: unsafe fn(*mut AddInfoVisitor, *const TqJSExternalObject),
    pub VisitJSGlobalProxy: unsafe fn(*mut AddInfoVisitor, *const TqJSGlobalProxy),
    pub VisitJSGlobalObject: unsafe fn(*mut AddInfoVisitor, *const TqJSGlobalObject),
    pub VisitJSPrimitiveWrapper: unsafe fn(*mut AddInfoVisitor, *const TqJSPrimitiveWrapper),
    pub VisitJSMessageObject: unsafe fn(*mut AddInfoVisitor, *const TqJSMessageObject),
    pub VisitJSDate: unsafe fn(*mut AddInfoVisitor, *const TqJSDate),
    pub VisitJSAsyncFromSyncIterator: unsafe fn(*mut AddInfoVisitor, *const TqJSAsyncFromSyncIterator),
    pub VisitJSStringIterator: unsafe fn(*mut AddInfoVisitor, *const TqJSStringIterator),
    pub VisitJSValidIteratorWrapper: unsafe fn(*mut AddInfoVisitor, *const TqJSValidIteratorWrapper),
    pub VisitJSProxyRevocableResult: unsafe fn(*mut AddInfoVisitor, *const TqJSProxyRevocableResult),
    pub VisitJSRawJson: unsafe fn(*mut AddInfoVisitor, *const TqJSRawJson),
    pub VisitJSRegExpStringIterator: unsafe fn(*mut AddInfoVisitor, *const TqJSRegExpStringIterator),
    pub VisitRegExpData: unsafe fn(*mut AddInfoVisitor, *const TqRegExpData),
    pub VisitAtomRegExpData: unsafe fn(*mut AddInfoVisitor, *const TqAtomRegExpData),
    pub VisitIrRegExpData: unsafe fn(*mut AddInfoVisitor, *const TqIrRegExpData),
    pub VisitRegExpDataWrapper: unsafe fn(*mut AddInfoVisitor, *const TqRegExpDataWrapper),
    pub VisitJSRegExp: unsafe fn(*mut AddInfoVisitor, *const TqJSRegExp),
    pub VisitJSRegExpResult: unsafe fn(*mut AddInfoVisitor, *const TqJSRegExpResult),
    pub VisitJSRegExpResultWithIndices: unsafe fn(*mut AddInfoVisitor, *const TqJSRegExpResultWithIndices),
    pub VisitJSRegExpResultIndices: unsafe fn(*mut AddInfoVisitor, *const TqJSRegExpResultIndices),
    pub VisitJSShadowRealm: unsafe fn(*mut AddInfoVisitor, *const TqJSShadowRealm),
    pub VisitJSFinalizationRegistry: unsafe fn(*mut AddInfoVisitor, *const TqJSFinalizationRegistry),
    pub VisitJSWeakRef: unsafe fn(*mut AddInfoVisitor, *const TqJSWeakRef),
    pub VisitObjectBoilerplateDescription: unsafe fn(*mut AddInfoVisitor, *const TqObjectBoilerplateDescription),
    pub VisitArrayBoilerplateDescription: unsafe fn(*mut AddInfoVisitor, *const TqArrayBoilerplateDescription),
    pub VisitRegExpBoilerplateDescription: unsafe fn(*mut AddInfoVisitor, *const TqRegExpBoilerplateDescription),
    pub VisitClassBoilerplate: unsafe fn(*mut AddInfoVisitor, *const TqClassBoilerplate),
    pub VisitPrototypeSharedClosureInfo: unsafe fn(*mut AddInfoVisitor, *const TqPrototypeSharedClosureInfo),
    pub VisitCppGCManagedBase: unsafe fn(*mut AddInfoVisitor, *const TqCppGCManagedBase),
    pub VisitMegaDomHandler: unsafe fn(*mut AddInfoVisitor, *const TqMegaDomHandler),
    pub VisitMicrotask: unsafe fn(*mut AddInfoVisitor, *const TqMicrotask),
    pub VisitCallbackTask: unsafe fn(*mut AddInfoVisitor, *const TqCallbackTask),
    pub VisitCallableTask: unsafe fn(*mut AddInfoVisitor, *const TqCallableTask),
    pub VisitAsyncResumeTask: unsafe fn(*mut AddInfoVisitor, *const TqAsyncResumeTask),
    pub VisitModule: unsafe fn(*mut AddInfoVisitor, *const TqModule),
    pub VisitJSModuleNamespace: unsafe fn(*mut AddInfoVisitor, *const TqJSModuleNamespace),
    pub VisitJSDeferredModuleNamespace: unsafe fn(*mut AddInfoVisitor, *const TqJSDeferredModuleNamespace),
    pub VisitScriptOrModule: unsafe fn(*mut AddInfoVisitor, *const TqScriptOrModule),
    pub VisitTrue: unsafe fn(*mut AddInfoVisitor, *const TqTrue),
    pub VisitFalse: unsafe fn(*mut AddInfoVisitor, *const TqFalse),
    pub VisitSmallOrderedHashTable: unsafe fn(*mut AddInfoVisitor, *const TqSmallOrderedHashTable),
    pub VisitSmallOrderedHashSet: unsafe fn(*mut AddInfoVisitor, *const TqSmallOrderedHashSet),
    pub VisitSmallOrderedHashMap: unsafe fn(*mut AddInfoVisitor, *const TqSmallOrderedHashMap),
    pub VisitSmallOrderedNameDictionary: unsafe fn(*mut AddInfoVisitor, *const TqSmallOrderedNameDictionary),
    pub VisitPromiseReaction: unsafe fn(*mut AddInfoVisitor, *const TqPromiseReaction),
    pub VisitPromiseReactionJobTask: unsafe fn(*mut AddInfoVisitor, *const TqPromiseReactionJobTask),
    pub VisitPromiseFulfillReactionJobTask: unsafe fn(*mut AddInfoVisitor, *const TqPromiseFulfillReactionJobTask),
    pub VisitPromiseRejectReactionJobTask: unsafe fn(*mut AddInfoVisitor, *const TqPromiseRejectReactionJobTask),
    pub VisitPromiseResolveThenableJobTask: unsafe fn(*mut AddInfoVisitor, *const TqPromiseResolveThenableJobTask),
    pub VisitPropertyArray: unsafe fn(*mut AddInfoVisitor, *const TqPropertyArray),
    pub VisitPropertyCell: unsafe fn(*mut AddInfoVisitor, *const TqPropertyCell),
    pub VisitPropertyDescriptorObject: unsafe fn(*mut AddInfoVisitor, *const TqPropertyDescriptorObject),
    pub VisitPrototypeInfo: unsafe fn(*mut AddInfoVisitor, *const TqPrototypeInfo),
    pub VisitScript: unsafe fn(*mut AddInfoVisitor, *const TqScript),
    pub VisitPreparseData: unsafe fn(*mut AddInfoVisitor, *const TqPreparseData),
    pub VisitInterpreterData: unsafe fn(*mut AddInfoVisitor, *const TqInterpreterData),
    pub VisitSharedFunctionInfo: unsafe fn(*mut AddInfoVisitor, *const TqSharedFunctionInfo),
    pub VisitSharedFunctionInfoWrapper: unsafe fn(*mut AddInfoVisitor, *const TqSharedFunctionInfoWrapper),
    pub VisitUncompiledData: unsafe fn(*mut AddInfoVisitor, *const TqUncompiledData),
    pub VisitUncompiledDataWithoutPreparseData:
        unsafe fn(*mut AddInfoVisitor, *const TqUncompiledDataWithoutPreparseData),
    pub VisitUncompiledDataWithPreparseData: unsafe fn(*mut AddInfoVisitor, *const TqUncompiledDataWithPreparseData),
    pub VisitUncompiledDataWithoutPreparseDataWithJob:
        unsafe fn(*mut AddInfoVisitor, *const TqUncompiledDataWithoutPreparseDataWithJob),
    pub VisitUncompiledDataWithPreparseDataAndJob:
        unsafe fn(*mut AddInfoVisitor, *const TqUncompiledDataWithPreparseDataAndJob),
    pub VisitOnHeapBasicBlockProfilerData: unsafe fn(*mut AddInfoVisitor, *const TqOnHeapBasicBlockProfilerData),
    pub VisitSourceTextModule: unsafe fn(*mut AddInfoVisitor, *const TqSourceTextModule),
    pub VisitModuleRequest: unsafe fn(*mut AddInfoVisitor, *const TqModuleRequest),
    pub VisitSourceTextModuleInfoEntry: unsafe fn(*mut AddInfoVisitor, *const TqSourceTextModuleInfoEntry),
    pub VisitConsString: unsafe fn(*mut AddInfoVisitor, *const TqConsString),
    pub VisitExternalString: unsafe fn(*mut AddInfoVisitor, *const TqExternalString),
    pub VisitExternalOneByteString: unsafe fn(*mut AddInfoVisitor, *const TqExternalOneByteString),
    pub VisitExternalTwoByteString: unsafe fn(*mut AddInfoVisitor, *const TqExternalTwoByteString),
    pub VisitInternalizedString: unsafe fn(*mut AddInfoVisitor, *const TqInternalizedString),
    pub VisitSeqString: unsafe fn(*mut AddInfoVisitor, *const TqSeqString),
    pub VisitSeqOneByteString: unsafe fn(*mut AddInfoVisitor, *const TqSeqOneByteString),
    pub VisitSeqTwoByteString: unsafe fn(*mut AddInfoVisitor, *const TqSeqTwoByteString),
    pub VisitSlicedString: unsafe fn(*mut AddInfoVisitor, *const TqSlicedString),
    pub VisitThinString: unsafe fn(*mut AddInfoVisitor, *const TqThinString),
    pub VisitForInEnumeratorHolder: unsafe fn(*mut AddInfoVisitor, *const TqForInEnumeratorHolder),
    pub VisitSwissNameDictionary: unsafe fn(*mut AddInfoVisitor, *const TqSwissNameDictionary),
    pub VisitSyntheticModule: unsafe fn(*mut AddInfoVisitor, *const TqSyntheticModule),
    pub VisitTemplateObjectDescription: unsafe fn(*mut AddInfoVisitor, *const TqTemplateObjectDescription),
    pub VisitFunctionTemplateRareData: unsafe fn(*mut AddInfoVisitor, *const TqFunctionTemplateRareData),
    pub VisitObjectTemplateInfo: unsafe fn(*mut AddInfoVisitor, *const TqObjectTemplateInfo),
    pub VisitDictionaryTemplateInfo: unsafe fn(*mut AddInfoVisitor, *const TqDictionaryTemplateInfo),
    pub VisitTurbofanType: unsafe fn(*mut AddInfoVisitor, *const TqTurbofanType),
    pub VisitTurbofanBitsetType: unsafe fn(*mut AddInfoVisitor, *const TqTurbofanBitsetType),
    pub VisitTurbofanUnionType: unsafe fn(*mut AddInfoVisitor, *const TqTurbofanUnionType),
    pub VisitTurbofanRangeType: unsafe fn(*mut AddInfoVisitor, *const TqTurbofanRangeType),
    pub VisitTurbofanHeapConstantType: unsafe fn(*mut AddInfoVisitor, *const TqTurbofanHeapConstantType),
    pub VisitTurbofanOtherNumberConstantType: unsafe fn(*mut AddInfoVisitor, *const TqTurbofanOtherNumberConstantType),
    pub VisitTurboshaftType: unsafe fn(*mut AddInfoVisitor, *const TqTurboshaftType),
    pub VisitTurboshaftWord32Type: unsafe fn(*mut AddInfoVisitor, *const TqTurboshaftWord32Type),
    pub VisitTurboshaftWord32RangeType: unsafe fn(*mut AddInfoVisitor, *const TqTurboshaftWord32RangeType),
    pub VisitTurboshaftWord32SetType: unsafe fn(*mut AddInfoVisitor, *const TqTurboshaftWord32SetType),
    pub VisitTurboshaftWord64Type: unsafe fn(*mut AddInfoVisitor, *const TqTurboshaftWord64Type),
    pub VisitTurboshaftWord64RangeType: unsafe fn(*mut AddInfoVisitor, *const TqTurboshaftWord64RangeType),
    pub VisitTurboshaftWord64SetType: unsafe fn(*mut AddInfoVisitor, *const TqTurboshaftWord64SetType),
    pub VisitTurboshaftFloat64Type: unsafe fn(*mut AddInfoVisitor, *const TqTurboshaftFloat64Type),
    pub VisitTurboshaftFloat64RangeType: unsafe fn(*mut AddInfoVisitor, *const TqTurboshaftFloat64RangeType),
    pub VisitTurboshaftFloat64SetType: unsafe fn(*mut AddInfoVisitor, *const TqTurboshaftFloat64SetType),
    pub VisitSortState: unsafe fn(*mut AddInfoVisitor, *const TqSortState),
    pub VisitJSV8BreakIterator: unsafe fn(*mut AddInfoVisitor, *const TqJSV8BreakIterator),
    pub VisitJSCollator: unsafe fn(*mut AddInfoVisitor, *const TqJSCollator),
    pub VisitJSDateTimeFormat: unsafe fn(*mut AddInfoVisitor, *const TqJSDateTimeFormat),
    pub VisitJSDisplayNames: unsafe fn(*mut AddInfoVisitor, *const TqJSDisplayNames),
    pub VisitJSDurationFormat: unsafe fn(*mut AddInfoVisitor, *const TqJSDurationFormat),
    pub VisitJSListFormat: unsafe fn(*mut AddInfoVisitor, *const TqJSListFormat),
    pub VisitJSLocale: unsafe fn(*mut AddInfoVisitor, *const TqJSLocale),
    pub VisitJSNumberFormat: unsafe fn(*mut AddInfoVisitor, *const TqJSNumberFormat),
    pub VisitJSPluralRules: unsafe fn(*mut AddInfoVisitor, *const TqJSPluralRules),
    pub VisitJSRelativeTimeFormat: unsafe fn(*mut AddInfoVisitor, *const TqJSRelativeTimeFormat),
    pub VisitJSSegmentIterator: unsafe fn(*mut AddInfoVisitor, *const TqJSSegmentIterator),
    pub VisitJSSegmentDataObject: unsafe fn(*mut AddInfoVisitor, *const TqJSSegmentDataObject),
    pub VisitJSSegmentDataObjectWithIsWordLike:
        unsafe fn(*mut AddInfoVisitor, *const TqJSSegmentDataObjectWithIsWordLike),
    pub VisitJSSegmenter: unsafe fn(*mut AddInfoVisitor, *const TqJSSegmenter),
    pub VisitJSSegments: unsafe fn(*mut AddInfoVisitor, *const TqJSSegments),
    pub VisitJSTemporalDuration: unsafe fn(*mut AddInfoVisitor, *const TqJSTemporalDuration),
    pub VisitJSTemporalInstant: unsafe fn(*mut AddInfoVisitor, *const TqJSTemporalInstant),
    pub VisitJSTemporalPlainDateTime: unsafe fn(*mut AddInfoVisitor, *const TqJSTemporalPlainDateTime),
    pub VisitJSTemporalPlainDate: unsafe fn(*mut AddInfoVisitor, *const TqJSTemporalPlainDate),
    pub VisitJSTemporalPlainMonthDay: unsafe fn(*mut AddInfoVisitor, *const TqJSTemporalPlainMonthDay),
    pub VisitJSTemporalPlainTime: unsafe fn(*mut AddInfoVisitor, *const TqJSTemporalPlainTime),
    pub VisitJSTemporalPlainYearMonth: unsafe fn(*mut AddInfoVisitor, *const TqJSTemporalPlainYearMonth),
    pub VisitJSTemporalZonedDateTime: unsafe fn(*mut AddInfoVisitor, *const TqJSTemporalZonedDateTime),
    pub VisitWasmImportData: unsafe fn(*mut AddInfoVisitor, *const TqWasmImportData),
    pub VisitWasmInstanceObject: unsafe fn(*mut AddInfoVisitor, *const TqWasmInstanceObject),
    pub VisitWasmFastApiCallData: unsafe fn(*mut AddInfoVisitor, *const TqWasmFastApiCallData),
    pub VisitWasmInternalFunction: unsafe fn(*mut AddInfoVisitor, *const TqWasmInternalFunction),
    pub VisitWasmFunctionData: unsafe fn(*mut AddInfoVisitor, *const TqWasmFunctionData),
    pub VisitWasmExportedFunctionData: unsafe fn(*mut AddInfoVisitor, *const TqWasmExportedFunctionData),
    pub VisitWasmCapiFunctionData: unsafe fn(*mut AddInfoVisitor, *const TqWasmCapiFunctionData),
    pub VisitWasmResumeData: unsafe fn(*mut AddInfoVisitor, *const TqWasmResumeData),
    pub VisitWasmSuspenderObject: unsafe fn(*mut AddInfoVisitor, *const TqWasmSuspenderObject),
    pub VisitWasmContinuationObject: unsafe fn(*mut AddInfoVisitor, *const TqWasmContinuationObject),
    pub VisitWasmStackObject: unsafe fn(*mut AddInfoVisitor, *const TqWasmStackObject),
    pub VisitWasmExceptionTag: unsafe fn(*mut AddInfoVisitor, *const TqWasmExceptionTag),
    pub VisitWasmModuleObject: unsafe fn(*mut AddInfoVisitor, *const TqWasmModuleObject),
    pub VisitWasmTableObject: unsafe fn(*mut AddInfoVisitor, *const TqWasmTableObject),
    pub VisitWasmMemoryObject: unsafe fn(*mut AddInfoVisitor, *const TqWasmMemoryObject),
    pub VisitWasmGlobalObject: unsafe fn(*mut AddInfoVisitor, *const TqWasmGlobalObject),
    pub VisitWasmTagObject: unsafe fn(*mut AddInfoVisitor, *const TqWasmTagObject),
    pub VisitWasmTypeInfo: unsafe fn(*mut AddInfoVisitor, *const TqWasmTypeInfo),
    pub VisitWasmObject: unsafe fn(*mut AddInfoVisitor, *const TqWasmObject),
    pub VisitWasmStruct: unsafe fn(*mut AddInfoVisitor, *const TqWasmStruct),
    pub VisitWasmArray: unsafe fn(*mut AddInfoVisitor, *const TqWasmArray),
    pub VisitWasmCustomMap: unsafe fn(*mut AddInfoVisitor, *const TqWasmCustomMap),
    pub VisitWasmCustomMapWrapper: unsafe fn(*mut AddInfoVisitor, *const TqWasmCustomMapWrapper),
    pub VisitWasmStringViewIter: unsafe fn(*mut AddInfoVisitor, *const TqWasmStringViewIter),
    pub VisitWasmSuspendingObject: unsafe fn(*mut AddInfoVisitor, *const TqWasmSuspendingObject),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddInfoVisitor {
    pub base: TqObjectVisitor,
    // Inputs used by this visitor:
    pub accessor_: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    pub heap_addresses_: *const HeapAddresses,
    // Outputs generated by this visitor:
    /// A brief description of the object.
    pub brief_: string,
    /// A list of extra properties to append after the automatic ones that are
    /// created for all Torque-defined class fields.
    pub properties_: vector_unique_ptr_ObjectProperty,
}

impl rt::Destroy for AddInfoVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddInfoVisitor) { AddInfoVisitor::dtor(this) }
}

pub static AddInfoVisitor_VTABLE: rt::Const<(rt::VTable<AddInfoVisitor_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: AddInfoVisitor_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: AddInfoVisitor_vtable {
        VisitObject: |p0, p1| unsafe { TqObjectVisitor::VisitObject(p0 as *mut TqObjectVisitor, p1) },
        VisitHeapObject: |p0, p1| unsafe { TqObjectVisitor::VisitHeapObject(p0 as *mut TqObjectVisitor, p1) },
        VisitFixedArrayBase: |p0, p1| unsafe { TqObjectVisitor::VisitFixedArrayBase(p0 as *mut TqObjectVisitor, p1) },
        VisitFixedArray: |p0, p1| unsafe { TqObjectVisitor::VisitFixedArray(p0 as *mut TqObjectVisitor, p1) },
        VisitPrimitiveHeapObject: |p0, p1| unsafe {
            TqObjectVisitor::VisitPrimitiveHeapObject(p0 as *mut TqObjectVisitor, p1)
        },
        VisitHeapNumber: |p0, p1| unsafe { TqObjectVisitor::VisitHeapNumber(p0 as *mut TqObjectVisitor, p1) },
        VisitName: |p0, p1| unsafe { TqObjectVisitor::VisitName(p0 as *mut TqObjectVisitor, p1) },
        VisitString: AddInfoVisitor::VisitString,
        VisitSymbol: |p0, p1| unsafe { TqObjectVisitor::VisitSymbol(p0 as *mut TqObjectVisitor, p1) },
        VisitOddball: |p0, p1| unsafe { TqObjectVisitor::VisitOddball(p0 as *mut TqObjectVisitor, p1) },
        VisitBoolean: |p0, p1| unsafe { TqObjectVisitor::VisitBoolean(p0 as *mut TqObjectVisitor, p1) },
        VisitNull: |p0, p1| unsafe { TqObjectVisitor::VisitNull(p0 as *mut TqObjectVisitor, p1) },
        VisitUndefined: |p0, p1| unsafe { TqObjectVisitor::VisitUndefined(p0 as *mut TqObjectVisitor, p1) },
        VisitJSReceiver: |p0, p1| unsafe { TqObjectVisitor::VisitJSReceiver(p0 as *mut TqObjectVisitor, p1) },
        VisitContext: |p0, p1| unsafe { TqObjectVisitor::VisitContext(p0 as *mut TqObjectVisitor, p1) },
        VisitJSObject: AddInfoVisitor::VisitJSObject,
        VisitJSObjectWithEmbedderSlots: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSObjectWithEmbedderSlots(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSPromise: |p0, p1| unsafe { TqObjectVisitor::VisitJSPromise(p0 as *mut TqObjectVisitor, p1) },
        VisitJSFunctionOrBoundFunctionOrWrappedFunction: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSFunctionOrBoundFunctionOrWrappedFunction(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSFunction: |p0, p1| unsafe { TqObjectVisitor::VisitJSFunction(p0 as *mut TqObjectVisitor, p1) },
        VisitTrustedObject: |p0, p1| unsafe { TqObjectVisitor::VisitTrustedObject(p0 as *mut TqObjectVisitor, p1) },
        VisitWeakFixedArray: |p0, p1| unsafe { TqObjectVisitor::VisitWeakFixedArray(p0 as *mut TqObjectVisitor, p1) },
        VisitForeign: |p0, p1| unsafe { TqObjectVisitor::VisitForeign(p0 as *mut TqObjectVisitor, p1) },
        VisitJSProxy: |p0, p1| unsafe { TqObjectVisitor::VisitJSProxy(p0 as *mut TqObjectVisitor, p1) },
        VisitJSBoundFunction: |p0, p1| unsafe { TqObjectVisitor::VisitJSBoundFunction(p0 as *mut TqObjectVisitor, p1) },
        VisitJSWrappedFunction: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSWrappedFunction(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSAPIObjectWithEmbedderSlots: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSAPIObjectWithEmbedderSlots(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSCustomElementsObject: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSCustomElementsObject(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSSpecialObject: |p0, p1| unsafe { TqObjectVisitor::VisitJSSpecialObject(p0 as *mut TqObjectVisitor, p1) },
        VisitMap: |p0, p1| unsafe { TqObjectVisitor::VisitMap(p0 as *mut TqObjectVisitor, p1) },
        VisitWeakCell: |p0, p1| unsafe { TqObjectVisitor::VisitWeakCell(p0 as *mut TqObjectVisitor, p1) },
        VisitTemplateInfo: |p0, p1| unsafe { TqObjectVisitor::VisitTemplateInfo(p0 as *mut TqObjectVisitor, p1) },
        VisitTemplateInfoWithProperties: |p0, p1| unsafe {
            TqObjectVisitor::VisitTemplateInfoWithProperties(p0 as *mut TqObjectVisitor, p1)
        },
        VisitFunctionTemplateInfo: |p0, p1| unsafe {
            TqObjectVisitor::VisitFunctionTemplateInfo(p0 as *mut TqObjectVisitor, p1)
        },
        VisitWasmFuncRef: |p0, p1| unsafe { TqObjectVisitor::VisitWasmFuncRef(p0 as *mut TqObjectVisitor, p1) },
        VisitWasmNull: |p0, p1| unsafe { TqObjectVisitor::VisitWasmNull(p0 as *mut TqObjectVisitor, p1) },
        VisitJSCollection: |p0, p1| unsafe { TqObjectVisitor::VisitJSCollection(p0 as *mut TqObjectVisitor, p1) },
        VisitJSSet: |p0, p1| unsafe { TqObjectVisitor::VisitJSSet(p0 as *mut TqObjectVisitor, p1) },
        VisitJSMap: |p0, p1| unsafe { TqObjectVisitor::VisitJSMap(p0 as *mut TqObjectVisitor, p1) },
        VisitStruct: |p0, p1| unsafe { TqObjectVisitor::VisitStruct(p0 as *mut TqObjectVisitor, p1) },
        VisitPromiseCapability: |p0, p1| unsafe {
            TqObjectVisitor::VisitPromiseCapability(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSArrayBufferView: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSArrayBufferView(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSTypedArray: |p0, p1| unsafe { TqObjectVisitor::VisitJSTypedArray(p0 as *mut TqObjectVisitor, p1) },
        VisitDataHandler: |p0, p1| unsafe { TqObjectVisitor::VisitDataHandler(p0 as *mut TqObjectVisitor, p1) },
        VisitInterceptorInfo: |p0, p1| unsafe { TqObjectVisitor::VisitInterceptorInfo(p0 as *mut TqObjectVisitor, p1) },
        VisitAccessCheckInfo: |p0, p1| unsafe { TqObjectVisitor::VisitAccessCheckInfo(p0 as *mut TqObjectVisitor, p1) },
        VisitAccessorInfo: |p0, p1| unsafe { TqObjectVisitor::VisitAccessorInfo(p0 as *mut TqObjectVisitor, p1) },
        VisitJSArgumentsObject: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSArgumentsObject(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSSloppyArgumentsObject: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSSloppyArgumentsObject(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSStrictArgumentsObject: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSStrictArgumentsObject(p0 as *mut TqObjectVisitor, p1)
        },
        VisitSloppyArgumentsElements: |p0, p1| unsafe {
            TqObjectVisitor::VisitSloppyArgumentsElements(p0 as *mut TqObjectVisitor, p1)
        },
        VisitAliasedArgumentsEntry: |p0, p1| unsafe {
            TqObjectVisitor::VisitAliasedArgumentsEntry(p0 as *mut TqObjectVisitor, p1)
        },
        VisitCallSiteInfo: |p0, p1| unsafe { TqObjectVisitor::VisitCallSiteInfo(p0 as *mut TqObjectVisitor, p1) },
        VisitCell: |p0, p1| unsafe { TqObjectVisitor::VisitCell(p0 as *mut TqObjectVisitor, p1) },
        VisitWeakArrayList: |p0, p1| unsafe { TqObjectVisitor::VisitWeakArrayList(p0 as *mut TqObjectVisitor, p1) },
        VisitExposedTrustedObject: |p0, p1| unsafe {
            TqObjectVisitor::VisitExposedTrustedObject(p0 as *mut TqObjectVisitor, p1)
        },
        VisitBytecodeArray: |p0, p1| unsafe { TqObjectVisitor::VisitBytecodeArray(p0 as *mut TqObjectVisitor, p1) },
        VisitBytecodeWrapper: |p0, p1| unsafe { TqObjectVisitor::VisitBytecodeWrapper(p0 as *mut TqObjectVisitor, p1) },
        VisitScriptContextTable: |p0, p1| unsafe {
            TqObjectVisitor::VisitScriptContextTable(p0 as *mut TqObjectVisitor, p1)
        },
        VisitContextCell: |p0, p1| unsafe { TqObjectVisitor::VisitContextCell(p0 as *mut TqObjectVisitor, p1) },
        VisitScopeInfo: |p0, p1| unsafe { TqObjectVisitor::VisitScopeInfo(p0 as *mut TqObjectVisitor, p1) },
        VisitFixedDoubleArray: |p0, p1| unsafe {
            TqObjectVisitor::VisitFixedDoubleArray(p0 as *mut TqObjectVisitor, p1)
        },
        VisitByteArray: |p0, p1| unsafe { TqObjectVisitor::VisitByteArray(p0 as *mut TqObjectVisitor, p1) },
        VisitRegExpMatchInfo: |p0, p1| unsafe { TqObjectVisitor::VisitRegExpMatchInfo(p0 as *mut TqObjectVisitor, p1) },
        VisitCppHeapExternalObject: |p0, p1| unsafe {
            TqObjectVisitor::VisitCppHeapExternalObject(p0 as *mut TqObjectVisitor, p1)
        },
        VisitBreakPoint: |p0, p1| unsafe { TqObjectVisitor::VisitBreakPoint(p0 as *mut TqObjectVisitor, p1) },
        VisitBreakPointInfo: |p0, p1| unsafe { TqObjectVisitor::VisitBreakPointInfo(p0 as *mut TqObjectVisitor, p1) },
        VisitDebugInfo: |p0, p1| unsafe { TqObjectVisitor::VisitDebugInfo(p0 as *mut TqObjectVisitor, p1) },
        VisitCoverageInfo: |p0, p1| unsafe { TqObjectVisitor::VisitCoverageInfo(p0 as *mut TqObjectVisitor, p1) },
        VisitStackFrameInfo: |p0, p1| unsafe { TqObjectVisitor::VisitStackFrameInfo(p0 as *mut TqObjectVisitor, p1) },
        VisitStackTraceInfo: |p0, p1| unsafe { TqObjectVisitor::VisitStackTraceInfo(p0 as *mut TqObjectVisitor, p1) },
        VisitErrorStackData: |p0, p1| unsafe { TqObjectVisitor::VisitErrorStackData(p0 as *mut TqObjectVisitor, p1) },
        VisitDebugScriptScopeInfo: |p0, p1| unsafe {
            TqObjectVisitor::VisitDebugScriptScopeInfo(p0 as *mut TqObjectVisitor, p1)
        },
        VisitEnumCache: |p0, p1| unsafe { TqObjectVisitor::VisitEnumCache(p0 as *mut TqObjectVisitor, p1) },
        VisitDescriptorArray: |p0, p1| unsafe { TqObjectVisitor::VisitDescriptorArray(p0 as *mut TqObjectVisitor, p1) },
        VisitEmbedderDataArray: |p0, p1| unsafe {
            TqObjectVisitor::VisitEmbedderDataArray(p0 as *mut TqObjectVisitor, p1)
        },
        VisitFeedbackCell: |p0, p1| unsafe { TqObjectVisitor::VisitFeedbackCell(p0 as *mut TqObjectVisitor, p1) },
        VisitClosureFeedbackCellArray: |p0, p1| unsafe {
            TqObjectVisitor::VisitClosureFeedbackCellArray(p0 as *mut TqObjectVisitor, p1)
        },
        VisitFeedbackVector: |p0, p1| unsafe { TqObjectVisitor::VisitFeedbackVector(p0 as *mut TqObjectVisitor, p1) },
        VisitFeedbackMetadata: |p0, p1| unsafe {
            TqObjectVisitor::VisitFeedbackMetadata(p0 as *mut TqObjectVisitor, p1)
        },
        VisitTrustedFixedArrayBase: |p0, p1| unsafe {
            TqObjectVisitor::VisitTrustedFixedArrayBase(p0 as *mut TqObjectVisitor, p1)
        },
        VisitTrustedFixedArray: |p0, p1| unsafe {
            TqObjectVisitor::VisitTrustedFixedArray(p0 as *mut TqObjectVisitor, p1)
        },
        VisitProtectedFixedArray: |p0, p1| unsafe {
            TqObjectVisitor::VisitProtectedFixedArray(p0 as *mut TqObjectVisitor, p1)
        },
        VisitWeakHomomorphicFixedArray: |p0, p1| unsafe {
            TqObjectVisitor::VisitWeakHomomorphicFixedArray(p0 as *mut TqObjectVisitor, p1)
        },
        VisitTrustedWeakFixedArray: |p0, p1| unsafe {
            TqObjectVisitor::VisitTrustedWeakFixedArray(p0 as *mut TqObjectVisitor, p1)
        },
        VisitProtectedWeakFixedArray: |p0, p1| unsafe {
            TqObjectVisitor::VisitProtectedWeakFixedArray(p0 as *mut TqObjectVisitor, p1)
        },
        VisitArrayList: |p0, p1| unsafe { TqObjectVisitor::VisitArrayList(p0 as *mut TqObjectVisitor, p1) },
        VisitTrustedByteArray: |p0, p1| unsafe {
            TqObjectVisitor::VisitTrustedByteArray(p0 as *mut TqObjectVisitor, p1)
        },
        VisitTrustedForeign: |p0, p1| unsafe { TqObjectVisitor::VisitTrustedForeign(p0 as *mut TqObjectVisitor, p1) },
        VisitUninitializedHeapNumber: |p0, p1| unsafe {
            TqObjectVisitor::VisitUninitializedHeapNumber(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSArrayBuffer: |p0, p1| unsafe { TqObjectVisitor::VisitJSArrayBuffer(p0 as *mut TqObjectVisitor, p1) },
        VisitJSDetachedTypedArray: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSDetachedTypedArray(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSDataViewOrRabGsabDataView: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSDataViewOrRabGsabDataView(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSDataView: |p0, p1| unsafe { TqObjectVisitor::VisitJSDataView(p0 as *mut TqObjectVisitor, p1) },
        VisitJSRabGsabDataView: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSRabGsabDataView(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSFunctionWithPrototype: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSFunctionWithPrototype(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSArrayIterator: |p0, p1| unsafe { TqObjectVisitor::VisitJSArrayIterator(p0 as *mut TqObjectVisitor, p1) },
        VisitJSArray: |p0, p1| unsafe { TqObjectVisitor::VisitJSArray(p0 as *mut TqObjectVisitor, p1) },
        VisitTemplateLiteralObject: |p0, p1| unsafe {
            TqObjectVisitor::VisitTemplateLiteralObject(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSCollectionIterator: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSCollectionIterator(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSWeakCollection: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSWeakCollection(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSWeakSet: |p0, p1| unsafe { TqObjectVisitor::VisitJSWeakSet(p0 as *mut TqObjectVisitor, p1) },
        VisitJSWeakMap: |p0, p1| unsafe { TqObjectVisitor::VisitJSWeakMap(p0 as *mut TqObjectVisitor, p1) },
        VisitJSMapIterator: |p0, p1| unsafe { TqObjectVisitor::VisitJSMapIterator(p0 as *mut TqObjectVisitor, p1) },
        VisitJSSetIterator: |p0, p1| unsafe { TqObjectVisitor::VisitJSSetIterator(p0 as *mut TqObjectVisitor, p1) },
        VisitJSDisposableStackBase: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSDisposableStackBase(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSSyncDisposableStack: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSSyncDisposableStack(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSAsyncDisposableStack: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSAsyncDisposableStack(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSFunctionWithoutPrototype: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSFunctionWithoutPrototype(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSGeneratorObject: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSGeneratorObject(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSAsyncFunctionObject: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSAsyncFunctionObject(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSAsyncGeneratorObject: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSAsyncGeneratorObject(p0 as *mut TqObjectVisitor, p1)
        },
        VisitAsyncGeneratorRequest: |p0, p1| unsafe {
            TqObjectVisitor::VisitAsyncGeneratorRequest(p0 as *mut TqObjectVisitor, p1)
        },
        VisitExtendedMap: |p0, p1| unsafe { TqObjectVisitor::VisitExtendedMap(p0 as *mut TqObjectVisitor, p1) },
        VisitJSInterceptorMap: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSInterceptorMap(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSIteratorHelper: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSIteratorHelper(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSIteratorHelperSimple: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSIteratorHelperSimple(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSIteratorMapHelper: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSIteratorMapHelper(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSIteratorFilterHelper: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSIteratorFilterHelper(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSIteratorTakeHelper: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSIteratorTakeHelper(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSIteratorDropHelper: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSIteratorDropHelper(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSIteratorFlatMapHelper: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSIteratorFlatMapHelper(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSIteratorConcatHelper: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSIteratorConcatHelper(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSIteratorZipHelper: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSIteratorZipHelper(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSIteratorZipKeyedHelper: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSIteratorZipKeyedHelper(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSExternalObject: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSExternalObject(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSGlobalProxy: |p0, p1| unsafe { TqObjectVisitor::VisitJSGlobalProxy(p0 as *mut TqObjectVisitor, p1) },
        VisitJSGlobalObject: |p0, p1| unsafe { TqObjectVisitor::VisitJSGlobalObject(p0 as *mut TqObjectVisitor, p1) },
        VisitJSPrimitiveWrapper: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSPrimitiveWrapper(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSMessageObject: |p0, p1| unsafe { TqObjectVisitor::VisitJSMessageObject(p0 as *mut TqObjectVisitor, p1) },
        VisitJSDate: |p0, p1| unsafe { TqObjectVisitor::VisitJSDate(p0 as *mut TqObjectVisitor, p1) },
        VisitJSAsyncFromSyncIterator: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSAsyncFromSyncIterator(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSStringIterator: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSStringIterator(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSValidIteratorWrapper: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSValidIteratorWrapper(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSProxyRevocableResult: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSProxyRevocableResult(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSRawJson: |p0, p1| unsafe { TqObjectVisitor::VisitJSRawJson(p0 as *mut TqObjectVisitor, p1) },
        VisitJSRegExpStringIterator: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSRegExpStringIterator(p0 as *mut TqObjectVisitor, p1)
        },
        VisitRegExpData: |p0, p1| unsafe { TqObjectVisitor::VisitRegExpData(p0 as *mut TqObjectVisitor, p1) },
        VisitAtomRegExpData: |p0, p1| unsafe { TqObjectVisitor::VisitAtomRegExpData(p0 as *mut TqObjectVisitor, p1) },
        VisitIrRegExpData: |p0, p1| unsafe { TqObjectVisitor::VisitIrRegExpData(p0 as *mut TqObjectVisitor, p1) },
        VisitRegExpDataWrapper: |p0, p1| unsafe {
            TqObjectVisitor::VisitRegExpDataWrapper(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSRegExp: |p0, p1| unsafe { TqObjectVisitor::VisitJSRegExp(p0 as *mut TqObjectVisitor, p1) },
        VisitJSRegExpResult: |p0, p1| unsafe { TqObjectVisitor::VisitJSRegExpResult(p0 as *mut TqObjectVisitor, p1) },
        VisitJSRegExpResultWithIndices: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSRegExpResultWithIndices(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSRegExpResultIndices: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSRegExpResultIndices(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSShadowRealm: |p0, p1| unsafe { TqObjectVisitor::VisitJSShadowRealm(p0 as *mut TqObjectVisitor, p1) },
        VisitJSFinalizationRegistry: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSFinalizationRegistry(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSWeakRef: |p0, p1| unsafe { TqObjectVisitor::VisitJSWeakRef(p0 as *mut TqObjectVisitor, p1) },
        VisitObjectBoilerplateDescription: |p0, p1| unsafe {
            TqObjectVisitor::VisitObjectBoilerplateDescription(p0 as *mut TqObjectVisitor, p1)
        },
        VisitArrayBoilerplateDescription: |p0, p1| unsafe {
            TqObjectVisitor::VisitArrayBoilerplateDescription(p0 as *mut TqObjectVisitor, p1)
        },
        VisitRegExpBoilerplateDescription: |p0, p1| unsafe {
            TqObjectVisitor::VisitRegExpBoilerplateDescription(p0 as *mut TqObjectVisitor, p1)
        },
        VisitClassBoilerplate: |p0, p1| unsafe {
            TqObjectVisitor::VisitClassBoilerplate(p0 as *mut TqObjectVisitor, p1)
        },
        VisitPrototypeSharedClosureInfo: |p0, p1| unsafe {
            TqObjectVisitor::VisitPrototypeSharedClosureInfo(p0 as *mut TqObjectVisitor, p1)
        },
        VisitCppGCManagedBase: |p0, p1| unsafe {
            TqObjectVisitor::VisitCppGCManagedBase(p0 as *mut TqObjectVisitor, p1)
        },
        VisitMegaDomHandler: |p0, p1| unsafe { TqObjectVisitor::VisitMegaDomHandler(p0 as *mut TqObjectVisitor, p1) },
        VisitMicrotask: |p0, p1| unsafe { TqObjectVisitor::VisitMicrotask(p0 as *mut TqObjectVisitor, p1) },
        VisitCallbackTask: |p0, p1| unsafe { TqObjectVisitor::VisitCallbackTask(p0 as *mut TqObjectVisitor, p1) },
        VisitCallableTask: |p0, p1| unsafe { TqObjectVisitor::VisitCallableTask(p0 as *mut TqObjectVisitor, p1) },
        VisitAsyncResumeTask: |p0, p1| unsafe { TqObjectVisitor::VisitAsyncResumeTask(p0 as *mut TqObjectVisitor, p1) },
        VisitModule: |p0, p1| unsafe { TqObjectVisitor::VisitModule(p0 as *mut TqObjectVisitor, p1) },
        VisitJSModuleNamespace: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSModuleNamespace(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSDeferredModuleNamespace: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSDeferredModuleNamespace(p0 as *mut TqObjectVisitor, p1)
        },
        VisitScriptOrModule: |p0, p1| unsafe { TqObjectVisitor::VisitScriptOrModule(p0 as *mut TqObjectVisitor, p1) },
        VisitTrue: |p0, p1| unsafe { TqObjectVisitor::VisitTrue(p0 as *mut TqObjectVisitor, p1) },
        VisitFalse: |p0, p1| unsafe { TqObjectVisitor::VisitFalse(p0 as *mut TqObjectVisitor, p1) },
        VisitSmallOrderedHashTable: |p0, p1| unsafe {
            TqObjectVisitor::VisitSmallOrderedHashTable(p0 as *mut TqObjectVisitor, p1)
        },
        VisitSmallOrderedHashSet: |p0, p1| unsafe {
            TqObjectVisitor::VisitSmallOrderedHashSet(p0 as *mut TqObjectVisitor, p1)
        },
        VisitSmallOrderedHashMap: |p0, p1| unsafe {
            TqObjectVisitor::VisitSmallOrderedHashMap(p0 as *mut TqObjectVisitor, p1)
        },
        VisitSmallOrderedNameDictionary: |p0, p1| unsafe {
            TqObjectVisitor::VisitSmallOrderedNameDictionary(p0 as *mut TqObjectVisitor, p1)
        },
        VisitPromiseReaction: |p0, p1| unsafe { TqObjectVisitor::VisitPromiseReaction(p0 as *mut TqObjectVisitor, p1) },
        VisitPromiseReactionJobTask: |p0, p1| unsafe {
            TqObjectVisitor::VisitPromiseReactionJobTask(p0 as *mut TqObjectVisitor, p1)
        },
        VisitPromiseFulfillReactionJobTask: |p0, p1| unsafe {
            TqObjectVisitor::VisitPromiseFulfillReactionJobTask(p0 as *mut TqObjectVisitor, p1)
        },
        VisitPromiseRejectReactionJobTask: |p0, p1| unsafe {
            TqObjectVisitor::VisitPromiseRejectReactionJobTask(p0 as *mut TqObjectVisitor, p1)
        },
        VisitPromiseResolveThenableJobTask: |p0, p1| unsafe {
            TqObjectVisitor::VisitPromiseResolveThenableJobTask(p0 as *mut TqObjectVisitor, p1)
        },
        VisitPropertyArray: |p0, p1| unsafe { TqObjectVisitor::VisitPropertyArray(p0 as *mut TqObjectVisitor, p1) },
        VisitPropertyCell: |p0, p1| unsafe { TqObjectVisitor::VisitPropertyCell(p0 as *mut TqObjectVisitor, p1) },
        VisitPropertyDescriptorObject: |p0, p1| unsafe {
            TqObjectVisitor::VisitPropertyDescriptorObject(p0 as *mut TqObjectVisitor, p1)
        },
        VisitPrototypeInfo: |p0, p1| unsafe { TqObjectVisitor::VisitPrototypeInfo(p0 as *mut TqObjectVisitor, p1) },
        VisitScript: |p0, p1| unsafe { TqObjectVisitor::VisitScript(p0 as *mut TqObjectVisitor, p1) },
        VisitPreparseData: |p0, p1| unsafe { TqObjectVisitor::VisitPreparseData(p0 as *mut TqObjectVisitor, p1) },
        VisitInterpreterData: |p0, p1| unsafe { TqObjectVisitor::VisitInterpreterData(p0 as *mut TqObjectVisitor, p1) },
        VisitSharedFunctionInfo: |p0, p1| unsafe {
            TqObjectVisitor::VisitSharedFunctionInfo(p0 as *mut TqObjectVisitor, p1)
        },
        VisitSharedFunctionInfoWrapper: |p0, p1| unsafe {
            TqObjectVisitor::VisitSharedFunctionInfoWrapper(p0 as *mut TqObjectVisitor, p1)
        },
        VisitUncompiledData: |p0, p1| unsafe { TqObjectVisitor::VisitUncompiledData(p0 as *mut TqObjectVisitor, p1) },
        VisitUncompiledDataWithoutPreparseData: |p0, p1| unsafe {
            TqObjectVisitor::VisitUncompiledDataWithoutPreparseData(p0 as *mut TqObjectVisitor, p1)
        },
        VisitUncompiledDataWithPreparseData: |p0, p1| unsafe {
            TqObjectVisitor::VisitUncompiledDataWithPreparseData(p0 as *mut TqObjectVisitor, p1)
        },
        VisitUncompiledDataWithoutPreparseDataWithJob: |p0, p1| unsafe {
            TqObjectVisitor::VisitUncompiledDataWithoutPreparseDataWithJob(p0 as *mut TqObjectVisitor, p1)
        },
        VisitUncompiledDataWithPreparseDataAndJob: |p0, p1| unsafe {
            TqObjectVisitor::VisitUncompiledDataWithPreparseDataAndJob(p0 as *mut TqObjectVisitor, p1)
        },
        VisitOnHeapBasicBlockProfilerData: |p0, p1| unsafe {
            TqObjectVisitor::VisitOnHeapBasicBlockProfilerData(p0 as *mut TqObjectVisitor, p1)
        },
        VisitSourceTextModule: |p0, p1| unsafe {
            TqObjectVisitor::VisitSourceTextModule(p0 as *mut TqObjectVisitor, p1)
        },
        VisitModuleRequest: |p0, p1| unsafe { TqObjectVisitor::VisitModuleRequest(p0 as *mut TqObjectVisitor, p1) },
        VisitSourceTextModuleInfoEntry: |p0, p1| unsafe {
            TqObjectVisitor::VisitSourceTextModuleInfoEntry(p0 as *mut TqObjectVisitor, p1)
        },
        VisitConsString: |p0, p1| unsafe { TqObjectVisitor::VisitConsString(p0 as *mut TqObjectVisitor, p1) },
        VisitExternalString: |p0, p1| unsafe { TqObjectVisitor::VisitExternalString(p0 as *mut TqObjectVisitor, p1) },
        VisitExternalOneByteString: |p0, p1| unsafe {
            TqObjectVisitor::VisitExternalOneByteString(p0 as *mut TqObjectVisitor, p1)
        },
        VisitExternalTwoByteString: |p0, p1| unsafe {
            TqObjectVisitor::VisitExternalTwoByteString(p0 as *mut TqObjectVisitor, p1)
        },
        VisitInternalizedString: |p0, p1| unsafe {
            TqObjectVisitor::VisitInternalizedString(p0 as *mut TqObjectVisitor, p1)
        },
        VisitSeqString: AddInfoVisitor::VisitSeqString,
        VisitSeqOneByteString: |p0, p1| unsafe {
            TqObjectVisitor::VisitSeqOneByteString(p0 as *mut TqObjectVisitor, p1)
        },
        VisitSeqTwoByteString: |p0, p1| unsafe {
            TqObjectVisitor::VisitSeqTwoByteString(p0 as *mut TqObjectVisitor, p1)
        },
        VisitSlicedString: |p0, p1| unsafe { TqObjectVisitor::VisitSlicedString(p0 as *mut TqObjectVisitor, p1) },
        VisitThinString: |p0, p1| unsafe { TqObjectVisitor::VisitThinString(p0 as *mut TqObjectVisitor, p1) },
        VisitForInEnumeratorHolder: |p0, p1| unsafe {
            TqObjectVisitor::VisitForInEnumeratorHolder(p0 as *mut TqObjectVisitor, p1)
        },
        VisitSwissNameDictionary: |p0, p1| unsafe {
            TqObjectVisitor::VisitSwissNameDictionary(p0 as *mut TqObjectVisitor, p1)
        },
        VisitSyntheticModule: |p0, p1| unsafe { TqObjectVisitor::VisitSyntheticModule(p0 as *mut TqObjectVisitor, p1) },
        VisitTemplateObjectDescription: |p0, p1| unsafe {
            TqObjectVisitor::VisitTemplateObjectDescription(p0 as *mut TqObjectVisitor, p1)
        },
        VisitFunctionTemplateRareData: |p0, p1| unsafe {
            TqObjectVisitor::VisitFunctionTemplateRareData(p0 as *mut TqObjectVisitor, p1)
        },
        VisitObjectTemplateInfo: |p0, p1| unsafe {
            TqObjectVisitor::VisitObjectTemplateInfo(p0 as *mut TqObjectVisitor, p1)
        },
        VisitDictionaryTemplateInfo: |p0, p1| unsafe {
            TqObjectVisitor::VisitDictionaryTemplateInfo(p0 as *mut TqObjectVisitor, p1)
        },
        VisitTurbofanType: |p0, p1| unsafe { TqObjectVisitor::VisitTurbofanType(p0 as *mut TqObjectVisitor, p1) },
        VisitTurbofanBitsetType: |p0, p1| unsafe {
            TqObjectVisitor::VisitTurbofanBitsetType(p0 as *mut TqObjectVisitor, p1)
        },
        VisitTurbofanUnionType: |p0, p1| unsafe {
            TqObjectVisitor::VisitTurbofanUnionType(p0 as *mut TqObjectVisitor, p1)
        },
        VisitTurbofanRangeType: |p0, p1| unsafe {
            TqObjectVisitor::VisitTurbofanRangeType(p0 as *mut TqObjectVisitor, p1)
        },
        VisitTurbofanHeapConstantType: |p0, p1| unsafe {
            TqObjectVisitor::VisitTurbofanHeapConstantType(p0 as *mut TqObjectVisitor, p1)
        },
        VisitTurbofanOtherNumberConstantType: |p0, p1| unsafe {
            TqObjectVisitor::VisitTurbofanOtherNumberConstantType(p0 as *mut TqObjectVisitor, p1)
        },
        VisitTurboshaftType: |p0, p1| unsafe { TqObjectVisitor::VisitTurboshaftType(p0 as *mut TqObjectVisitor, p1) },
        VisitTurboshaftWord32Type: |p0, p1| unsafe {
            TqObjectVisitor::VisitTurboshaftWord32Type(p0 as *mut TqObjectVisitor, p1)
        },
        VisitTurboshaftWord32RangeType: |p0, p1| unsafe {
            TqObjectVisitor::VisitTurboshaftWord32RangeType(p0 as *mut TqObjectVisitor, p1)
        },
        VisitTurboshaftWord32SetType: |p0, p1| unsafe {
            TqObjectVisitor::VisitTurboshaftWord32SetType(p0 as *mut TqObjectVisitor, p1)
        },
        VisitTurboshaftWord64Type: |p0, p1| unsafe {
            TqObjectVisitor::VisitTurboshaftWord64Type(p0 as *mut TqObjectVisitor, p1)
        },
        VisitTurboshaftWord64RangeType: |p0, p1| unsafe {
            TqObjectVisitor::VisitTurboshaftWord64RangeType(p0 as *mut TqObjectVisitor, p1)
        },
        VisitTurboshaftWord64SetType: |p0, p1| unsafe {
            TqObjectVisitor::VisitTurboshaftWord64SetType(p0 as *mut TqObjectVisitor, p1)
        },
        VisitTurboshaftFloat64Type: |p0, p1| unsafe {
            TqObjectVisitor::VisitTurboshaftFloat64Type(p0 as *mut TqObjectVisitor, p1)
        },
        VisitTurboshaftFloat64RangeType: |p0, p1| unsafe {
            TqObjectVisitor::VisitTurboshaftFloat64RangeType(p0 as *mut TqObjectVisitor, p1)
        },
        VisitTurboshaftFloat64SetType: |p0, p1| unsafe {
            TqObjectVisitor::VisitTurboshaftFloat64SetType(p0 as *mut TqObjectVisitor, p1)
        },
        VisitSortState: |p0, p1| unsafe { TqObjectVisitor::VisitSortState(p0 as *mut TqObjectVisitor, p1) },
        VisitJSV8BreakIterator: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSV8BreakIterator(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSCollator: |p0, p1| unsafe { TqObjectVisitor::VisitJSCollator(p0 as *mut TqObjectVisitor, p1) },
        VisitJSDateTimeFormat: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSDateTimeFormat(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSDisplayNames: |p0, p1| unsafe { TqObjectVisitor::VisitJSDisplayNames(p0 as *mut TqObjectVisitor, p1) },
        VisitJSDurationFormat: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSDurationFormat(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSListFormat: |p0, p1| unsafe { TqObjectVisitor::VisitJSListFormat(p0 as *mut TqObjectVisitor, p1) },
        VisitJSLocale: |p0, p1| unsafe { TqObjectVisitor::VisitJSLocale(p0 as *mut TqObjectVisitor, p1) },
        VisitJSNumberFormat: |p0, p1| unsafe { TqObjectVisitor::VisitJSNumberFormat(p0 as *mut TqObjectVisitor, p1) },
        VisitJSPluralRules: |p0, p1| unsafe { TqObjectVisitor::VisitJSPluralRules(p0 as *mut TqObjectVisitor, p1) },
        VisitJSRelativeTimeFormat: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSRelativeTimeFormat(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSSegmentIterator: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSSegmentIterator(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSSegmentDataObject: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSSegmentDataObject(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSSegmentDataObjectWithIsWordLike: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSSegmentDataObjectWithIsWordLike(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSSegmenter: |p0, p1| unsafe { TqObjectVisitor::VisitJSSegmenter(p0 as *mut TqObjectVisitor, p1) },
        VisitJSSegments: |p0, p1| unsafe { TqObjectVisitor::VisitJSSegments(p0 as *mut TqObjectVisitor, p1) },
        VisitJSTemporalDuration: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSTemporalDuration(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSTemporalInstant: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSTemporalInstant(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSTemporalPlainDateTime: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSTemporalPlainDateTime(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSTemporalPlainDate: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSTemporalPlainDate(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSTemporalPlainMonthDay: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSTemporalPlainMonthDay(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSTemporalPlainTime: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSTemporalPlainTime(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSTemporalPlainYearMonth: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSTemporalPlainYearMonth(p0 as *mut TqObjectVisitor, p1)
        },
        VisitJSTemporalZonedDateTime: |p0, p1| unsafe {
            TqObjectVisitor::VisitJSTemporalZonedDateTime(p0 as *mut TqObjectVisitor, p1)
        },
        VisitWasmImportData: |p0, p1| unsafe { TqObjectVisitor::VisitWasmImportData(p0 as *mut TqObjectVisitor, p1) },
        VisitWasmInstanceObject: |p0, p1| unsafe {
            TqObjectVisitor::VisitWasmInstanceObject(p0 as *mut TqObjectVisitor, p1)
        },
        VisitWasmFastApiCallData: |p0, p1| unsafe {
            TqObjectVisitor::VisitWasmFastApiCallData(p0 as *mut TqObjectVisitor, p1)
        },
        VisitWasmInternalFunction: |p0, p1| unsafe {
            TqObjectVisitor::VisitWasmInternalFunction(p0 as *mut TqObjectVisitor, p1)
        },
        VisitWasmFunctionData: |p0, p1| unsafe {
            TqObjectVisitor::VisitWasmFunctionData(p0 as *mut TqObjectVisitor, p1)
        },
        VisitWasmExportedFunctionData: |p0, p1| unsafe {
            TqObjectVisitor::VisitWasmExportedFunctionData(p0 as *mut TqObjectVisitor, p1)
        },
        VisitWasmCapiFunctionData: |p0, p1| unsafe {
            TqObjectVisitor::VisitWasmCapiFunctionData(p0 as *mut TqObjectVisitor, p1)
        },
        VisitWasmResumeData: |p0, p1| unsafe { TqObjectVisitor::VisitWasmResumeData(p0 as *mut TqObjectVisitor, p1) },
        VisitWasmSuspenderObject: |p0, p1| unsafe {
            TqObjectVisitor::VisitWasmSuspenderObject(p0 as *mut TqObjectVisitor, p1)
        },
        VisitWasmContinuationObject: |p0, p1| unsafe {
            TqObjectVisitor::VisitWasmContinuationObject(p0 as *mut TqObjectVisitor, p1)
        },
        VisitWasmStackObject: |p0, p1| unsafe { TqObjectVisitor::VisitWasmStackObject(p0 as *mut TqObjectVisitor, p1) },
        VisitWasmExceptionTag: |p0, p1| unsafe {
            TqObjectVisitor::VisitWasmExceptionTag(p0 as *mut TqObjectVisitor, p1)
        },
        VisitWasmModuleObject: |p0, p1| unsafe {
            TqObjectVisitor::VisitWasmModuleObject(p0 as *mut TqObjectVisitor, p1)
        },
        VisitWasmTableObject: |p0, p1| unsafe { TqObjectVisitor::VisitWasmTableObject(p0 as *mut TqObjectVisitor, p1) },
        VisitWasmMemoryObject: |p0, p1| unsafe {
            TqObjectVisitor::VisitWasmMemoryObject(p0 as *mut TqObjectVisitor, p1)
        },
        VisitWasmGlobalObject: |p0, p1| unsafe {
            TqObjectVisitor::VisitWasmGlobalObject(p0 as *mut TqObjectVisitor, p1)
        },
        VisitWasmTagObject: |p0, p1| unsafe { TqObjectVisitor::VisitWasmTagObject(p0 as *mut TqObjectVisitor, p1) },
        VisitWasmTypeInfo: |p0, p1| unsafe { TqObjectVisitor::VisitWasmTypeInfo(p0 as *mut TqObjectVisitor, p1) },
        VisitWasmObject: |p0, p1| unsafe { TqObjectVisitor::VisitWasmObject(p0 as *mut TqObjectVisitor, p1) },
        VisitWasmStruct: |p0, p1| unsafe { TqObjectVisitor::VisitWasmStruct(p0 as *mut TqObjectVisitor, p1) },
        VisitWasmArray: |p0, p1| unsafe { TqObjectVisitor::VisitWasmArray(p0 as *mut TqObjectVisitor, p1) },
        VisitWasmCustomMap: |p0, p1| unsafe { TqObjectVisitor::VisitWasmCustomMap(p0 as *mut TqObjectVisitor, p1) },
        VisitWasmCustomMapWrapper: |p0, p1| unsafe {
            TqObjectVisitor::VisitWasmCustomMapWrapper(p0 as *mut TqObjectVisitor, p1)
        },
        VisitWasmStringViewIter: |p0, p1| unsafe {
            TqObjectVisitor::VisitWasmStringViewIter(p0 as *mut TqObjectVisitor, p1)
        },
        VisitWasmSuspendingObject: |p0, p1| unsafe {
            TqObjectVisitor::VisitWasmSuspendingObject(p0 as *mut TqObjectVisitor, p1)
        },
    },
},));

impl AddInfoVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const AddInfoVisitor_VTABLE.0.0.slots as *const rt::Table;
        vector_unique_ptr_ObjectProperty::__Cr_dtor_fd458(&raw mut (*this).properties_);
        string::__Cr_dtor_8796b(&raw mut (*this).brief_);
    }

    /// Returns a descriptive string and a list of properties for the given object.
    /// Both may be empty, and are meant as an addition or a replacement for,
    /// the Torque-generated data about the object.
    #[inline]
    pub unsafe fn Visit(
        ret: *mut pair<string, vector_unique_ptr_ObjectProperty>,
        object: *const TqObject,
        accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
        heap_addresses: *const HeapAddresses,
    ) {
        rt::local!(visitor, Self);
        Self::ctor(visitor, accessor, heap_addresses);
        let _visitor = rt::guard(visitor);
        ((**(object as *const *const TqObject_vtable)).Visit)(object, visitor as *mut TqObjectVisitor);
        pair::<string, vector_unique_ptr_ObjectProperty>::ctor_string_0b38(
            ret,
            &raw mut (*visitor).brief_,
            &raw mut (*visitor).properties_,
        );
    }

    #[inline]
    pub unsafe fn VisitStringImpl(this: *mut Self, object: *const TqString, is_sequential: bool) {
        let mut visit_result = rt::room!(ReadStringVisitor_Result_);
        ReadStringVisitor::Visit(&raw mut visit_result, (*this).accessor_, (*this).heap_addresses_, object);
        let _visit_result = rt::guard(&raw mut visit_result);
        rt::local!(str_, __Cr_optional_695cf<string, __optional_move_base_string_0>);
        __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_optional_string_ref_430f6(
            str_,
            &raw const visit_result.maybe_truncated_string,
        );
        let _str = rt::guard(str_);
        if __optional_storage_base_string::__Cr_has_value_const_c7ad7(&raw const (*str_).base.base.base.base.base) {
            {
                rt::temp!(t_2, string);
                rt::temp!(t_1, string);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_1.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8(
                            t_2.p(),
                            c"\"".as_ptr(),
                            __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_op_deref_6c06b(str_),
                        );
                        t_2.live()
                    },
                    c"\"".as_ptr(),
                );
                string::__Cr_op_assign_string_ref_7549b(&raw mut (*this).brief_, t_1.live());
            }
        }
        // Sequential strings already have a "chars" property based on the Torque
        // type definition, so there's no need to duplicate it. Otherwise, it is
        // useful to display a pointer to the flattened character data if possible.
        if !is_sequential && visit_result.maybe_raw_characters_property.to_bool() {
            vector_unique_ptr_ObjectProperty::__Cr_push_back_T_73067(
                &raw mut (*this).properties_,
                &raw mut visit_result.maybe_raw_characters_property,
            );
        }
    }

    #[inline]
    pub unsafe fn VisitString(this: *mut Self, object: *const TqString) {
        Self::VisitStringImpl(this, object, /* is_sequential= */ false);
    }

    #[inline]
    pub unsafe fn VisitSeqString(this: *mut Self, object: *const TqSeqString) {
        Self::VisitStringImpl(this, object as *const TqString, /* is_sequential= */ true);
    }

    #[inline]
    pub unsafe fn VisitJSObject(this: *mut Self, object: *const TqJSObject) {
        // JSObject and its subclasses can be followed directly by an array of
        // property values. The start and end offsets of those values are described
        // by a pair of values in its Map.
        let map_ptr = TqHeapObject::GetMapValue(&raw const (*object).base.base, (*this).accessor_);
        if map_ptr.validity != memory_access_result::kOk {
            // Can't read the JSObject. Nothing useful to do.
            return;
        }
        let map = TqMap::new(map_ptr.value);
        // On JSObject instances, this value is the start of in-object properties.
        // The constructor function index option is only for primitives.
        let start_offset =
            TqMap::GetInobjectPropertiesStartOrConstructorFunctionIndexValue(&raw const map, (*this).accessor_);
        // The total size of the object in memory. This may include over-allocated
        // expansion space that doesn't correspond to any user-accessible property.
        let instance_size = TqMap::GetInstanceSizeInWordsValue(&raw const map, (*this).accessor_);
        if start_offset.validity != memory_access_result::kOk || instance_size.validity != memory_access_result::kOk {
            // Can't read the Map. Nothing useful to do.
            return;
        }
        let mut num_properties = (instance_size.value as i32).wrapping_sub(start_offset.value as i32);
        if num_properties > 0 {
            vector_unique_ptr_ObjectProperty::__Cr_push_back_T_73067(
                &raw mut (*this).properties_,
                &mut rt::scoped(__Cr_make_unique_i8_array_ref_i8_array_ref_usize_ref_i32_ref_i32_5a97f::<21>(
                    c"in-object properties".as_ptr() as *const [i8; 21],
                    kObjectAsStoredInHeap.p(),
                    &mut TqHeapObject::GetMapAddress(&raw const (*object).base.base)
                        .wrapping_add((start_offset.value as i32).wrapping_mul(kTaggedSize) as usize),
                    &raw mut num_properties,
                    kTaggedSize_.p(),
                    &mut rt::scoped(vector_unique_ptr_StructProperty::new()).0,
                    &mut property_kind::kArrayOfKnownSize,
                ))
                .0,
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
        heap_addresses: *const HeapAddresses,
    ) {
        *(this as *mut TqObjectVisitor) = TqObjectVisitor::new();
        (*this).base.vptr = &raw const AddInfoVisitor_VTABLE.0.0.slots as *const rt::Table;
        (*this).accessor_ = accessor;
        (*this).heap_addresses_ = heap_addresses;
        string::ctor(&raw mut (*this).brief_);
        (*this).properties_ = vector_unique_ptr_ObjectProperty::new();
    }
}

pub unsafe fn GetHeapObjectPropertiesNotCompressed(
    address: usize,
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    type_hint: *const i8,
    heap_addresses: *const HeapAddresses,
) -> unique_ptr_ObjectPropertiesResult {
    // Regardless of whether we can read the object itself, maybe we can find its
    // pointer in the list of known objects.
    rt::local!(brief, string);
    FindKnownObject(brief, address, heap_addresses);
    let _brief = rt::guard(brief);
    rt::local!(typed, TypedObject);
    GetTypedHeapObject(typed, address, accessor, type_hint, heap_addresses);
    let _typed = rt::guard(typed);
    rt::local!(props, vector_unique_ptr_ObjectProperty);
    let this_1 = (*typed).object.op_arrow() as *const TqObject;
    ((**(this_1 as *const *const TqObject_vtable)).GetProperties)(props, this_1, accessor);
    let _props = rt::guard(props);
    // Use the AddInfoVisitor to get any extra properties or descriptive text that
    // can't be directly derived from Torque class definitions.
    let mut extra_info = rt::room!(pair<string, vector_unique_ptr_ObjectProperty>);
    AddInfoVisitor::Visit(&raw mut extra_info, (*typed).object.get(), accessor, heap_addresses);
    let _extra_info = rt::guard(&raw mut extra_info);
    {
        rt::temp!(t_2, string);
        JoinWithSpace(t_2.p(), brief, &raw const extra_info.first);
        string::__Cr_op_assign_string_ref_7549b(brief, t_2.live());
    }
    // Overwrite existing properties if they have the same name.
    let mut i: usize = 0;
    while i < vector_unique_ptr_ObjectProperty::size(&raw const extra_info.second) {
        'next: {
            let mut overwrite = false;
            let mut j: usize = 0;
            while j < vector_unique_ptr_ObjectProperty::size(props) {
                if strcmp(
                    (*ObjectProperty::GetPublicView(
                        (*vector_unique_ptr_ObjectProperty::op_index(props, j)).op_arrow(),
                    ))
                    .base
                    .name,
                    (*ObjectProperty::GetPublicView(
                        (*vector_unique_ptr_ObjectProperty::op_index(&raw mut extra_info.second, i)).op_arrow(),
                    ))
                    .base
                    .name,
                ) == 0
                {
                    unique_ptr_ObjectProperty::op_assign_unique_ptr_ObjectProperty_ref(
                        vector_unique_ptr_ObjectProperty::op_index(props, j),
                        vector_unique_ptr_ObjectProperty::op_index(&raw mut extra_info.second, i),
                    );
                    overwrite = true;
                    break;
                }
                j = j.wrapping_add(1);
            }
            if overwrite {
                break 'next;
            }
            vector_unique_ptr_ObjectProperty::__Cr_push_back_T_73067(
                props,
                vector_unique_ptr_ObjectProperty::op_index(&raw mut extra_info.second, i),
            );
        }
        i = i.wrapping_add(1);
    }
    {
        rt::temp!(t_3, string);
        AppendAddressAndType(t_3.p(), brief, address, {
            let this_4 = (*typed).object.op_arrow() as *const TqObject;
            ((**(this_4 as *const *const TqObject_vtable)).GetName)(this_4)
        });
        string::__Cr_op_assign_string_ref_7549b(brief, t_3.live());
    }
    // Convert the low-confidence guessed types to a list of strings as expected
    // for the response.
    let mut guessed_types = vector_string::new();
    let _guessed_types = rt::guard(&raw mut guessed_types);
    for guess in rt::each(
        vector_TypedObject::begin(&raw mut (*typed).possible_types).__i_,
        vector_TypedObject::end(&raw mut (*typed).possible_types).__i_,
    ) {
        {
            rt::temp!(t_5, string);
            string::ctor_0(
                t_5.p(),
                {
                    let this_6 = (*guess).object.op_arrow() as *const TqObject;
                    ((**(this_6 as *const *const TqObject_vtable)).GetName)(this_6)
                },
                rt::zeroed!(allocator<i8>),
            );
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut guessed_types, t_5.live());
        }
    }
    let p_7 = &raw mut (*typed).type_check_result;
    let this_9 = (*typed).object.op_arrow() as *const TqObject;
    let mut t_13: *const i8 = ((**(this_9 as *const *const TqObject_vtable)).GetName)(this_9);
    make_unique_53ed(*p_7, brief, &raw mut t_13, props, &raw mut guessed_types)
}

/// Describes one bitfield of a SmiTagged<...> slot as a struct property. The
/// reported shift includes the Smi encoding, so a consumer can decode the value
/// without untagging:
///
///   untagged value: ...|  field  |...
///                                ^ BitField::kShift
///
///   stored format:  ...|  field  |...                |   0 ... 0      |T|
///                                ^                    kSmiShiftSize kSmiTagSize
///                                BitField::kShift + kSmiShiftSize + kSmiTagSize
///
/// kSmiShiftSize is 0 in pointer-compressed builds and 31 otherwise.
pub unsafe fn SmiBitFieldProperty_BitField_bool_6_1(
    name: *const i8,
    mut type_: *const i8,
) -> unique_ptr_StructProperty {
    make_unique_StructProperty_4d63(
        name,
        &raw mut type_,
        &mut 0,
        BitField_bool_6_1_kSize_.p(),
        &mut (kSmiTagSize + kSmiShiftSize + base_kShift_1b599),
    )
}

pub unsafe fn SmiBitFieldProperty_BitField_u32_7_16(
    name: *const i8,
    mut type_: *const i8,
) -> unique_ptr_StructProperty {
    make_unique_StructProperty_4d63(
        name,
        &raw mut type_,
        &mut 0,
        BitField_u32_7_16_kSize_.p(),
        &mut (kSmiTagSize + kSmiShiftSize + base_kShift_0b8df),
    )
}

pub unsafe fn SmiBitFieldProperty_BitField_InitializationFlag_4_1(
    name: *const i8,
    mut type_: *const i8,
) -> unique_ptr_StructProperty {
    make_unique_StructProperty_4d63(
        name,
        &raw mut type_,
        &mut 0,
        BitField_InitializationFlag_4_1_kSize_.p(),
        &mut (kSmiTagSize + kSmiShiftSize + base_kShift_148a0),
    )
}

pub unsafe fn SmiBitFieldProperty_BitField_IsStaticFlag_23_1(
    name: *const i8,
    mut type_: *const i8,
) -> unique_ptr_StructProperty {
    make_unique_StructProperty_4d63(
        name,
        &raw mut type_,
        &mut 0,
        BitField_IsStaticFlag_23_1_kSize_.p(),
        &mut (kSmiTagSize + kSmiShiftSize + base_kShift_ac8b2),
    )
}

pub unsafe fn SmiBitFieldProperty_BitField_MaybeAssignedFlag_5_1(
    name: *const i8,
    mut type_: *const i8,
) -> unique_ptr_StructProperty {
    make_unique_StructProperty_4d63(
        name,
        &raw mut type_,
        &mut 0,
        BitField_MaybeAssignedFlag_5_1_kSize_.p(),
        &mut (kSmiTagSize + kSmiShiftSize + base_kShift_aba77),
    )
}

pub unsafe fn SmiBitFieldProperty_BitField_VariableMode_0_4(
    name: *const i8,
    mut type_: *const i8,
) -> unique_ptr_StructProperty {
    make_unique_StructProperty_4d63(
        name,
        &raw mut type_,
        &mut 0,
        BitField_VariableMode_0_4_kSize_.p(),
        &mut (kSmiTagSize + kSmiShiftSize + base_kShift_185f4),
    )
}

/// Returns the first page of the given root. If the root cannot be read, or
/// if the generated table at the offset contains a different object, returns
/// zero, and in this case the hint is left as-is.
pub unsafe fn FirstPageFromRoot(
    isolate_address: usize,
    memory_accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    root: RootIndex,
    name: *const i8,
    lookup: Option<unsafe fn(*mut string, usize)>,
) -> usize {
    let slot = isolate_address
        .wrapping_add(Internals::kIsolateRootsOffset as usize)
        .wrapping_add((root as usize).wrapping_mul(kSystemPointerSize as usize));
    let mut address: usize = 0;
    if rt::known(memory_accessor)(slot, &raw mut address as *mut rt::c_void, size_of::<usize>())
        != memory_access_result::kOk
    {
        return 0;
    }
    if {
        rt::temp!(t_1, string);
        rt::known(lookup)(t_1.p(), MemoryChunk::AddressToOffset(address) as usize);
        !op_eq_i8_char_traits_i8_allocator_i8(t_1.live(), name)
    } {
        return 0;
    }
    MemoryChunk::address(MemoryChunk::FromAddress(address))
}

/// Fill heap_addresses with info about first pages using the roots table
/// reached from the provided isolate pointer. The page of each space is located
/// through a root object known to live in it.
///
///   isolate --+ kIsolateRootsOffset
///             v
///   roots table   [kUndefinedValue]  an address in read-only space
///
///   |      page base      | offset |     e.g. 0x34ed0bf40000 | 0x11
///              |
///              '--> read_only_space_first_page, but only if
///                   FindKnownObjectInReadOnlySpace(offset) == "UndefinedValue",
///
///   kEmptyScript works similarly, but it's known to be in old space.
pub unsafe fn FillHeapAddressesWithIsolate(
    heap_addresses: *mut HeapAddresses,
    memory_accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
) {
    if (*heap_addresses).read_only_space_first_page == 0 {
        (*heap_addresses).read_only_space_first_page = FirstPageFromRoot(
            (*heap_addresses).isolate,
            memory_accessor,
            root_index::kUndefinedValue,
            c"UndefinedValue".as_ptr(),
            Some(FindKnownObjectInReadOnlySpace),
        );
    }
    if (*heap_addresses).old_space_first_page == 0 {
        (*heap_addresses).old_space_first_page = FirstPageFromRoot(
            (*heap_addresses).isolate,
            memory_accessor,
            root_index::kEmptyScript,
            c"EmptyScript".as_ptr(),
            Some(FindKnownObjectInOldSpace),
        );
    }
}

pub unsafe fn GetHeapObjectPropertiesMaybeCompressed(
    mut address: usize,
    memory_accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    mut heap_addresses: HeapAddresses,
    type_hint: *const i8,
) -> unique_ptr_ObjectPropertiesResult {
    // Try to figure out the heap range, for pointer compression (this is unused
    // if pointer compression is disabled).
    let mut any_uncompressed_ptr: usize = 0;
    if !IsPointerCompressed(address) {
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
    let base = V8HeapCompressionSchemeImpl::<MainCage>::GetPtrComprCageBaseAddress(any_uncompressed_ptr);
    if base != V8HeapCompressionSchemeImpl::<MainCage>::internal_base_690a9() {
        V8HeapCompressionSchemeImpl::<MainCage>::internal_InitBase_usize_1f7b3(base);
    }
    FillInUnknownHeapAddresses(&raw mut heap_addresses, any_uncompressed_ptr);
    if heap_addresses.isolate != 0 {
        FillHeapAddressesWithIsolate(&raw mut heap_addresses, memory_accessor);
    }
    if any_uncompressed_ptr == 0 {
        // We can't figure out the heap range. Just check for known objects.
        rt::local!(brief, string);
        FindKnownObject(brief, address, &raw const heap_addresses);
        let _brief = rt::guard(brief);
        {
            rt::temp!(t_1, string);
            AppendAddressAndType(t_1.p(), brief, address, kTaggedValue.p() as *const i8);
            string::__Cr_op_assign_string_ref_7549b(brief, t_1.live());
        }
        return make_unique_d8d8(type_check_result::kUnableToDecompress, brief, kTaggedValue.p());
    }
    address = EnsureDecompressed(address, any_uncompressed_ptr);
    GetHeapObjectPropertiesNotCompressed(address, memory_accessor, type_hint, &raw const heap_addresses)
}

pub unsafe fn GetObjectProperties(
    mut address: usize,
    memory_accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    heap_addresses: *const HeapAddresses,
    type_hint: *const i8,
) -> unique_ptr_ObjectPropertiesResult {
    if address as u32 == kClearedWeakHeapObjectLower32 {
        return make_unique_a6cb(
            type_check_result::kWeakRef,
            c"cleared weak ref".as_ptr() as *const [i8; 17],
            kHeapObject.p(),
        );
    }
    let is_weak = (address & kHeapObjectTagMask as usize) == kWeakHeapObjectTag as usize;
    if is_weak {
        address &= !kWeakHeapObjectMask;
    }
    if Internals::HasHeapObjectTag(address) {
        let mut result = GetHeapObjectPropertiesMaybeCompressed(address, memory_accessor, *heap_addresses, type_hint);
        let _result = rt::guard(&raw mut result);
        if is_weak {
            ObjectPropertiesResult::Prepend(result.op_arrow(), c"weak ref to ".as_ptr());
        }
        core::mem::forget(_result);
        return result;
    }
    // For smi values, construct a response with a description representing the
    // untagged value.
    let value = PlatformSmiTagging::SmiToInt(address);
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    op_shl_char_traits_i8_i8_ptr(
        ostream::__Cr_op_shl_fn_912af(
            ostream::op_shl_i32(
                ostream::__Cr_op_shl_fn_912af(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32((stream as *mut u8).add(16) as *mut ostream, value),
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
        rt::temp!(t_1, string);
        stringstream::str__const(t_1.p(), stream);
        make_unique_7e32(type_check_result::kSmi, t_1.live(), kSmi.p())
    }
}

pub unsafe fn GetStackFrame(
    frame_pointer: usize,
    memory_accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
) -> unique_ptr_StackFrameResult {
    // Read the data at frame_pointer + kContextOrFrameTypeOffset.
    let mut context_or_frame_type: isize = 0;
    let mut validity: MemoryAccessResult = rt::known(memory_accessor)(
        frame_pointer.wrapping_add(CommonFrameConstants::kContextOrFrameTypeOffset as usize),
        &raw mut context_or_frame_type as *mut rt::c_void,
        size_of::<isize>(),
    );
    let mut props = vector_unique_ptr_ObjectProperty::new();
    let _props = rt::guard(&raw mut props);
    if validity == memory_access_result::kOk {
        // If it is context, not frame marker then add new property
        // "currently_executing_function".
        if !StackFrame::IsTypeMarker(context_or_frame_type as usize) {
            vector_unique_ptr_ObjectProperty::__Cr_push_back_T_73067(
                &raw mut props,
                &mut rt::scoped(make_unique_ObjectProperty_9ade(
                    c"currently_executing_jsfunction".as_ptr() as *const [i8; 31],
                    &mut c"v8::internal::Tagged<v8::internal::JSFunction>".as_ptr(),
                    &mut frame_pointer.wrapping_add(StandardFrameConstants::kFunctionOffset as usize),
                    &mut 1,
                    &mut size_of::<JSFunction>(),
                    &mut rt::scoped(vector_unique_ptr_StructProperty::new()).0,
                    &mut property_kind::kSingle,
                ))
                .0,
            );
            // Add more items in the Locals pane representing the JS function name,
            // source file name, and line & column numbers within the source file, so
            // that the user doesn’t need to dig through the shared_function_info to
            // find them.
            let mut js_function_ptr: isize = 0;
            validity = rt::known(memory_accessor)(
                frame_pointer.wrapping_add(StandardFrameConstants::kFunctionOffset as usize),
                &raw mut js_function_ptr as *mut rt::c_void,
                size_of::<isize>(),
            );
            if validity == memory_access_result::kOk {
                let js_function = TqJSFunction::new(js_function_ptr as usize);
                let shared_function_info_ptr =
                    TqJSFunction::GetSharedFunctionInfoValue(&raw const js_function, memory_accessor);
                if shared_function_info_ptr.validity == memory_access_result::kOk {
                    let shared_function_info = TqSharedFunctionInfo::new(shared_function_info_ptr.value);
                    let script_ptr =
                        TqSharedFunctionInfo::GetScriptValue(&raw const shared_function_info, memory_accessor);
                    if script_ptr.validity == memory_access_result::kOk {
                        // Make sure script_ptr is script.
                        let address = script_ptr.value;
                        if IsTypedHeapObjectInstanceTypeOf(address, memory_accessor, instance_types::SCRIPT_TYPE) {
                            let script = TqScript::new(script_ptr.value);
                            vector_unique_ptr_ObjectProperty::__Cr_push_back_T_73067(
                                &raw mut props,
                                &mut rt::scoped(
                                    __Cr_make_unique_i8_array_ref_i8_array_ref_usize_ref_i32_ref_i32_5a97f::<12>(
                                        c"script_name".as_ptr() as *const [i8; 12],
                                        kObjectAsStoredInHeap.p(),
                                        &mut TqScript::GetNameAddress(&raw const script),
                                        &mut 1,
                                        kTaggedSize_.p(),
                                        &mut rt::scoped(vector_unique_ptr_StructProperty::new()).0,
                                        &mut property_kind::kSingle,
                                    ),
                                )
                                .0,
                            );
                            vector_unique_ptr_ObjectProperty::__Cr_push_back_T_73067(
                                &raw mut props,
                                &mut rt::scoped(
                                    __Cr_make_unique_i8_array_ref_i8_array_ref_usize_ref_i32_ref_i32_5a97f::<14>(
                                        c"script_source".as_ptr() as *const [i8; 14],
                                        kObjectAsStoredInHeap.p(),
                                        &mut TqScript::GetSourceAddress(&raw const script),
                                        &mut 1,
                                        kTaggedSize_.p(),
                                        &mut rt::scoped(vector_unique_ptr_StructProperty::new()).0,
                                        &mut property_kind::kSingle,
                                    ),
                                )
                                .0,
                            );
                        }
                    }
                    let name_or_scope_info_ptr =
                        TqSharedFunctionInfo::GetNameOrScopeInfoValue(&raw const shared_function_info, memory_accessor);
                    if name_or_scope_info_ptr.validity == memory_access_result::kOk {
                        let scope_info_address = name_or_scope_info_ptr.value;
                        // Make sure name_or_scope_info_ptr is scope info.
                        if IsTypedHeapObjectInstanceTypeOf(
                            scope_info_address,
                            memory_accessor,
                            instance_types::SCOPE_INFO_TYPE,
                        ) {
                            let scope_info = TqScopeInfo::new(scope_info_address);
                            // Torque only models the fixed ScopeInfo header; locate the tail
                            // sections by hand, mirroring the offset accessors in
                            // scope-info-inl.h.
                            let flags = TqScopeInfo::GetFlagsValue(&raw const scope_info, memory_accessor);
                            let context_local_count =
                                TqScopeInfo::GetContextLocalCountValue(&raw const scope_info, memory_accessor);
                            if flags.validity == memory_access_result::kOk
                                && context_local_count.validity == memory_access_result::kOk
                            {
                                let local_count = PlatformSmiTagging::SmiToInt(context_local_count.value);
                                let is_module = BitField_CodeKind_0_4::base_decode_u32_b9b77::<
                                    { BitField_CodeKind_0_4::base_kMask_d6734 },
                                    { base_kShift_185f4 },
                                >(flags.value)
                                    == MODULE_SCOPE;
                                let has_hashtable = local_count >= kScopeInfoMaxInlinedLocalNamesSize;
                                let has_saved_class_variable = BitField_bool_10_1::base_decode_u32_37bc9::<
                                    { BitField_bool_10_1::base_kMask_687a2 },
                                >(flags.value);
                                let has_function_variable = BitField_VariableAllocationInfo_12_2::base_decode_u32_94e85::<
                                    { BitField_VariableAllocationInfo_12_2::base_kMask_bf8b0 },
                                    { base_kShift_46c08 },
                                >(flags.value)
                                    != variable_allocation_info::NONE;
                                let context_local_names_offset = ScopeInfo::OffsetOfDataStart_ScopeInfo()
                                    .wrapping_add(if is_module { kTaggedSize } else { 0 })
                                    as usize;
                                let context_local_infos_offset = context_local_names_offset.wrapping_add(
                                    (if has_hashtable { 1i32 } else { local_count }).wrapping_mul(kTaggedSize) as usize,
                                );
                                let function_variable_info_offset = context_local_infos_offset.wrapping_add(
                                    local_count
                                        .wrapping_add(if has_saved_class_variable { 1 } else { 0 })
                                        .wrapping_mul(kTaggedSize) as usize,
                                );
                                vector_unique_ptr_ObjectProperty::__Cr_push_back_T_73067(
                                    &raw mut props,
                                    &mut rt::scoped(
                                        __Cr_make_unique_i8_array_ref_i8_array_ref_usize_ref_i32_ref_i32_5a97f::<14>(
                                            c"function_name".as_ptr() as *const [i8; 14],
                                            kObjectAsStoredInHeap.p(),
                                            &mut scope_info_address
                                                .wrapping_sub(kHeapObjectTag as usize)
                                                .wrapping_add(function_variable_info_offset),
                                            &mut if has_function_variable { 1 } else { 0 },
                                            kTaggedSize_.p(),
                                            &mut rt::scoped(vector_unique_ptr_StructProperty::new()).0,
                                            &mut property_kind::kSingle,
                                        ),
                                    )
                                    .0,
                                );
                                // Pass the context local info to consumers to recover the
                                // context-allocated (closure-captured) parameter names.
                                vector_unique_ptr_ObjectProperty::__Cr_push_back_T_73067(
                                    &raw mut props,
                                    &mut rt::scoped(
                                        __Cr_make_unique_i8_array_ref_i8_ptr_ref_usize_ref_i32_ref_i32_r_4dd9b::<20>(
                                            c"context_local_names".as_ptr() as *const [i8; 20],
                                            &mut c"v8::internal::TaggedMember<v8::internal::String>".as_ptr(),
                                            &mut scope_info_address
                                                .wrapping_sub(kHeapObjectTag as usize)
                                                .wrapping_add(context_local_names_offset),
                                            &mut if has_hashtable { 0 } else { local_count },
                                            kTaggedSize_.p(),
                                            &mut rt::scoped(vector_unique_ptr_StructProperty::new()).0,
                                            &mut property_kind::kArrayOfKnownSize,
                                        ),
                                    )
                                    .0,
                                );
                                let mut info_fields = vector_unique_ptr_StructProperty::new();
                                let _info_fields = rt::guard(&raw mut info_fields);
                                vector_unique_ptr_StructProperty::__Cr_push_back_T_73067(
                                    &raw mut info_fields,
                                    &mut rt::scoped(SmiBitFieldProperty_BitField_VariableMode_0_4(
                                        c"variable_mode".as_ptr(),
                                        c"VariableMode".as_ptr(),
                                    ))
                                    .0,
                                );
                                vector_unique_ptr_StructProperty::__Cr_push_back_T_73067(
                                    &raw mut info_fields,
                                    &mut rt::scoped(SmiBitFieldProperty_BitField_InitializationFlag_4_1(
                                        c"init_flag".as_ptr(),
                                        c"InitializationFlag".as_ptr(),
                                    ))
                                    .0,
                                );
                                vector_unique_ptr_StructProperty::__Cr_push_back_T_73067(
                                    &raw mut info_fields,
                                    &mut rt::scoped(SmiBitFieldProperty_BitField_MaybeAssignedFlag_5_1(
                                        c"maybe_assigned_flag".as_ptr(),
                                        c"MaybeAssignedFlag".as_ptr(),
                                    ))
                                    .0,
                                );
                                vector_unique_ptr_StructProperty::__Cr_push_back_T_73067(
                                    &raw mut info_fields,
                                    &mut rt::scoped(SmiBitFieldProperty_BitField_bool_6_1(
                                        c"is_parameter".as_ptr(),
                                        c"bool".as_ptr(),
                                    ))
                                    .0,
                                );
                                vector_unique_ptr_StructProperty::__Cr_push_back_T_73067(
                                    &raw mut info_fields,
                                    &mut rt::scoped(SmiBitFieldProperty_BitField_u32_7_16(
                                        c"parameter_number_or_position".as_ptr(),
                                        c"uint32_t".as_ptr(),
                                    ))
                                    .0,
                                );
                                vector_unique_ptr_StructProperty::__Cr_push_back_T_73067(
                                    &raw mut info_fields,
                                    &mut rt::scoped(SmiBitFieldProperty_BitField_IsStaticFlag_23_1(
                                        c"is_static_flag".as_ptr(),
                                        c"IsStaticFlag".as_ptr(),
                                    ))
                                    .0,
                                );
                                vector_unique_ptr_ObjectProperty::__Cr_push_back_T_73067(
                                    &raw mut props,
                                    &mut rt::scoped(make_unique_ObjectProperty_b0f5(
                                        c"context_local_infos".as_ptr() as *const [i8; 20],
                                        kObjectAsStoredInHeap.p(),
                                        &mut scope_info_address
                                            .wrapping_sub(kHeapObjectTag as usize)
                                            .wrapping_add(context_local_infos_offset),
                                        &raw const local_count,
                                        kTaggedSize_.p(),
                                        &raw mut info_fields,
                                        &mut property_kind::kArrayOfKnownSize,
                                    ))
                                    .0,
                                );
                            }
                            let mut position_info_struct_field_list = vector_unique_ptr_StructProperty::new();
                            let _position_info_struct_field_list = rt::guard(&raw mut position_info_struct_field_list);
                            vector_unique_ptr_StructProperty::__Cr_push_back_T_73067(
                                &raw mut position_info_struct_field_list,
                                &mut rt::scoped(make_unique_i8_array_ref_i8_array_ref_i32_ref_i32_ref_i32_r::<6, 49>(
                                    c"start".as_ptr() as *const [i8; 6],
                                    kObjectAsStoredInHeap.p(),
                                    &mut 0,
                                    &mut 0,
                                    &mut 0,
                                ))
                                .0,
                            );
                            vector_unique_ptr_StructProperty::__Cr_push_back_T_73067(
                                &raw mut position_info_struct_field_list,
                                &mut rt::scoped(make_unique_i8_array_ref_i8_array_ref_i32_ref_i32_ref_i32_r::<4, 49>(
                                    c"end".as_ptr() as *const [i8; 4],
                                    kObjectAsStoredInHeap.p(),
                                    &mut 4,
                                    &mut 0,
                                    &mut 0,
                                ))
                                .0,
                            );
                            vector_unique_ptr_ObjectProperty::__Cr_push_back_T_73067(
                                &raw mut props,
                                &mut rt::scoped(
                                    __Cr_make_unique_i8_array_ref_i8_array_ref_usize_ref_i32_ref_i32_df1f7::<26, 1>(
                                        c"function_character_offset".as_ptr() as *const [i8; 26],
                                        rt::EMPTY.as_ptr() as *const [i8; 1],
                                        &mut TqScopeInfo::GetPositionInfoAddress(&raw const scope_info),
                                        &mut 1,
                                        &mut (2 * kTaggedSize),
                                        &raw mut position_info_struct_field_list,
                                        &mut property_kind::kSingle,
                                    ),
                                )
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
            vector_unique_ptr_ObjectProperty::__Cr_push_back_T_73067(
                &raw mut props,
                &mut rt::scoped(__Cr_make_unique_i8_array_ref_i8_ptr_ref_usize_ref_i32_ref_i32_r_4dd9b::<9>(
                    c"receiver".as_ptr() as *const [i8; 9],
                    &mut c"v8::internal::Tagged<v8::internal::Object>".as_ptr(),
                    &mut frame_pointer.wrapping_add(CommonFrameConstants::kCallerSPOffset as usize),
                    &mut 1,
                    kSystemPointerSize_.p(),
                    &mut rt::scoped(vector_unique_ptr_StructProperty::new()).0,
                    &mut property_kind::kSingle,
                ))
                .0,
            );
            // The argc slot counts the receiver. Report the user-visible arguments
            // as an array. If the slot is unreadable or the count is out of range,
            // report an array of unknown size so debug tools can still show the
            // base address.
            let mut argc: isize = 0;
            let mut argument_count: usize = 0;
            let mut arguments_kind = property_kind::kArrayOfUnknownSizeDueToInvalidMemory;
            let argc_validity: MemoryAccessResult = rt::known(memory_accessor)(
                frame_pointer.wrapping_add(StandardFrameConstants::kArgCOffset as usize),
                &raw mut argc as *mut rt::c_void,
                size_of::<isize>(),
            );
            if argc_validity == memory_access_result::kOk {
                let user_argc = argc.wrapping_sub(kJSArgcReceiverSlots as isize);
                if user_argc >= 0 && user_argc <= Code::kMaxArguments as isize {
                    argument_count = user_argc as usize;
                    arguments_kind = property_kind::kArrayOfKnownSize;
                }
            } else if argc_validity == memory_access_result::kAddressValidButInaccessible {
                arguments_kind = property_kind::kArrayOfUnknownSizeDueToValidButInaccessibleMemory;
            }
            vector_unique_ptr_ObjectProperty::__Cr_push_back_T_73067(
                &raw mut props,
                &mut rt::scoped(make_unique_ObjectProperty_ceb9(
                    c"arguments".as_ptr() as *const [i8; 10],
                    &mut c"v8::internal::Tagged<v8::internal::Object>".as_ptr(),
                    &mut frame_pointer
                        .wrapping_add(CommonFrameConstants::kCallerSPOffset as usize)
                        .wrapping_add(kSystemPointerSize as usize),
                    &raw mut argument_count,
                    kSystemPointerSize_.p(),
                    &mut rt::scoped(vector_unique_ptr_StructProperty::new()).0,
                    &raw mut arguments_kind,
                ))
                .0,
            );
        }
    }
    make_unique_StackFrameResult_1066(&raw mut props)
}

#[unsafe(export_name = "_v8_debug_helper_GetObjectProperties")]
pub unsafe extern "C" fn _v8_debug_helper_GetObjectProperties_c(
    p0: usize,
    p1: Option<unsafe extern "C" fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p2: *const HeapAddresses,
    p3: *const i8,
) -> *mut crate::tools::debug_helper::debug_helper::ObjectPropertiesResult {
    _v8_debug_helper_GetObjectProperties(p0, rt::plain_callback(p1), p2, p3)
}

/// Raw library interface. If possible, use functions in v8::debug_helper
/// namespace instead because they use smart pointers to prevent leaks.
pub unsafe fn _v8_debug_helper_GetObjectProperties(
    object: usize,
    memory_accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    heap_addresses: *const HeapAddresses,
    type_hint: *const i8,
) -> *mut crate::tools::debug_helper::debug_helper::ObjectPropertiesResult {
    ObjectPropertiesResult::GetPublicView(unique_ptr_ObjectPropertiesResult::release(
        &mut rt::scoped(GetObjectProperties(object, memory_accessor, heap_addresses, type_hint)).0,
    ))
}

#[unsafe(export_name = "_v8_debug_helper_Free_ObjectPropertiesResult")]
pub unsafe extern "C" fn _v8_debug_helper_Free_ObjectPropertiesResult_c(
    p0: *mut crate::tools::debug_helper::debug_helper::ObjectPropertiesResult,
) {
    _v8_debug_helper_Free_ObjectPropertiesResult(p0)
}

pub unsafe fn _v8_debug_helper_Free_ObjectPropertiesResult(
    result: *mut crate::tools::debug_helper::debug_helper::ObjectPropertiesResult,
) {
    let _ptr =
        rt::scoped(unique_ptr_ObjectPropertiesResult::new_165((*(result as *mut ObjectPropertiesResultExtended)).base));
}

#[unsafe(export_name = "_v8_debug_helper_GetStackFrame")]
pub unsafe extern "C" fn _v8_debug_helper_GetStackFrame_c(
    p0: usize,
    p1: Option<unsafe extern "C" fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
) -> *mut StackFrameResult {
    _v8_debug_helper_GetStackFrame(p0, rt::plain_callback(p1))
}

pub unsafe fn _v8_debug_helper_GetStackFrame(
    frame_pointer: usize,
    memory_accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
) -> *mut StackFrameResult {
    crate::tools::debug_helper::debug_helper_internal::StackFrameResult::GetPublicView(
        unique_ptr_StackFrameResult::release(&mut rt::scoped(GetStackFrame(frame_pointer, memory_accessor)).0),
    )
}

#[unsafe(export_name = "_v8_debug_helper_Free_StackFrameResult")]
pub unsafe extern "C" fn _v8_debug_helper_Free_StackFrameResult_c(p0: *mut StackFrameResult) {
    _v8_debug_helper_Free_StackFrameResult(p0)
}

pub unsafe fn _v8_debug_helper_Free_StackFrameResult(result: *mut StackFrameResult) {
    let _ptr = rt::scoped(unique_ptr_StackFrameResult::new_165((*(result as *mut StackFrameResultExtended)).base));
}
