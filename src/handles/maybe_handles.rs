// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/maybe-handles-inl.h, src/handles/maybe-handles.h

use crate::include::v8_maybe::NullMaybeType;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{HeapObjectReferenceType, heap_object_reference_type};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandle_1ed7, DirectHandle_8f68, DirectHandle_AccessorPair, DirectHandle_AllocationSite,
    DirectHandle_ArrayList, DirectHandle_BigInt, DirectHandle_BreakPoint, DirectHandle_Cell, DirectHandle_Code,
    DirectHandle_CodeWrapper, DirectHandle_CompilationCacheTable, DirectHandle_Context, DirectHandle_CoverageInfo,
    DirectHandle_EphemeronHashTable, DirectHandle_FeedbackCell, DirectHandle_FieldType, DirectHandle_FixedArray,
    DirectHandle_FixedArrayBase, DirectHandle_ForInEnumeratorHolder, DirectHandle_FunctionTemplateInfo,
    DirectHandle_GlobalDictionary, DirectHandle_HeapObject, DirectHandle_InternalizedString, DirectHandle_JSAny,
    DirectHandle_JSArray, DirectHandle_JSArrayBuffer, DirectHandle_JSBoundFunction, DirectHandle_JSCollator,
    DirectHandle_JSDataViewOrRabGsabDataView, DirectHandle_JSDate, DirectHandle_JSDateTimeFormat,
    DirectHandle_JSDisplayNames, DirectHandle_JSDurationFormat, DirectHandle_JSFinalizationRegistry,
    DirectHandle_JSFunction, DirectHandle_JSGeneratorObject, DirectHandle_JSGlobalProxy, DirectHandle_JSIteratorResult,
    DirectHandle_JSListFormat, DirectHandle_JSLocale, DirectHandle_JSMap, DirectHandle_JSNumberFormat,
    DirectHandle_JSObject, DirectHandle_JSPluralRules, DirectHandle_JSPrimitiveWrapper, DirectHandle_JSPromise,
    DirectHandle_JSPrototype, DirectHandle_JSProxy, DirectHandle_JSRawJson, DirectHandle_JSReceiver,
    DirectHandle_JSRegExp, DirectHandle_JSRelativeTimeFormat, DirectHandle_JSSegmentDataObject,
    DirectHandle_JSSegmentIterator, DirectHandle_JSSegmenter, DirectHandle_JSSegments, DirectHandle_JSSet,
    DirectHandle_JSTemporalDuration, DirectHandle_JSTemporalInstant, DirectHandle_JSTemporalPlainDate,
    DirectHandle_JSTemporalPlainDateTime, DirectHandle_JSTemporalPlainMonthDay, DirectHandle_JSTemporalPlainTime,
    DirectHandle_JSTemporalPlainYearMonth, DirectHandle_JSTemporalZonedDateTime, DirectHandle_JSTypedArray,
    DirectHandle_JSV8BreakIterator, DirectHandle_JSWrappedFunction, DirectHandle_Map, DirectHandle_Name,
    DirectHandle_NameDictionary, DirectHandle_NameToIndexHashTable, DirectHandle_NativeContext, DirectHandle_Number,
    DirectHandle_NumberDictionary, DirectHandle_Object, DirectHandle_ObjectHashSet, DirectHandle_ObjectHashTable,
    DirectHandle_ObjectTwoHashTable, DirectHandle_Oddball, DirectHandle_OrderedHashMap, DirectHandle_OrderedHashSet,
    DirectHandle_OrderedNameDictionary, DirectHandle_PrimitiveHeapObject, DirectHandle_RegExpData,
    DirectHandle_RegExpMatchInfo, DirectHandle_RegisteredSymbolTable, DirectHandle_ScopeInfo, DirectHandle_Script,
    DirectHandle_SeqOneByteString, DirectHandle_SeqString, DirectHandle_SeqTwoByteString,
    DirectHandle_SharedFunctionInfo, DirectHandle_SimpleNameDictionary, DirectHandle_SimpleNumberDictionary,
    DirectHandle_Smi, DirectHandle_StringSet, DirectHandle_String_, DirectHandle_Symbol, DirectHandle_TrustedByteArray,
    DirectHandle_UncompiledData, DirectHandle_Union_ByteArray_FixedArray, DirectHandle_Union_Smi_Cell,
    DirectHandle_WasmCapiFunctionData, DirectHandle_WasmCustomMap, DirectHandle_WasmExportedFunctionData,
    DirectHandle_WasmFuncRef, DirectHandle_WasmGlobalObject, DirectHandle_WasmInstanceObject,
    DirectHandle_WasmMemoryObject, DirectHandle_WasmModuleObject, DirectHandle_WasmResumeData,
    DirectHandle_WasmSuspenderObject, DirectHandle_WasmTagObject, DirectHandle_WasmTrustedInstanceData,
    DirectHandle_WeakFixedArray, DirectHandle_bfd9, HandleBase, Handle_30dd, Handle_4195, Handle_82b7, Handle_8c80,
    Handle_AccessorPair, Handle_AllocationSite, Handle_ArrayList, Handle_BigInt, Handle_Boolean, Handle_BreakPoint,
    Handle_BytecodeArray, Handle_Cell, Handle_Code, Handle_CodeWrapper, Handle_CompilationCacheTable, Handle_Context,
    Handle_CoverageInfo, Handle_DeoptimizationData, Handle_EphemeronHashTable, Handle_ExternalTwoByteString,
    Handle_False, Handle_FeedbackCell, Handle_FieldType, Handle_FixedArray, Handle_FixedArrayBase,
    Handle_ForInEnumeratorHolder, Handle_FunctionTemplateInfo, Handle_GlobalDictionary, Handle_HeapNumber,
    Handle_HeapObject, Handle_InstructionStream, Handle_InternalizedString, Handle_JSAny, Handle_JSArray,
    Handle_JSArrayBuffer, Handle_JSBoundFunction, Handle_JSCollator, Handle_JSDataViewOrRabGsabDataView, Handle_JSDate,
    Handle_JSDateTimeFormat, Handle_JSDisplayNames, Handle_JSDurationFormat, Handle_JSFinalizationRegistry,
    Handle_JSFunction, Handle_JSGeneratorObject, Handle_JSGlobalProxy, Handle_JSIteratorResult, Handle_JSListFormat,
    Handle_JSLocale, Handle_JSMap, Handle_JSNumberFormat, Handle_JSObject, Handle_JSPluralRules,
    Handle_JSPrimitiveWrapper, Handle_JSPromise, Handle_JSPrototype, Handle_JSProxy, Handle_JSRawJson,
    Handle_JSReceiver, Handle_JSRegExp, Handle_JSRelativeTimeFormat, Handle_JSSegmentDataObject,
    Handle_JSSegmentIterator, Handle_JSSegmenter, Handle_JSSegments, Handle_JSSet, Handle_JSTemporalDuration,
    Handle_JSTemporalInstant, Handle_JSTemporalPlainDate, Handle_JSTemporalPlainDateTime,
    Handle_JSTemporalPlainMonthDay, Handle_JSTemporalPlainTime, Handle_JSTemporalPlainYearMonth,
    Handle_JSTemporalZonedDateTime, Handle_JSTypedArray, Handle_JSV8BreakIterator, Handle_JSWrappedFunction,
    Handle_Map, Handle_MutableBigInt, Handle_Name, Handle_NameDictionary, Handle_NameToIndexHashTable,
    Handle_NativeContext, Handle_Null, Handle_Number, Handle_NumberDictionary, Handle_Object, Handle_ObjectHashSet,
    Handle_ObjectHashTable, Handle_ObjectTwoHashTable, Handle_Oddball, Handle_OrderedHashMap, Handle_OrderedHashSet,
    Handle_OrderedNameDictionary, Handle_PrimitiveHeapObject, Handle_RegExpData, Handle_RegExpMatchInfo,
    Handle_RegisteredSymbolTable, Handle_ScopeInfo, Handle_Script, Handle_SeqOneByteString, Handle_SeqString,
    Handle_SeqTwoByteString, Handle_SharedFunctionInfo, Handle_SimpleNameDictionary, Handle_SimpleNumberDictionary,
    Handle_SmallOrderedHashMap, Handle_SmallOrderedHashSet, Handle_SmallOrderedNameDictionary, Handle_Smi,
    Handle_SourceTextModule, Handle_StringSet, Handle_String_, Handle_Symbol, Handle_True, Handle_TrustedByteArray,
    Handle_UncompiledData, Handle_Undefined, Handle_Union_ByteArray_FixedArray, Handle_Union_JSObject_TheHole,
    Handle_Union_Smi_Cell, Handle_WasmCapiFunctionData, Handle_WasmCustomMap, Handle_WasmExportedFunctionData,
    Handle_WasmFuncRef, Handle_WasmGlobalObject, Handle_WasmInstanceObject, Handle_WasmMemoryObject,
    Handle_WasmModuleObject, Handle_WasmResumeData, Handle_WasmSuspenderObject, Handle_WasmTagObject,
    Handle_WasmTrustedInstanceData, Handle_WeakFixedArray, Handle_dde4, Handle_ec73, Handle_ed83,
    direct_handle_CodeWrapper_Tagged_CodeWrapper_Isolate_ptr_140, direct_handle_HeapObject, direct_handle_Object,
    handle_FixedArray, handle_HeapObject, handle_HeapObject_LocalHeap_ptr, handle_Map, handle_Object,
    handle_Object_LocalHeap_ptr,
};
use crate::src::heap::local_heap::LocalHeap;
use crate::src::objects::casting::{Cast_4643, Cast_Object_MaybeObject_Tagged};
use crate::src::objects::tagged::{
    MakeStrong_Weak_CodeWrapper, MakeWeak_HeapObjectReference, Tagged_FixedArray, Tagged_HeapObject, Tagged_Map,
    Tagged_MaybeObject, Tagged_Object, Tagged_Weak_CodeWrapper,
};

impl MaybeHandle_FixedArray {
    #[inline(always)]
    pub unsafe fn new_Tagged_FixedArray(object: Tagged_FixedArray, isolate: *mut Isolate) -> Self {
        Self::new_FixedArray(handle_FixedArray(object, isolate))
    }
}

impl MaybeHandle_Map {
    #[inline(always)]
    pub unsafe fn new_Tagged_Map(object: Tagged_Map, isolate: *mut Isolate) -> Self {
        Self::new_Map(handle_Map(object, isolate))
    }
}

impl MaybeHandle_Object {
    #[inline(always)]
    pub unsafe fn new_Tagged_Object(object: Tagged_Object, isolate: *mut Isolate) -> Self {
        Self::new_Object(handle_Object(object, isolate))
    }
}

#[inline]
pub unsafe fn UncheckedCast_JSDate_JSObject(value: MaybeHandle_JSObject) -> MaybeHandle_JSDate {
    MaybeHandle_JSDate::new_usize_ptr(value.base.location())
}

#[inline]
pub unsafe fn UncheckedCast_JSMap_Object(value: MaybeHandle_Object) -> MaybeHandle_JSMap {
    MaybeHandle_JSMap::new_usize_ptr(value.base.location())
}

#[inline]
pub unsafe fn UncheckedCast_JSObject_Object(value: MaybeHandle_Object) -> MaybeHandle_JSObject {
    MaybeHandle_JSObject::new_usize_ptr(value.base.location())
}

#[inline]
pub unsafe fn UncheckedCast_JSReceiver_Object(value: MaybeHandle_Object) -> MaybeHandle_JSReceiver {
    MaybeHandle_JSReceiver::new_usize_ptr(value.base.location())
}

#[inline]
pub unsafe fn UncheckedCast_JSSet_Object(value: MaybeHandle_Object) -> MaybeHandle_JSSet {
    MaybeHandle_JSSet::new_usize_ptr(value.base.location())
}

#[inline]
pub unsafe fn UncheckedCast_Map_Object(value: MaybeHandle_Object) -> MaybeHandle_Map {
    MaybeHandle_Map::new_usize_ptr(value.base.location())
}

#[inline]
pub unsafe fn UncheckedCast_String__Object(value: MaybeHandle_Object) -> MaybeHandle_String_ {
    MaybeHandle_String_::new_usize_ptr(value.base.location())
}

#[inline]
pub unsafe fn UncheckedCast_JSAny_Object(value: MaybeHandle_Object) -> MaybeHandle_JSAny {
    MaybeHandle_JSAny::new_usize_ptr(value.base.location())
}

impl MaybeHandle_AllocationSite {
    #[inline(always)]
    pub unsafe fn ToHandle_AllocationSite(self, out: *mut DirectHandle_AllocationSite) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_AllocationSite::null();
            false
        } else {
            *out = DirectHandle_AllocationSite::new_AllocationSite(Handle_AllocationSite::new_usize_ptr(
                self.base.location_,
            ));
            true
        }
    }
}

impl MaybeHandle_ArrayList {
    #[inline(always)]
    pub unsafe fn ToHandle_ArrayList(self, out: *mut DirectHandle_ArrayList) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_ArrayList::null();
            false
        } else {
            *out = DirectHandle_ArrayList::new_ArrayList(Handle_ArrayList::new_usize_ptr(self.base.location_));
            true
        }
    }
}

impl MaybeHandle_BigInt {
    #[inline(always)]
    pub unsafe fn ToHandle_BigInt_DirectHandle_BigInt_ptr(self, out: *mut DirectHandle_BigInt) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_BigInt::null();
            false
        } else {
            *out = DirectHandle_BigInt::new_BigInt(Handle_BigInt::new_usize_ptr(self.base.location_));
            true
        }
    }

    #[inline(always)]
    pub unsafe fn ToHandle_Object_DirectHandle_Object_ptr(self, out: *mut DirectHandle_Object) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_Object::new_BigInt_DirectHandle_BigInt(DirectHandle_BigInt::null());
            false
        } else {
            *out = DirectHandle_Object::new_BigInt_DirectHandle_BigInt(DirectHandle_BigInt::new_BigInt(
                Handle_BigInt::new_usize_ptr(self.base.location_),
            ));
            true
        }
    }
}

impl MaybeHandle_BreakPoint {
    #[inline(always)]
    pub unsafe fn ToHandle_BreakPoint(self, out: *mut DirectHandle_BreakPoint) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_BreakPoint::null();
            false
        } else {
            *out = DirectHandle_BreakPoint::new_BreakPoint(Handle_BreakPoint::new_usize_ptr(self.base.location_));
            true
        }
    }
}

impl MaybeHandle_Cell {
    #[inline(always)]
    pub unsafe fn ToHandle_Cell_DirectHandle_Cell_ptr(self, out: *mut DirectHandle_Cell) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_Cell::null();
            false
        } else {
            *out = DirectHandle_Cell::new_Cell(Handle_Cell::new_usize_ptr(self.base.location_));
            true
        }
    }
}

impl MaybeHandle_Code {
    #[inline(always)]
    pub unsafe fn ToHandle_Code_DirectHandle_Code_ptr(self, out: *mut DirectHandle_Code) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_Code::null();
            false
        } else {
            *out = DirectHandle_Code::new_Code(Handle_Code::new_usize_ptr(self.base.location_));
            true
        }
    }
}

impl MaybeHandle_CompilationCacheTable {
    #[inline(always)]
    pub unsafe fn ToHandle_CompilationCacheTable_DirectHandle_CompilationCacheTable_ptr(
        self,
        out: *mut DirectHandle_CompilationCacheTable,
    ) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_CompilationCacheTable::null();
            false
        } else {
            *out = DirectHandle_CompilationCacheTable::new_CompilationCacheTable(
                Handle_CompilationCacheTable::new_usize_ptr(self.base.location_),
            );
            true
        }
    }
}

impl MaybeHandle_Context {
    #[inline(always)]
    pub unsafe fn ToHandle_Context(self, out: *mut DirectHandle_Context) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_Context::null();
            false
        } else {
            *out = DirectHandle_Context::new_Context(Handle_Context::new_usize_ptr(self.base.location_));
            true
        }
    }
}

impl MaybeHandle_CoverageInfo {
    #[inline(always)]
    pub unsafe fn ToHandle_CoverageInfo(self, out: *mut DirectHandle_CoverageInfo) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_CoverageInfo::null();
            false
        } else {
            *out = DirectHandle_CoverageInfo::new_CoverageInfo(Handle_CoverageInfo::new_usize_ptr(self.base.location_));
            true
        }
    }
}

impl MaybeHandle_EphemeronHashTable {
    #[inline(always)]
    pub unsafe fn ToHandle_EphemeronHashTable_DirectHandle_EphemeronHashTable_ptr(
        self,
        out: *mut DirectHandle_EphemeronHashTable,
    ) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_EphemeronHashTable::null();
            false
        } else {
            *out = DirectHandle_EphemeronHashTable::new_EphemeronHashTable(Handle_EphemeronHashTable::new_usize_ptr(
                self.base.location_,
            ));
            true
        }
    }
}

impl MaybeHandle_FeedbackCell {
    #[inline(always)]
    pub unsafe fn ToHandle_FeedbackCell(self, out: *mut DirectHandle_FeedbackCell) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_FeedbackCell::null();
            false
        } else {
            *out = DirectHandle_FeedbackCell::new_FeedbackCell(Handle_FeedbackCell::new_usize_ptr(self.base.location_));
            true
        }
    }
}

impl MaybeHandle_FixedArray {
    #[inline(always)]
    pub unsafe fn ToHandle_FixedArray_DirectHandle_FixedArray_ptr(self, out: *mut DirectHandle_FixedArray) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_FixedArray::null();
            false
        } else {
            *out = DirectHandle_FixedArray::new_FixedArray(Handle_FixedArray::new_usize_ptr(self.base.location_));
            true
        }
    }
}

impl MaybeHandle_FixedArrayBase {
    #[inline(always)]
    pub unsafe fn ToHandle_FixedArrayBase(self, out: *mut DirectHandle_FixedArrayBase) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_FixedArrayBase::null();
            false
        } else {
            *out = DirectHandle_FixedArrayBase::new_FixedArrayBase(Handle_FixedArrayBase::new_usize_ptr(
                self.base.location_,
            ));
            true
        }
    }
}

impl MaybeHandle_ForInEnumeratorHolder {
    #[inline(always)]
    pub unsafe fn ToHandle_ForInEnumeratorHolder(self, out: *mut DirectHandle_ForInEnumeratorHolder) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_ForInEnumeratorHolder::null();
            false
        } else {
            *out = DirectHandle_ForInEnumeratorHolder::new_ForInEnumeratorHolder(
                Handle_ForInEnumeratorHolder::new_usize_ptr(self.base.location_),
            );
            true
        }
    }
}

impl MaybeHandle_GlobalDictionary {
    #[inline(always)]
    pub unsafe fn ToHandle_GlobalDictionary_DirectHandle_GlobalDictionary_ptr(
        self,
        out: *mut DirectHandle_GlobalDictionary,
    ) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_GlobalDictionary::null();
            false
        } else {
            *out = DirectHandle_GlobalDictionary::new_GlobalDictionary(Handle_GlobalDictionary::new_usize_ptr(
                self.base.location_,
            ));
            true
        }
    }
}

impl MaybeHandle_HeapObject {
    #[inline(always)]
    pub unsafe fn ToHandle_HeapObject(self, out: *mut DirectHandle_HeapObject) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_HeapObject::null();
            false
        } else {
            *out = DirectHandle_HeapObject::new_HeapObject(Handle_HeapObject::new_usize_ptr(self.base.location_));
            true
        }
    }
}

impl MaybeHandle_JSArray {
    #[inline(always)]
    pub unsafe fn ToHandle_JSArray(self, out: *mut DirectHandle_JSArray) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_JSArray::null();
            false
        } else {
            *out = DirectHandle_JSArray::new_JSArray(Handle_JSArray::new_usize_ptr(self.base.location_));
            true
        }
    }
}

impl MaybeHandle_JSArrayBuffer {
    #[inline(always)]
    pub unsafe fn ToHandle_JSArrayBuffer(self, out: *mut DirectHandle_JSArrayBuffer) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_JSArrayBuffer::null();
            false
        } else {
            *out =
                DirectHandle_JSArrayBuffer::new_JSArrayBuffer(Handle_JSArrayBuffer::new_usize_ptr(self.base.location_));
            true
        }
    }
}

impl MaybeHandle_JSBoundFunction {
    #[inline(always)]
    pub unsafe fn ToHandle_JSBoundFunction(self, out: *mut DirectHandle_JSBoundFunction) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_JSBoundFunction::null();
            false
        } else {
            *out = DirectHandle_JSBoundFunction::new_JSBoundFunction(Handle_JSBoundFunction::new_usize_ptr(
                self.base.location_,
            ));
            true
        }
    }
}

impl MaybeHandle_JSCollator {
    #[inline(always)]
    pub unsafe fn ToHandle_JSCollator_DirectHandle_JSCollator_ptr(self, out: *mut DirectHandle_JSCollator) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_JSCollator::null();
            false
        } else {
            *out = DirectHandle_JSCollator::new_JSCollator(Handle_JSCollator::new_usize_ptr(self.base.location_));
            true
        }
    }
}

impl MaybeHandle_JSDate {
    #[inline(always)]
    pub unsafe fn ToHandle_JSDate(self, out: *mut DirectHandle_JSDate) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_JSDate::null();
            false
        } else {
            *out = DirectHandle_JSDate::new_JSDate(Handle_JSDate::new_usize_ptr(self.base.location_));
            true
        }
    }
}

impl MaybeHandle_JSDateTimeFormat {
    #[inline(always)]
    pub unsafe fn ToHandle_JSDateTimeFormat(self, out: *mut DirectHandle_JSDateTimeFormat) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_JSDateTimeFormat::null();
            false
        } else {
            *out = DirectHandle_JSDateTimeFormat::new_JSDateTimeFormat(Handle_JSDateTimeFormat::new_usize_ptr(
                self.base.location_,
            ));
            true
        }
    }
}

impl MaybeHandle_JSDisplayNames {
    #[inline(always)]
    pub unsafe fn ToHandle_JSDisplayNames(self, out: *mut DirectHandle_JSDisplayNames) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_JSDisplayNames::null();
            false
        } else {
            *out = DirectHandle_JSDisplayNames::new_JSDisplayNames(Handle_JSDisplayNames::new_usize_ptr(
                self.base.location_,
            ));
            true
        }
    }
}

impl MaybeHandle_JSDurationFormat {
    #[inline(always)]
    pub unsafe fn ToHandle_JSDurationFormat(self, out: *mut DirectHandle_JSDurationFormat) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_JSDurationFormat::null();
            false
        } else {
            *out = DirectHandle_JSDurationFormat::new_JSDurationFormat(Handle_JSDurationFormat::new_usize_ptr(
                self.base.location_,
            ));
            true
        }
    }
}

impl MaybeHandle_JSFinalizationRegistry {
    #[inline(always)]
    pub unsafe fn ToHandle_JSFinalizationRegistry(self, out: *mut DirectHandle_JSFinalizationRegistry) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_JSFinalizationRegistry::null();
            false
        } else {
            *out = DirectHandle_JSFinalizationRegistry::new_JSFinalizationRegistry(
                Handle_JSFinalizationRegistry::new_usize_ptr(self.base.location_),
            );
            true
        }
    }
}

impl MaybeHandle_JSFunction {
    #[inline(always)]
    pub unsafe fn ToHandle_JSFunction_DirectHandle_JSFunction_ptr(self, out: *mut DirectHandle_JSFunction) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_JSFunction::null();
            false
        } else {
            *out = DirectHandle_JSFunction::new_JSFunction(Handle_JSFunction::new_usize_ptr(self.base.location_));
            true
        }
    }

    #[inline(always)]
    pub unsafe fn ToHandle_JSReceiver(self, out: *mut DirectHandle_JSReceiver) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_JSReceiver::new_JSFunction_DirectHandle_JSFunction(DirectHandle_JSFunction::null());
            false
        } else {
            *out = DirectHandle_JSReceiver::new_JSFunction_DirectHandle_JSFunction(
                DirectHandle_JSFunction::new_JSFunction(Handle_JSFunction::new_usize_ptr(self.base.location_)),
            );
            true
        }
    }

    #[inline(always)]
    pub unsafe fn ToHandle_Object(self, out: *mut DirectHandle_Object) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(DirectHandle_JSFunction::null());
            false
        } else {
            *out = DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(
                DirectHandle_JSFunction::new_JSFunction(Handle_JSFunction::new_usize_ptr(self.base.location_)),
            );
            true
        }
    }
}

impl MaybeHandle_JSGeneratorObject {
    #[inline(always)]
    pub unsafe fn ToHandle_JSGeneratorObject_DirectHandle_JSGeneratorObject_ptr(
        self,
        out: *mut DirectHandle_JSGeneratorObject,
    ) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_JSGeneratorObject::null();
            false
        } else {
            *out = DirectHandle_JSGeneratorObject::new_JSGeneratorObject(Handle_JSGeneratorObject::new_usize_ptr(
                self.base.location_,
            ));
            true
        }
    }
}

impl MaybeHandle_JSGlobalProxy {
    #[inline(always)]
    pub unsafe fn ToHandle_JSGlobalProxy(self, out: *mut DirectHandle_JSGlobalProxy) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_JSGlobalProxy::null();
            false
        } else {
            *out =
                DirectHandle_JSGlobalProxy::new_JSGlobalProxy(Handle_JSGlobalProxy::new_usize_ptr(self.base.location_));
            true
        }
    }
}

impl MaybeHandle_JSListFormat {
    #[inline(always)]
    pub unsafe fn ToHandle_JSListFormat(self, out: *mut DirectHandle_JSListFormat) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_JSListFormat::null();
            false
        } else {
            *out = DirectHandle_JSListFormat::new_JSListFormat(Handle_JSListFormat::new_usize_ptr(self.base.location_));
            true
        }
    }
}

impl MaybeHandle_JSLocale {
    #[inline(always)]
    pub unsafe fn ToHandle_JSLocale(self, out: *mut DirectHandle_JSLocale) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_JSLocale::null();
            false
        } else {
            *out = DirectHandle_JSLocale::new_JSLocale(Handle_JSLocale::new_usize_ptr(self.base.location_));
            true
        }
    }
}

impl MaybeHandle_JSMap {
    #[inline(always)]
    pub unsafe fn ToHandle_JSMap(self, out: *mut DirectHandle_JSMap) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_JSMap::null();
            false
        } else {
            *out = DirectHandle_JSMap::new_JSMap(Handle_JSMap::new_usize_ptr(self.base.location_));
            true
        }
    }
}

impl MaybeHandle_JSNumberFormat {
    #[inline(always)]
    pub unsafe fn ToHandle_JSNumberFormat(self, out: *mut DirectHandle_JSNumberFormat) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_JSNumberFormat::null();
            false
        } else {
            *out = DirectHandle_JSNumberFormat::new_JSNumberFormat(Handle_JSNumberFormat::new_usize_ptr(
                self.base.location_,
            ));
            true
        }
    }
}

impl MaybeHandle_JSObject {
    #[inline(always)]
    pub unsafe fn ToHandle_JSObject_DirectHandle_JSObject_ptr(self, out: *mut DirectHandle_JSObject) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_JSObject::null();
            false
        } else {
            *out = DirectHandle_JSObject::new_JSObject(Handle_JSObject::new_usize_ptr(self.base.location_));
            true
        }
    }

    #[inline(always)]
    pub unsafe fn ToHandle_Object(self, out: *mut DirectHandle_Object) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_Object::new_JSObject_DirectHandle_JSObject(DirectHandle_JSObject::null());
            false
        } else {
            *out = DirectHandle_Object::new_JSObject_DirectHandle_JSObject(DirectHandle_JSObject::new_JSObject(
                Handle_JSObject::new_usize_ptr(self.base.location_),
            ));
            true
        }
    }
}

impl MaybeHandle_JSPluralRules {
    #[inline(always)]
    pub unsafe fn ToHandle_JSPluralRules(self, out: *mut DirectHandle_JSPluralRules) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_JSPluralRules::null();
            false
        } else {
            *out =
                DirectHandle_JSPluralRules::new_JSPluralRules(Handle_JSPluralRules::new_usize_ptr(self.base.location_));
            true
        }
    }
}

impl MaybeHandle_JSPromise {
    #[inline(always)]
    pub unsafe fn ToHandle_JSPromise(self, out: *mut DirectHandle_JSPromise) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_JSPromise::null();
            false
        } else {
            *out = DirectHandle_JSPromise::new_JSPromise(Handle_JSPromise::new_usize_ptr(self.base.location_));
            true
        }
    }

    #[inline(always)]
    pub unsafe fn ToHandle_Object(self, out: *mut DirectHandle_Object) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_Object::new_JSPromise_DirectHandle_JSPromise(DirectHandle_JSPromise::null());
            false
        } else {
            *out = DirectHandle_Object::new_JSPromise_DirectHandle_JSPromise(DirectHandle_JSPromise::new_JSPromise(
                Handle_JSPromise::new_usize_ptr(self.base.location_),
            ));
            true
        }
    }
}

impl MaybeHandle_JSProxy {
    #[inline(always)]
    pub unsafe fn ToHandle_JSProxy(self, out: *mut DirectHandle_JSProxy) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_JSProxy::null();
            false
        } else {
            *out = DirectHandle_JSProxy::new_JSProxy(Handle_JSProxy::new_usize_ptr(self.base.location_));
            true
        }
    }
}

impl MaybeHandle_JSRawJson {
    #[inline(always)]
    pub unsafe fn ToHandle_JSRawJson(self, out: *mut DirectHandle_JSRawJson) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_JSRawJson::null();
            false
        } else {
            *out = DirectHandle_JSRawJson::new_JSRawJson(Handle_JSRawJson::new_usize_ptr(self.base.location_));
            true
        }
    }
}

impl MaybeHandle_JSReceiver {
    #[inline(always)]
    pub unsafe fn ToHandle_JSReceiver(self, out: *mut DirectHandle_JSReceiver) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_JSReceiver::null();
            false
        } else {
            *out = DirectHandle_JSReceiver::new_JSReceiver(Handle_JSReceiver::new_usize_ptr(self.base.location_));
            true
        }
    }

    #[inline(always)]
    pub unsafe fn ToHandle_Object(self, out: *mut DirectHandle_Object) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_Object::new_JSReceiver_DirectHandle_JSReceiver(DirectHandle_JSReceiver::null());
            false
        } else {
            *out = DirectHandle_Object::new_JSReceiver_DirectHandle_JSReceiver(
                DirectHandle_JSReceiver::new_JSReceiver(Handle_JSReceiver::new_usize_ptr(self.base.location_)),
            );
            true
        }
    }

    #[inline(always)]
    pub unsafe fn ToHandle_JSAny(self, out: *mut DirectHandle_JSAny) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(DirectHandle_JSReceiver::null());
            false
        } else {
            *out = DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(DirectHandle_JSReceiver::new_JSReceiver(
                Handle_JSReceiver::new_usize_ptr(self.base.location_),
            ));
            true
        }
    }
}

impl MaybeHandle_JSRegExp {
    #[inline(always)]
    pub unsafe fn ToHandle_JSRegExp(self, out: *mut DirectHandle_JSRegExp) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_JSRegExp::null();
            false
        } else {
            *out = DirectHandle_JSRegExp::new_JSRegExp(Handle_JSRegExp::new_usize_ptr(self.base.location_));
            true
        }
    }
}

impl MaybeHandle_JSRelativeTimeFormat {
    #[inline(always)]
    pub unsafe fn ToHandle_JSRelativeTimeFormat(self, out: *mut DirectHandle_JSRelativeTimeFormat) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_JSRelativeTimeFormat::null();
            false
        } else {
            *out = DirectHandle_JSRelativeTimeFormat::new_JSRelativeTimeFormat(
                Handle_JSRelativeTimeFormat::new_usize_ptr(self.base.location_),
            );
            true
        }
    }
}

impl MaybeHandle_JSSegmentDataObject {
    #[inline(always)]
    pub unsafe fn ToHandle_JSSegmentDataObject(self, out: *mut DirectHandle_JSSegmentDataObject) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_JSSegmentDataObject::null();
            false
        } else {
            *out = DirectHandle_JSSegmentDataObject::new_JSSegmentDataObject(
                Handle_JSSegmentDataObject::new_usize_ptr(self.base.location_),
            );
            true
        }
    }
}

impl MaybeHandle_JSSegmentIterator {
    #[inline(always)]
    pub unsafe fn ToHandle_JSSegmentIterator(self, out: *mut DirectHandle_JSSegmentIterator) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_JSSegmentIterator::null();
            false
        } else {
            *out = DirectHandle_JSSegmentIterator::new_JSSegmentIterator(Handle_JSSegmentIterator::new_usize_ptr(
                self.base.location_,
            ));
            true
        }
    }
}

impl MaybeHandle_JSSegmenter {
    #[inline(always)]
    pub unsafe fn ToHandle_JSSegmenter(self, out: *mut DirectHandle_JSSegmenter) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_JSSegmenter::null();
            false
        } else {
            *out = DirectHandle_JSSegmenter::new_JSSegmenter(Handle_JSSegmenter::new_usize_ptr(self.base.location_));
            true
        }
    }
}

impl MaybeHandle_JSSegments {
    #[inline(always)]
    pub unsafe fn ToHandle_JSSegments(self, out: *mut DirectHandle_JSSegments) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_JSSegments::null();
            false
        } else {
            *out = DirectHandle_JSSegments::new_JSSegments(Handle_JSSegments::new_usize_ptr(self.base.location_));
            true
        }
    }
}

impl MaybeHandle_JSSet {
    #[inline(always)]
    pub unsafe fn ToHandle_JSSet(self, out: *mut DirectHandle_JSSet) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_JSSet::null();
            false
        } else {
            *out = DirectHandle_JSSet::new_JSSet(Handle_JSSet::new_usize_ptr(self.base.location_));
            true
        }
    }
}

impl MaybeHandle_JSTemporalDuration {
    #[inline(always)]
    pub unsafe fn ToHandle_JSTemporalDuration(self, out: *mut DirectHandle_JSTemporalDuration) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_JSTemporalDuration::null();
            false
        } else {
            *out = DirectHandle_JSTemporalDuration::new_JSTemporalDuration(Handle_JSTemporalDuration::new_usize_ptr(
                self.base.location_,
            ));
            true
        }
    }
}

impl MaybeHandle_JSTemporalInstant {
    #[inline(always)]
    pub unsafe fn ToHandle_JSTemporalInstant(self, out: *mut DirectHandle_JSTemporalInstant) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_JSTemporalInstant::null();
            false
        } else {
            *out = DirectHandle_JSTemporalInstant::new_JSTemporalInstant(Handle_JSTemporalInstant::new_usize_ptr(
                self.base.location_,
            ));
            true
        }
    }
}

impl MaybeHandle_JSTemporalPlainDate {
    #[inline(always)]
    pub unsafe fn ToHandle_JSTemporalPlainDate(self, out: *mut DirectHandle_JSTemporalPlainDate) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_JSTemporalPlainDate::null();
            false
        } else {
            *out = DirectHandle_JSTemporalPlainDate::new_JSTemporalPlainDate(
                Handle_JSTemporalPlainDate::new_usize_ptr(self.base.location_),
            );
            true
        }
    }
}

impl MaybeHandle_JSTemporalPlainDateTime {
    #[inline(always)]
    pub unsafe fn ToHandle_JSTemporalPlainDateTime(self, out: *mut DirectHandle_JSTemporalPlainDateTime) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_JSTemporalPlainDateTime::null();
            false
        } else {
            *out = DirectHandle_JSTemporalPlainDateTime::new_JSTemporalPlainDateTime(
                Handle_JSTemporalPlainDateTime::new_usize_ptr(self.base.location_),
            );
            true
        }
    }
}

impl MaybeHandle_JSTemporalPlainMonthDay {
    #[inline(always)]
    pub unsafe fn ToHandle_JSTemporalPlainMonthDay(self, out: *mut DirectHandle_JSTemporalPlainMonthDay) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_JSTemporalPlainMonthDay::null();
            false
        } else {
            *out = DirectHandle_JSTemporalPlainMonthDay::new_JSTemporalPlainMonthDay(
                Handle_JSTemporalPlainMonthDay::new_usize_ptr(self.base.location_),
            );
            true
        }
    }
}

impl MaybeHandle_JSTemporalPlainTime {
    #[inline(always)]
    pub unsafe fn ToHandle_JSTemporalPlainTime(self, out: *mut DirectHandle_JSTemporalPlainTime) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_JSTemporalPlainTime::null();
            false
        } else {
            *out = DirectHandle_JSTemporalPlainTime::new_JSTemporalPlainTime(
                Handle_JSTemporalPlainTime::new_usize_ptr(self.base.location_),
            );
            true
        }
    }
}

impl MaybeHandle_JSTemporalPlainYearMonth {
    #[inline(always)]
    pub unsafe fn ToHandle_JSTemporalPlainYearMonth(self, out: *mut DirectHandle_JSTemporalPlainYearMonth) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_JSTemporalPlainYearMonth::null();
            false
        } else {
            *out = DirectHandle_JSTemporalPlainYearMonth::new_JSTemporalPlainYearMonth(
                Handle_JSTemporalPlainYearMonth::new_usize_ptr(self.base.location_),
            );
            true
        }
    }
}

impl MaybeHandle_JSTemporalZonedDateTime {
    #[inline(always)]
    pub unsafe fn ToHandle_JSTemporalZonedDateTime(self, out: *mut DirectHandle_JSTemporalZonedDateTime) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_JSTemporalZonedDateTime::null();
            false
        } else {
            *out = DirectHandle_JSTemporalZonedDateTime::new_JSTemporalZonedDateTime(
                Handle_JSTemporalZonedDateTime::new_usize_ptr(self.base.location_),
            );
            true
        }
    }
}

impl MaybeHandle_JSTypedArray {
    #[inline(always)]
    pub unsafe fn ToHandle_JSTypedArray(self, out: *mut DirectHandle_JSTypedArray) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_JSTypedArray::null();
            false
        } else {
            *out = DirectHandle_JSTypedArray::new_JSTypedArray(Handle_JSTypedArray::new_usize_ptr(self.base.location_));
            true
        }
    }
}

impl MaybeHandle_JSV8BreakIterator {
    #[inline(always)]
    pub unsafe fn ToHandle_JSV8BreakIterator(self, out: *mut DirectHandle_JSV8BreakIterator) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_JSV8BreakIterator::null();
            false
        } else {
            *out = DirectHandle_JSV8BreakIterator::new_JSV8BreakIterator(Handle_JSV8BreakIterator::new_usize_ptr(
                self.base.location_,
            ));
            true
        }
    }
}

impl MaybeHandle_Map {
    #[inline(always)]
    pub unsafe fn ToHandle_Map_DirectHandle_Map_ptr(self, out: *mut DirectHandle_Map) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_Map::null();
            false
        } else {
            *out = DirectHandle_Map::new_Map(Handle_Map::new_usize_ptr(self.base.location_));
            true
        }
    }
}

impl MaybeHandle_Name {
    #[inline(always)]
    pub unsafe fn ToHandle_Name(self, out: *mut DirectHandle_Name) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_Name::null();
            false
        } else {
            *out = DirectHandle_Name::new_Name(Handle_Name::new_usize_ptr(self.base.location_));
            true
        }
    }
}

impl MaybeHandle_NameDictionary {
    #[inline(always)]
    pub unsafe fn ToHandle_NameDictionary_DirectHandle_NameDictionary_ptr(
        self,
        out: *mut DirectHandle_NameDictionary,
    ) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_NameDictionary::null();
            false
        } else {
            *out = DirectHandle_NameDictionary::new_NameDictionary(Handle_NameDictionary::new_usize_ptr(
                self.base.location_,
            ));
            true
        }
    }
}

impl MaybeHandle_NameToIndexHashTable {
    #[inline(always)]
    pub unsafe fn ToHandle_NameToIndexHashTable_DirectHandle_NameToIndexHashTable_ptr(
        self,
        out: *mut DirectHandle_NameToIndexHashTable,
    ) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_NameToIndexHashTable::null();
            false
        } else {
            *out = DirectHandle_NameToIndexHashTable::new_NameToIndexHashTable(
                Handle_NameToIndexHashTable::new_usize_ptr(self.base.location_),
            );
            true
        }
    }
}

impl MaybeHandle_NativeContext {
    #[inline(always)]
    pub unsafe fn ToHandle_NativeContext(self, out: *mut DirectHandle_NativeContext) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_NativeContext::null();
            false
        } else {
            *out =
                DirectHandle_NativeContext::new_NativeContext(Handle_NativeContext::new_usize_ptr(self.base.location_));
            true
        }
    }
}

impl MaybeHandle_NumberDictionary {
    #[inline(always)]
    pub unsafe fn ToHandle_NumberDictionary_DirectHandle_NumberDictionary_ptr(
        self,
        out: *mut DirectHandle_NumberDictionary,
    ) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_NumberDictionary::null();
            false
        } else {
            *out = DirectHandle_NumberDictionary::new_NumberDictionary(Handle_NumberDictionary::new_usize_ptr(
                self.base.location_,
            ));
            true
        }
    }

    #[inline(always)]
    pub unsafe fn ToHandle_84cc(self, out: *mut DirectHandle_bfd9) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_bfd9::new_NumberDictionary(DirectHandle_NumberDictionary::null());
            false
        } else {
            *out = DirectHandle_bfd9::new_NumberDictionary(DirectHandle_NumberDictionary::new_NumberDictionary(
                Handle_NumberDictionary::new_usize_ptr(self.base.location_),
            ));
            true
        }
    }
}

impl MaybeHandle_Object {
    #[inline(always)]
    pub unsafe fn ToHandle_Object_DirectHandle_Object_ptr(self, out: *mut DirectHandle_Object) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_Object::null();
            false
        } else {
            *out = DirectHandle_Object::new_Object(Handle_Object::new_usize_ptr(self.base.location_));
            true
        }
    }
}

impl MaybeHandle_ObjectHashSet {
    #[inline(always)]
    pub unsafe fn ToHandle_ObjectHashSet_DirectHandle_ObjectHashSet_ptr(
        self,
        out: *mut DirectHandle_ObjectHashSet,
    ) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_ObjectHashSet::null();
            false
        } else {
            *out =
                DirectHandle_ObjectHashSet::new_ObjectHashSet(Handle_ObjectHashSet::new_usize_ptr(self.base.location_));
            true
        }
    }
}

impl MaybeHandle_ObjectHashTable {
    #[inline(always)]
    pub unsafe fn ToHandle_ObjectHashTable_DirectHandle_ObjectHashTable_ptr(
        self,
        out: *mut DirectHandle_ObjectHashTable,
    ) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_ObjectHashTable::null();
            false
        } else {
            *out = DirectHandle_ObjectHashTable::new_ObjectHashTable(Handle_ObjectHashTable::new_usize_ptr(
                self.base.location_,
            ));
            true
        }
    }
}

impl MaybeHandle_ObjectTwoHashTable {
    #[inline(always)]
    pub unsafe fn ToHandle_ObjectTwoHashTable_DirectHandle_ObjectTwoHashTable_ptr(
        self,
        out: *mut DirectHandle_ObjectTwoHashTable,
    ) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_ObjectTwoHashTable::null();
            false
        } else {
            *out = DirectHandle_ObjectTwoHashTable::new_ObjectTwoHashTable(Handle_ObjectTwoHashTable::new_usize_ptr(
                self.base.location_,
            ));
            true
        }
    }
}

impl MaybeHandle_Oddball {
    #[inline(always)]
    pub unsafe fn ToHandle_Oddball(self, out: *mut DirectHandle_Oddball) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_Oddball::null();
            false
        } else {
            *out = DirectHandle_Oddball::new_Oddball(Handle_Oddball::new_usize_ptr(self.base.location_));
            true
        }
    }
}

impl MaybeHandle_OrderedHashMap {
    #[inline(always)]
    pub unsafe fn ToHandle_OrderedHashMap_DirectHandle_OrderedHashMap_ptr(
        self,
        out: *mut DirectHandle_OrderedHashMap,
    ) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_OrderedHashMap::null();
            false
        } else {
            *out = DirectHandle_OrderedHashMap::new_OrderedHashMap(Handle_OrderedHashMap::new_usize_ptr(
                self.base.location_,
            ));
            true
        }
    }
}

impl MaybeHandle_OrderedHashSet {
    #[inline(always)]
    pub unsafe fn ToHandle_OrderedHashSet_DirectHandle_OrderedHashSet_ptr(
        self,
        out: *mut DirectHandle_OrderedHashSet,
    ) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_OrderedHashSet::null();
            false
        } else {
            *out = DirectHandle_OrderedHashSet::new_OrderedHashSet(Handle_OrderedHashSet::new_usize_ptr(
                self.base.location_,
            ));
            true
        }
    }
}

impl MaybeHandle_OrderedNameDictionary {
    #[inline(always)]
    pub unsafe fn ToHandle_OrderedNameDictionary_DirectHandle_OrderedNameDictionary_ptr(
        self,
        out: *mut DirectHandle_OrderedNameDictionary,
    ) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_OrderedNameDictionary::null();
            false
        } else {
            *out = DirectHandle_OrderedNameDictionary::new_OrderedNameDictionary(
                Handle_OrderedNameDictionary::new_usize_ptr(self.base.location_),
            );
            true
        }
    }
}

impl MaybeHandle_PrimitiveHeapObject {
    #[inline(always)]
    pub unsafe fn ToHandle_PrimitiveHeapObject(self, out: *mut DirectHandle_PrimitiveHeapObject) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_PrimitiveHeapObject::null();
            false
        } else {
            *out = DirectHandle_PrimitiveHeapObject::new_PrimitiveHeapObject(
                Handle_PrimitiveHeapObject::new_usize_ptr(self.base.location_),
            );
            true
        }
    }
}

impl MaybeHandle_RegExpData {
    #[inline(always)]
    pub unsafe fn ToHandle_RegExpData(self, out: *mut DirectHandle_RegExpData) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_RegExpData::null();
            false
        } else {
            *out = DirectHandle_RegExpData::new_RegExpData(Handle_RegExpData::new_usize_ptr(self.base.location_));
            true
        }
    }
}

impl MaybeHandle_RegisteredSymbolTable {
    #[inline(always)]
    pub unsafe fn ToHandle_RegisteredSymbolTable_DirectHandle_RegisteredSymbolTable_ptr(
        self,
        out: *mut DirectHandle_RegisteredSymbolTable,
    ) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_RegisteredSymbolTable::null();
            false
        } else {
            *out = DirectHandle_RegisteredSymbolTable::new_RegisteredSymbolTable(
                Handle_RegisteredSymbolTable::new_usize_ptr(self.base.location_),
            );
            true
        }
    }
}

impl MaybeHandle_ScopeInfo {
    #[inline(always)]
    pub unsafe fn ToHandle_ScopeInfo(self, out: *mut DirectHandle_ScopeInfo) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_ScopeInfo::null();
            false
        } else {
            *out = DirectHandle_ScopeInfo::new_ScopeInfo(Handle_ScopeInfo::new_usize_ptr(self.base.location_));
            true
        }
    }
}

impl MaybeHandle_Script {
    #[inline(always)]
    pub unsafe fn ToHandle_Script_DirectHandle_Script_ptr(self, out: *mut DirectHandle_Script) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_Script::null();
            false
        } else {
            *out = DirectHandle_Script::new_Script(Handle_Script::new_usize_ptr(self.base.location_));
            true
        }
    }
}

impl MaybeHandle_SeqOneByteString {
    #[inline(always)]
    pub unsafe fn ToHandle_SeqOneByteString_DirectHandle_SeqOneByteString_ptr(
        self,
        out: *mut DirectHandle_SeqOneByteString,
    ) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_SeqOneByteString::null();
            false
        } else {
            *out = DirectHandle_SeqOneByteString::new_SeqOneByteString(Handle_SeqOneByteString::new_usize_ptr(
                self.base.location_,
            ));
            true
        }
    }

    #[inline(always)]
    pub unsafe fn ToHandle_String_(self, out: *mut DirectHandle_String_) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_String_::new_SeqOneByteString_DirectHandle_SeqOneByteString(
                DirectHandle_SeqOneByteString::null(),
            );
            false
        } else {
            *out = DirectHandle_String_::new_SeqOneByteString_DirectHandle_SeqOneByteString(
                DirectHandle_SeqOneByteString::new_SeqOneByteString(Handle_SeqOneByteString::new_usize_ptr(
                    self.base.location_,
                )),
            );
            true
        }
    }
}

impl MaybeHandle_SeqString {
    #[inline(always)]
    pub unsafe fn ToHandle_SeqString(self, out: *mut DirectHandle_SeqString) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_SeqString::null();
            false
        } else {
            *out = DirectHandle_SeqString::new_SeqString(Handle_SeqString::new_usize_ptr(self.base.location_));
            true
        }
    }
}

impl MaybeHandle_SeqTwoByteString {
    #[inline(always)]
    pub unsafe fn ToHandle_SeqTwoByteString_DirectHandle_SeqTwoByteString_ptr(
        self,
        out: *mut DirectHandle_SeqTwoByteString,
    ) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_SeqTwoByteString::null();
            false
        } else {
            *out = DirectHandle_SeqTwoByteString::new_SeqTwoByteString(Handle_SeqTwoByteString::new_usize_ptr(
                self.base.location_,
            ));
            true
        }
    }

    #[inline(always)]
    pub unsafe fn ToHandle_String_(self, out: *mut DirectHandle_String_) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_String_::new_SeqTwoByteString_DirectHandle_SeqTwoByteString(
                DirectHandle_SeqTwoByteString::null(),
            );
            false
        } else {
            *out = DirectHandle_String_::new_SeqTwoByteString_DirectHandle_SeqTwoByteString(
                DirectHandle_SeqTwoByteString::new_SeqTwoByteString(Handle_SeqTwoByteString::new_usize_ptr(
                    self.base.location_,
                )),
            );
            true
        }
    }
}

impl MaybeHandle_SharedFunctionInfo {
    #[inline(always)]
    pub unsafe fn ToHandle_SharedFunctionInfo_DirectHandle_SharedFunctionInfo_ptr(
        self,
        out: *mut DirectHandle_SharedFunctionInfo,
    ) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_SharedFunctionInfo::null();
            false
        } else {
            *out = DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(Handle_SharedFunctionInfo::new_usize_ptr(
                self.base.location_,
            ));
            true
        }
    }
}

impl MaybeHandle_SimpleNameDictionary {
    #[inline(always)]
    pub unsafe fn ToHandle_SimpleNameDictionary_DirectHandle_SimpleNameDictionary_ptr(
        self,
        out: *mut DirectHandle_SimpleNameDictionary,
    ) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_SimpleNameDictionary::null();
            false
        } else {
            *out = DirectHandle_SimpleNameDictionary::new_SimpleNameDictionary(
                Handle_SimpleNameDictionary::new_usize_ptr(self.base.location_),
            );
            true
        }
    }
}

impl MaybeHandle_SimpleNumberDictionary {
    #[inline(always)]
    pub unsafe fn ToHandle_SimpleNumberDictionary_DirectHandle_SimpleNumberDictionary_ptr(
        self,
        out: *mut DirectHandle_SimpleNumberDictionary,
    ) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_SimpleNumberDictionary::null();
            false
        } else {
            *out = DirectHandle_SimpleNumberDictionary::new_SimpleNumberDictionary(
                Handle_SimpleNumberDictionary::new_usize_ptr(self.base.location_),
            );
            true
        }
    }
}

impl MaybeHandle_Smi {
    #[inline(always)]
    pub unsafe fn ToHandle_Smi(self, out: *mut DirectHandle_Smi) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_Smi::null();
            false
        } else {
            *out = DirectHandle_Smi::new_Smi(Handle_Smi::new_usize_ptr(self.base.location_));
            true
        }
    }
}

impl MaybeHandle_String_ {
    #[inline(always)]
    pub unsafe fn ToHandle_Object_DirectHandle_Object_ptr(self, out: *mut DirectHandle_Object) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_Object::new_String__DirectHandle_String_(DirectHandle_String_::null());
            false
        } else {
            *out = DirectHandle_Object::new_String__DirectHandle_String_(DirectHandle_String_::new_String_(
                Handle_String_::new_usize_ptr(self.base.location_),
            ));
            true
        }
    }

    #[inline(always)]
    pub unsafe fn ToHandle_String__DirectHandle_String__ptr(self, out: *mut DirectHandle_String_) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_String_::null();
            false
        } else {
            *out = DirectHandle_String_::new_String_(Handle_String_::new_usize_ptr(self.base.location_));
            true
        }
    }
}

impl MaybeHandle_StringSet {
    #[inline(always)]
    pub unsafe fn ToHandle_StringSet_DirectHandle_StringSet_ptr(self, out: *mut DirectHandle_StringSet) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_StringSet::null();
            false
        } else {
            *out = DirectHandle_StringSet::new_StringSet(Handle_StringSet::new_usize_ptr(self.base.location_));
            true
        }
    }
}

impl MaybeHandle_TrustedByteArray {
    #[inline(always)]
    pub unsafe fn ToHandle_TrustedByteArray_DirectHandle_TrustedByteArray_ptr(
        self,
        out: *mut DirectHandle_TrustedByteArray,
    ) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_TrustedByteArray::null();
            false
        } else {
            *out = DirectHandle_TrustedByteArray::new_TrustedByteArray(Handle_TrustedByteArray::new_usize_ptr(
                self.base.location_,
            ));
            true
        }
    }
}

impl MaybeHandle_Union_ByteArray_FixedArray {
    #[inline(always)]
    pub unsafe fn ToHandle_Union_ByteArray_FixedArray(self, out: *mut DirectHandle_Union_ByteArray_FixedArray) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_Union_ByteArray_FixedArray::null();
            false
        } else {
            *out = DirectHandle_Union_ByteArray_FixedArray::new_Union_ByteArray_FixedArray(
                Handle_Union_ByteArray_FixedArray::new_usize_ptr(self.base.location_),
            );
            true
        }
    }
}

impl MaybeHandle_JSPrototype {
    #[inline(always)]
    pub unsafe fn ToHandle_Object(self, out: *mut DirectHandle_Object) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_Object::new_JSPrototype(DirectHandle_JSPrototype::null());
            false
        } else {
            *out = DirectHandle_Object::new_JSPrototype(DirectHandle_JSPrototype::new_JSPrototype(
                Handle_JSPrototype::new_usize_ptr(self.base.location_),
            ));
            true
        }
    }

    #[inline(always)]
    pub unsafe fn ToHandle_JSPrototype(self, out: *mut DirectHandle_JSPrototype) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_JSPrototype::null();
            false
        } else {
            *out = DirectHandle_JSPrototype::new_JSPrototype(Handle_JSPrototype::new_usize_ptr(self.base.location_));
            true
        }
    }
}

impl MaybeHandle_f728 {
    #[inline(always)]
    pub unsafe fn ToHandle_97cc(self, out: *mut DirectHandle_1ed7) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_1ed7::null();
            false
        } else {
            *out = DirectHandle_1ed7::new_d6cb(Handle_dde4::new_usize_ptr(self.base.location_));
            true
        }
    }
}

impl MaybeHandle_Union_Smi_Cell {
    #[inline(always)]
    pub unsafe fn ToHandle_Union_Smi_Cell(self, out: *mut DirectHandle_Union_Smi_Cell) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_Union_Smi_Cell::null();
            false
        } else {
            *out = DirectHandle_Union_Smi_Cell::new_Union_Smi_Cell(Handle_Union_Smi_Cell::new_usize_ptr(
                self.base.location_,
            ));
            true
        }
    }
}

impl MaybeHandle_JSAny {
    #[inline(always)]
    pub unsafe fn ToHandle_Object_DirectHandle_Object_ptr(self, out: *mut DirectHandle_Object) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_Object::new_JSAny_DirectHandle_JSAny(DirectHandle_JSAny::null());
            false
        } else {
            *out = DirectHandle_Object::new_JSAny_DirectHandle_JSAny(DirectHandle_JSAny::new_JSAny(
                Handle_JSAny::new_usize_ptr(self.base.location_),
            ));
            true
        }
    }

    #[inline(always)]
    pub unsafe fn ToHandle_JSAny_DirectHandle_JSAny_ptr(self, out: *mut DirectHandle_JSAny) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_JSAny::null();
            false
        } else {
            *out = DirectHandle_JSAny::new_JSAny(Handle_JSAny::new_usize_ptr(self.base.location_));
            true
        }
    }
}

impl MaybeHandle_Number {
    #[inline(always)]
    pub unsafe fn ToHandle_Object_DirectHandle_Object_ptr(self, out: *mut DirectHandle_Object) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_Object::new_Number_DirectHandle_Number(DirectHandle_Number::null());
            false
        } else {
            *out = DirectHandle_Object::new_Number_DirectHandle_Number(DirectHandle_Number::new_Number(
                Handle_Number::new_usize_ptr(self.base.location_),
            ));
            true
        }
    }

    #[inline(always)]
    pub unsafe fn ToHandle_Number(self, out: *mut DirectHandle_Number) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_Number::null();
            false
        } else {
            *out = DirectHandle_Number::new_Number(Handle_Number::new_usize_ptr(self.base.location_));
            true
        }
    }
}

impl MaybeHandle_WasmGlobalObject {
    #[inline(always)]
    pub unsafe fn ToHandle_WasmGlobalObject(self, out: *mut DirectHandle_WasmGlobalObject) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_WasmGlobalObject::null();
            false
        } else {
            *out = DirectHandle_WasmGlobalObject::new_WasmGlobalObject(Handle_WasmGlobalObject::new_usize_ptr(
                self.base.location_,
            ));
            true
        }
    }
}

impl MaybeHandle_WasmInstanceObject {
    #[inline(always)]
    pub unsafe fn ToHandle_WasmInstanceObject(self, out: *mut DirectHandle_WasmInstanceObject) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_WasmInstanceObject::null();
            false
        } else {
            *out = DirectHandle_WasmInstanceObject::new_WasmInstanceObject(Handle_WasmInstanceObject::new_usize_ptr(
                self.base.location_,
            ));
            true
        }
    }
}

impl MaybeHandle_WasmMemoryObject {
    #[inline(always)]
    pub unsafe fn ToHandle_WasmMemoryObject(self, out: *mut DirectHandle_WasmMemoryObject) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_WasmMemoryObject::null();
            false
        } else {
            *out = DirectHandle_WasmMemoryObject::new_WasmMemoryObject(Handle_WasmMemoryObject::new_usize_ptr(
                self.base.location_,
            ));
            true
        }
    }
}

impl MaybeHandle_WasmModuleObject {
    #[inline(always)]
    pub unsafe fn ToHandle_WasmModuleObject(self, out: *mut DirectHandle_WasmModuleObject) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_WasmModuleObject::null();
            false
        } else {
            *out = DirectHandle_WasmModuleObject::new_WasmModuleObject(Handle_WasmModuleObject::new_usize_ptr(
                self.base.location_,
            ));
            true
        }
    }
}

impl MaybeHandle_WasmSuspenderObject {
    #[inline(always)]
    pub unsafe fn ToHandle_WasmSuspenderObject(self, out: *mut DirectHandle_WasmSuspenderObject) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_WasmSuspenderObject::null();
            false
        } else {
            *out = DirectHandle_WasmSuspenderObject::new_WasmSuspenderObject(
                Handle_WasmSuspenderObject::new_usize_ptr(self.base.location_),
            );
            true
        }
    }
}

impl MaybeHandle_WasmTagObject {
    #[inline(always)]
    pub unsafe fn ToHandle_WasmTagObject(self, out: *mut DirectHandle_WasmTagObject) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_WasmTagObject::null();
            false
        } else {
            *out =
                DirectHandle_WasmTagObject::new_WasmTagObject(Handle_WasmTagObject::new_usize_ptr(self.base.location_));
            true
        }
    }
}

impl MaybeHandle_WeakFixedArray {
    #[inline(always)]
    pub unsafe fn ToHandle_WeakFixedArray(self, out: *mut DirectHandle_WeakFixedArray) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_WeakFixedArray::null();
            false
        } else {
            *out = DirectHandle_WeakFixedArray::new_WeakFixedArray(Handle_WeakFixedArray::new_usize_ptr(
                self.base.location_,
            ));
            true
        }
    }
}

impl MaybeObjectHandle {
    #[inline]
    pub unsafe fn new_Tagged_MaybeObject_Isolate_ptr(object: Tagged_MaybeObject, isolate: *mut Isolate) -> Self {
        let mut this = Self { reference_type_: 0, handle_: MaybeHandle_Object::new() };
        let mut heap_object = Tagged_HeapObject::new();
        if object.base.GetHeapObjectIfWeak(&raw mut heap_object) {
            this.handle_ = MaybeHandle_Object::new_HeapObject(handle_HeapObject(heap_object, isolate));
            this.reference_type_ = heap_object_reference_type::WEAK;
        } else {
            this.handle_ = MaybeHandle_Object::new_Object(handle_Object(
                Cast_Object_MaybeObject_Tagged(object, SourceLocation::CurrentIfDebug()),
                isolate,
            ));
            this.reference_type_ = heap_object_reference_type::STRONG;
        }
        this
    }

    #[inline]
    pub unsafe fn new_Tagged_MaybeObject_LocalHeap_ptr(object: Tagged_MaybeObject, local_heap: *mut LocalHeap) -> Self {
        let mut this = Self { reference_type_: 0, handle_: MaybeHandle_Object::new() };
        let mut heap_object = Tagged_HeapObject::new();
        if object.base.GetHeapObjectIfWeak(&raw mut heap_object) {
            this.handle_ = MaybeHandle_Object::new_HeapObject(handle_HeapObject_LocalHeap_ptr(heap_object, local_heap));
            this.reference_type_ = heap_object_reference_type::WEAK;
        } else {
            this.handle_ = MaybeHandle_Object::new_Object(handle_Object_LocalHeap_ptr(
                Cast_Object_MaybeObject_Tagged(object, SourceLocation::CurrentIfDebug()),
                local_heap,
            ));
            this.reference_type_ = heap_object_reference_type::STRONG;
        }
        this
    }

    #[inline]
    pub unsafe fn new_Handle_Object(object: Handle_Object) -> Self {
        Self { reference_type_: heap_object_reference_type::STRONG, handle_: MaybeHandle_Object::new_Object(object) }
    }

    #[inline]
    pub unsafe fn new_Tagged_Object_Isolate_ptr(object: Tagged_Object, isolate: *mut Isolate) -> Self {
        Self {
            reference_type_: heap_object_reference_type::STRONG,
            handle_: MaybeHandle_Object::new_Tagged_Object(object, isolate),
        }
    }

    #[inline]
    pub unsafe fn new_Tagged_Object_HeapObjectReferenceType_Isolate_p(
        object: Tagged_Object,
        reference_type: HeapObjectReferenceType,
        isolate: *mut Isolate,
    ) -> Self {
        Self {
            reference_type_: reference_type,
            handle_: MaybeHandle_Object::new_Object(handle_Object(object, isolate)),
        }
    }

    #[inline]
    pub unsafe fn new_Handle_Object_HeapObjectReferenceType(
        object: Handle_Object,
        reference_type: HeapObjectReferenceType,
    ) -> Self {
        Self { reference_type_: reference_type, handle_: MaybeHandle_Object::new_Object(object) }
    }

    #[inline]
    pub unsafe fn Weak(object: Handle_Object) -> Self {
        Self::new_Handle_Object_HeapObjectReferenceType(object, heap_object_reference_type::WEAK)
    }

    #[inline]
    pub unsafe fn Weak_Tagged_Object(object: Tagged_Object, isolate: *mut Isolate) -> Self {
        Self::new_Tagged_Object_HeapObjectReferenceType_Isolate_p(object, heap_object_reference_type::WEAK, isolate)
    }

    #[inline]
    pub unsafe fn op_deref(self) -> Tagged_MaybeObject {
        if self.reference_type_ == heap_object_reference_type::WEAK {
            Tagged_MaybeObject::new_Weak_HeapObject(MakeWeak_HeapObjectReference(Cast_4643(
                self.handle_.ToHandleChecked().op_deref(),
                SourceLocation::CurrentIfDebug(),
            )))
        } else {
            Tagged_MaybeObject::new_Object(self.handle_.ToHandleChecked().op_deref())
        }
    }

    #[inline]
    pub unsafe fn object(self) -> Handle_Object { self.handle_.ToHandleChecked() }
}

#[inline]
pub unsafe fn handle(object: Tagged_MaybeObject, isolate: *mut Isolate) -> MaybeObjectHandle {
    MaybeObjectHandle::new_Tagged_MaybeObject_Isolate_ptr(object, isolate)
}

#[inline]
pub unsafe fn handle_LocalHeap_ptr(object: Tagged_MaybeObject, local_heap: *mut LocalHeap) -> MaybeObjectHandle {
    MaybeObjectHandle::new_Tagged_MaybeObject_LocalHeap_ptr(object, local_heap)
}

#[inline]
pub unsafe fn op_shl_Map(os: *mut ostream, handle: MaybeHandle_Map) -> *mut ostream {
    if handle.base.is_null() {
        return op_shl_char_traits_i8_i8_ptr(os, c"null".as_ptr());
    }
    crate::src::handles::handles::op_shl_Map(os, handle.ToHandleChecked())
}

impl MaybeObjectDirectHandle {
    #[inline]
    pub unsafe fn new_MaybeObject(object: Tagged_MaybeObject, isolate: *mut Isolate) -> Self {
        let mut this = Self { reference_type_: 0, handle_: MaybeDirectHandle_Object::new() };
        let mut heap_object = Tagged_HeapObject::new();
        if object.base.GetHeapObjectIfWeak(&raw mut heap_object) {
            this.handle_ = MaybeDirectHandle_Object::new_HeapObject(direct_handle_HeapObject(heap_object, isolate));
            this.reference_type_ = heap_object_reference_type::WEAK;
        } else {
            this.handle_ = MaybeDirectHandle_Object::new_Object_DirectHandle_Object(direct_handle_Object(
                Cast_Object_MaybeObject_Tagged(object, SourceLocation::CurrentIfDebug()),
                isolate,
            ));
            this.reference_type_ = heap_object_reference_type::STRONG;
        }
        this
    }

    #[inline]
    pub unsafe fn new_Weak_CodeWrapper(object: Tagged_Weak_CodeWrapper, isolate: *mut Isolate) -> Self {
        let mut this = Self { reference_type_: 0, handle_: MaybeDirectHandle_Object::new() };
        this.handle_ = MaybeDirectHandle_Object::new_CodeWrapper(
            direct_handle_CodeWrapper_Tagged_CodeWrapper_Isolate_ptr_140(MakeStrong_Weak_CodeWrapper(object), isolate),
        );
        this.reference_type_ = heap_object_reference_type::WEAK;
        this
    }

    #[inline]
    pub unsafe fn new_Tagged_Object(
        object: Tagged_Object,
        reference_type: HeapObjectReferenceType,
        isolate: *mut Isolate,
    ) -> Self {
        Self { reference_type_: reference_type, handle_: MaybeDirectHandle_Object::new_Tagged_Object(object, isolate) }
    }

    #[inline]
    pub unsafe fn new_MaybeObjectHandle(object: MaybeObjectHandle) -> Self {
        Self {
            reference_type_: object.reference_type_,
            handle_: MaybeDirectHandle_Object::new_Object_MaybeHandle_Object(object.handle_),
        }
    }

    #[inline]
    pub unsafe fn Weak_Tagged_Object(object: Tagged_Object, isolate: *mut Isolate) -> Self {
        Self::new_Tagged_Object(object, heap_object_reference_type::WEAK, isolate)
    }

    #[inline]
    pub unsafe fn is_identical_to(self, other: *const Self) -> bool {
        let mut this_handle = DirectHandle_Object::new();
        let mut other_handle = DirectHandle_Object::new();
        self.reference_type_ == (*other).reference_type_
            && self.handle_.ToHandle_Object(&raw mut this_handle)
                == (*other).handle_.ToHandle_Object(&raw mut other_handle)
            && this_handle.is_identical_to_Object_DirectHandle_Object(other_handle)
    }

    #[inline]
    pub unsafe fn op_deref(self) -> Tagged_MaybeObject {
        if self.reference_type_ == heap_object_reference_type::WEAK {
            Tagged_MaybeObject::new_Weak_HeapObject(MakeWeak_HeapObjectReference(Cast_4643(
                self.handle_.ToHandleChecked().op_deref(),
                SourceLocation::CurrentIfDebug(),
            )))
        } else {
            Tagged_MaybeObject::new_Object(self.handle_.ToHandleChecked().op_deref())
        }
    }
}

#[inline(always)]
pub unsafe fn indirect_handle_String_(
    maybe_handle: MaybeDirectHandle_String_,
    isolate: *mut Isolate,
) -> MaybeHandle_String_ {
    maybe_handle.handle_
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullMaybeHandleType {
    pub _empty: u8,
}

pub const kNullMaybeHandle: NullMaybeHandleType = NullMaybeHandleType { _empty: 0 };

pub static kNullMaybeHandle_: rt::Const<NullMaybeHandleType> = rt::Const::new(kNullMaybeHandle);

// ----------------------------------------------------------------------------
// A Handle can be converted into a MaybeHandle. Converting a MaybeHandle
// into a Handle requires checking that it does not point to nullptr. This
// ensures nullptr checks before use.
//
// Also note that MaybeHandles do not provide default equality comparison or
// hashing operators on purpose. Such operators would be misleading, because
// intended semantics is ambiguous between handle location and object identity.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_AllocationSite {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_ArrayList {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_BigInt {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_BreakPoint {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_BytecodeArray {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_Cell {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_Code {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_CompilationCacheTable {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_Context {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_CoverageInfo {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_DeoptimizationData {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_EphemeronHashTable {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_FeedbackCell {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_FieldType {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_FixedArray {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_FixedArrayBase {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_ForInEnumeratorHolder {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_GlobalDictionary {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_HeapObject {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_InstructionStream {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_InternalizedString {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_JSArray {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_JSArrayBuffer {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_JSArrayBufferView {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_JSBoundFunction {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_JSCollator {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_JSDate {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_JSDateTimeFormat {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_JSDisplayNames {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_JSDurationFormat {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_JSFinalizationRegistry {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_JSFunction {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_JSGeneratorObject {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_JSGlobalProxy {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_JSListFormat {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_JSLocale {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_JSMap {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_JSNumberFormat {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_JSObject {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_JSPluralRules {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_JSPrimitiveWrapper {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_JSPromise {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_JSProxy {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_JSRawJson {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_JSReceiver {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_JSRegExp {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_JSRelativeTimeFormat {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_JSSegmentDataObject {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_JSSegmentIterator {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_JSSegmenter {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_JSSegments {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_JSSet {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_JSTemporalDuration {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_JSTemporalInstant {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_JSTemporalPlainDate {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_JSTemporalPlainDateTime {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_JSTemporalPlainMonthDay {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_JSTemporalPlainTime {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_JSTemporalPlainYearMonth {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_JSTemporalZonedDateTime {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_JSTypedArray {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_JSV8BreakIterator {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_Map {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_MutableBigInt {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_Name {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_NameDictionary {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_NameToIndexHashTable {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_NativeContext {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_NumberDictionary {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_Object {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_ObjectHashSet {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_ObjectHashTable {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_ObjectTwoHashTable {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_Oddball {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_OrderedHashMap {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_OrderedHashSet {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_OrderedNameDictionary {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_PrimitiveHeapObject {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_RegExpData {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_RegisteredSymbolTable {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_ScopeInfo {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_Script {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_SeqOneByteString {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_SeqString {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_SeqTwoByteString {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_SharedFunctionInfo {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_SimpleNameDictionary {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_SimpleNumberDictionary {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_SmallOrderedHashMap {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_SmallOrderedHashSet {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_SmallOrderedNameDictionary {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_Smi {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_SourceTextModule {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_String_ {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_StringSet {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_TrustedByteArray {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_UncompiledData {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_Union_ByteArray_FixedArray {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_3b26 {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_JSPrototype {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_f728 {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_Union_Smi_Cell {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_JSAny {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_Numeric {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_Number {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_0424 {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_WasmGlobalObject {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_WasmInstanceObject {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_WasmMemoryObject {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_WasmModuleObject {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_WasmSuspenderObject {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_WasmTagObject {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_WasmTrustedInstanceData {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_WeakFixedArray {
    pub base: HandleBase,
}

impl MaybeHandle_AllocationSite {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_ArrayList {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_BigInt {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_BreakPoint {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_BytecodeArray {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_Cell {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_Code {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_CompilationCacheTable {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_Context {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_CoverageInfo {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_DeoptimizationData {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_EphemeronHashTable {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_FeedbackCell {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_FieldType {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_FixedArray {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_FixedArrayBase {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_ForInEnumeratorHolder {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_GlobalDictionary {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_HeapObject {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_InstructionStream {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_InternalizedString {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_JSArray {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_JSArrayBuffer {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_JSArrayBufferView {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_JSBoundFunction {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_JSCollator {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_JSDate {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_JSDateTimeFormat {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_JSDisplayNames {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_JSDurationFormat {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_JSFinalizationRegistry {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_JSFunction {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_JSGeneratorObject {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_JSGlobalProxy {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_JSListFormat {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_JSLocale {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_JSMap {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_JSNumberFormat {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_JSObject {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_JSPluralRules {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_JSPrimitiveWrapper {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_JSPromise {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_JSProxy {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_JSRawJson {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_JSReceiver {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_JSRegExp {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_JSRelativeTimeFormat {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_JSSegmentDataObject {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_JSSegmenter {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_JSSet {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_JSTemporalDuration {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_JSTemporalInstant {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_JSTemporalPlainDate {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_JSTemporalPlainDateTime {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_JSTemporalPlainMonthDay {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_JSTemporalPlainTime {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_JSTemporalPlainYearMonth {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_JSTemporalZonedDateTime {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_JSTypedArray {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_JSV8BreakIterator {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_Map {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_MutableBigInt {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_Name {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_NameDictionary {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_NameToIndexHashTable {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_NativeContext {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_NumberDictionary {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_Object {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_ObjectHashSet {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_ObjectHashTable {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_ObjectTwoHashTable {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_Oddball {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_OrderedHashMap {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_OrderedHashSet {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_OrderedNameDictionary {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_RegExpData {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_RegisteredSymbolTable {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_ScopeInfo {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_Script {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_SeqOneByteString {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_SeqString {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_SeqTwoByteString {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_SharedFunctionInfo {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_SimpleNameDictionary {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_SimpleNumberDictionary {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_SmallOrderedHashMap {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_SmallOrderedHashSet {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_SmallOrderedNameDictionary {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_Smi {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_SourceTextModule {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_String_ {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_StringSet {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_TrustedByteArray {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_UncompiledData {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_Union_ByteArray_FixedArray {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_3b26 {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_JSPrototype {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_f728 {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_Union_Smi_Cell {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_JSAny {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_Numeric {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_Number {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_0424 {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_WasmInstanceObject {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_WasmMemoryObject {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_WasmModuleObject {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_WasmSuspenderObject {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_WasmTagObject {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_WeakFixedArray {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_BigInt {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self::new() }
}

impl MaybeHandle_FixedArray {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self::new() }
}

impl MaybeHandle_GlobalDictionary {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self::new() }
}

impl MaybeHandle_JSCollator {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self::new() }
}

impl MaybeHandle_JSFunction {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self::new() }
}

impl MaybeHandle_JSObject {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self::new() }
}

impl MaybeHandle_JSPromise {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self::new() }
}

impl MaybeHandle_JSReceiver {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self::new() }
}

impl MaybeHandle_Map {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self::new() }
}

impl MaybeHandle_MutableBigInt {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self::new() }
}

impl MaybeHandle_Name {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self::new() }
}

impl MaybeHandle_NameDictionary {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self::new() }
}

impl MaybeHandle_Object {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self::new() }
}

impl MaybeHandle_OrderedHashMap {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self::new() }
}

impl MaybeHandle_OrderedHashSet {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self::new() }
}

impl MaybeHandle_OrderedNameDictionary {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self::new() }
}

impl MaybeHandle_SeqOneByteString {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self::new() }
}

impl MaybeHandle_SeqTwoByteString {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self::new() }
}

impl MaybeHandle_String_ {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self::new() }
}

impl MaybeHandle_JSAny {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self::new() }
}

impl MaybeHandle_Numeric {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self::new() }
}

impl MaybeHandle_Number {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self::new() }
}

impl MaybeHandle_BytecodeArray {
    #[inline(always)]
    pub unsafe fn new_NullMaybeHandleType(p1: NullMaybeHandleType) -> Self { Self::new() }
}

impl MaybeHandle_Cell {
    #[inline(always)]
    pub unsafe fn new_NullMaybeHandleType(p1: NullMaybeHandleType) -> Self { Self::new() }
}

impl MaybeHandle_Code {
    #[inline(always)]
    pub unsafe fn new_NullMaybeHandleType(p1: NullMaybeHandleType) -> Self { Self::new() }
}

impl MaybeHandle_CompilationCacheTable {
    #[inline(always)]
    pub unsafe fn new_NullMaybeHandleType(p1: NullMaybeHandleType) -> Self { Self::new() }
}

impl MaybeHandle_CoverageInfo {
    #[inline(always)]
    pub unsafe fn new_NullMaybeHandleType(p1: NullMaybeHandleType) -> Self { Self::new() }
}

impl MaybeHandle_EphemeronHashTable {
    #[inline(always)]
    pub unsafe fn new_NullMaybeHandleType(p1: NullMaybeHandleType) -> Self { Self::new() }
}

impl MaybeHandle_FixedArray {
    #[inline(always)]
    pub unsafe fn new_NullMaybeHandleType(p1: NullMaybeHandleType) -> Self { Self::new() }
}

impl MaybeHandle_GlobalDictionary {
    #[inline(always)]
    pub unsafe fn new_NullMaybeHandleType(p1: NullMaybeHandleType) -> Self { Self::new() }
}

impl MaybeHandle_NameDictionary {
    #[inline(always)]
    pub unsafe fn new_NullMaybeHandleType(p1: NullMaybeHandleType) -> Self { Self::new() }
}

impl MaybeHandle_NameToIndexHashTable {
    #[inline(always)]
    pub unsafe fn new_NullMaybeHandleType(p1: NullMaybeHandleType) -> Self { Self::new() }
}

impl MaybeHandle_NumberDictionary {
    #[inline(always)]
    pub unsafe fn new_NullMaybeHandleType(p1: NullMaybeHandleType) -> Self { Self::new() }
}

impl MaybeHandle_Object {
    #[inline(always)]
    pub unsafe fn new_NullMaybeHandleType(p1: NullMaybeHandleType) -> Self { Self::new() }
}

impl MaybeHandle_ObjectHashSet {
    #[inline(always)]
    pub unsafe fn new_NullMaybeHandleType(p1: NullMaybeHandleType) -> Self { Self::new() }
}

impl MaybeHandle_ObjectHashTable {
    #[inline(always)]
    pub unsafe fn new_NullMaybeHandleType(p1: NullMaybeHandleType) -> Self { Self::new() }
}

impl MaybeHandle_ObjectTwoHashTable {
    #[inline(always)]
    pub unsafe fn new_NullMaybeHandleType(p1: NullMaybeHandleType) -> Self { Self::new() }
}

impl MaybeHandle_RegisteredSymbolTable {
    #[inline(always)]
    pub unsafe fn new_NullMaybeHandleType(p1: NullMaybeHandleType) -> Self { Self::new() }
}

impl MaybeHandle_SharedFunctionInfo {
    #[inline(always)]
    pub unsafe fn new_NullMaybeHandleType(p1: NullMaybeHandleType) -> Self { Self::new() }
}

impl MaybeHandle_SimpleNameDictionary {
    #[inline(always)]
    pub unsafe fn new_NullMaybeHandleType(p1: NullMaybeHandleType) -> Self { Self::new() }
}

impl MaybeHandle_SimpleNumberDictionary {
    #[inline(always)]
    pub unsafe fn new_NullMaybeHandleType(p1: NullMaybeHandleType) -> Self { Self::new() }
}

impl MaybeHandle_StringSet {
    #[inline(always)]
    pub unsafe fn new_NullMaybeHandleType(p1: NullMaybeHandleType) -> Self { Self::new() }
}

impl MaybeHandle_JSAny {
    #[inline(always)]
    pub unsafe fn new_NullMaybeHandleType(p1: NullMaybeHandleType) -> Self { Self::new() }
}

impl MaybeHandle_0424 {
    #[inline(always)]
    pub unsafe fn new_NullMaybeHandleType(p1: NullMaybeHandleType) -> Self { Self::new() }
}

impl MaybeHandle_AllocationSite {
    // Constructor for handling automatic up casting from Handle.
    // Ex. Handle<JSArray> can be passed when MaybeHandle<Object> is expected.
    #[inline(always)]
    pub unsafe fn new_AllocationSite(handle: Handle_AllocationSite) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_ArrayList {
    #[inline(always)]
    pub unsafe fn new_ArrayList(handle: Handle_ArrayList) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_BigInt {
    #[inline(always)]
    pub unsafe fn new_BigInt(handle: Handle_BigInt) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_BreakPoint {
    #[inline(always)]
    pub unsafe fn new_BreakPoint(handle: Handle_BreakPoint) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_BytecodeArray {
    #[inline(always)]
    pub unsafe fn new_BytecodeArray(handle: Handle_BytecodeArray) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_Cell {
    #[inline(always)]
    pub unsafe fn new_Cell(handle: Handle_Cell) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_Code {
    #[inline(always)]
    pub unsafe fn new_Code(handle: Handle_Code) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_CompilationCacheTable {
    #[inline(always)]
    pub unsafe fn new_CompilationCacheTable(handle: Handle_CompilationCacheTable) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_Context {
    #[inline(always)]
    pub unsafe fn new_Context(handle: Handle_Context) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_CoverageInfo {
    #[inline(always)]
    pub unsafe fn new_CoverageInfo(handle: Handle_CoverageInfo) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_DeoptimizationData {
    #[inline(always)]
    pub unsafe fn new_DeoptimizationData(handle: Handle_DeoptimizationData) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_EphemeronHashTable {
    #[inline(always)]
    pub unsafe fn new_EphemeronHashTable(handle: Handle_EphemeronHashTable) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_FeedbackCell {
    #[inline(always)]
    pub unsafe fn new_FeedbackCell(handle: Handle_FeedbackCell) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_FieldType {
    #[inline(always)]
    pub unsafe fn new_FieldType(handle: Handle_FieldType) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_FixedArray {
    #[inline(always)]
    pub unsafe fn new_FixedArray(handle: Handle_FixedArray) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_FixedArrayBase {
    #[inline(always)]
    pub unsafe fn new_FixedArray(handle: Handle_FixedArray) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_FixedArrayBase(handle: Handle_FixedArrayBase) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_ForInEnumeratorHolder {
    #[inline(always)]
    pub unsafe fn new_ForInEnumeratorHolder(handle: Handle_ForInEnumeratorHolder) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_GlobalDictionary {
    #[inline(always)]
    pub unsafe fn new_GlobalDictionary(handle: Handle_GlobalDictionary) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_HeapObject {
    #[inline(always)]
    pub unsafe fn new_BytecodeArray(handle: Handle_BytecodeArray) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_FixedArray(handle: Handle_FixedArray) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_ForInEnumeratorHolder(handle: Handle_ForInEnumeratorHolder) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_FunctionTemplateInfo(handle: Handle_FunctionTemplateInfo) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_HeapObject(handle: Handle_HeapObject) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_Map(handle: Handle_Map) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_SmallOrderedHashMap(handle: Handle_SmallOrderedHashMap) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_SmallOrderedHashSet(handle: Handle_SmallOrderedHashSet) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_SmallOrderedNameDictionary(handle: Handle_SmallOrderedNameDictionary) -> Self {
        Self { base: handle.base }
    }

    #[inline(always)]
    pub unsafe fn new_WasmCapiFunctionData(handle: Handle_WasmCapiFunctionData) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_WasmExportedFunctionData(handle: Handle_WasmExportedFunctionData) -> Self {
        Self { base: handle.base }
    }

    #[inline(always)]
    pub unsafe fn new_WasmResumeData(handle: Handle_WasmResumeData) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_InstructionStream {
    #[inline(always)]
    pub unsafe fn new_InstructionStream(handle: Handle_InstructionStream) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_InternalizedString {
    #[inline(always)]
    pub unsafe fn new_InternalizedString(handle: Handle_InternalizedString) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_JSArray {
    #[inline(always)]
    pub unsafe fn new_JSArray(handle: Handle_JSArray) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_JSArrayBuffer {
    #[inline(always)]
    pub unsafe fn new_JSArrayBuffer(handle: Handle_JSArrayBuffer) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_JSArrayBufferView {
    #[inline(always)]
    pub unsafe fn new_JSDataViewOrRabGsabDataView(handle: Handle_JSDataViewOrRabGsabDataView) -> Self {
        Self { base: handle.base }
    }

    #[inline(always)]
    pub unsafe fn new_JSTypedArray(handle: Handle_JSTypedArray) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_JSBoundFunction {
    #[inline(always)]
    pub unsafe fn new_JSBoundFunction(handle: Handle_JSBoundFunction) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_JSCollator {
    #[inline(always)]
    pub unsafe fn new_JSCollator(handle: Handle_JSCollator) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_JSDate {
    #[inline(always)]
    pub unsafe fn new_JSDate(handle: Handle_JSDate) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_JSDateTimeFormat {
    #[inline(always)]
    pub unsafe fn new_JSDateTimeFormat(handle: Handle_JSDateTimeFormat) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_JSDisplayNames {
    #[inline(always)]
    pub unsafe fn new_JSDisplayNames(handle: Handle_JSDisplayNames) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_JSDurationFormat {
    #[inline(always)]
    pub unsafe fn new_JSDurationFormat(handle: Handle_JSDurationFormat) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_JSFinalizationRegistry {
    #[inline(always)]
    pub unsafe fn new_JSFinalizationRegistry(handle: Handle_JSFinalizationRegistry) -> Self {
        Self { base: handle.base }
    }
}

impl MaybeHandle_JSFunction {
    #[inline(always)]
    pub unsafe fn new_JSFunction(handle: Handle_JSFunction) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_JSGeneratorObject {
    #[inline(always)]
    pub unsafe fn new_JSGeneratorObject(handle: Handle_JSGeneratorObject) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_JSGlobalProxy {
    #[inline(always)]
    pub unsafe fn new_JSGlobalProxy(handle: Handle_JSGlobalProxy) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_JSListFormat {
    #[inline(always)]
    pub unsafe fn new_JSListFormat(handle: Handle_JSListFormat) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_JSLocale {
    #[inline(always)]
    pub unsafe fn new_JSLocale(handle: Handle_JSLocale) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_JSMap {
    #[inline(always)]
    pub unsafe fn new_JSMap(handle: Handle_JSMap) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_JSNumberFormat {
    #[inline(always)]
    pub unsafe fn new_JSNumberFormat(handle: Handle_JSNumberFormat) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_JSObject {
    #[inline(always)]
    pub unsafe fn new_JSObject(handle: Handle_JSObject) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_JSPluralRules {
    #[inline(always)]
    pub unsafe fn new_JSPluralRules(handle: Handle_JSPluralRules) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_JSPrimitiveWrapper {
    #[inline(always)]
    pub unsafe fn new_JSPrimitiveWrapper(handle: Handle_JSPrimitiveWrapper) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_JSPromise {
    #[inline(always)]
    pub unsafe fn new_JSPromise(handle: Handle_JSPromise) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_JSProxy {
    #[inline(always)]
    pub unsafe fn new_JSProxy(handle: Handle_JSProxy) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_JSRawJson {
    #[inline(always)]
    pub unsafe fn new_JSRawJson(handle: Handle_JSRawJson) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_JSReceiver {
    #[inline(always)]
    pub unsafe fn new_JSGlobalProxy(handle: Handle_JSGlobalProxy) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_JSIteratorResult(handle: Handle_JSIteratorResult) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_JSObject(handle: Handle_JSObject) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_JSReceiver(handle: Handle_JSReceiver) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_JSRegExp {
    #[inline(always)]
    pub unsafe fn new_JSRegExp(handle: Handle_JSRegExp) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_JSRelativeTimeFormat {
    #[inline(always)]
    pub unsafe fn new_JSRelativeTimeFormat(handle: Handle_JSRelativeTimeFormat) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_JSSegmentDataObject {
    #[inline(always)]
    pub unsafe fn new_JSSegmentDataObject(handle: Handle_JSSegmentDataObject) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_JSSegmentIterator {
    #[inline(always)]
    pub unsafe fn new_JSSegmentIterator(handle: Handle_JSSegmentIterator) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_JSSegmenter {
    #[inline(always)]
    pub unsafe fn new_JSSegmenter(handle: Handle_JSSegmenter) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_JSSegments {
    #[inline(always)]
    pub unsafe fn new_JSSegments(handle: Handle_JSSegments) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_JSSet {
    #[inline(always)]
    pub unsafe fn new_JSSet(handle: Handle_JSSet) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_JSTemporalDuration {
    #[inline(always)]
    pub unsafe fn new_JSTemporalDuration(handle: Handle_JSTemporalDuration) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_JSTemporalInstant {
    #[inline(always)]
    pub unsafe fn new_JSTemporalInstant(handle: Handle_JSTemporalInstant) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_JSTemporalPlainDate {
    #[inline(always)]
    pub unsafe fn new_JSTemporalPlainDate(handle: Handle_JSTemporalPlainDate) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_JSTemporalPlainDateTime {
    #[inline(always)]
    pub unsafe fn new_JSTemporalPlainDateTime(handle: Handle_JSTemporalPlainDateTime) -> Self {
        Self { base: handle.base }
    }
}

impl MaybeHandle_JSTemporalPlainMonthDay {
    #[inline(always)]
    pub unsafe fn new_JSTemporalPlainMonthDay(handle: Handle_JSTemporalPlainMonthDay) -> Self {
        Self { base: handle.base }
    }
}

impl MaybeHandle_JSTemporalPlainTime {
    #[inline(always)]
    pub unsafe fn new_JSTemporalPlainTime(handle: Handle_JSTemporalPlainTime) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_JSTemporalPlainYearMonth {
    #[inline(always)]
    pub unsafe fn new_JSTemporalPlainYearMonth(handle: Handle_JSTemporalPlainYearMonth) -> Self {
        Self { base: handle.base }
    }
}

impl MaybeHandle_JSTemporalZonedDateTime {
    #[inline(always)]
    pub unsafe fn new_JSTemporalZonedDateTime(handle: Handle_JSTemporalZonedDateTime) -> Self {
        Self { base: handle.base }
    }
}

impl MaybeHandle_JSTypedArray {
    #[inline(always)]
    pub unsafe fn new_JSTypedArray(handle: Handle_JSTypedArray) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_JSV8BreakIterator {
    #[inline(always)]
    pub unsafe fn new_JSV8BreakIterator(handle: Handle_JSV8BreakIterator) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_Map {
    #[inline(always)]
    pub unsafe fn new_Map(handle: Handle_Map) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_MutableBigInt {
    #[inline(always)]
    pub unsafe fn new_MutableBigInt(handle: Handle_MutableBigInt) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_Name {
    #[inline(always)]
    pub unsafe fn new_InternalizedString(handle: Handle_InternalizedString) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_Name(handle: Handle_Name) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_String_(handle: Handle_String_) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_Symbol(handle: Handle_Symbol) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_NameDictionary {
    #[inline(always)]
    pub unsafe fn new_NameDictionary(handle: Handle_NameDictionary) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_NameToIndexHashTable {
    #[inline(always)]
    pub unsafe fn new_NameToIndexHashTable(handle: Handle_NameToIndexHashTable) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_NativeContext {
    #[inline(always)]
    pub unsafe fn new_NativeContext(handle: Handle_NativeContext) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_NumberDictionary {
    #[inline(always)]
    pub unsafe fn new_NumberDictionary(handle: Handle_NumberDictionary) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_Object {
    #[inline(always)]
    pub unsafe fn new_AccessorPair(handle: Handle_AccessorPair) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_Boolean(handle: Handle_Boolean) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_CodeWrapper(handle: Handle_CodeWrapper) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_False(handle: Handle_False) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_FixedArray(handle: Handle_FixedArray) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_HeapNumber(handle: Handle_HeapNumber) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_HeapObject(handle: Handle_HeapObject) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_InternalizedString(handle: Handle_InternalizedString) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_JSArray(handle: Handle_JSArray) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_JSFunction(handle: Handle_JSFunction) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_JSObject(handle: Handle_JSObject) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_JSReceiver(handle: Handle_JSReceiver) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_JSRegExp(handle: Handle_JSRegExp) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_JSTypedArray(handle: Handle_JSTypedArray) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_JSWrappedFunction(handle: Handle_JSWrappedFunction) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_Name(handle: Handle_Name) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_Null(handle: Handle_Null) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_Object(handle: Handle_Object) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_RegExpMatchInfo(handle: Handle_RegExpMatchInfo) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_SeqOneByteString(handle: Handle_SeqOneByteString) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_SeqTwoByteString(handle: Handle_SeqTwoByteString) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_Smi(handle: Handle_Smi) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_String_(handle: Handle_String_) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_True(handle: Handle_True) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_Undefined(handle: Handle_Undefined) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_JSPrototype(handle: Handle_JSPrototype) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_JSAny(handle: Handle_JSAny) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_Number(handle: Handle_Number) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_WasmCustomMap(handle: Handle_WasmCustomMap) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_WasmFuncRef(handle: Handle_WasmFuncRef) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_ObjectHashSet {
    #[inline(always)]
    pub unsafe fn new_ObjectHashSet(handle: Handle_ObjectHashSet) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_ObjectHashTable {
    #[inline(always)]
    pub unsafe fn new_ObjectHashTable(handle: Handle_ObjectHashTable) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_ObjectTwoHashTable {
    #[inline(always)]
    pub unsafe fn new_ObjectTwoHashTable(handle: Handle_ObjectTwoHashTable) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_Oddball {
    #[inline(always)]
    pub unsafe fn new_Boolean(handle: Handle_Boolean) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_OrderedHashMap {
    #[inline(always)]
    pub unsafe fn new_OrderedHashMap(handle: Handle_OrderedHashMap) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_OrderedHashSet {
    #[inline(always)]
    pub unsafe fn new_OrderedHashSet(handle: Handle_OrderedHashSet) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_OrderedNameDictionary {
    #[inline(always)]
    pub unsafe fn new_OrderedNameDictionary(handle: Handle_OrderedNameDictionary) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_PrimitiveHeapObject {
    #[inline(always)]
    pub unsafe fn new_String_(handle: Handle_String_) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_Undefined(handle: Handle_Undefined) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_RegExpData {
    #[inline(always)]
    pub unsafe fn new_RegExpData(handle: Handle_RegExpData) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_RegisteredSymbolTable {
    #[inline(always)]
    pub unsafe fn new_RegisteredSymbolTable(handle: Handle_RegisteredSymbolTable) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_ScopeInfo {
    #[inline(always)]
    pub unsafe fn new_ScopeInfo(handle: Handle_ScopeInfo) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_Script {
    #[inline(always)]
    pub unsafe fn new_Script(handle: Handle_Script) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_SeqOneByteString {
    #[inline(always)]
    pub unsafe fn new_SeqOneByteString(handle: Handle_SeqOneByteString) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_SeqTwoByteString {
    #[inline(always)]
    pub unsafe fn new_SeqTwoByteString(handle: Handle_SeqTwoByteString) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_SharedFunctionInfo {
    #[inline(always)]
    pub unsafe fn new_SharedFunctionInfo(handle: Handle_SharedFunctionInfo) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_SimpleNameDictionary {
    #[inline(always)]
    pub unsafe fn new_SimpleNameDictionary(handle: Handle_SimpleNameDictionary) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_SimpleNumberDictionary {
    #[inline(always)]
    pub unsafe fn new_SimpleNumberDictionary(handle: Handle_SimpleNumberDictionary) -> Self {
        Self { base: handle.base }
    }
}

impl MaybeHandle_SmallOrderedHashMap {
    #[inline(always)]
    pub unsafe fn new_SmallOrderedHashMap(handle: Handle_SmallOrderedHashMap) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_SmallOrderedHashSet {
    #[inline(always)]
    pub unsafe fn new_SmallOrderedHashSet(handle: Handle_SmallOrderedHashSet) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_SmallOrderedNameDictionary {
    #[inline(always)]
    pub unsafe fn new_SmallOrderedNameDictionary(handle: Handle_SmallOrderedNameDictionary) -> Self {
        Self { base: handle.base }
    }
}

impl MaybeHandle_Smi {
    #[inline(always)]
    pub unsafe fn new_Smi(handle: Handle_Smi) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_SourceTextModule {
    #[inline(always)]
    pub unsafe fn new_SourceTextModule(handle: Handle_SourceTextModule) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_String_ {
    #[inline(always)]
    pub unsafe fn new_ExternalTwoByteString(handle: Handle_ExternalTwoByteString) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_InternalizedString(handle: Handle_InternalizedString) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_SeqOneByteString(handle: Handle_SeqOneByteString) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_SeqTwoByteString(handle: Handle_SeqTwoByteString) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_String_(handle: Handle_String_) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_StringSet {
    #[inline(always)]
    pub unsafe fn new_StringSet(handle: Handle_StringSet) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_TrustedByteArray {
    #[inline(always)]
    pub unsafe fn new_TrustedByteArray(handle: Handle_TrustedByteArray) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_UncompiledData {
    #[inline(always)]
    pub unsafe fn new_4c30(handle: Handle_ec73) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_Union_ByteArray_FixedArray {
    #[inline(always)]
    pub unsafe fn new_Union_ByteArray_FixedArray(handle: Handle_Union_ByteArray_FixedArray) -> Self {
        Self { base: handle.base }
    }
}

impl MaybeHandle_3b26 {
    #[inline(always)]
    pub unsafe fn new_a47d(handle: Handle_30dd) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_JSPrototype {
    #[inline(always)]
    pub unsafe fn new_JSPrototype(handle: Handle_JSPrototype) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_f728 {
    #[inline(always)]
    pub unsafe fn new_Null(handle: Handle_Null) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_Union_Smi_Cell {
    #[inline(always)]
    pub unsafe fn new_Union_Smi_Cell(handle: Handle_Union_Smi_Cell) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_JSAny {
    #[inline(always)]
    pub unsafe fn new_InternalizedString(handle: Handle_InternalizedString) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_Undefined(handle: Handle_Undefined) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_JSAny(handle: Handle_JSAny) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_Numeric {
    #[inline(always)]
    pub unsafe fn new_BigInt(handle: Handle_BigInt) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_Number(handle: Handle_Number) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_Number {
    #[inline(always)]
    pub unsafe fn new_Smi(handle: Handle_Smi) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_Number(handle: Handle_Number) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_0424 {
    #[inline(always)]
    pub unsafe fn new_5266(handle: Handle_82b7) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_144a(handle: Handle_4195) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_WasmGlobalObject {
    #[inline(always)]
    pub unsafe fn new_WasmGlobalObject(handle: Handle_WasmGlobalObject) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_WasmInstanceObject {
    #[inline(always)]
    pub unsafe fn new_WasmInstanceObject(handle: Handle_WasmInstanceObject) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_WasmMemoryObject {
    #[inline(always)]
    pub unsafe fn new_WasmMemoryObject(handle: Handle_WasmMemoryObject) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_WasmModuleObject {
    #[inline(always)]
    pub unsafe fn new_WasmModuleObject(handle: Handle_WasmModuleObject) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_WasmSuspenderObject {
    #[inline(always)]
    pub unsafe fn new_WasmSuspenderObject(handle: Handle_WasmSuspenderObject) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_WasmTagObject {
    #[inline(always)]
    pub unsafe fn new_WasmTagObject(handle: Handle_WasmTagObject) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_WasmTrustedInstanceData {
    #[inline(always)]
    pub unsafe fn new_WasmTrustedInstanceData(handle: Handle_WasmTrustedInstanceData) -> Self {
        Self { base: handle.base }
    }
}

impl MaybeHandle_WeakFixedArray {
    #[inline(always)]
    pub unsafe fn new_WeakFixedArray(handle: Handle_WeakFixedArray) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_HeapObject {
    // Constructor for handling automatic up casting.
    // Ex. MaybeHandle<JSArray> can be passed when MaybeHandle<Object> is
    // expected.
    #[inline(always)]
    pub unsafe fn new_OrderedHashMap(maybe_handle: MaybeHandle_OrderedHashMap) -> Self {
        Self { base: maybe_handle.base }
    }

    #[inline(always)]
    pub unsafe fn new_OrderedHashSet(maybe_handle: MaybeHandle_OrderedHashSet) -> Self {
        Self { base: maybe_handle.base }
    }

    #[inline(always)]
    pub unsafe fn new_OrderedNameDictionary(maybe_handle: MaybeHandle_OrderedNameDictionary) -> Self {
        Self { base: maybe_handle.base }
    }
}

impl MaybeHandle_JSObject {
    #[inline(always)]
    pub unsafe fn new_JSArray(maybe_handle: MaybeHandle_JSArray) -> Self { Self { base: maybe_handle.base } }
}

impl MaybeHandle_Name {
    #[inline(always)]
    pub unsafe fn new_String__MaybeHandle_String_(maybe_handle: MaybeHandle_String_) -> Self {
        Self { base: maybe_handle.base }
    }
}

impl MaybeHandle_Object {
    #[inline(always)]
    pub unsafe fn new_BigInt(maybe_handle: MaybeHandle_BigInt) -> Self { Self { base: maybe_handle.base } }

    #[inline(always)]
    pub unsafe fn new_HeapObject_MaybeHandle_HeapObject(maybe_handle: MaybeHandle_HeapObject) -> Self {
        Self { base: maybe_handle.base }
    }

    #[inline(always)]
    pub unsafe fn new_JSArray_MaybeHandle_JSArray(maybe_handle: MaybeHandle_JSArray) -> Self {
        Self { base: maybe_handle.base }
    }

    #[inline(always)]
    pub unsafe fn new_JSArrayBuffer(maybe_handle: MaybeHandle_JSArrayBuffer) -> Self {
        Self { base: maybe_handle.base }
    }

    #[inline(always)]
    pub unsafe fn new_JSArrayBufferView(maybe_handle: MaybeHandle_JSArrayBufferView) -> Self {
        Self { base: maybe_handle.base }
    }

    #[inline(always)]
    pub unsafe fn new_JSDate(maybe_handle: MaybeHandle_JSDate) -> Self { Self { base: maybe_handle.base } }

    #[inline(always)]
    pub unsafe fn new_JSFunction_MaybeHandle_JSFunction(maybe_handle: MaybeHandle_JSFunction) -> Self {
        Self { base: maybe_handle.base }
    }

    #[inline(always)]
    pub unsafe fn new_JSMap(maybe_handle: MaybeHandle_JSMap) -> Self { Self { base: maybe_handle.base } }

    #[inline(always)]
    pub unsafe fn new_JSObject_MaybeHandle_JSObject(maybe_handle: MaybeHandle_JSObject) -> Self {
        Self { base: maybe_handle.base }
    }

    #[inline(always)]
    pub unsafe fn new_JSPrimitiveWrapper(maybe_handle: MaybeHandle_JSPrimitiveWrapper) -> Self {
        Self { base: maybe_handle.base }
    }

    #[inline(always)]
    pub unsafe fn new_JSReceiver_MaybeHandle_JSReceiver(maybe_handle: MaybeHandle_JSReceiver) -> Self {
        Self { base: maybe_handle.base }
    }

    #[inline(always)]
    pub unsafe fn new_JSRegExp_MaybeHandle_JSRegExp(maybe_handle: MaybeHandle_JSRegExp) -> Self {
        Self { base: maybe_handle.base }
    }

    #[inline(always)]
    pub unsafe fn new_JSSegmentDataObject(maybe_handle: MaybeHandle_JSSegmentDataObject) -> Self {
        Self { base: maybe_handle.base }
    }

    #[inline(always)]
    pub unsafe fn new_JSSet(maybe_handle: MaybeHandle_JSSet) -> Self { Self { base: maybe_handle.base } }

    #[inline(always)]
    pub unsafe fn new_String__MaybeHandle_String_(maybe_handle: MaybeHandle_String_) -> Self {
        Self { base: maybe_handle.base }
    }

    #[inline(always)]
    pub unsafe fn new_JSAny_MaybeHandle_JSAny(maybe_handle: MaybeHandle_JSAny) -> Self {
        Self { base: maybe_handle.base }
    }

    #[inline(always)]
    pub unsafe fn new_Numeric(maybe_handle: MaybeHandle_Numeric) -> Self { Self { base: maybe_handle.base } }

    #[inline(always)]
    pub unsafe fn new_Number_MaybeHandle_Number(maybe_handle: MaybeHandle_Number) -> Self {
        Self { base: maybe_handle.base }
    }

    #[inline(always)]
    pub unsafe fn new_WasmMemoryObject(maybe_handle: MaybeHandle_WasmMemoryObject) -> Self {
        Self { base: maybe_handle.base }
    }
}

impl MaybeHandle_PrimitiveHeapObject {
    #[inline(always)]
    pub unsafe fn new_String__MaybeHandle_String_(maybe_handle: MaybeHandle_String_) -> Self {
        Self { base: maybe_handle.base }
    }
}

impl MaybeHandle_SeqString {
    #[inline(always)]
    pub unsafe fn new_SeqOneByteString(maybe_handle: MaybeHandle_SeqOneByteString) -> Self {
        Self { base: maybe_handle.base }
    }

    #[inline(always)]
    pub unsafe fn new_SeqTwoByteString(maybe_handle: MaybeHandle_SeqTwoByteString) -> Self {
        Self { base: maybe_handle.base }
    }
}

impl MaybeHandle_f728 {
    #[inline(always)]
    pub unsafe fn new_JSTemporalZonedDateTime(maybe_handle: MaybeHandle_JSTemporalZonedDateTime) -> Self {
        Self { base: maybe_handle.base }
    }
}

impl MaybeHandle_JSAny {
    #[inline(always)]
    pub unsafe fn new_JSReceiver(maybe_handle: MaybeHandle_JSReceiver) -> Self { Self { base: maybe_handle.base } }

    #[inline(always)]
    pub unsafe fn new_String_(maybe_handle: MaybeHandle_String_) -> Self { Self { base: maybe_handle.base } }
}

impl MaybeHandle_Object {
    #[inline(always)]
    pub unsafe fn Assert(self) {}
}

impl MaybeHandle_AllocationSite {
    #[inline(always)]
    pub unsafe fn Check(self) {
        rt::check!(!self.base.is_null(), V8_Fatal, c"!is_null()");
    }
}

impl MaybeHandle_BigInt {
    #[inline(always)]
    pub unsafe fn Check(self) {
        rt::check!(!self.base.is_null(), V8_Fatal, c"!is_null()");
    }
}

impl MaybeHandle_BytecodeArray {
    #[inline(always)]
    pub unsafe fn Check(self) {
        rt::check!(!self.base.is_null(), V8_Fatal, c"!is_null()");
    }
}

impl MaybeHandle_Code {
    #[inline(always)]
    pub unsafe fn Check(self) {
        rt::check!(!self.base.is_null(), V8_Fatal, c"!is_null()");
    }
}

impl MaybeHandle_DeoptimizationData {
    #[inline(always)]
    pub unsafe fn Check(self) {
        rt::check!(!self.base.is_null(), V8_Fatal, c"!is_null()");
    }
}

impl MaybeHandle_FieldType {
    #[inline(always)]
    pub unsafe fn Check(self) {
        rt::check!(!self.base.is_null(), V8_Fatal, c"!is_null()");
    }
}

impl MaybeHandle_FixedArray {
    #[inline(always)]
    pub unsafe fn Check(self) {
        rt::check!(!self.base.is_null(), V8_Fatal, c"!is_null()");
    }
}

impl MaybeHandle_FixedArrayBase {
    #[inline(always)]
    pub unsafe fn Check(self) {
        rt::check!(!self.base.is_null(), V8_Fatal, c"!is_null()");
    }
}

impl MaybeHandle_InternalizedString {
    #[inline(always)]
    pub unsafe fn Check(self) {
        rt::check!(!self.base.is_null(), V8_Fatal, c"!is_null()");
    }
}

impl MaybeHandle_JSArrayBuffer {
    #[inline(always)]
    pub unsafe fn Check(self) {
        rt::check!(!self.base.is_null(), V8_Fatal, c"!is_null()");
    }
}

impl MaybeHandle_JSFunction {
    #[inline(always)]
    pub unsafe fn Check(self) {
        rt::check!(!self.base.is_null(), V8_Fatal, c"!is_null()");
    }
}

impl MaybeHandle_JSObject {
    #[inline(always)]
    pub unsafe fn Check(self) {
        rt::check!(!self.base.is_null(), V8_Fatal, c"!is_null()");
    }
}

impl MaybeHandle_JSPromise {
    #[inline(always)]
    pub unsafe fn Check(self) {
        rt::check!(!self.base.is_null(), V8_Fatal, c"!is_null()");
    }
}

impl MaybeHandle_JSReceiver {
    #[inline(always)]
    pub unsafe fn Check(self) {
        rt::check!(!self.base.is_null(), V8_Fatal, c"!is_null()");
    }
}

impl MaybeHandle_JSTemporalInstant {
    #[inline(always)]
    pub unsafe fn Check(self) {
        rt::check!(!self.base.is_null(), V8_Fatal, c"!is_null()");
    }
}

impl MaybeHandle_Map {
    #[inline(always)]
    pub unsafe fn Check(self) {
        rt::check!(!self.base.is_null(), V8_Fatal, c"!is_null()");
    }
}

impl MaybeHandle_MutableBigInt {
    #[inline(always)]
    pub unsafe fn Check(self) {
        rt::check!(!self.base.is_null(), V8_Fatal, c"!is_null()");
    }
}

impl MaybeHandle_NameDictionary {
    #[inline(always)]
    pub unsafe fn Check(self) {
        rt::check!(!self.base.is_null(), V8_Fatal, c"!is_null()");
    }
}

impl MaybeHandle_NativeContext {
    #[inline(always)]
    pub unsafe fn Check(self) {
        rt::check!(!self.base.is_null(), V8_Fatal, c"!is_null()");
    }
}

impl MaybeHandle_Object {
    #[inline(always)]
    pub unsafe fn Check(self) {
        rt::check!(!self.base.is_null(), V8_Fatal, c"!is_null()");
    }
}

impl MaybeHandle_OrderedHashMap {
    #[inline(always)]
    pub unsafe fn Check(self) {
        rt::check!(!self.base.is_null(), V8_Fatal, c"!is_null()");
    }
}

impl MaybeHandle_OrderedHashSet {
    #[inline(always)]
    pub unsafe fn Check(self) {
        rt::check!(!self.base.is_null(), V8_Fatal, c"!is_null()");
    }
}

impl MaybeHandle_OrderedNameDictionary {
    #[inline(always)]
    pub unsafe fn Check(self) {
        rt::check!(!self.base.is_null(), V8_Fatal, c"!is_null()");
    }
}

impl MaybeHandle_ScopeInfo {
    #[inline(always)]
    pub unsafe fn Check(self) {
        rt::check!(!self.base.is_null(), V8_Fatal, c"!is_null()");
    }
}

impl MaybeHandle_Script {
    #[inline(always)]
    pub unsafe fn Check(self) {
        rt::check!(!self.base.is_null(), V8_Fatal, c"!is_null()");
    }
}

impl MaybeHandle_SeqOneByteString {
    #[inline(always)]
    pub unsafe fn Check(self) {
        rt::check!(!self.base.is_null(), V8_Fatal, c"!is_null()");
    }
}

impl MaybeHandle_SeqTwoByteString {
    #[inline(always)]
    pub unsafe fn Check(self) {
        rt::check!(!self.base.is_null(), V8_Fatal, c"!is_null()");
    }
}

impl MaybeHandle_SharedFunctionInfo {
    #[inline(always)]
    pub unsafe fn Check(self) {
        rt::check!(!self.base.is_null(), V8_Fatal, c"!is_null()");
    }
}

impl MaybeHandle_SimpleNumberDictionary {
    #[inline(always)]
    pub unsafe fn Check(self) {
        rt::check!(!self.base.is_null(), V8_Fatal, c"!is_null()");
    }
}

impl MaybeHandle_SmallOrderedHashMap {
    #[inline(always)]
    pub unsafe fn Check(self) {
        rt::check!(!self.base.is_null(), V8_Fatal, c"!is_null()");
    }
}

impl MaybeHandle_SmallOrderedHashSet {
    #[inline(always)]
    pub unsafe fn Check(self) {
        rt::check!(!self.base.is_null(), V8_Fatal, c"!is_null()");
    }
}

impl MaybeHandle_SmallOrderedNameDictionary {
    #[inline(always)]
    pub unsafe fn Check(self) {
        rt::check!(!self.base.is_null(), V8_Fatal, c"!is_null()");
    }
}

impl MaybeHandle_String_ {
    #[inline(always)]
    pub unsafe fn Check(self) {
        rt::check!(!self.base.is_null(), V8_Fatal, c"!is_null()");
    }
}

impl MaybeHandle_TrustedByteArray {
    #[inline(always)]
    pub unsafe fn Check(self) {
        rt::check!(!self.base.is_null(), V8_Fatal, c"!is_null()");
    }
}

impl MaybeHandle_UncompiledData {
    #[inline(always)]
    pub unsafe fn Check(self) {
        rt::check!(!self.base.is_null(), V8_Fatal, c"!is_null()");
    }
}

impl MaybeHandle_3b26 {
    #[inline(always)]
    pub unsafe fn Check(self) {
        rt::check!(!self.base.is_null(), V8_Fatal, c"!is_null()");
    }
}

impl MaybeHandle_JSAny {
    #[inline(always)]
    pub unsafe fn Check(self) {
        rt::check!(!self.base.is_null(), V8_Fatal, c"!is_null()");
    }
}

impl MaybeHandle_WasmGlobalObject {
    #[inline(always)]
    pub unsafe fn Check(self) {
        rt::check!(!self.base.is_null(), V8_Fatal, c"!is_null()");
    }
}

impl MaybeHandle_WasmInstanceObject {
    #[inline(always)]
    pub unsafe fn Check(self) {
        rt::check!(!self.base.is_null(), V8_Fatal, c"!is_null()");
    }
}

impl MaybeHandle_WasmModuleObject {
    #[inline(always)]
    pub unsafe fn Check(self) {
        rt::check!(!self.base.is_null(), V8_Fatal, c"!is_null()");
    }
}

impl MaybeHandle_WasmTrustedInstanceData {
    #[inline(always)]
    pub unsafe fn Check(self) {
        rt::check!(!self.base.is_null(), V8_Fatal, c"!is_null()");
    }
}

impl MaybeHandle_AllocationSite {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> Handle_AllocationSite {
        self.Check();
        Handle_AllocationSite::new_usize_ptr(self.base.location_)
    }
}

impl MaybeHandle_BigInt {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> Handle_BigInt {
        self.Check();
        Handle_BigInt::new_usize_ptr(self.base.location_)
    }
}

impl MaybeHandle_BytecodeArray {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> Handle_BytecodeArray {
        self.Check();
        Handle_BytecodeArray::new_usize_ptr(self.base.location_)
    }
}

impl MaybeHandle_Code {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> Handle_Code {
        self.Check();
        Handle_Code::new_usize_ptr(self.base.location_)
    }
}

impl MaybeHandle_DeoptimizationData {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> Handle_DeoptimizationData {
        self.Check();
        Handle_DeoptimizationData::new_usize_ptr(self.base.location_)
    }
}

impl MaybeHandle_FieldType {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> Handle_FieldType {
        self.Check();
        Handle_FieldType::new_usize_ptr(self.base.location_)
    }
}

impl MaybeHandle_FixedArray {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> Handle_FixedArray {
        self.Check();
        Handle_FixedArray::new_usize_ptr(self.base.location_)
    }
}

impl MaybeHandle_FixedArrayBase {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> Handle_FixedArrayBase {
        self.Check();
        Handle_FixedArrayBase::new_usize_ptr(self.base.location_)
    }
}

impl MaybeHandle_InternalizedString {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> Handle_InternalizedString {
        self.Check();
        Handle_InternalizedString::new_usize_ptr(self.base.location_)
    }
}

impl MaybeHandle_JSArrayBuffer {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> Handle_JSArrayBuffer {
        self.Check();
        Handle_JSArrayBuffer::new_usize_ptr(self.base.location_)
    }
}

impl MaybeHandle_JSFunction {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> Handle_JSFunction {
        self.Check();
        Handle_JSFunction::new_usize_ptr(self.base.location_)
    }
}

impl MaybeHandle_JSObject {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> Handle_JSObject {
        self.Check();
        Handle_JSObject::new_usize_ptr(self.base.location_)
    }
}

impl MaybeHandle_JSPromise {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> Handle_JSPromise {
        self.Check();
        Handle_JSPromise::new_usize_ptr(self.base.location_)
    }
}

impl MaybeHandle_JSReceiver {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> Handle_JSReceiver {
        self.Check();
        Handle_JSReceiver::new_usize_ptr(self.base.location_)
    }
}

impl MaybeHandle_JSTemporalInstant {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> Handle_JSTemporalInstant {
        self.Check();
        Handle_JSTemporalInstant::new_usize_ptr(self.base.location_)
    }
}

impl MaybeHandle_Map {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> Handle_Map {
        self.Check();
        Handle_Map::new_usize_ptr(self.base.location_)
    }
}

impl MaybeHandle_MutableBigInt {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> Handle_MutableBigInt {
        self.Check();
        Handle_MutableBigInt::new_usize_ptr(self.base.location_)
    }
}

impl MaybeHandle_NameDictionary {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> Handle_NameDictionary {
        self.Check();
        Handle_NameDictionary::new_usize_ptr(self.base.location_)
    }
}

impl MaybeHandle_NativeContext {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> Handle_NativeContext {
        self.Check();
        Handle_NativeContext::new_usize_ptr(self.base.location_)
    }
}

impl MaybeHandle_Object {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> Handle_Object {
        self.Check();
        Handle_Object::new_usize_ptr(self.base.location_)
    }
}

impl MaybeHandle_OrderedHashMap {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> Handle_OrderedHashMap {
        self.Check();
        Handle_OrderedHashMap::new_usize_ptr(self.base.location_)
    }
}

impl MaybeHandle_OrderedHashSet {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> Handle_OrderedHashSet {
        self.Check();
        Handle_OrderedHashSet::new_usize_ptr(self.base.location_)
    }
}

impl MaybeHandle_OrderedNameDictionary {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> Handle_OrderedNameDictionary {
        self.Check();
        Handle_OrderedNameDictionary::new_usize_ptr(self.base.location_)
    }
}

impl MaybeHandle_ScopeInfo {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> Handle_ScopeInfo {
        self.Check();
        Handle_ScopeInfo::new_usize_ptr(self.base.location_)
    }
}

impl MaybeHandle_Script {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> Handle_Script {
        self.Check();
        Handle_Script::new_usize_ptr(self.base.location_)
    }
}

impl MaybeHandle_SeqOneByteString {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> Handle_SeqOneByteString {
        self.Check();
        Handle_SeqOneByteString::new_usize_ptr(self.base.location_)
    }
}

impl MaybeHandle_SeqTwoByteString {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> Handle_SeqTwoByteString {
        self.Check();
        Handle_SeqTwoByteString::new_usize_ptr(self.base.location_)
    }
}

impl MaybeHandle_SharedFunctionInfo {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> Handle_SharedFunctionInfo {
        self.Check();
        Handle_SharedFunctionInfo::new_usize_ptr(self.base.location_)
    }
}

impl MaybeHandle_SimpleNumberDictionary {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> Handle_SimpleNumberDictionary {
        self.Check();
        Handle_SimpleNumberDictionary::new_usize_ptr(self.base.location_)
    }
}

impl MaybeHandle_SmallOrderedHashMap {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> Handle_SmallOrderedHashMap {
        self.Check();
        Handle_SmallOrderedHashMap::new_usize_ptr(self.base.location_)
    }
}

impl MaybeHandle_SmallOrderedHashSet {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> Handle_SmallOrderedHashSet {
        self.Check();
        Handle_SmallOrderedHashSet::new_usize_ptr(self.base.location_)
    }
}

impl MaybeHandle_SmallOrderedNameDictionary {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> Handle_SmallOrderedNameDictionary {
        self.Check();
        Handle_SmallOrderedNameDictionary::new_usize_ptr(self.base.location_)
    }
}

impl MaybeHandle_String_ {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> Handle_String_ {
        self.Check();
        Handle_String_::new_usize_ptr(self.base.location_)
    }
}

impl MaybeHandle_TrustedByteArray {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> Handle_TrustedByteArray {
        self.Check();
        Handle_TrustedByteArray::new_usize_ptr(self.base.location_)
    }
}

impl MaybeHandle_UncompiledData {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> Handle_UncompiledData {
        self.Check();
        Handle_UncompiledData::new_usize_ptr(self.base.location_)
    }
}

impl MaybeHandle_3b26 {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> Handle_30dd {
        self.Check();
        Handle_30dd::new(self.base.location_)
    }
}

impl MaybeHandle_JSAny {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> Handle_JSAny {
        self.Check();
        Handle_JSAny::new_usize_ptr(self.base.location_)
    }
}

impl MaybeHandle_WasmGlobalObject {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> Handle_WasmGlobalObject {
        self.Check();
        Handle_WasmGlobalObject::new_usize_ptr(self.base.location_)
    }
}

impl MaybeHandle_WasmInstanceObject {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> Handle_WasmInstanceObject {
        self.Check();
        Handle_WasmInstanceObject::new_usize_ptr(self.base.location_)
    }
}

impl MaybeHandle_WasmModuleObject {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> Handle_WasmModuleObject {
        self.Check();
        Handle_WasmModuleObject::new_usize_ptr(self.base.location_)
    }
}

impl MaybeHandle_WasmTrustedInstanceData {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> Handle_WasmTrustedInstanceData {
        self.Check();
        Handle_WasmTrustedInstanceData::new_usize_ptr(self.base.location_)
    }
}

impl MaybeHandle_BigInt {
    // Convert to a Handle with a type that can be upcasted to.
    #[inline(always)]
    pub unsafe fn ToHandle_BigInt(self, out: *mut Handle_BigInt) -> bool {
        if self.base.is_null() {
            *out = Handle_BigInt::null();
            false
        } else {
            *out = Handle_BigInt::new_usize_ptr(self.base.location_);
            true
        }
    }

    #[inline(always)]
    pub unsafe fn ToHandle_Object(self, out: *mut Handle_Object) -> bool {
        if self.base.is_null() {
            *out = Handle_Object::new_BigInt(Handle_BigInt::null());
            false
        } else {
            *out = Handle_Object::new_BigInt(Handle_BigInt::new_usize_ptr(self.base.location_));
            true
        }
    }
}

impl MaybeHandle_Cell {
    #[inline(always)]
    pub unsafe fn ToHandle_Cell(self, out: *mut Handle_Cell) -> bool {
        if self.base.is_null() {
            *out = Handle_Cell::null();
            false
        } else {
            *out = Handle_Cell::new_usize_ptr(self.base.location_);
            true
        }
    }
}

impl MaybeHandle_Code {
    #[inline(always)]
    pub unsafe fn ToHandle_Code(self, out: *mut Handle_Code) -> bool {
        if self.base.is_null() {
            *out = Handle_Code::null();
            false
        } else {
            *out = Handle_Code::new_usize_ptr(self.base.location_);
            true
        }
    }
}

impl MaybeHandle_CompilationCacheTable {
    #[inline(always)]
    pub unsafe fn ToHandle_CompilationCacheTable(self, out: *mut Handle_CompilationCacheTable) -> bool {
        if self.base.is_null() {
            *out = Handle_CompilationCacheTable::null();
            false
        } else {
            *out = Handle_CompilationCacheTable::new_usize_ptr(self.base.location_);
            true
        }
    }
}

impl MaybeHandle_EphemeronHashTable {
    #[inline(always)]
    pub unsafe fn ToHandle_EphemeronHashTable(self, out: *mut Handle_EphemeronHashTable) -> bool {
        if self.base.is_null() {
            *out = Handle_EphemeronHashTable::null();
            false
        } else {
            *out = Handle_EphemeronHashTable::new_usize_ptr(self.base.location_);
            true
        }
    }
}

impl MaybeHandle_FixedArray {
    #[inline(always)]
    pub unsafe fn ToHandle_FixedArray(self, out: *mut Handle_FixedArray) -> bool {
        if self.base.is_null() {
            *out = Handle_FixedArray::null();
            false
        } else {
            *out = Handle_FixedArray::new_usize_ptr(self.base.location_);
            true
        }
    }
}

impl MaybeHandle_GlobalDictionary {
    #[inline(always)]
    pub unsafe fn ToHandle_GlobalDictionary(self, out: *mut Handle_GlobalDictionary) -> bool {
        if self.base.is_null() {
            *out = Handle_GlobalDictionary::null();
            false
        } else {
            *out = Handle_GlobalDictionary::new_usize_ptr(self.base.location_);
            true
        }
    }
}

impl MaybeHandle_InstructionStream {
    #[inline(always)]
    pub unsafe fn ToHandle_InstructionStream(self, out: *mut Handle_InstructionStream) -> bool {
        if self.base.is_null() {
            *out = Handle_InstructionStream::null();
            false
        } else {
            *out = Handle_InstructionStream::new_usize_ptr(self.base.location_);
            true
        }
    }
}

impl MaybeHandle_JSCollator {
    #[inline(always)]
    pub unsafe fn ToHandle_JSCollator(self, out: *mut Handle_JSCollator) -> bool {
        if self.base.is_null() {
            *out = Handle_JSCollator::null();
            false
        } else {
            *out = Handle_JSCollator::new_usize_ptr(self.base.location_);
            true
        }
    }
}

impl MaybeHandle_JSFunction {
    #[inline(always)]
    pub unsafe fn ToHandle_JSFunction(self, out: *mut Handle_JSFunction) -> bool {
        if self.base.is_null() {
            *out = Handle_JSFunction::null();
            false
        } else {
            *out = Handle_JSFunction::new_usize_ptr(self.base.location_);
            true
        }
    }
}

impl MaybeHandle_JSGeneratorObject {
    #[inline(always)]
    pub unsafe fn ToHandle_JSGeneratorObject(self, out: *mut Handle_JSGeneratorObject) -> bool {
        if self.base.is_null() {
            *out = Handle_JSGeneratorObject::null();
            false
        } else {
            *out = Handle_JSGeneratorObject::new_usize_ptr(self.base.location_);
            true
        }
    }
}

impl MaybeHandle_JSObject {
    #[inline(always)]
    pub unsafe fn ToHandle_JSObject(self, out: *mut Handle_JSObject) -> bool {
        if self.base.is_null() {
            *out = Handle_JSObject::null();
            false
        } else {
            *out = Handle_JSObject::new_usize_ptr(self.base.location_);
            true
        }
    }

    #[inline(always)]
    pub unsafe fn ToHandle_JSReceiver(self, out: *mut Handle_JSReceiver) -> bool {
        if self.base.is_null() {
            *out = Handle_JSReceiver::new_JSObject(Handle_JSObject::null());
            false
        } else {
            *out = Handle_JSReceiver::new_JSObject(Handle_JSObject::new_usize_ptr(self.base.location_));
            true
        }
    }

    #[inline(always)]
    pub unsafe fn ToHandle_Union_JSObject_TheHole(self, out: *mut Handle_Union_JSObject_TheHole) -> bool {
        if self.base.is_null() {
            *out = Handle_Union_JSObject_TheHole::new_JSObject(Handle_JSObject::null());
            false
        } else {
            *out = Handle_Union_JSObject_TheHole::new_JSObject(Handle_JSObject::new_usize_ptr(self.base.location_));
            true
        }
    }
}

impl MaybeHandle_Map {
    #[inline(always)]
    pub unsafe fn ToHandle_Map(self, out: *mut Handle_Map) -> bool {
        if self.base.is_null() {
            *out = Handle_Map::null();
            false
        } else {
            *out = Handle_Map::new_usize_ptr(self.base.location_);
            true
        }
    }
}

impl MaybeHandle_MutableBigInt {
    #[inline(always)]
    pub unsafe fn ToHandle_MutableBigInt(self, out: *mut Handle_MutableBigInt) -> bool {
        if self.base.is_null() {
            *out = Handle_MutableBigInt::null();
            false
        } else {
            *out = Handle_MutableBigInt::new_usize_ptr(self.base.location_);
            true
        }
    }
}

impl MaybeHandle_NameDictionary {
    #[inline(always)]
    pub unsafe fn ToHandle_NameDictionary(self, out: *mut Handle_NameDictionary) -> bool {
        if self.base.is_null() {
            *out = Handle_NameDictionary::null();
            false
        } else {
            *out = Handle_NameDictionary::new_usize_ptr(self.base.location_);
            true
        }
    }
}

impl MaybeHandle_NameToIndexHashTable {
    #[inline(always)]
    pub unsafe fn ToHandle_NameToIndexHashTable(self, out: *mut Handle_NameToIndexHashTable) -> bool {
        if self.base.is_null() {
            *out = Handle_NameToIndexHashTable::null();
            false
        } else {
            *out = Handle_NameToIndexHashTable::new_usize_ptr(self.base.location_);
            true
        }
    }
}

impl MaybeHandle_NumberDictionary {
    #[inline(always)]
    pub unsafe fn ToHandle_NumberDictionary(self, out: *mut Handle_NumberDictionary) -> bool {
        if self.base.is_null() {
            *out = Handle_NumberDictionary::null();
            false
        } else {
            *out = Handle_NumberDictionary::new_usize_ptr(self.base.location_);
            true
        }
    }
}

impl MaybeHandle_Object {
    #[inline(always)]
    pub unsafe fn ToHandle_Object(self, out: *mut Handle_Object) -> bool {
        if self.base.is_null() {
            *out = Handle_Object::null();
            false
        } else {
            *out = Handle_Object::new_usize_ptr(self.base.location_);
            true
        }
    }
}

impl MaybeHandle_ObjectHashSet {
    #[inline(always)]
    pub unsafe fn ToHandle_ObjectHashSet(self, out: *mut Handle_ObjectHashSet) -> bool {
        if self.base.is_null() {
            *out = Handle_ObjectHashSet::null();
            false
        } else {
            *out = Handle_ObjectHashSet::new_usize_ptr(self.base.location_);
            true
        }
    }
}

impl MaybeHandle_ObjectHashTable {
    #[inline(always)]
    pub unsafe fn ToHandle_ObjectHashTable(self, out: *mut Handle_ObjectHashTable) -> bool {
        if self.base.is_null() {
            *out = Handle_ObjectHashTable::null();
            false
        } else {
            *out = Handle_ObjectHashTable::new_usize_ptr(self.base.location_);
            true
        }
    }
}

impl MaybeHandle_ObjectTwoHashTable {
    #[inline(always)]
    pub unsafe fn ToHandle_ObjectTwoHashTable(self, out: *mut Handle_ObjectTwoHashTable) -> bool {
        if self.base.is_null() {
            *out = Handle_ObjectTwoHashTable::null();
            false
        } else {
            *out = Handle_ObjectTwoHashTable::new_usize_ptr(self.base.location_);
            true
        }
    }
}

impl MaybeHandle_OrderedHashMap {
    #[inline(always)]
    pub unsafe fn ToHandle_HeapObject(self, out: *mut Handle_HeapObject) -> bool {
        if self.base.is_null() {
            *out = Handle_HeapObject::new_OrderedHashMap(Handle_OrderedHashMap::null());
            false
        } else {
            *out = Handle_HeapObject::new_OrderedHashMap(Handle_OrderedHashMap::new_usize_ptr(self.base.location_));
            true
        }
    }

    #[inline(always)]
    pub unsafe fn ToHandle_OrderedHashMap(self, out: *mut Handle_OrderedHashMap) -> bool {
        if self.base.is_null() {
            *out = Handle_OrderedHashMap::null();
            false
        } else {
            *out = Handle_OrderedHashMap::new_usize_ptr(self.base.location_);
            true
        }
    }
}

impl MaybeHandle_OrderedHashSet {
    #[inline(always)]
    pub unsafe fn ToHandle_HeapObject(self, out: *mut Handle_HeapObject) -> bool {
        if self.base.is_null() {
            *out = Handle_HeapObject::new_OrderedHashSet(Handle_OrderedHashSet::null());
            false
        } else {
            *out = Handle_HeapObject::new_OrderedHashSet(Handle_OrderedHashSet::new_usize_ptr(self.base.location_));
            true
        }
    }

    #[inline(always)]
    pub unsafe fn ToHandle_OrderedHashSet(self, out: *mut Handle_OrderedHashSet) -> bool {
        if self.base.is_null() {
            *out = Handle_OrderedHashSet::null();
            false
        } else {
            *out = Handle_OrderedHashSet::new_usize_ptr(self.base.location_);
            true
        }
    }
}

impl MaybeHandle_OrderedNameDictionary {
    #[inline(always)]
    pub unsafe fn ToHandle_HeapObject(self, out: *mut Handle_HeapObject) -> bool {
        if self.base.is_null() {
            *out = Handle_HeapObject::new_OrderedNameDictionary(Handle_OrderedNameDictionary::null());
            false
        } else {
            *out = Handle_HeapObject::new_OrderedNameDictionary(Handle_OrderedNameDictionary::new_usize_ptr(
                self.base.location_,
            ));
            true
        }
    }

    #[inline(always)]
    pub unsafe fn ToHandle_OrderedNameDictionary(self, out: *mut Handle_OrderedNameDictionary) -> bool {
        if self.base.is_null() {
            *out = Handle_OrderedNameDictionary::null();
            false
        } else {
            *out = Handle_OrderedNameDictionary::new_usize_ptr(self.base.location_);
            true
        }
    }
}

impl MaybeHandle_RegisteredSymbolTable {
    #[inline(always)]
    pub unsafe fn ToHandle_RegisteredSymbolTable(self, out: *mut Handle_RegisteredSymbolTable) -> bool {
        if self.base.is_null() {
            *out = Handle_RegisteredSymbolTable::null();
            false
        } else {
            *out = Handle_RegisteredSymbolTable::new_usize_ptr(self.base.location_);
            true
        }
    }
}

impl MaybeHandle_Script {
    #[inline(always)]
    pub unsafe fn ToHandle_Script(self, out: *mut Handle_Script) -> bool {
        if self.base.is_null() {
            *out = Handle_Script::null();
            false
        } else {
            *out = Handle_Script::new_usize_ptr(self.base.location_);
            true
        }
    }
}

impl MaybeHandle_SeqOneByteString {
    #[inline(always)]
    pub unsafe fn ToHandle_SeqOneByteString(self, out: *mut Handle_SeqOneByteString) -> bool {
        if self.base.is_null() {
            *out = Handle_SeqOneByteString::null();
            false
        } else {
            *out = Handle_SeqOneByteString::new_usize_ptr(self.base.location_);
            true
        }
    }
}

impl MaybeHandle_SeqTwoByteString {
    #[inline(always)]
    pub unsafe fn ToHandle_SeqTwoByteString(self, out: *mut Handle_SeqTwoByteString) -> bool {
        if self.base.is_null() {
            *out = Handle_SeqTwoByteString::null();
            false
        } else {
            *out = Handle_SeqTwoByteString::new_usize_ptr(self.base.location_);
            true
        }
    }
}

impl MaybeHandle_SharedFunctionInfo {
    #[inline(always)]
    pub unsafe fn ToHandle_SharedFunctionInfo(self, out: *mut Handle_SharedFunctionInfo) -> bool {
        if self.base.is_null() {
            *out = Handle_SharedFunctionInfo::null();
            false
        } else {
            *out = Handle_SharedFunctionInfo::new_usize_ptr(self.base.location_);
            true
        }
    }
}

impl MaybeHandle_SimpleNameDictionary {
    #[inline(always)]
    pub unsafe fn ToHandle_SimpleNameDictionary(self, out: *mut Handle_SimpleNameDictionary) -> bool {
        if self.base.is_null() {
            *out = Handle_SimpleNameDictionary::null();
            false
        } else {
            *out = Handle_SimpleNameDictionary::new_usize_ptr(self.base.location_);
            true
        }
    }
}

impl MaybeHandle_SimpleNumberDictionary {
    #[inline(always)]
    pub unsafe fn ToHandle_Object(self, out: *mut Handle_Object) -> bool {
        if self.base.is_null() {
            *out = Handle_Object::new_SimpleNumberDictionary(Handle_SimpleNumberDictionary::null());
            false
        } else {
            *out = Handle_Object::new_SimpleNumberDictionary(Handle_SimpleNumberDictionary::new_usize_ptr(
                self.base.location_,
            ));
            true
        }
    }

    #[inline(always)]
    pub unsafe fn ToHandle_SimpleNumberDictionary(self, out: *mut Handle_SimpleNumberDictionary) -> bool {
        if self.base.is_null() {
            *out = Handle_SimpleNumberDictionary::null();
            false
        } else {
            *out = Handle_SimpleNumberDictionary::new_usize_ptr(self.base.location_);
            true
        }
    }
}

impl MaybeHandle_SmallOrderedHashMap {
    #[inline(always)]
    pub unsafe fn ToHandle_SmallOrderedHashMap(self, out: *mut Handle_SmallOrderedHashMap) -> bool {
        if self.base.is_null() {
            *out = Handle_SmallOrderedHashMap::null();
            false
        } else {
            *out = Handle_SmallOrderedHashMap::new_usize_ptr(self.base.location_);
            true
        }
    }
}

impl MaybeHandle_SmallOrderedHashSet {
    #[inline(always)]
    pub unsafe fn ToHandle_SmallOrderedHashSet(self, out: *mut Handle_SmallOrderedHashSet) -> bool {
        if self.base.is_null() {
            *out = Handle_SmallOrderedHashSet::null();
            false
        } else {
            *out = Handle_SmallOrderedHashSet::new_usize_ptr(self.base.location_);
            true
        }
    }
}

impl MaybeHandle_SmallOrderedNameDictionary {
    #[inline(always)]
    pub unsafe fn ToHandle_SmallOrderedNameDictionary(self, out: *mut Handle_SmallOrderedNameDictionary) -> bool {
        if self.base.is_null() {
            *out = Handle_SmallOrderedNameDictionary::null();
            false
        } else {
            *out = Handle_SmallOrderedNameDictionary::new_usize_ptr(self.base.location_);
            true
        }
    }
}

impl MaybeHandle_SourceTextModule {
    #[inline(always)]
    pub unsafe fn ToHandle_SourceTextModule(self, out: *mut Handle_SourceTextModule) -> bool {
        if self.base.is_null() {
            *out = Handle_SourceTextModule::null();
            false
        } else {
            *out = Handle_SourceTextModule::new_usize_ptr(self.base.location_);
            true
        }
    }
}

impl MaybeHandle_String_ {
    #[inline(always)]
    pub unsafe fn ToHandle_Object(self, out: *mut Handle_Object) -> bool {
        if self.base.is_null() {
            *out = Handle_Object::new_String_(Handle_String_::null());
            false
        } else {
            *out = Handle_Object::new_String_(Handle_String_::new_usize_ptr(self.base.location_));
            true
        }
    }

    #[inline(always)]
    pub unsafe fn ToHandle_String_(self, out: *mut Handle_String_) -> bool {
        if self.base.is_null() {
            *out = Handle_String_::null();
            false
        } else {
            *out = Handle_String_::new_usize_ptr(self.base.location_);
            true
        }
    }
}

impl MaybeHandle_StringSet {
    #[inline(always)]
    pub unsafe fn ToHandle_StringSet(self, out: *mut Handle_StringSet) -> bool {
        if self.base.is_null() {
            *out = Handle_StringSet::null();
            false
        } else {
            *out = Handle_StringSet::new_usize_ptr(self.base.location_);
            true
        }
    }
}

impl MaybeHandle_TrustedByteArray {
    #[inline(always)]
    pub unsafe fn ToHandle_TrustedByteArray(self, out: *mut Handle_TrustedByteArray) -> bool {
        if self.base.is_null() {
            *out = Handle_TrustedByteArray::null();
            false
        } else {
            *out = Handle_TrustedByteArray::new_usize_ptr(self.base.location_);
            true
        }
    }
}

impl MaybeHandle_JSAny {
    #[inline(always)]
    pub unsafe fn ToHandle_Object(self, out: *mut Handle_Object) -> bool {
        if self.base.is_null() {
            *out = Handle_Object::new_JSAny(Handle_JSAny::null());
            false
        } else {
            *out = Handle_Object::new_JSAny(Handle_JSAny::new_usize_ptr(self.base.location_));
            true
        }
    }

    #[inline(always)]
    pub unsafe fn ToHandle_JSAny(self, out: *mut Handle_JSAny) -> bool {
        if self.base.is_null() {
            *out = Handle_JSAny::null();
            false
        } else {
            *out = Handle_JSAny::new_usize_ptr(self.base.location_);
            true
        }
    }
}

impl MaybeHandle_Number {
    #[inline(always)]
    pub unsafe fn ToHandle_Object(self, out: *mut Handle_Object) -> bool {
        if self.base.is_null() {
            *out = Handle_Object::new_Number(Handle_Number::null());
            false
        } else {
            *out = Handle_Object::new_Number(Handle_Number::new_usize_ptr(self.base.location_));
            true
        }
    }
}

impl MaybeHandle_0424 {
    #[inline(always)]
    pub unsafe fn ToHandle_3c22(self, out: *mut Handle_ed83) -> bool {
        if self.base.is_null() {
            *out = Handle_ed83::new_815e(Handle_8c80::null());
            false
        } else {
            *out = Handle_ed83::new_815e(Handle_8c80::new_usize_ptr(self.base.location_));
            true
        }
    }
}

impl MaybeHandle_BigInt {
    // Adapter methods to make error handling macros like
    // ASSIGN_RETURN_ON_EXCEPTION work with MaybeHandles.
    #[inline(always)]
    pub unsafe fn To_BigInt(self, out: *mut Handle_BigInt) -> bool { self.ToHandle_BigInt(out) }

    #[inline(always)]
    pub unsafe fn To_Object(self, out: *mut Handle_Object) -> bool { self.ToHandle_Object(out) }
}

impl MaybeHandle_CompilationCacheTable {
    #[inline(always)]
    pub unsafe fn To_CompilationCacheTable(self, out: *mut Handle_CompilationCacheTable) -> bool {
        self.ToHandle_CompilationCacheTable(out)
    }
}

impl MaybeHandle_EphemeronHashTable {
    #[inline(always)]
    pub unsafe fn To_EphemeronHashTable(self, out: *mut Handle_EphemeronHashTable) -> bool {
        self.ToHandle_EphemeronHashTable(out)
    }
}

impl MaybeHandle_FixedArray {
    #[inline(always)]
    pub unsafe fn To_FixedArray(self, out: *mut Handle_FixedArray) -> bool { self.ToHandle_FixedArray(out) }
}

impl MaybeHandle_GlobalDictionary {
    #[inline(always)]
    pub unsafe fn To_GlobalDictionary(self, out: *mut Handle_GlobalDictionary) -> bool {
        self.ToHandle_GlobalDictionary(out)
    }
}

impl MaybeHandle_JSCollator {
    #[inline(always)]
    pub unsafe fn To_JSCollator(self, out: *mut Handle_JSCollator) -> bool { self.ToHandle_JSCollator(out) }
}

impl MaybeHandle_JSObject {
    #[inline(always)]
    pub unsafe fn To_JSObject(self, out: *mut Handle_JSObject) -> bool { self.ToHandle_JSObject(out) }

    #[inline(always)]
    pub unsafe fn To_JSReceiver(self, out: *mut Handle_JSReceiver) -> bool { self.ToHandle_JSReceiver(out) }
}

impl MaybeHandle_Map {
    #[inline(always)]
    pub unsafe fn To_Map(self, out: *mut Handle_Map) -> bool { self.ToHandle_Map(out) }
}

impl MaybeHandle_NameDictionary {
    #[inline(always)]
    pub unsafe fn To_NameDictionary(self, out: *mut Handle_NameDictionary) -> bool { self.ToHandle_NameDictionary(out) }
}

impl MaybeHandle_NameToIndexHashTable {
    #[inline(always)]
    pub unsafe fn To_NameToIndexHashTable(self, out: *mut Handle_NameToIndexHashTable) -> bool {
        self.ToHandle_NameToIndexHashTable(out)
    }
}

impl MaybeHandle_NumberDictionary {
    #[inline(always)]
    pub unsafe fn To_NumberDictionary(self, out: *mut Handle_NumberDictionary) -> bool {
        self.ToHandle_NumberDictionary(out)
    }
}

impl MaybeHandle_Object {
    #[inline(always)]
    pub unsafe fn To_Object(self, out: *mut Handle_Object) -> bool { self.ToHandle_Object(out) }
}

impl MaybeHandle_ObjectHashSet {
    #[inline(always)]
    pub unsafe fn To_ObjectHashSet(self, out: *mut Handle_ObjectHashSet) -> bool { self.ToHandle_ObjectHashSet(out) }
}

impl MaybeHandle_ObjectHashTable {
    #[inline(always)]
    pub unsafe fn To_ObjectHashTable(self, out: *mut Handle_ObjectHashTable) -> bool {
        self.ToHandle_ObjectHashTable(out)
    }
}

impl MaybeHandle_ObjectTwoHashTable {
    #[inline(always)]
    pub unsafe fn To_ObjectTwoHashTable(self, out: *mut Handle_ObjectTwoHashTable) -> bool {
        self.ToHandle_ObjectTwoHashTable(out)
    }
}

impl MaybeHandle_RegisteredSymbolTable {
    #[inline(always)]
    pub unsafe fn To_RegisteredSymbolTable(self, out: *mut Handle_RegisteredSymbolTable) -> bool {
        self.ToHandle_RegisteredSymbolTable(out)
    }
}

impl MaybeHandle_SeqOneByteString {
    #[inline(always)]
    pub unsafe fn To_SeqOneByteString(self, out: *mut Handle_SeqOneByteString) -> bool {
        self.ToHandle_SeqOneByteString(out)
    }
}

impl MaybeHandle_SeqTwoByteString {
    #[inline(always)]
    pub unsafe fn To_SeqTwoByteString(self, out: *mut Handle_SeqTwoByteString) -> bool {
        self.ToHandle_SeqTwoByteString(out)
    }
}

impl MaybeHandle_SimpleNameDictionary {
    #[inline(always)]
    pub unsafe fn To_SimpleNameDictionary(self, out: *mut Handle_SimpleNameDictionary) -> bool {
        self.ToHandle_SimpleNameDictionary(out)
    }
}

impl MaybeHandle_SimpleNumberDictionary {
    #[inline(always)]
    pub unsafe fn To_SimpleNumberDictionary(self, out: *mut Handle_SimpleNumberDictionary) -> bool {
        self.ToHandle_SimpleNumberDictionary(out)
    }
}

impl MaybeHandle_String_ {
    #[inline(always)]
    pub unsafe fn To_Object(self, out: *mut Handle_Object) -> bool { self.ToHandle_Object(out) }

    #[inline(always)]
    pub unsafe fn To_String_(self, out: *mut Handle_String_) -> bool { self.ToHandle_String_(out) }
}

impl MaybeHandle_StringSet {
    #[inline(always)]
    pub unsafe fn To_StringSet(self, out: *mut Handle_StringSet) -> bool { self.ToHandle_StringSet(out) }
}

impl MaybeHandle_JSAny {
    #[inline(always)]
    pub unsafe fn To_JSAny(self, out: *mut Handle_JSAny) -> bool { self.ToHandle_JSAny(out) }
}

impl MaybeHandle_Number {
    #[inline(always)]
    pub unsafe fn To_Object(self, out: *mut Handle_Object) -> bool { self.ToHandle_Object(out) }
}

impl MaybeHandle_BigInt {
    #[inline(always)]
    pub unsafe fn To_BigInt_DirectHandle_BigInt_ptr(self, out: *mut DirectHandle_BigInt) -> bool {
        self.ToHandle_BigInt_DirectHandle_BigInt_ptr(out)
    }
}

impl MaybeHandle_CompilationCacheTable {
    #[inline(always)]
    pub unsafe fn To_CompilationCacheTable_DirectHandle_CompilationCacheTable_ptr(
        self,
        out: *mut DirectHandle_CompilationCacheTable,
    ) -> bool {
        self.ToHandle_CompilationCacheTable_DirectHandle_CompilationCacheTable_ptr(out)
    }
}

impl MaybeHandle_EphemeronHashTable {
    #[inline(always)]
    pub unsafe fn To_EphemeronHashTable_DirectHandle_EphemeronHashTable_ptr(
        self,
        out: *mut DirectHandle_EphemeronHashTable,
    ) -> bool {
        self.ToHandle_EphemeronHashTable_DirectHandle_EphemeronHashTable_ptr(out)
    }
}

impl MaybeHandle_FixedArray {
    #[inline(always)]
    pub unsafe fn To_FixedArray_DirectHandle_FixedArray_ptr(self, out: *mut DirectHandle_FixedArray) -> bool {
        self.ToHandle_FixedArray_DirectHandle_FixedArray_ptr(out)
    }
}

impl MaybeHandle_GlobalDictionary {
    #[inline(always)]
    pub unsafe fn To_GlobalDictionary_DirectHandle_GlobalDictionary_ptr(
        self,
        out: *mut DirectHandle_GlobalDictionary,
    ) -> bool {
        self.ToHandle_GlobalDictionary_DirectHandle_GlobalDictionary_ptr(out)
    }
}

impl MaybeHandle_JSDate {
    #[inline(always)]
    pub unsafe fn To_JSDate(self, out: *mut DirectHandle_JSDate) -> bool { self.ToHandle_JSDate(out) }
}

impl MaybeHandle_JSFunction {
    #[inline(always)]
    pub unsafe fn To_JSFunction(self, out: *mut DirectHandle_JSFunction) -> bool {
        self.ToHandle_JSFunction_DirectHandle_JSFunction_ptr(out)
    }

    #[inline(always)]
    pub unsafe fn To_Object(self, out: *mut DirectHandle_Object) -> bool { self.ToHandle_Object(out) }
}

impl MaybeHandle_JSObject {
    #[inline(always)]
    pub unsafe fn To_JSObject_DirectHandle_JSObject_ptr(self, out: *mut DirectHandle_JSObject) -> bool {
        self.ToHandle_JSObject_DirectHandle_JSObject_ptr(out)
    }

    #[inline(always)]
    pub unsafe fn To_Object(self, out: *mut DirectHandle_Object) -> bool { self.ToHandle_Object(out) }
}

impl MaybeHandle_JSReceiver {
    #[inline(always)]
    pub unsafe fn To_JSReceiver(self, out: *mut DirectHandle_JSReceiver) -> bool { self.ToHandle_JSReceiver(out) }

    #[inline(always)]
    pub unsafe fn To_JSAny(self, out: *mut DirectHandle_JSAny) -> bool { self.ToHandle_JSAny(out) }
}

impl MaybeHandle_Map {
    #[inline(always)]
    pub unsafe fn To_Map_DirectHandle_Map_ptr(self, out: *mut DirectHandle_Map) -> bool {
        self.ToHandle_Map_DirectHandle_Map_ptr(out)
    }
}

impl MaybeHandle_Name {
    #[inline(always)]
    pub unsafe fn To_Name(self, out: *mut DirectHandle_Name) -> bool { self.ToHandle_Name(out) }
}

impl MaybeHandle_NameDictionary {
    #[inline(always)]
    pub unsafe fn To_NameDictionary_DirectHandle_NameDictionary_ptr(
        self,
        out: *mut DirectHandle_NameDictionary,
    ) -> bool {
        self.ToHandle_NameDictionary_DirectHandle_NameDictionary_ptr(out)
    }
}

impl MaybeHandle_NameToIndexHashTable {
    #[inline(always)]
    pub unsafe fn To_NameToIndexHashTable_DirectHandle_NameToIndexHashTable_ptr(
        self,
        out: *mut DirectHandle_NameToIndexHashTable,
    ) -> bool {
        self.ToHandle_NameToIndexHashTable_DirectHandle_NameToIndexHashTable_ptr(out)
    }
}

impl MaybeHandle_NumberDictionary {
    #[inline(always)]
    pub unsafe fn To_NumberDictionary_DirectHandle_NumberDictionary_ptr(
        self,
        out: *mut DirectHandle_NumberDictionary,
    ) -> bool {
        self.ToHandle_NumberDictionary_DirectHandle_NumberDictionary_ptr(out)
    }

    #[inline(always)]
    pub unsafe fn To_7e3e(self, out: *mut DirectHandle_bfd9) -> bool { self.ToHandle_84cc(out) }
}

impl MaybeHandle_Object {
    #[inline(always)]
    pub unsafe fn To_Object_DirectHandle_Object_ptr(self, out: *mut DirectHandle_Object) -> bool {
        self.ToHandle_Object_DirectHandle_Object_ptr(out)
    }
}

impl MaybeHandle_ObjectHashSet {
    #[inline(always)]
    pub unsafe fn To_ObjectHashSet_DirectHandle_ObjectHashSet_ptr(self, out: *mut DirectHandle_ObjectHashSet) -> bool {
        self.ToHandle_ObjectHashSet_DirectHandle_ObjectHashSet_ptr(out)
    }
}

impl MaybeHandle_ObjectHashTable {
    #[inline(always)]
    pub unsafe fn To_ObjectHashTable_DirectHandle_ObjectHashTable_ptr(
        self,
        out: *mut DirectHandle_ObjectHashTable,
    ) -> bool {
        self.ToHandle_ObjectHashTable_DirectHandle_ObjectHashTable_ptr(out)
    }
}

impl MaybeHandle_ObjectTwoHashTable {
    #[inline(always)]
    pub unsafe fn To_ObjectTwoHashTable_DirectHandle_ObjectTwoHashTable_ptr(
        self,
        out: *mut DirectHandle_ObjectTwoHashTable,
    ) -> bool {
        self.ToHandle_ObjectTwoHashTable_DirectHandle_ObjectTwoHashTable_ptr(out)
    }
}

impl MaybeHandle_RegisteredSymbolTable {
    #[inline(always)]
    pub unsafe fn To_RegisteredSymbolTable_DirectHandle_RegisteredSymbolTable_ptr(
        self,
        out: *mut DirectHandle_RegisteredSymbolTable,
    ) -> bool {
        self.ToHandle_RegisteredSymbolTable_DirectHandle_RegisteredSymbolTable_ptr(out)
    }
}

impl MaybeHandle_SeqOneByteString {
    #[inline(always)]
    pub unsafe fn To_SeqOneByteString_DirectHandle_SeqOneByteString_ptr(
        self,
        out: *mut DirectHandle_SeqOneByteString,
    ) -> bool {
        self.ToHandle_SeqOneByteString_DirectHandle_SeqOneByteString_ptr(out)
    }

    #[inline(always)]
    pub unsafe fn To_String_(self, out: *mut DirectHandle_String_) -> bool { self.ToHandle_String_(out) }
}

impl MaybeHandle_SeqTwoByteString {
    #[inline(always)]
    pub unsafe fn To_SeqTwoByteString_DirectHandle_SeqTwoByteString_ptr(
        self,
        out: *mut DirectHandle_SeqTwoByteString,
    ) -> bool {
        self.ToHandle_SeqTwoByteString_DirectHandle_SeqTwoByteString_ptr(out)
    }

    #[inline(always)]
    pub unsafe fn To_String_(self, out: *mut DirectHandle_String_) -> bool { self.ToHandle_String_(out) }
}

impl MaybeHandle_SimpleNameDictionary {
    #[inline(always)]
    pub unsafe fn To_SimpleNameDictionary_DirectHandle_SimpleNameDictionary_ptr(
        self,
        out: *mut DirectHandle_SimpleNameDictionary,
    ) -> bool {
        self.ToHandle_SimpleNameDictionary_DirectHandle_SimpleNameDictionary_ptr(out)
    }
}

impl MaybeHandle_SimpleNumberDictionary {
    #[inline(always)]
    pub unsafe fn To_SimpleNumberDictionary_DirectHandle_SimpleNumberDictionary_ptr(
        self,
        out: *mut DirectHandle_SimpleNumberDictionary,
    ) -> bool {
        self.ToHandle_SimpleNumberDictionary_DirectHandle_SimpleNumberDictionary_ptr(out)
    }
}

impl MaybeHandle_String_ {
    #[inline(always)]
    pub unsafe fn To_Object_DirectHandle_Object_ptr(self, out: *mut DirectHandle_Object) -> bool {
        self.ToHandle_Object_DirectHandle_Object_ptr(out)
    }

    #[inline(always)]
    pub unsafe fn To_String__DirectHandle_String__ptr(self, out: *mut DirectHandle_String_) -> bool {
        self.ToHandle_String__DirectHandle_String__ptr(out)
    }
}

impl MaybeHandle_StringSet {
    #[inline(always)]
    pub unsafe fn To_StringSet_DirectHandle_StringSet_ptr(self, out: *mut DirectHandle_StringSet) -> bool {
        self.ToHandle_StringSet_DirectHandle_StringSet_ptr(out)
    }
}

impl MaybeHandle_JSAny {
    #[inline(always)]
    pub unsafe fn To_Object(self, out: *mut DirectHandle_Object) -> bool {
        self.ToHandle_Object_DirectHandle_Object_ptr(out)
    }

    #[inline(always)]
    pub unsafe fn To_JSAny_DirectHandle_JSAny_ptr(self, out: *mut DirectHandle_JSAny) -> bool {
        self.ToHandle_JSAny_DirectHandle_JSAny_ptr(out)
    }
}

impl MaybeHandle_Number {
    #[inline(always)]
    pub unsafe fn To_Object_DirectHandle_Object_ptr(self, out: *mut DirectHandle_Object) -> bool {
        self.ToHandle_Object_DirectHandle_Object_ptr(out)
    }

    #[inline(always)]
    pub unsafe fn To_Number(self, out: *mut DirectHandle_Number) -> bool { self.ToHandle_Number(out) }
}

impl MaybeHandle_Object {
    #[inline]
    pub unsafe fn IsEmpty(self) -> bool { self.base.is_null() }
}

impl MaybeHandle_BytecodeArray {
    // Location equality.
    #[inline]
    pub unsafe fn equals(self, other: Self) -> bool { self.base.address() == other.base.address() }
}

impl MaybeHandle_Map {
    #[inline]
    pub unsafe fn equals(self, other: Self) -> bool { self.base.address() == other.base.address() }
}

impl MaybeHandle_JSDate {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self { Self { base: HandleBase::new(location) } }
}

impl MaybeHandle_JSMap {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self { Self { base: HandleBase::new(location) } }
}

impl MaybeHandle_JSObject {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self { Self { base: HandleBase::new(location) } }
}

impl MaybeHandle_JSReceiver {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self { Self { base: HandleBase::new(location) } }
}

impl MaybeHandle_JSSet {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self { Self { base: HandleBase::new(location) } }
}

impl MaybeHandle_Map {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self { Self { base: HandleBase::new(location) } }
}

impl MaybeHandle_String_ {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self { Self { base: HandleBase::new(location) } }
}

impl MaybeHandle_JSAny {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self { Self { base: HandleBase::new(location) } }
}

// A handle which contains a potentially weak pointer. Keeps it alive (strongly)
// while the MaybeObjectHandle is alive.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeObjectHandle {
    pub reference_type_: HeapObjectReferenceType,
    pub handle_: MaybeHandle_Object,
}

impl MaybeObjectHandle {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { reference_type_: heap_object_reference_type::STRONG, handle_: MaybeHandle_Object::new() }
    }

    #[inline]
    pub unsafe fn is_null(self) -> bool { self.handle_.base.is_null() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_AllocationSite {
    pub handle_: MaybeHandle_AllocationSite,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_ArrayList {
    pub handle_: MaybeHandle_ArrayList,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_BigInt {
    pub handle_: MaybeHandle_BigInt,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_BreakPoint {
    pub handle_: MaybeHandle_BreakPoint,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_Code {
    pub handle_: MaybeHandle_Code,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_CompilationCacheTable {
    pub handle_: MaybeHandle_CompilationCacheTable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_Context {
    pub handle_: MaybeHandle_Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_CoverageInfo {
    pub handle_: MaybeHandle_CoverageInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_EphemeronHashTable {
    pub handle_: MaybeHandle_EphemeronHashTable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_FeedbackCell {
    pub handle_: MaybeHandle_FeedbackCell,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_FieldType {
    pub handle_: MaybeHandle_FieldType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_FixedArray {
    pub handle_: MaybeHandle_FixedArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_FixedArrayBase {
    pub handle_: MaybeHandle_FixedArrayBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_ForInEnumeratorHolder {
    pub handle_: MaybeHandle_ForInEnumeratorHolder,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_GlobalDictionary {
    pub handle_: MaybeHandle_GlobalDictionary,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_HeapObject {
    pub handle_: MaybeHandle_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_InternalizedString {
    pub handle_: MaybeHandle_InternalizedString,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_JSArray {
    pub handle_: MaybeHandle_JSArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_JSArrayBuffer {
    pub handle_: MaybeHandle_JSArrayBuffer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_JSArrayBufferView {
    pub handle_: MaybeHandle_JSArrayBufferView,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_JSBoundFunction {
    pub handle_: MaybeHandle_JSBoundFunction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_JSCollator {
    pub handle_: MaybeHandle_JSCollator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_JSDate {
    pub handle_: MaybeHandle_JSDate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_JSDateTimeFormat {
    pub handle_: MaybeHandle_JSDateTimeFormat,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_JSDisplayNames {
    pub handle_: MaybeHandle_JSDisplayNames,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_JSDurationFormat {
    pub handle_: MaybeHandle_JSDurationFormat,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_JSFinalizationRegistry {
    pub handle_: MaybeHandle_JSFinalizationRegistry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_JSFunction {
    pub handle_: MaybeHandle_JSFunction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_JSGeneratorObject {
    pub handle_: MaybeHandle_JSGeneratorObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_JSGlobalProxy {
    pub handle_: MaybeHandle_JSGlobalProxy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_JSListFormat {
    pub handle_: MaybeHandle_JSListFormat,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_JSLocale {
    pub handle_: MaybeHandle_JSLocale,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_JSMap {
    pub handle_: MaybeHandle_JSMap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_JSNumberFormat {
    pub handle_: MaybeHandle_JSNumberFormat,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_JSObject {
    pub handle_: MaybeHandle_JSObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_JSPluralRules {
    pub handle_: MaybeHandle_JSPluralRules,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_JSPrimitiveWrapper {
    pub handle_: MaybeHandle_JSPrimitiveWrapper,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_JSPromise {
    pub handle_: MaybeHandle_JSPromise,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_JSProxy {
    pub handle_: MaybeHandle_JSProxy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_JSRawJson {
    pub handle_: MaybeHandle_JSRawJson,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_JSReceiver {
    pub handle_: MaybeHandle_JSReceiver,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_JSRegExp {
    pub handle_: MaybeHandle_JSRegExp,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_JSRelativeTimeFormat {
    pub handle_: MaybeHandle_JSRelativeTimeFormat,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_JSSegmentDataObject {
    pub handle_: MaybeHandle_JSSegmentDataObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_JSSegmentIterator {
    pub handle_: MaybeHandle_JSSegmentIterator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_JSSegmenter {
    pub handle_: MaybeHandle_JSSegmenter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_JSSegments {
    pub handle_: MaybeHandle_JSSegments,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_JSSet {
    pub handle_: MaybeHandle_JSSet,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_JSTemporalDuration {
    pub handle_: MaybeHandle_JSTemporalDuration,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_JSTemporalInstant {
    pub handle_: MaybeHandle_JSTemporalInstant,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_JSTemporalPlainDate {
    pub handle_: MaybeHandle_JSTemporalPlainDate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_JSTemporalPlainDateTime {
    pub handle_: MaybeHandle_JSTemporalPlainDateTime,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_JSTemporalPlainMonthDay {
    pub handle_: MaybeHandle_JSTemporalPlainMonthDay,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_JSTemporalPlainTime {
    pub handle_: MaybeHandle_JSTemporalPlainTime,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_JSTemporalPlainYearMonth {
    pub handle_: MaybeHandle_JSTemporalPlainYearMonth,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_JSTemporalZonedDateTime {
    pub handle_: MaybeHandle_JSTemporalZonedDateTime,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_JSTypedArray {
    pub handle_: MaybeHandle_JSTypedArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_JSV8BreakIterator {
    pub handle_: MaybeHandle_JSV8BreakIterator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_Map {
    pub handle_: MaybeHandle_Map,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_Name {
    pub handle_: MaybeHandle_Name,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_NameDictionary {
    pub handle_: MaybeHandle_NameDictionary,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_NameToIndexHashTable {
    pub handle_: MaybeHandle_NameToIndexHashTable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_NativeContext {
    pub handle_: MaybeHandle_NativeContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_NumberDictionary {
    pub handle_: MaybeHandle_NumberDictionary,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_Object {
    pub handle_: MaybeHandle_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_ObjectHashSet {
    pub handle_: MaybeHandle_ObjectHashSet,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_ObjectHashTable {
    pub handle_: MaybeHandle_ObjectHashTable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_ObjectTwoHashTable {
    pub handle_: MaybeHandle_ObjectTwoHashTable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_Oddball {
    pub handle_: MaybeHandle_Oddball,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_OrderedHashMap {
    pub handle_: MaybeHandle_OrderedHashMap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_OrderedHashSet {
    pub handle_: MaybeHandle_OrderedHashSet,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_OrderedNameDictionary {
    pub handle_: MaybeHandle_OrderedNameDictionary,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_PrimitiveHeapObject {
    pub handle_: MaybeHandle_PrimitiveHeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_RegExpData {
    pub handle_: MaybeHandle_RegExpData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_RegisteredSymbolTable {
    pub handle_: MaybeHandle_RegisteredSymbolTable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_ScopeInfo {
    pub handle_: MaybeHandle_ScopeInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_Script {
    pub handle_: MaybeHandle_Script,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_SeqOneByteString {
    pub handle_: MaybeHandle_SeqOneByteString,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_SeqString {
    pub handle_: MaybeHandle_SeqString,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_SeqTwoByteString {
    pub handle_: MaybeHandle_SeqTwoByteString,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_SharedFunctionInfo {
    pub handle_: MaybeHandle_SharedFunctionInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_SimpleNameDictionary {
    pub handle_: MaybeHandle_SimpleNameDictionary,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_SimpleNumberDictionary {
    pub handle_: MaybeHandle_SimpleNumberDictionary,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_Smi {
    pub handle_: MaybeHandle_Smi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_String_ {
    pub handle_: MaybeHandle_String_,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_StringSet {
    pub handle_: MaybeHandle_StringSet,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_TrustedByteArray {
    pub handle_: MaybeHandle_TrustedByteArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_UncompiledData {
    pub handle_: MaybeHandle_UncompiledData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_Union_ByteArray_FixedArray {
    pub handle_: MaybeHandle_Union_ByteArray_FixedArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_JSPrototype {
    pub handle_: MaybeHandle_JSPrototype,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_cb1e {
    pub handle_: MaybeHandle_f728,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_Union_Smi_Cell {
    pub handle_: MaybeHandle_Union_Smi_Cell,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_JSAny {
    pub handle_: MaybeHandle_JSAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_Numeric {
    pub handle_: MaybeHandle_Numeric,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_Number {
    pub handle_: MaybeHandle_Number,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_WasmGlobalObject {
    pub handle_: MaybeHandle_WasmGlobalObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_WasmInstanceObject {
    pub handle_: MaybeHandle_WasmInstanceObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_WasmMemoryObject {
    pub handle_: MaybeHandle_WasmMemoryObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_WasmModuleObject {
    pub handle_: MaybeHandle_WasmModuleObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_WasmSuspenderObject {
    pub handle_: MaybeHandle_WasmSuspenderObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_WasmTagObject {
    pub handle_: MaybeHandle_WasmTagObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_WasmTrustedInstanceData {
    pub handle_: MaybeHandle_WasmTrustedInstanceData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_WeakFixedArray {
    pub handle_: MaybeHandle_WeakFixedArray,
}

impl MaybeDirectHandle_AllocationSite {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_AllocationSite::new() } }
}

impl MaybeDirectHandle_ArrayList {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_ArrayList::new() } }
}

impl MaybeDirectHandle_BigInt {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_BigInt::new() } }
}

impl MaybeDirectHandle_BreakPoint {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_BreakPoint::new() } }
}

impl MaybeDirectHandle_Code {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_Code::new() } }
}

impl MaybeDirectHandle_CompilationCacheTable {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_CompilationCacheTable::new() } }
}

impl MaybeDirectHandle_Context {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_Context::new() } }
}

impl MaybeDirectHandle_EphemeronHashTable {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_EphemeronHashTable::new() } }
}

impl MaybeDirectHandle_FeedbackCell {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_FeedbackCell::new() } }
}

impl MaybeDirectHandle_FieldType {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_FieldType::new() } }
}

impl MaybeDirectHandle_FixedArray {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_FixedArray::new() } }
}

impl MaybeDirectHandle_ForInEnumeratorHolder {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_ForInEnumeratorHolder::new() } }
}

impl MaybeDirectHandle_GlobalDictionary {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_GlobalDictionary::new() } }
}

impl MaybeDirectHandle_HeapObject {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_HeapObject::new() } }
}

impl MaybeDirectHandle_InternalizedString {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_InternalizedString::new() } }
}

impl MaybeDirectHandle_JSArray {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_JSArray::new() } }
}

impl MaybeDirectHandle_JSArrayBuffer {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_JSArrayBuffer::new() } }
}

impl MaybeDirectHandle_JSArrayBufferView {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_JSArrayBufferView::new() } }
}

impl MaybeDirectHandle_JSDate {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_JSDate::new() } }
}

impl MaybeDirectHandle_JSDateTimeFormat {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_JSDateTimeFormat::new() } }
}

impl MaybeDirectHandle_JSDisplayNames {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_JSDisplayNames::new() } }
}

impl MaybeDirectHandle_JSDurationFormat {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_JSDurationFormat::new() } }
}

impl MaybeDirectHandle_JSFinalizationRegistry {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_JSFinalizationRegistry::new() } }
}

impl MaybeDirectHandle_JSFunction {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_JSFunction::new() } }
}

impl MaybeDirectHandle_JSGeneratorObject {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_JSGeneratorObject::new() } }
}

impl MaybeDirectHandle_JSGlobalProxy {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_JSGlobalProxy::new() } }
}

impl MaybeDirectHandle_JSListFormat {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_JSListFormat::new() } }
}

impl MaybeDirectHandle_JSLocale {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_JSLocale::new() } }
}

impl MaybeDirectHandle_JSMap {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_JSMap::new() } }
}

impl MaybeDirectHandle_JSNumberFormat {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_JSNumberFormat::new() } }
}

impl MaybeDirectHandle_JSObject {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_JSObject::new() } }
}

impl MaybeDirectHandle_JSPluralRules {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_JSPluralRules::new() } }
}

impl MaybeDirectHandle_JSPrimitiveWrapper {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_JSPrimitiveWrapper::new() } }
}

impl MaybeDirectHandle_JSPromise {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_JSPromise::new() } }
}

impl MaybeDirectHandle_JSRawJson {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_JSRawJson::new() } }
}

impl MaybeDirectHandle_JSReceiver {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_JSReceiver::new() } }
}

impl MaybeDirectHandle_JSRegExp {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_JSRegExp::new() } }
}

impl MaybeDirectHandle_JSRelativeTimeFormat {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_JSRelativeTimeFormat::new() } }
}

impl MaybeDirectHandle_JSSegmenter {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_JSSegmenter::new() } }
}

impl MaybeDirectHandle_JSSet {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_JSSet::new() } }
}

impl MaybeDirectHandle_JSV8BreakIterator {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_JSV8BreakIterator::new() } }
}

impl MaybeDirectHandle_Map {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_Map::new() } }
}

impl MaybeDirectHandle_Name {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_Name::new() } }
}

impl MaybeDirectHandle_NameDictionary {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_NameDictionary::new() } }
}

impl MaybeDirectHandle_NameToIndexHashTable {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_NameToIndexHashTable::new() } }
}

impl MaybeDirectHandle_NativeContext {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_NativeContext::new() } }
}

impl MaybeDirectHandle_NumberDictionary {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_NumberDictionary::new() } }
}

impl MaybeDirectHandle_Object {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_Object::new() } }
}

impl MaybeDirectHandle_ObjectHashSet {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_ObjectHashSet::new() } }
}

impl MaybeDirectHandle_ObjectHashTable {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_ObjectHashTable::new() } }
}

impl MaybeDirectHandle_ObjectTwoHashTable {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_ObjectTwoHashTable::new() } }
}

impl MaybeDirectHandle_RegExpData {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_RegExpData::new() } }
}

impl MaybeDirectHandle_RegisteredSymbolTable {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_RegisteredSymbolTable::new() } }
}

impl MaybeDirectHandle_ScopeInfo {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_ScopeInfo::new() } }
}

impl MaybeDirectHandle_Script {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_Script::new() } }
}

impl MaybeDirectHandle_SeqString {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_SeqString::new() } }
}

impl MaybeDirectHandle_SharedFunctionInfo {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_SharedFunctionInfo::new() } }
}

impl MaybeDirectHandle_SimpleNameDictionary {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_SimpleNameDictionary::new() } }
}

impl MaybeDirectHandle_SimpleNumberDictionary {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_SimpleNumberDictionary::new() } }
}

impl MaybeDirectHandle_String_ {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_String_::new() } }
}

impl MaybeDirectHandle_StringSet {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_StringSet::new() } }
}

impl MaybeDirectHandle_TrustedByteArray {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_TrustedByteArray::new() } }
}

impl MaybeDirectHandle_UncompiledData {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_UncompiledData::new() } }
}

impl MaybeDirectHandle_Union_ByteArray_FixedArray {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_Union_ByteArray_FixedArray::new() } }
}

impl MaybeDirectHandle_JSPrototype {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_JSPrototype::new() } }
}

impl MaybeDirectHandle_Union_Smi_Cell {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_Union_Smi_Cell::new() } }
}

impl MaybeDirectHandle_JSAny {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_JSAny::new() } }
}

impl MaybeDirectHandle_WasmInstanceObject {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_WasmInstanceObject::new() } }
}

impl MaybeDirectHandle_WasmMemoryObject {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_WasmMemoryObject::new() } }
}

impl MaybeDirectHandle_WasmModuleObject {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_WasmModuleObject::new() } }
}

impl MaybeDirectHandle_WasmSuspenderObject {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_WasmSuspenderObject::new() } }
}

impl MaybeDirectHandle_WasmTagObject {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_WasmTagObject::new() } }
}

impl MaybeDirectHandle_WeakFixedArray {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_WeakFixedArray::new() } }
}

impl MaybeDirectHandle_BigInt {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self { handle_: MaybeHandle_BigInt::new() } }
}

impl MaybeDirectHandle_FixedArray {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self { handle_: MaybeHandle_FixedArray::new() } }
}

impl MaybeDirectHandle_FixedArrayBase {
    #[inline(always)]
    pub unsafe fn new(p1: NullMaybeType) -> Self { Self { handle_: MaybeHandle_FixedArrayBase::new() } }
}

impl MaybeDirectHandle_GlobalDictionary {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self { handle_: MaybeHandle_GlobalDictionary::new() } }
}

impl MaybeDirectHandle_HeapObject {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self { handle_: MaybeHandle_HeapObject::new() } }
}

impl MaybeDirectHandle_JSArray {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self { handle_: MaybeHandle_JSArray::new() } }
}

impl MaybeDirectHandle_JSArrayBuffer {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self { handle_: MaybeHandle_JSArrayBuffer::new() } }
}

impl MaybeDirectHandle_JSBoundFunction {
    #[inline(always)]
    pub unsafe fn new(p1: NullMaybeType) -> Self { Self { handle_: MaybeHandle_JSBoundFunction::new() } }
}

impl MaybeDirectHandle_JSCollator {
    #[inline(always)]
    pub unsafe fn new(p1: NullMaybeType) -> Self { Self { handle_: MaybeHandle_JSCollator::new() } }
}

impl MaybeDirectHandle_JSDate {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self { handle_: MaybeHandle_JSDate::new() } }
}

impl MaybeDirectHandle_JSDateTimeFormat {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self { handle_: MaybeHandle_JSDateTimeFormat::new() } }
}

impl MaybeDirectHandle_JSDisplayNames {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self { handle_: MaybeHandle_JSDisplayNames::new() } }
}

impl MaybeDirectHandle_JSDurationFormat {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self { handle_: MaybeHandle_JSDurationFormat::new() } }
}

impl MaybeDirectHandle_JSFunction {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self { handle_: MaybeHandle_JSFunction::new() } }
}

impl MaybeDirectHandle_JSListFormat {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self { handle_: MaybeHandle_JSListFormat::new() } }
}

impl MaybeDirectHandle_JSLocale {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self { handle_: MaybeHandle_JSLocale::new() } }
}

impl MaybeDirectHandle_JSNumberFormat {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self { handle_: MaybeHandle_JSNumberFormat::new() } }
}

impl MaybeDirectHandle_JSObject {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self { handle_: MaybeHandle_JSObject::new() } }
}

impl MaybeDirectHandle_JSPluralRules {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self { handle_: MaybeHandle_JSPluralRules::new() } }
}

impl MaybeDirectHandle_JSProxy {
    #[inline(always)]
    pub unsafe fn new(p1: NullMaybeType) -> Self { Self { handle_: MaybeHandle_JSProxy::new() } }
}

impl MaybeDirectHandle_JSRawJson {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self { handle_: MaybeHandle_JSRawJson::new() } }
}

impl MaybeDirectHandle_JSReceiver {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self { handle_: MaybeHandle_JSReceiver::new() } }
}

impl MaybeDirectHandle_JSRegExp {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self { handle_: MaybeHandle_JSRegExp::new() } }
}

impl MaybeDirectHandle_JSRelativeTimeFormat {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self {
        Self { handle_: MaybeHandle_JSRelativeTimeFormat::new() }
    }
}

impl MaybeDirectHandle_JSSegmentDataObject {
    #[inline(always)]
    pub unsafe fn new(p1: NullMaybeType) -> Self { Self { handle_: MaybeHandle_JSSegmentDataObject::new() } }
}

impl MaybeDirectHandle_JSSegmenter {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self { handle_: MaybeHandle_JSSegmenter::new() } }
}

impl MaybeDirectHandle_JSTemporalDuration {
    #[inline(always)]
    pub unsafe fn new(p1: NullMaybeType) -> Self { Self { handle_: MaybeHandle_JSTemporalDuration::new() } }
}

impl MaybeDirectHandle_JSTemporalInstant {
    #[inline(always)]
    pub unsafe fn new(p1: NullMaybeType) -> Self { Self { handle_: MaybeHandle_JSTemporalInstant::new() } }
}

impl MaybeDirectHandle_JSTemporalPlainDate {
    #[inline(always)]
    pub unsafe fn new(p1: NullMaybeType) -> Self { Self { handle_: MaybeHandle_JSTemporalPlainDate::new() } }
}

impl MaybeDirectHandle_JSTemporalPlainDateTime {
    #[inline(always)]
    pub unsafe fn new(p1: NullMaybeType) -> Self { Self { handle_: MaybeHandle_JSTemporalPlainDateTime::new() } }
}

impl MaybeDirectHandle_JSTemporalPlainMonthDay {
    #[inline(always)]
    pub unsafe fn new(p1: NullMaybeType) -> Self { Self { handle_: MaybeHandle_JSTemporalPlainMonthDay::new() } }
}

impl MaybeDirectHandle_JSTemporalPlainTime {
    #[inline(always)]
    pub unsafe fn new(p1: NullMaybeType) -> Self { Self { handle_: MaybeHandle_JSTemporalPlainTime::new() } }
}

impl MaybeDirectHandle_JSTemporalPlainYearMonth {
    #[inline(always)]
    pub unsafe fn new(p1: NullMaybeType) -> Self { Self { handle_: MaybeHandle_JSTemporalPlainYearMonth::new() } }
}

impl MaybeDirectHandle_JSTemporalZonedDateTime {
    #[inline(always)]
    pub unsafe fn new(p1: NullMaybeType) -> Self { Self { handle_: MaybeHandle_JSTemporalZonedDateTime::new() } }
}

impl MaybeDirectHandle_JSTypedArray {
    #[inline(always)]
    pub unsafe fn new(p1: NullMaybeType) -> Self { Self { handle_: MaybeHandle_JSTypedArray::new() } }
}

impl MaybeDirectHandle_JSV8BreakIterator {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self {
        Self { handle_: MaybeHandle_JSV8BreakIterator::new() }
    }
}

impl MaybeDirectHandle_Name {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self { handle_: MaybeHandle_Name::new() } }
}

impl MaybeDirectHandle_NameDictionary {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self { handle_: MaybeHandle_NameDictionary::new() } }
}

impl MaybeDirectHandle_NativeContext {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self { handle_: MaybeHandle_NativeContext::new() } }
}

impl MaybeDirectHandle_Object {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self { handle_: MaybeHandle_Object::new() } }
}

impl MaybeDirectHandle_Oddball {
    #[inline(always)]
    pub unsafe fn new(p1: NullMaybeType) -> Self { Self { handle_: MaybeHandle_Oddball::new() } }
}

impl MaybeDirectHandle_Smi {
    #[inline(always)]
    pub unsafe fn new(p1: NullMaybeType) -> Self { Self { handle_: MaybeHandle_Smi::new() } }
}

impl MaybeDirectHandle_String_ {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self { handle_: MaybeHandle_String_::new() } }
}

impl MaybeDirectHandle_JSPrototype {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self { handle_: MaybeHandle_JSPrototype::new() } }
}

impl MaybeDirectHandle_cb1e {
    #[inline(always)]
    pub unsafe fn new(p1: NullMaybeType) -> Self { Self { handle_: MaybeHandle_f728::new() } }
}

impl MaybeDirectHandle_JSAny {
    #[inline(always)]
    pub unsafe fn new_NullMaybeType(p1: NullMaybeType) -> Self { Self { handle_: MaybeHandle_JSAny::new() } }
}

impl MaybeDirectHandle_Numeric {
    #[inline(always)]
    pub unsafe fn new(p1: NullMaybeType) -> Self { Self { handle_: MaybeHandle_Numeric::new() } }
}

impl MaybeDirectHandle_Number {
    #[inline(always)]
    pub unsafe fn new(p1: NullMaybeType) -> Self { Self { handle_: MaybeHandle_Number::new() } }
}

impl MaybeDirectHandle_AllocationSite {
    #[inline(always)]
    pub unsafe fn new_NullMaybeHandleType(p1: NullMaybeHandleType) -> Self {
        Self { handle_: MaybeHandle_AllocationSite::new() }
    }
}

impl MaybeDirectHandle_FixedArray {
    #[inline(always)]
    pub unsafe fn new_NullMaybeHandleType(p1: NullMaybeHandleType) -> Self {
        Self { handle_: MaybeHandle_FixedArray::new() }
    }
}

impl MaybeDirectHandle_JSTemporalZonedDateTime {
    #[inline(always)]
    pub unsafe fn new_NullMaybeHandleType(p1: NullMaybeHandleType) -> Self {
        Self { handle_: MaybeHandle_JSTemporalZonedDateTime::new() }
    }
}

impl MaybeDirectHandle_NativeContext {
    #[inline(always)]
    pub unsafe fn new_NullMaybeHandleType(p1: NullMaybeHandleType) -> Self {
        Self { handle_: MaybeHandle_NativeContext::new() }
    }
}

impl MaybeDirectHandle_ScopeInfo {
    #[inline(always)]
    pub unsafe fn new_NullMaybeHandleType(p1: NullMaybeHandleType) -> Self {
        Self { handle_: MaybeHandle_ScopeInfo::new() }
    }
}

impl MaybeDirectHandle_Script {
    #[inline(always)]
    pub unsafe fn new_NullMaybeHandleType(p1: NullMaybeHandleType) -> Self {
        Self { handle_: MaybeHandle_Script::new() }
    }
}

impl MaybeDirectHandle_String_ {
    #[inline(always)]
    pub unsafe fn new_NullMaybeHandleType(p1: NullMaybeHandleType) -> Self {
        Self { handle_: MaybeHandle_String_::new() }
    }
}

impl MaybeDirectHandle_Union_Smi_Cell {
    #[inline(always)]
    pub unsafe fn new_NullMaybeHandleType(p1: NullMaybeHandleType) -> Self {
        Self { handle_: MaybeHandle_Union_Smi_Cell::new() }
    }
}

impl MaybeDirectHandle_FixedArray {
    #[inline(always)]
    pub unsafe fn new_Tagged_FixedArray(object: Tagged_FixedArray, isolate: *mut Isolate) -> Self {
        Self { handle_: MaybeHandle_FixedArray::new_Tagged_FixedArray(object, isolate) }
    }
}

impl MaybeDirectHandle_Object {
    #[inline(always)]
    pub unsafe fn new_Tagged_Object(object: Tagged_Object, isolate: *mut Isolate) -> Self {
        Self { handle_: MaybeHandle_Object::new_Tagged_Object(object, isolate) }
    }
}

impl MaybeDirectHandle_AllocationSite {
    #[inline(always)]
    pub unsafe fn new_AllocationSite(handle: DirectHandle_AllocationSite) -> Self {
        Self { handle_: MaybeHandle_AllocationSite::new_AllocationSite(handle.handle_) }
    }
}

impl MaybeDirectHandle_ArrayList {
    #[inline(always)]
    pub unsafe fn new_ArrayList(handle: DirectHandle_ArrayList) -> Self {
        Self { handle_: MaybeHandle_ArrayList::new_ArrayList(handle.handle_) }
    }
}

impl MaybeDirectHandle_BigInt {
    #[inline(always)]
    pub unsafe fn new_BigInt_DirectHandle_BigInt(handle: DirectHandle_BigInt) -> Self {
        Self { handle_: MaybeHandle_BigInt::new_BigInt(handle.handle_) }
    }
}

impl MaybeDirectHandle_BreakPoint {
    #[inline(always)]
    pub unsafe fn new_BreakPoint(handle: DirectHandle_BreakPoint) -> Self {
        Self { handle_: MaybeHandle_BreakPoint::new_BreakPoint(handle.handle_) }
    }
}

impl MaybeDirectHandle_Code {
    #[inline(always)]
    pub unsafe fn new_Code_DirectHandle_Code(handle: DirectHandle_Code) -> Self {
        Self { handle_: MaybeHandle_Code::new_Code(handle.handle_) }
    }
}

impl MaybeDirectHandle_CompilationCacheTable {
    #[inline(always)]
    pub unsafe fn new_CompilationCacheTable(handle: DirectHandle_CompilationCacheTable) -> Self {
        Self { handle_: MaybeHandle_CompilationCacheTable::new_CompilationCacheTable(handle.handle_) }
    }
}

impl MaybeDirectHandle_Context {
    #[inline(always)]
    pub unsafe fn new_Context(handle: DirectHandle_Context) -> Self {
        Self { handle_: MaybeHandle_Context::new_Context(handle.handle_) }
    }
}

impl MaybeDirectHandle_EphemeronHashTable {
    #[inline(always)]
    pub unsafe fn new_EphemeronHashTable(handle: DirectHandle_EphemeronHashTable) -> Self {
        Self { handle_: MaybeHandle_EphemeronHashTable::new_EphemeronHashTable(handle.handle_) }
    }
}

impl MaybeDirectHandle_FeedbackCell {
    #[inline(always)]
    pub unsafe fn new_FeedbackCell(handle: DirectHandle_FeedbackCell) -> Self {
        Self { handle_: MaybeHandle_FeedbackCell::new_FeedbackCell(handle.handle_) }
    }
}

impl MaybeDirectHandle_FieldType {
    #[inline(always)]
    pub unsafe fn new_FieldType(handle: DirectHandle_FieldType) -> Self {
        Self { handle_: MaybeHandle_FieldType::new_FieldType(handle.handle_) }
    }
}

impl MaybeDirectHandle_FixedArray {
    #[inline(always)]
    pub unsafe fn new_FixedArray_DirectHandle_FixedArray(handle: DirectHandle_FixedArray) -> Self {
        Self { handle_: MaybeHandle_FixedArray::new_FixedArray(handle.handle_) }
    }
}

impl MaybeDirectHandle_FixedArrayBase {
    #[inline(always)]
    pub unsafe fn new_FixedArray(handle: DirectHandle_FixedArray) -> Self {
        Self { handle_: MaybeHandle_FixedArrayBase::new_FixedArray(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_FixedArrayBase_DirectHandle_FixedArrayBase(handle: DirectHandle_FixedArrayBase) -> Self {
        Self { handle_: MaybeHandle_FixedArrayBase::new_FixedArrayBase(handle.handle_) }
    }
}

impl MaybeDirectHandle_ForInEnumeratorHolder {
    #[inline(always)]
    pub unsafe fn new_ForInEnumeratorHolder(handle: DirectHandle_ForInEnumeratorHolder) -> Self {
        Self { handle_: MaybeHandle_ForInEnumeratorHolder::new_ForInEnumeratorHolder(handle.handle_) }
    }
}

impl MaybeDirectHandle_GlobalDictionary {
    #[inline(always)]
    pub unsafe fn new_GlobalDictionary(handle: DirectHandle_GlobalDictionary) -> Self {
        Self { handle_: MaybeHandle_GlobalDictionary::new_GlobalDictionary(handle.handle_) }
    }
}

impl MaybeDirectHandle_HeapObject {
    #[inline(always)]
    pub unsafe fn new_ForInEnumeratorHolder(handle: DirectHandle_ForInEnumeratorHolder) -> Self {
        Self { handle_: MaybeHandle_HeapObject::new_ForInEnumeratorHolder(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_FunctionTemplateInfo(handle: DirectHandle_FunctionTemplateInfo) -> Self {
        Self { handle_: MaybeHandle_HeapObject::new_FunctionTemplateInfo(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_HeapObject(handle: DirectHandle_HeapObject) -> Self {
        Self { handle_: MaybeHandle_HeapObject::new_HeapObject(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_Map(handle: DirectHandle_Map) -> Self {
        Self { handle_: MaybeHandle_HeapObject::new_Map(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_WasmCapiFunctionData(handle: DirectHandle_WasmCapiFunctionData) -> Self {
        Self { handle_: MaybeHandle_HeapObject::new_WasmCapiFunctionData(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_WasmExportedFunctionData(handle: DirectHandle_WasmExportedFunctionData) -> Self {
        Self { handle_: MaybeHandle_HeapObject::new_WasmExportedFunctionData(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_WasmResumeData(handle: DirectHandle_WasmResumeData) -> Self {
        Self { handle_: MaybeHandle_HeapObject::new_WasmResumeData(handle.handle_) }
    }
}

impl MaybeDirectHandle_InternalizedString {
    #[inline(always)]
    pub unsafe fn new_InternalizedString(handle: DirectHandle_InternalizedString) -> Self {
        Self { handle_: MaybeHandle_InternalizedString::new_InternalizedString(handle.handle_) }
    }
}

impl MaybeDirectHandle_JSArray {
    #[inline(always)]
    pub unsafe fn new_JSArray_DirectHandle_JSArray(handle: DirectHandle_JSArray) -> Self {
        Self { handle_: MaybeHandle_JSArray::new_JSArray(handle.handle_) }
    }
}

impl MaybeDirectHandle_JSArrayBuffer {
    #[inline(always)]
    pub unsafe fn new_JSArrayBuffer_DirectHandle_JSArrayBuffer(handle: DirectHandle_JSArrayBuffer) -> Self {
        Self { handle_: MaybeHandle_JSArrayBuffer::new_JSArrayBuffer(handle.handle_) }
    }
}

impl MaybeDirectHandle_JSArrayBufferView {
    #[inline(always)]
    pub unsafe fn new_JSDataViewOrRabGsabDataView(handle: DirectHandle_JSDataViewOrRabGsabDataView) -> Self {
        Self { handle_: MaybeHandle_JSArrayBufferView::new_JSDataViewOrRabGsabDataView(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_JSTypedArray(handle: DirectHandle_JSTypedArray) -> Self {
        Self { handle_: MaybeHandle_JSArrayBufferView::new_JSTypedArray(handle.handle_) }
    }
}

impl MaybeDirectHandle_JSBoundFunction {
    #[inline(always)]
    pub unsafe fn new_JSBoundFunction(handle: DirectHandle_JSBoundFunction) -> Self {
        Self { handle_: MaybeHandle_JSBoundFunction::new_JSBoundFunction(handle.handle_) }
    }
}

impl MaybeDirectHandle_JSDate {
    #[inline(always)]
    pub unsafe fn new_JSDate(handle: DirectHandle_JSDate) -> Self {
        Self { handle_: MaybeHandle_JSDate::new_JSDate(handle.handle_) }
    }
}

impl MaybeDirectHandle_JSDateTimeFormat {
    #[inline(always)]
    pub unsafe fn new_JSDateTimeFormat(handle: DirectHandle_JSDateTimeFormat) -> Self {
        Self { handle_: MaybeHandle_JSDateTimeFormat::new_JSDateTimeFormat(handle.handle_) }
    }
}

impl MaybeDirectHandle_JSDisplayNames {
    #[inline(always)]
    pub unsafe fn new_JSDisplayNames(handle: DirectHandle_JSDisplayNames) -> Self {
        Self { handle_: MaybeHandle_JSDisplayNames::new_JSDisplayNames(handle.handle_) }
    }
}

impl MaybeDirectHandle_JSDurationFormat {
    #[inline(always)]
    pub unsafe fn new_JSDurationFormat(handle: DirectHandle_JSDurationFormat) -> Self {
        Self { handle_: MaybeHandle_JSDurationFormat::new_JSDurationFormat(handle.handle_) }
    }
}

impl MaybeDirectHandle_JSFinalizationRegistry {
    #[inline(always)]
    pub unsafe fn new_JSFinalizationRegistry(handle: DirectHandle_JSFinalizationRegistry) -> Self {
        Self { handle_: MaybeHandle_JSFinalizationRegistry::new_JSFinalizationRegistry(handle.handle_) }
    }
}

impl MaybeDirectHandle_JSFunction {
    #[inline(always)]
    pub unsafe fn new_JSFunction_DirectHandle_JSFunction(handle: DirectHandle_JSFunction) -> Self {
        Self { handle_: MaybeHandle_JSFunction::new_JSFunction(handle.handle_) }
    }
}

impl MaybeDirectHandle_JSGeneratorObject {
    #[inline(always)]
    pub unsafe fn new_JSGeneratorObject(handle: DirectHandle_JSGeneratorObject) -> Self {
        Self { handle_: MaybeHandle_JSGeneratorObject::new_JSGeneratorObject(handle.handle_) }
    }
}

impl MaybeDirectHandle_JSGlobalProxy {
    #[inline(always)]
    pub unsafe fn new_JSGlobalProxy(handle: DirectHandle_JSGlobalProxy) -> Self {
        Self { handle_: MaybeHandle_JSGlobalProxy::new_JSGlobalProxy(handle.handle_) }
    }
}

impl MaybeDirectHandle_JSListFormat {
    #[inline(always)]
    pub unsafe fn new_JSListFormat(handle: DirectHandle_JSListFormat) -> Self {
        Self { handle_: MaybeHandle_JSListFormat::new_JSListFormat(handle.handle_) }
    }
}

impl MaybeDirectHandle_JSLocale {
    #[inline(always)]
    pub unsafe fn new_JSLocale(handle: DirectHandle_JSLocale) -> Self {
        Self { handle_: MaybeHandle_JSLocale::new_JSLocale(handle.handle_) }
    }
}

impl MaybeDirectHandle_JSMap {
    #[inline(always)]
    pub unsafe fn new_JSMap_DirectHandle_JSMap(handle: DirectHandle_JSMap) -> Self {
        Self { handle_: MaybeHandle_JSMap::new_JSMap(handle.handle_) }
    }
}

impl MaybeDirectHandle_JSNumberFormat {
    #[inline(always)]
    pub unsafe fn new_JSNumberFormat(handle: DirectHandle_JSNumberFormat) -> Self {
        Self { handle_: MaybeHandle_JSNumberFormat::new_JSNumberFormat(handle.handle_) }
    }
}

impl MaybeDirectHandle_JSObject {
    #[inline(always)]
    pub unsafe fn new_JSObject_DirectHandle_JSObject(handle: DirectHandle_JSObject) -> Self {
        Self { handle_: MaybeHandle_JSObject::new_JSObject(handle.handle_) }
    }
}

impl MaybeDirectHandle_JSPluralRules {
    #[inline(always)]
    pub unsafe fn new_JSPluralRules(handle: DirectHandle_JSPluralRules) -> Self {
        Self { handle_: MaybeHandle_JSPluralRules::new_JSPluralRules(handle.handle_) }
    }
}

impl MaybeDirectHandle_JSPrimitiveWrapper {
    #[inline(always)]
    pub unsafe fn new_JSPrimitiveWrapper(handle: DirectHandle_JSPrimitiveWrapper) -> Self {
        Self { handle_: MaybeHandle_JSPrimitiveWrapper::new_JSPrimitiveWrapper(handle.handle_) }
    }
}

impl MaybeDirectHandle_JSPromise {
    #[inline(always)]
    pub unsafe fn new_JSPromise(handle: DirectHandle_JSPromise) -> Self {
        Self { handle_: MaybeHandle_JSPromise::new_JSPromise(handle.handle_) }
    }
}

impl MaybeDirectHandle_JSRawJson {
    #[inline(always)]
    pub unsafe fn new_JSRawJson(handle: DirectHandle_JSRawJson) -> Self {
        Self { handle_: MaybeHandle_JSRawJson::new_JSRawJson(handle.handle_) }
    }
}

impl MaybeDirectHandle_JSReceiver {
    #[inline(always)]
    pub unsafe fn new_JSIteratorResult(handle: DirectHandle_JSIteratorResult) -> Self {
        Self { handle_: MaybeHandle_JSReceiver::new_JSIteratorResult(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_JSObject_DirectHandle_JSObject(handle: DirectHandle_JSObject) -> Self {
        Self { handle_: MaybeHandle_JSReceiver::new_JSObject(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_JSReceiver_DirectHandle_JSReceiver(handle: DirectHandle_JSReceiver) -> Self {
        Self { handle_: MaybeHandle_JSReceiver::new_JSReceiver(handle.handle_) }
    }
}

impl MaybeDirectHandle_JSRegExp {
    #[inline(always)]
    pub unsafe fn new_JSRegExp(handle: DirectHandle_JSRegExp) -> Self {
        Self { handle_: MaybeHandle_JSRegExp::new_JSRegExp(handle.handle_) }
    }
}

impl MaybeDirectHandle_JSRelativeTimeFormat {
    #[inline(always)]
    pub unsafe fn new_JSRelativeTimeFormat(handle: DirectHandle_JSRelativeTimeFormat) -> Self {
        Self { handle_: MaybeHandle_JSRelativeTimeFormat::new_JSRelativeTimeFormat(handle.handle_) }
    }
}

impl MaybeDirectHandle_JSSegmentDataObject {
    #[inline(always)]
    pub unsafe fn new_JSSegmentDataObject(handle: DirectHandle_JSSegmentDataObject) -> Self {
        Self { handle_: MaybeHandle_JSSegmentDataObject::new_JSSegmentDataObject(handle.handle_) }
    }
}

impl MaybeDirectHandle_JSSegmentIterator {
    #[inline(always)]
    pub unsafe fn new_JSSegmentIterator(handle: DirectHandle_JSSegmentIterator) -> Self {
        Self { handle_: MaybeHandle_JSSegmentIterator::new_JSSegmentIterator(handle.handle_) }
    }
}

impl MaybeDirectHandle_JSSegmenter {
    #[inline(always)]
    pub unsafe fn new_JSSegmenter(handle: DirectHandle_JSSegmenter) -> Self {
        Self { handle_: MaybeHandle_JSSegmenter::new_JSSegmenter(handle.handle_) }
    }
}

impl MaybeDirectHandle_JSSegments {
    #[inline(always)]
    pub unsafe fn new_JSSegments(handle: DirectHandle_JSSegments) -> Self {
        Self { handle_: MaybeHandle_JSSegments::new_JSSegments(handle.handle_) }
    }
}

impl MaybeDirectHandle_JSSet {
    #[inline(always)]
    pub unsafe fn new_JSSet_DirectHandle_JSSet(handle: DirectHandle_JSSet) -> Self {
        Self { handle_: MaybeHandle_JSSet::new_JSSet(handle.handle_) }
    }
}

impl MaybeDirectHandle_JSTemporalDuration {
    #[inline(always)]
    pub unsafe fn new_JSTemporalDuration(handle: DirectHandle_JSTemporalDuration) -> Self {
        Self { handle_: MaybeHandle_JSTemporalDuration::new_JSTemporalDuration(handle.handle_) }
    }
}

impl MaybeDirectHandle_JSTemporalInstant {
    #[inline(always)]
    pub unsafe fn new_JSTemporalInstant(handle: DirectHandle_JSTemporalInstant) -> Self {
        Self { handle_: MaybeHandle_JSTemporalInstant::new_JSTemporalInstant(handle.handle_) }
    }
}

impl MaybeDirectHandle_JSTemporalPlainDate {
    #[inline(always)]
    pub unsafe fn new_JSTemporalPlainDate(handle: DirectHandle_JSTemporalPlainDate) -> Self {
        Self { handle_: MaybeHandle_JSTemporalPlainDate::new_JSTemporalPlainDate(handle.handle_) }
    }
}

impl MaybeDirectHandle_JSTemporalPlainDateTime {
    #[inline(always)]
    pub unsafe fn new_JSTemporalPlainDateTime(handle: DirectHandle_JSTemporalPlainDateTime) -> Self {
        Self { handle_: MaybeHandle_JSTemporalPlainDateTime::new_JSTemporalPlainDateTime(handle.handle_) }
    }
}

impl MaybeDirectHandle_JSTemporalPlainMonthDay {
    #[inline(always)]
    pub unsafe fn new_JSTemporalPlainMonthDay(handle: DirectHandle_JSTemporalPlainMonthDay) -> Self {
        Self { handle_: MaybeHandle_JSTemporalPlainMonthDay::new_JSTemporalPlainMonthDay(handle.handle_) }
    }
}

impl MaybeDirectHandle_JSTemporalPlainTime {
    #[inline(always)]
    pub unsafe fn new_JSTemporalPlainTime(handle: DirectHandle_JSTemporalPlainTime) -> Self {
        Self { handle_: MaybeHandle_JSTemporalPlainTime::new_JSTemporalPlainTime(handle.handle_) }
    }
}

impl MaybeDirectHandle_JSTemporalPlainYearMonth {
    #[inline(always)]
    pub unsafe fn new_JSTemporalPlainYearMonth(handle: DirectHandle_JSTemporalPlainYearMonth) -> Self {
        Self { handle_: MaybeHandle_JSTemporalPlainYearMonth::new_JSTemporalPlainYearMonth(handle.handle_) }
    }
}

impl MaybeDirectHandle_JSTemporalZonedDateTime {
    #[inline(always)]
    pub unsafe fn new_JSTemporalZonedDateTime(handle: DirectHandle_JSTemporalZonedDateTime) -> Self {
        Self { handle_: MaybeHandle_JSTemporalZonedDateTime::new_JSTemporalZonedDateTime(handle.handle_) }
    }
}

impl MaybeDirectHandle_JSTypedArray {
    #[inline(always)]
    pub unsafe fn new_JSTypedArray(handle: DirectHandle_JSTypedArray) -> Self {
        Self { handle_: MaybeHandle_JSTypedArray::new_JSTypedArray(handle.handle_) }
    }
}

impl MaybeDirectHandle_JSV8BreakIterator {
    #[inline(always)]
    pub unsafe fn new_JSV8BreakIterator(handle: DirectHandle_JSV8BreakIterator) -> Self {
        Self { handle_: MaybeHandle_JSV8BreakIterator::new_JSV8BreakIterator(handle.handle_) }
    }
}

impl MaybeDirectHandle_Map {
    #[inline(always)]
    pub unsafe fn new_Map_DirectHandle_Map(handle: DirectHandle_Map) -> Self {
        Self { handle_: MaybeHandle_Map::new_Map(handle.handle_) }
    }
}

impl MaybeDirectHandle_Name {
    #[inline(always)]
    pub unsafe fn new_InternalizedString_DirectHandle_InternalizedString(
        handle: DirectHandle_InternalizedString,
    ) -> Self {
        Self { handle_: MaybeHandle_Name::new_InternalizedString(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_Name(handle: DirectHandle_Name) -> Self {
        Self { handle_: MaybeHandle_Name::new_Name(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_String_(handle: DirectHandle_String_) -> Self {
        Self { handle_: MaybeHandle_Name::new_String_(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_Symbol(handle: DirectHandle_Symbol) -> Self {
        Self { handle_: MaybeHandle_Name::new_Symbol(handle.handle_) }
    }
}

impl MaybeDirectHandle_NameDictionary {
    #[inline(always)]
    pub unsafe fn new_NameDictionary(handle: DirectHandle_NameDictionary) -> Self {
        Self { handle_: MaybeHandle_NameDictionary::new_NameDictionary(handle.handle_) }
    }
}

impl MaybeDirectHandle_NameToIndexHashTable {
    #[inline(always)]
    pub unsafe fn new_NameToIndexHashTable(handle: DirectHandle_NameToIndexHashTable) -> Self {
        Self { handle_: MaybeHandle_NameToIndexHashTable::new_NameToIndexHashTable(handle.handle_) }
    }
}

impl MaybeDirectHandle_NativeContext {
    #[inline(always)]
    pub unsafe fn new_NativeContext_DirectHandle_NativeContext(handle: DirectHandle_NativeContext) -> Self {
        Self { handle_: MaybeHandle_NativeContext::new_NativeContext(handle.handle_) }
    }
}

impl MaybeDirectHandle_NumberDictionary {
    #[inline(always)]
    pub unsafe fn new_NumberDictionary(handle: DirectHandle_NumberDictionary) -> Self {
        Self { handle_: MaybeHandle_NumberDictionary::new_NumberDictionary(handle.handle_) }
    }
}

impl MaybeDirectHandle_Object {
    #[inline(always)]
    pub unsafe fn new_AccessorPair(handle: DirectHandle_AccessorPair) -> Self {
        Self { handle_: MaybeHandle_Object::new_AccessorPair(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_CodeWrapper(handle: DirectHandle_CodeWrapper) -> Self {
        Self { handle_: MaybeHandle_Object::new_CodeWrapper(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_HeapObject(handle: DirectHandle_HeapObject) -> Self {
        Self { handle_: MaybeHandle_Object::new_HeapObject(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_JSArray(handle: DirectHandle_JSArray) -> Self {
        Self { handle_: MaybeHandle_Object::new_JSArray(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_JSFunction_DirectHandle_JSFunction(handle: DirectHandle_JSFunction) -> Self {
        Self { handle_: MaybeHandle_Object::new_JSFunction(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_JSObject_DirectHandle_JSObject(handle: DirectHandle_JSObject) -> Self {
        Self { handle_: MaybeHandle_Object::new_JSObject(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_JSReceiver(handle: DirectHandle_JSReceiver) -> Self {
        Self { handle_: MaybeHandle_Object::new_JSReceiver(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_JSRegExp(handle: DirectHandle_JSRegExp) -> Self {
        Self { handle_: MaybeHandle_Object::new_JSRegExp(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_JSTypedArray(handle: DirectHandle_JSTypedArray) -> Self {
        Self { handle_: MaybeHandle_Object::new_JSTypedArray(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_JSWrappedFunction(handle: DirectHandle_JSWrappedFunction) -> Self {
        Self { handle_: MaybeHandle_Object::new_JSWrappedFunction(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_Name_DirectHandle_Name(handle: DirectHandle_Name) -> Self {
        Self { handle_: MaybeHandle_Object::new_Name(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_Object_DirectHandle_Object(handle: DirectHandle_Object) -> Self {
        Self { handle_: MaybeHandle_Object::new_Object(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_RegExpMatchInfo(handle: DirectHandle_RegExpMatchInfo) -> Self {
        Self { handle_: MaybeHandle_Object::new_RegExpMatchInfo(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_SeqOneByteString(handle: DirectHandle_SeqOneByteString) -> Self {
        Self { handle_: MaybeHandle_Object::new_SeqOneByteString(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_SeqTwoByteString(handle: DirectHandle_SeqTwoByteString) -> Self {
        Self { handle_: MaybeHandle_Object::new_SeqTwoByteString(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_Smi(handle: DirectHandle_Smi) -> Self {
        Self { handle_: MaybeHandle_Object::new_Smi(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_String__DirectHandle_String_(handle: DirectHandle_String_) -> Self {
        Self { handle_: MaybeHandle_Object::new_String_(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_JSPrototype(handle: DirectHandle_JSPrototype) -> Self {
        Self { handle_: MaybeHandle_Object::new_JSPrototype(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_JSAny_DirectHandle_JSAny(handle: DirectHandle_JSAny) -> Self {
        Self { handle_: MaybeHandle_Object::new_JSAny(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_Number_DirectHandle_Number(handle: DirectHandle_Number) -> Self {
        Self { handle_: MaybeHandle_Object::new_Number(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_WasmCustomMap(handle: DirectHandle_WasmCustomMap) -> Self {
        Self { handle_: MaybeHandle_Object::new_WasmCustomMap(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_WasmFuncRef(handle: DirectHandle_WasmFuncRef) -> Self {
        Self { handle_: MaybeHandle_Object::new_WasmFuncRef(handle.handle_) }
    }
}

impl MaybeDirectHandle_ObjectHashSet {
    #[inline(always)]
    pub unsafe fn new_ObjectHashSet(handle: DirectHandle_ObjectHashSet) -> Self {
        Self { handle_: MaybeHandle_ObjectHashSet::new_ObjectHashSet(handle.handle_) }
    }
}

impl MaybeDirectHandle_ObjectHashTable {
    #[inline(always)]
    pub unsafe fn new_ObjectHashTable(handle: DirectHandle_ObjectHashTable) -> Self {
        Self { handle_: MaybeHandle_ObjectHashTable::new_ObjectHashTable(handle.handle_) }
    }
}

impl MaybeDirectHandle_ObjectTwoHashTable {
    #[inline(always)]
    pub unsafe fn new_ObjectTwoHashTable(handle: DirectHandle_ObjectTwoHashTable) -> Self {
        Self { handle_: MaybeHandle_ObjectTwoHashTable::new_ObjectTwoHashTable(handle.handle_) }
    }
}

impl MaybeDirectHandle_OrderedHashMap {
    #[inline(always)]
    pub unsafe fn new_OrderedHashMap_DirectHandle_OrderedHashMap(handle: DirectHandle_OrderedHashMap) -> Self {
        Self { handle_: MaybeHandle_OrderedHashMap::new_OrderedHashMap(handle.handle_) }
    }
}

impl MaybeDirectHandle_OrderedHashSet {
    #[inline(always)]
    pub unsafe fn new_OrderedHashSet_DirectHandle_OrderedHashSet(handle: DirectHandle_OrderedHashSet) -> Self {
        Self { handle_: MaybeHandle_OrderedHashSet::new_OrderedHashSet(handle.handle_) }
    }
}

impl MaybeDirectHandle_OrderedNameDictionary {
    #[inline(always)]
    pub unsafe fn new_OrderedNameDictionary_DirectHandle_OrderedNameDictionary(
        handle: DirectHandle_OrderedNameDictionary,
    ) -> Self {
        Self { handle_: MaybeHandle_OrderedNameDictionary::new_OrderedNameDictionary(handle.handle_) }
    }
}

impl MaybeDirectHandle_PrimitiveHeapObject {
    #[inline(always)]
    pub unsafe fn new_String_(handle: DirectHandle_String_) -> Self {
        Self { handle_: MaybeHandle_PrimitiveHeapObject::new_String_(handle.handle_) }
    }
}

impl MaybeDirectHandle_RegisteredSymbolTable {
    #[inline(always)]
    pub unsafe fn new_RegisteredSymbolTable(handle: DirectHandle_RegisteredSymbolTable) -> Self {
        Self { handle_: MaybeHandle_RegisteredSymbolTable::new_RegisteredSymbolTable(handle.handle_) }
    }
}

impl MaybeDirectHandle_ScopeInfo {
    #[inline(always)]
    pub unsafe fn new_ScopeInfo_DirectHandle_ScopeInfo(handle: DirectHandle_ScopeInfo) -> Self {
        Self { handle_: MaybeHandle_ScopeInfo::new_ScopeInfo(handle.handle_) }
    }
}

impl MaybeDirectHandle_Script {
    #[inline(always)]
    pub unsafe fn new_Script_DirectHandle_Script(handle: DirectHandle_Script) -> Self {
        Self { handle_: MaybeHandle_Script::new_Script(handle.handle_) }
    }
}

impl MaybeDirectHandle_SharedFunctionInfo {
    #[inline(always)]
    pub unsafe fn new_SharedFunctionInfo_DirectHandle_SharedFunctionInfo(
        handle: DirectHandle_SharedFunctionInfo,
    ) -> Self {
        Self { handle_: MaybeHandle_SharedFunctionInfo::new_SharedFunctionInfo(handle.handle_) }
    }
}

impl MaybeDirectHandle_SimpleNameDictionary {
    #[inline(always)]
    pub unsafe fn new_SimpleNameDictionary(handle: DirectHandle_SimpleNameDictionary) -> Self {
        Self { handle_: MaybeHandle_SimpleNameDictionary::new_SimpleNameDictionary(handle.handle_) }
    }
}

impl MaybeDirectHandle_SimpleNumberDictionary {
    #[inline(always)]
    pub unsafe fn new_SimpleNumberDictionary(handle: DirectHandle_SimpleNumberDictionary) -> Self {
        Self { handle_: MaybeHandle_SimpleNumberDictionary::new_SimpleNumberDictionary(handle.handle_) }
    }
}

impl MaybeDirectHandle_Smi {
    #[inline(always)]
    pub unsafe fn new_Smi(handle: DirectHandle_Smi) -> Self {
        Self { handle_: MaybeHandle_Smi::new_Smi(handle.handle_) }
    }
}

impl MaybeDirectHandle_String_ {
    #[inline(always)]
    pub unsafe fn new_SeqOneByteString_DirectHandle_SeqOneByteString(handle: DirectHandle_SeqOneByteString) -> Self {
        Self { handle_: MaybeHandle_String_::new_SeqOneByteString(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_SeqTwoByteString(handle: DirectHandle_SeqTwoByteString) -> Self {
        Self { handle_: MaybeHandle_String_::new_SeqTwoByteString(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_String__DirectHandle_String_(handle: DirectHandle_String_) -> Self {
        Self { handle_: MaybeHandle_String_::new_String_(handle.handle_) }
    }
}

impl MaybeDirectHandle_StringSet {
    #[inline(always)]
    pub unsafe fn new_StringSet(handle: DirectHandle_StringSet) -> Self {
        Self { handle_: MaybeHandle_StringSet::new_StringSet(handle.handle_) }
    }
}

impl MaybeDirectHandle_TrustedByteArray {
    #[inline(always)]
    pub unsafe fn new_TrustedByteArray_DirectHandle_TrustedByteArray(handle: DirectHandle_TrustedByteArray) -> Self {
        Self { handle_: MaybeHandle_TrustedByteArray::new_TrustedByteArray(handle.handle_) }
    }
}

impl MaybeDirectHandle_UncompiledData {
    #[inline(always)]
    pub unsafe fn new_0d02(handle: DirectHandle_8f68) -> Self {
        Self { handle_: MaybeHandle_UncompiledData::new_4c30(handle.handle_) }
    }
}

impl MaybeDirectHandle_Union_ByteArray_FixedArray {
    #[inline(always)]
    pub unsafe fn new_Union_ByteArray_FixedArray(handle: DirectHandle_Union_ByteArray_FixedArray) -> Self {
        Self { handle_: MaybeHandle_Union_ByteArray_FixedArray::new_Union_ByteArray_FixedArray(handle.handle_) }
    }
}

impl MaybeDirectHandle_JSPrototype {
    #[inline(always)]
    pub unsafe fn new_JSPrototype(handle: DirectHandle_JSPrototype) -> Self {
        Self { handle_: MaybeHandle_JSPrototype::new_JSPrototype(handle.handle_) }
    }
}

impl MaybeDirectHandle_Union_Smi_Cell {
    #[inline(always)]
    pub unsafe fn new_Union_Smi_Cell(handle: DirectHandle_Union_Smi_Cell) -> Self {
        Self { handle_: MaybeHandle_Union_Smi_Cell::new_Union_Smi_Cell(handle.handle_) }
    }
}

impl MaybeDirectHandle_JSAny {
    #[inline(always)]
    pub unsafe fn new_JSAny_DirectHandle_JSAny(handle: DirectHandle_JSAny) -> Self {
        Self { handle_: MaybeHandle_JSAny::new_JSAny(handle.handle_) }
    }
}

impl MaybeDirectHandle_Numeric {
    #[inline(always)]
    pub unsafe fn new_BigInt(handle: DirectHandle_BigInt) -> Self {
        Self { handle_: MaybeHandle_Numeric::new_BigInt(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_Number_DirectHandle_Number(handle: DirectHandle_Number) -> Self {
        Self { handle_: MaybeHandle_Numeric::new_Number(handle.handle_) }
    }
}

impl MaybeDirectHandle_Number {
    #[inline(always)]
    pub unsafe fn new_Smi(handle: DirectHandle_Smi) -> Self {
        Self { handle_: MaybeHandle_Number::new_Smi(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_Number_DirectHandle_Number(handle: DirectHandle_Number) -> Self {
        Self { handle_: MaybeHandle_Number::new_Number(handle.handle_) }
    }
}

impl MaybeDirectHandle_WasmGlobalObject {
    #[inline(always)]
    pub unsafe fn new_WasmGlobalObject(handle: DirectHandle_WasmGlobalObject) -> Self {
        Self { handle_: MaybeHandle_WasmGlobalObject::new_WasmGlobalObject(handle.handle_) }
    }
}

impl MaybeDirectHandle_WasmInstanceObject {
    #[inline(always)]
    pub unsafe fn new_WasmInstanceObject(handle: DirectHandle_WasmInstanceObject) -> Self {
        Self { handle_: MaybeHandle_WasmInstanceObject::new_WasmInstanceObject(handle.handle_) }
    }
}

impl MaybeDirectHandle_WasmMemoryObject {
    #[inline(always)]
    pub unsafe fn new_WasmMemoryObject(handle: DirectHandle_WasmMemoryObject) -> Self {
        Self { handle_: MaybeHandle_WasmMemoryObject::new_WasmMemoryObject(handle.handle_) }
    }
}

impl MaybeDirectHandle_WasmModuleObject {
    #[inline(always)]
    pub unsafe fn new_WasmModuleObject(handle: DirectHandle_WasmModuleObject) -> Self {
        Self { handle_: MaybeHandle_WasmModuleObject::new_WasmModuleObject(handle.handle_) }
    }
}

impl MaybeDirectHandle_WasmSuspenderObject {
    #[inline(always)]
    pub unsafe fn new_WasmSuspenderObject(handle: DirectHandle_WasmSuspenderObject) -> Self {
        Self { handle_: MaybeHandle_WasmSuspenderObject::new_WasmSuspenderObject(handle.handle_) }
    }
}

impl MaybeDirectHandle_WasmTagObject {
    #[inline(always)]
    pub unsafe fn new_WasmTagObject(handle: DirectHandle_WasmTagObject) -> Self {
        Self { handle_: MaybeHandle_WasmTagObject::new_WasmTagObject(handle.handle_) }
    }
}

impl MaybeDirectHandle_WasmTrustedInstanceData {
    #[inline(always)]
    pub unsafe fn new_WasmTrustedInstanceData(handle: DirectHandle_WasmTrustedInstanceData) -> Self {
        Self { handle_: MaybeHandle_WasmTrustedInstanceData::new_WasmTrustedInstanceData(handle.handle_) }
    }
}

impl MaybeDirectHandle_WeakFixedArray {
    #[inline(always)]
    pub unsafe fn new_WeakFixedArray(handle: DirectHandle_WeakFixedArray) -> Self {
        Self { handle_: MaybeHandle_WeakFixedArray::new_WeakFixedArray(handle.handle_) }
    }
}

impl MaybeDirectHandle_BigInt {
    #[inline(always)]
    pub unsafe fn new_BigInt(handle: Handle_BigInt) -> Self { Self { handle_: MaybeHandle_BigInt::new_BigInt(handle) } }
}

impl MaybeDirectHandle_FixedArray {
    #[inline(always)]
    pub unsafe fn new_FixedArray(handle: Handle_FixedArray) -> Self {
        Self { handle_: MaybeHandle_FixedArray::new_FixedArray(handle) }
    }
}

impl MaybeDirectHandle_FixedArrayBase {
    #[inline(always)]
    pub unsafe fn new_FixedArrayBase(handle: Handle_FixedArrayBase) -> Self {
        Self { handle_: MaybeHandle_FixedArrayBase::new_FixedArrayBase(handle) }
    }
}

impl MaybeDirectHandle_HeapObject {
    #[inline(always)]
    pub unsafe fn new_FixedArray(handle: Handle_FixedArray) -> Self {
        Self { handle_: MaybeHandle_HeapObject::new_FixedArray(handle) }
    }
}

impl MaybeDirectHandle_JSArray {
    #[inline(always)]
    pub unsafe fn new_JSArray(handle: Handle_JSArray) -> Self {
        Self { handle_: MaybeHandle_JSArray::new_JSArray(handle) }
    }
}

impl MaybeDirectHandle_JSFunction {
    #[inline(always)]
    pub unsafe fn new_JSFunction(handle: Handle_JSFunction) -> Self {
        Self { handle_: MaybeHandle_JSFunction::new_JSFunction(handle) }
    }
}

impl MaybeDirectHandle_JSObject {
    #[inline(always)]
    pub unsafe fn new_JSObject(handle: Handle_JSObject) -> Self {
        Self { handle_: MaybeHandle_JSObject::new_JSObject(handle) }
    }
}

impl MaybeDirectHandle_JSProxy {
    #[inline(always)]
    pub unsafe fn new_JSProxy(handle: Handle_JSProxy) -> Self {
        Self { handle_: MaybeHandle_JSProxy::new_JSProxy(handle) }
    }
}

impl MaybeDirectHandle_JSReceiver {
    #[inline(always)]
    pub unsafe fn new_JSGlobalProxy(handle: Handle_JSGlobalProxy) -> Self {
        Self { handle_: MaybeHandle_JSReceiver::new_JSGlobalProxy(handle) }
    }

    #[inline(always)]
    pub unsafe fn new_JSObject(handle: Handle_JSObject) -> Self {
        Self { handle_: MaybeHandle_JSReceiver::new_JSObject(handle) }
    }

    #[inline(always)]
    pub unsafe fn new_JSReceiver(handle: Handle_JSReceiver) -> Self {
        Self { handle_: MaybeHandle_JSReceiver::new_JSReceiver(handle) }
    }
}

impl MaybeDirectHandle_Map {
    #[inline(always)]
    pub unsafe fn new_Map(handle: Handle_Map) -> Self { Self { handle_: MaybeHandle_Map::new_Map(handle) } }
}

impl MaybeDirectHandle_Name {
    #[inline(always)]
    pub unsafe fn new_InternalizedString(handle: Handle_InternalizedString) -> Self {
        Self { handle_: MaybeHandle_Name::new_InternalizedString(handle) }
    }
}

impl MaybeDirectHandle_NativeContext {
    #[inline(always)]
    pub unsafe fn new_NativeContext(handle: Handle_NativeContext) -> Self {
        Self { handle_: MaybeHandle_NativeContext::new_NativeContext(handle) }
    }
}

impl MaybeDirectHandle_Object {
    #[inline(always)]
    pub unsafe fn new_Boolean(handle: Handle_Boolean) -> Self {
        Self { handle_: MaybeHandle_Object::new_Boolean(handle) }
    }

    #[inline(always)]
    pub unsafe fn new_False(handle: Handle_False) -> Self { Self { handle_: MaybeHandle_Object::new_False(handle) } }

    #[inline(always)]
    pub unsafe fn new_HeapNumber(handle: Handle_HeapNumber) -> Self {
        Self { handle_: MaybeHandle_Object::new_HeapNumber(handle) }
    }

    #[inline(always)]
    pub unsafe fn new_JSObject(handle: Handle_JSObject) -> Self {
        Self { handle_: MaybeHandle_Object::new_JSObject(handle) }
    }

    #[inline(always)]
    pub unsafe fn new_Name(handle: Handle_Name) -> Self { Self { handle_: MaybeHandle_Object::new_Name(handle) } }

    #[inline(always)]
    pub unsafe fn new_Null(handle: Handle_Null) -> Self { Self { handle_: MaybeHandle_Object::new_Null(handle) } }

    #[inline(always)]
    pub unsafe fn new_Object(handle: Handle_Object) -> Self { Self { handle_: MaybeHandle_Object::new_Object(handle) } }

    #[inline(always)]
    pub unsafe fn new_String_(handle: Handle_String_) -> Self {
        Self { handle_: MaybeHandle_Object::new_String_(handle) }
    }

    #[inline(always)]
    pub unsafe fn new_True(handle: Handle_True) -> Self { Self { handle_: MaybeHandle_Object::new_True(handle) } }

    #[inline(always)]
    pub unsafe fn new_Undefined(handle: Handle_Undefined) -> Self {
        Self { handle_: MaybeHandle_Object::new_Undefined(handle) }
    }

    #[inline(always)]
    pub unsafe fn new_JSAny(handle: Handle_JSAny) -> Self { Self { handle_: MaybeHandle_Object::new_JSAny(handle) } }

    #[inline(always)]
    pub unsafe fn new_Number(handle: Handle_Number) -> Self { Self { handle_: MaybeHandle_Object::new_Number(handle) } }
}

impl MaybeDirectHandle_Oddball {
    #[inline(always)]
    pub unsafe fn new_Boolean(handle: Handle_Boolean) -> Self {
        Self { handle_: MaybeHandle_Oddball::new_Boolean(handle) }
    }
}

impl MaybeDirectHandle_PrimitiveHeapObject {
    #[inline(always)]
    pub unsafe fn new_Undefined(handle: Handle_Undefined) -> Self {
        Self { handle_: MaybeHandle_PrimitiveHeapObject::new_Undefined(handle) }
    }
}

impl MaybeDirectHandle_RegExpData {
    #[inline(always)]
    pub unsafe fn new_RegExpData(handle: Handle_RegExpData) -> Self {
        Self { handle_: MaybeHandle_RegExpData::new_RegExpData(handle) }
    }
}

impl MaybeDirectHandle_ScopeInfo {
    #[inline(always)]
    pub unsafe fn new_ScopeInfo(handle: Handle_ScopeInfo) -> Self {
        Self { handle_: MaybeHandle_ScopeInfo::new_ScopeInfo(handle) }
    }
}

impl MaybeDirectHandle_SharedFunctionInfo {
    #[inline(always)]
    pub unsafe fn new_SharedFunctionInfo(handle: Handle_SharedFunctionInfo) -> Self {
        Self { handle_: MaybeHandle_SharedFunctionInfo::new_SharedFunctionInfo(handle) }
    }
}

impl MaybeDirectHandle_String_ {
    #[inline(always)]
    pub unsafe fn new_InternalizedString(handle: Handle_InternalizedString) -> Self {
        Self { handle_: MaybeHandle_String_::new_InternalizedString(handle) }
    }

    #[inline(always)]
    pub unsafe fn new_SeqOneByteString(handle: Handle_SeqOneByteString) -> Self {
        Self { handle_: MaybeHandle_String_::new_SeqOneByteString(handle) }
    }

    #[inline(always)]
    pub unsafe fn new_String_(handle: Handle_String_) -> Self {
        Self { handle_: MaybeHandle_String_::new_String_(handle) }
    }
}

impl MaybeDirectHandle_cb1e {
    #[inline(always)]
    pub unsafe fn new_Null(handle: Handle_Null) -> Self { Self { handle_: MaybeHandle_f728::new_Null(handle) } }
}

impl MaybeDirectHandle_JSAny {
    #[inline(always)]
    pub unsafe fn new_InternalizedString(handle: Handle_InternalizedString) -> Self {
        Self { handle_: MaybeHandle_JSAny::new_InternalizedString(handle) }
    }
}

impl MaybeDirectHandle_Numeric {
    #[inline(always)]
    pub unsafe fn new_Number(handle: Handle_Number) -> Self {
        Self { handle_: MaybeHandle_Numeric::new_Number(handle) }
    }
}

impl MaybeDirectHandle_Number {
    #[inline(always)]
    pub unsafe fn new_Number(handle: Handle_Number) -> Self { Self { handle_: MaybeHandle_Number::new_Number(handle) } }
}

impl MaybeDirectHandle_JSObject {
    #[inline(always)]
    pub unsafe fn new_JSArray(handle: MaybeDirectHandle_JSArray) -> Self {
        Self { handle_: MaybeHandle_JSObject::new_JSArray(handle.handle_) }
    }
}

impl MaybeDirectHandle_Name {
    #[inline(always)]
    pub unsafe fn new_String__MaybeDirectHandle_String_(handle: MaybeDirectHandle_String_) -> Self {
        Self { handle_: MaybeHandle_Name::new_String__MaybeHandle_String_(handle.handle_) }
    }
}

impl MaybeDirectHandle_Object {
    #[inline(always)]
    pub unsafe fn new_BigInt(handle: MaybeDirectHandle_BigInt) -> Self {
        Self { handle_: MaybeHandle_Object::new_BigInt(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_HeapObject_MaybeDirectHandle_HeapObject(handle: MaybeDirectHandle_HeapObject) -> Self {
        Self { handle_: MaybeHandle_Object::new_HeapObject_MaybeHandle_HeapObject(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_JSArray_MaybeDirectHandle_JSArray(handle: MaybeDirectHandle_JSArray) -> Self {
        Self { handle_: MaybeHandle_Object::new_JSArray_MaybeHandle_JSArray(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_JSArrayBuffer(handle: MaybeDirectHandle_JSArrayBuffer) -> Self {
        Self { handle_: MaybeHandle_Object::new_JSArrayBuffer(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_JSArrayBufferView(handle: MaybeDirectHandle_JSArrayBufferView) -> Self {
        Self { handle_: MaybeHandle_Object::new_JSArrayBufferView(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_JSDate(handle: MaybeDirectHandle_JSDate) -> Self {
        Self { handle_: MaybeHandle_Object::new_JSDate(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_JSMap(handle: MaybeDirectHandle_JSMap) -> Self {
        Self { handle_: MaybeHandle_Object::new_JSMap(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_JSObject_MaybeDirectHandle_JSObject(handle: MaybeDirectHandle_JSObject) -> Self {
        Self { handle_: MaybeHandle_Object::new_JSObject_MaybeHandle_JSObject(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_JSPrimitiveWrapper(handle: MaybeDirectHandle_JSPrimitiveWrapper) -> Self {
        Self { handle_: MaybeHandle_Object::new_JSPrimitiveWrapper(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_JSReceiver_MaybeDirectHandle_JSReceiver(handle: MaybeDirectHandle_JSReceiver) -> Self {
        Self { handle_: MaybeHandle_Object::new_JSReceiver_MaybeHandle_JSReceiver(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_JSRegExp_MaybeDirectHandle_JSRegExp(handle: MaybeDirectHandle_JSRegExp) -> Self {
        Self { handle_: MaybeHandle_Object::new_JSRegExp_MaybeHandle_JSRegExp(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_JSSegmentDataObject(handle: MaybeDirectHandle_JSSegmentDataObject) -> Self {
        Self { handle_: MaybeHandle_Object::new_JSSegmentDataObject(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_JSSet(handle: MaybeDirectHandle_JSSet) -> Self {
        Self { handle_: MaybeHandle_Object::new_JSSet(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_String__MaybeDirectHandle_String_(handle: MaybeDirectHandle_String_) -> Self {
        Self { handle_: MaybeHandle_Object::new_String__MaybeHandle_String_(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_Numeric(handle: MaybeDirectHandle_Numeric) -> Self {
        Self { handle_: MaybeHandle_Object::new_Numeric(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_Number_MaybeDirectHandle_Number(handle: MaybeDirectHandle_Number) -> Self {
        Self { handle_: MaybeHandle_Object::new_Number_MaybeHandle_Number(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_WasmMemoryObject(handle: MaybeDirectHandle_WasmMemoryObject) -> Self {
        Self { handle_: MaybeHandle_Object::new_WasmMemoryObject(handle.handle_) }
    }
}

impl MaybeDirectHandle_PrimitiveHeapObject {
    #[inline(always)]
    pub unsafe fn new_String__MaybeDirectHandle_String_(handle: MaybeDirectHandle_String_) -> Self {
        Self { handle_: MaybeHandle_PrimitiveHeapObject::new_String__MaybeHandle_String_(handle.handle_) }
    }
}

impl MaybeDirectHandle_cb1e {
    #[inline(always)]
    pub unsafe fn new_JSTemporalZonedDateTime(handle: MaybeDirectHandle_JSTemporalZonedDateTime) -> Self {
        Self { handle_: MaybeHandle_f728::new_JSTemporalZonedDateTime(handle.handle_) }
    }
}

impl MaybeDirectHandle_JSAny {
    #[inline(always)]
    pub unsafe fn new_JSReceiver(handle: MaybeDirectHandle_JSReceiver) -> Self {
        Self { handle_: MaybeHandle_JSAny::new_JSReceiver(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_String_(handle: MaybeDirectHandle_String_) -> Self {
        Self { handle_: MaybeHandle_JSAny::new_String_(handle.handle_) }
    }
}

impl MaybeDirectHandle_BigInt {
    #[inline(always)]
    pub unsafe fn new_BigInt_MaybeHandle_BigInt(handle: MaybeHandle_BigInt) -> Self { Self { handle_: handle } }
}

impl MaybeDirectHandle_Code {
    #[inline(always)]
    pub unsafe fn new_Code(handle: MaybeHandle_Code) -> Self { Self { handle_: handle } }
}

impl MaybeDirectHandle_CoverageInfo {
    #[inline(always)]
    pub unsafe fn new_CoverageInfo(handle: MaybeHandle_CoverageInfo) -> Self { Self { handle_: handle } }
}

impl MaybeDirectHandle_FixedArray {
    #[inline(always)]
    pub unsafe fn new_FixedArray_MaybeHandle_FixedArray(handle: MaybeHandle_FixedArray) -> Self {
        Self { handle_: handle }
    }
}

impl MaybeDirectHandle_JSArrayBuffer {
    #[inline(always)]
    pub unsafe fn new_JSArrayBuffer(handle: MaybeHandle_JSArrayBuffer) -> Self { Self { handle_: handle } }
}

impl MaybeDirectHandle_JSCollator {
    #[inline(always)]
    pub unsafe fn new_JSCollator(handle: MaybeHandle_JSCollator) -> Self { Self { handle_: handle } }
}

impl MaybeDirectHandle_JSFunction {
    #[inline(always)]
    pub unsafe fn new_JSFunction_MaybeHandle_JSFunction(handle: MaybeHandle_JSFunction) -> Self {
        Self { handle_: handle }
    }
}

impl MaybeDirectHandle_JSMap {
    #[inline(always)]
    pub unsafe fn new_JSMap(handle: MaybeHandle_JSMap) -> Self { Self { handle_: handle } }
}

impl MaybeDirectHandle_JSObject {
    #[inline(always)]
    pub unsafe fn new_JSObject_MaybeHandle_JSObject(handle: MaybeHandle_JSObject) -> Self { Self { handle_: handle } }
}

impl MaybeDirectHandle_JSReceiver {
    #[inline(always)]
    pub unsafe fn new_JSReceiver_MaybeHandle_JSReceiver(handle: MaybeHandle_JSReceiver) -> Self {
        Self { handle_: handle }
    }
}

impl MaybeDirectHandle_JSSet {
    #[inline(always)]
    pub unsafe fn new_JSSet(handle: MaybeHandle_JSSet) -> Self { Self { handle_: handle } }
}

impl MaybeDirectHandle_Map {
    #[inline(always)]
    pub unsafe fn new_Map_MaybeHandle_Map(handle: MaybeHandle_Map) -> Self { Self { handle_: handle } }
}

impl MaybeDirectHandle_Object {
    #[inline(always)]
    pub unsafe fn new_JSFunction(handle: MaybeHandle_JSFunction) -> Self {
        Self { handle_: MaybeHandle_Object::new_JSFunction_MaybeHandle_JSFunction(handle) }
    }

    #[inline(always)]
    pub unsafe fn new_JSObject_MaybeHandle_JSObject(handle: MaybeHandle_JSObject) -> Self {
        Self { handle_: MaybeHandle_Object::new_JSObject_MaybeHandle_JSObject(handle) }
    }

    #[inline(always)]
    pub unsafe fn new_Object_MaybeHandle_Object(handle: MaybeHandle_Object) -> Self { Self { handle_: handle } }

    #[inline(always)]
    pub unsafe fn new_String__MaybeHandle_String_(handle: MaybeHandle_String_) -> Self {
        Self { handle_: MaybeHandle_Object::new_String__MaybeHandle_String_(handle) }
    }
}

impl MaybeDirectHandle_OrderedHashMap {
    #[inline(always)]
    pub unsafe fn new_OrderedHashMap(handle: MaybeHandle_OrderedHashMap) -> Self { Self { handle_: handle } }
}

impl MaybeDirectHandle_OrderedHashSet {
    #[inline(always)]
    pub unsafe fn new_OrderedHashSet(handle: MaybeHandle_OrderedHashSet) -> Self { Self { handle_: handle } }
}

impl MaybeDirectHandle_OrderedNameDictionary {
    #[inline(always)]
    pub unsafe fn new_OrderedNameDictionary(handle: MaybeHandle_OrderedNameDictionary) -> Self {
        Self { handle_: handle }
    }
}

impl MaybeDirectHandle_ScopeInfo {
    #[inline(always)]
    pub unsafe fn new_ScopeInfo_MaybeHandle_ScopeInfo(handle: MaybeHandle_ScopeInfo) -> Self {
        Self { handle_: handle }
    }
}

impl MaybeDirectHandle_Script {
    #[inline(always)]
    pub unsafe fn new_Script_MaybeHandle_Script(handle: MaybeHandle_Script) -> Self { Self { handle_: handle } }
}

impl MaybeDirectHandle_SeqOneByteString {
    #[inline(always)]
    pub unsafe fn new_SeqOneByteString(handle: MaybeHandle_SeqOneByteString) -> Self { Self { handle_: handle } }
}

impl MaybeDirectHandle_SeqString {
    #[inline(always)]
    pub unsafe fn new_SeqOneByteString(handle: MaybeHandle_SeqOneByteString) -> Self {
        Self { handle_: MaybeHandle_SeqString::new_SeqOneByteString(handle) }
    }

    #[inline(always)]
    pub unsafe fn new_SeqTwoByteString(handle: MaybeHandle_SeqTwoByteString) -> Self {
        Self { handle_: MaybeHandle_SeqString::new_SeqTwoByteString(handle) }
    }
}

impl MaybeDirectHandle_SeqTwoByteString {
    #[inline(always)]
    pub unsafe fn new_SeqTwoByteString(handle: MaybeHandle_SeqTwoByteString) -> Self { Self { handle_: handle } }
}

impl MaybeDirectHandle_SharedFunctionInfo {
    #[inline(always)]
    pub unsafe fn new_SharedFunctionInfo_MaybeHandle_SharedFunctionInfo(
        handle: MaybeHandle_SharedFunctionInfo,
    ) -> Self {
        Self { handle_: handle }
    }
}

impl MaybeDirectHandle_String_ {
    #[inline(always)]
    pub unsafe fn new_String__MaybeHandle_String_(handle: MaybeHandle_String_) -> Self { Self { handle_: handle } }
}

impl MaybeDirectHandle_JSAny {
    #[inline(always)]
    pub unsafe fn new_JSAny(handle: MaybeHandle_JSAny) -> Self { Self { handle_: handle } }
}

impl MaybeDirectHandle_Object {
    #[inline(always)]
    pub unsafe fn Assert(self) {}

    #[inline(always)]
    pub unsafe fn Check(self) { self.handle_.Check(); }
}

impl MaybeDirectHandle_AllocationSite {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> DirectHandle_AllocationSite {
        DirectHandle_AllocationSite::new_AllocationSite(self.handle_.ToHandleChecked())
    }
}

impl MaybeDirectHandle_Code {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> DirectHandle_Code {
        DirectHandle_Code::new_Code(self.handle_.ToHandleChecked())
    }
}

impl MaybeDirectHandle_FieldType {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> DirectHandle_FieldType {
        DirectHandle_FieldType::new_FieldType(self.handle_.ToHandleChecked())
    }
}

impl MaybeDirectHandle_FixedArray {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> DirectHandle_FixedArray {
        DirectHandle_FixedArray::new_FixedArray(self.handle_.ToHandleChecked())
    }
}

impl MaybeDirectHandle_FixedArrayBase {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> DirectHandle_FixedArrayBase {
        DirectHandle_FixedArrayBase::new_FixedArrayBase(self.handle_.ToHandleChecked())
    }
}

impl MaybeDirectHandle_InternalizedString {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> DirectHandle_InternalizedString {
        DirectHandle_InternalizedString::new_InternalizedString(self.handle_.ToHandleChecked())
    }
}

impl MaybeDirectHandle_JSArrayBuffer {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> DirectHandle_JSArrayBuffer {
        DirectHandle_JSArrayBuffer::new_JSArrayBuffer(self.handle_.ToHandleChecked())
    }
}

impl MaybeDirectHandle_JSFunction {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> DirectHandle_JSFunction {
        DirectHandle_JSFunction::new_JSFunction(self.handle_.ToHandleChecked())
    }
}

impl MaybeDirectHandle_JSObject {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> DirectHandle_JSObject {
        DirectHandle_JSObject::new_JSObject(self.handle_.ToHandleChecked())
    }
}

impl MaybeDirectHandle_JSReceiver {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> DirectHandle_JSReceiver {
        DirectHandle_JSReceiver::new_JSReceiver(self.handle_.ToHandleChecked())
    }
}

impl MaybeDirectHandle_JSTemporalInstant {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> DirectHandle_JSTemporalInstant {
        DirectHandle_JSTemporalInstant::new_JSTemporalInstant(self.handle_.ToHandleChecked())
    }
}

impl MaybeDirectHandle_Map {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> DirectHandle_Map {
        DirectHandle_Map::new_Map(self.handle_.ToHandleChecked())
    }
}

impl MaybeDirectHandle_NameDictionary {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> DirectHandle_NameDictionary {
        DirectHandle_NameDictionary::new_NameDictionary(self.handle_.ToHandleChecked())
    }
}

impl MaybeDirectHandle_NativeContext {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> DirectHandle_NativeContext {
        DirectHandle_NativeContext::new_NativeContext(self.handle_.ToHandleChecked())
    }
}

impl MaybeDirectHandle_Object {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> DirectHandle_Object {
        DirectHandle_Object::new_Object(self.handle_.ToHandleChecked())
    }
}

impl MaybeDirectHandle_OrderedHashMap {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> DirectHandle_OrderedHashMap {
        DirectHandle_OrderedHashMap::new_OrderedHashMap(self.handle_.ToHandleChecked())
    }
}

impl MaybeDirectHandle_OrderedHashSet {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> DirectHandle_OrderedHashSet {
        DirectHandle_OrderedHashSet::new_OrderedHashSet(self.handle_.ToHandleChecked())
    }
}

impl MaybeDirectHandle_OrderedNameDictionary {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> DirectHandle_OrderedNameDictionary {
        DirectHandle_OrderedNameDictionary::new_OrderedNameDictionary(self.handle_.ToHandleChecked())
    }
}

impl MaybeDirectHandle_ScopeInfo {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> DirectHandle_ScopeInfo {
        DirectHandle_ScopeInfo::new_ScopeInfo(self.handle_.ToHandleChecked())
    }
}

impl MaybeDirectHandle_Script {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> DirectHandle_Script {
        DirectHandle_Script::new_Script(self.handle_.ToHandleChecked())
    }
}

impl MaybeDirectHandle_String_ {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> DirectHandle_String_ {
        DirectHandle_String_::new_String_(self.handle_.ToHandleChecked())
    }
}

impl MaybeDirectHandle_UncompiledData {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> DirectHandle_UncompiledData {
        DirectHandle_UncompiledData::new_UncompiledData(self.handle_.ToHandleChecked())
    }
}

impl MaybeDirectHandle_WasmGlobalObject {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> DirectHandle_WasmGlobalObject {
        DirectHandle_WasmGlobalObject::new_WasmGlobalObject(self.handle_.ToHandleChecked())
    }
}

impl MaybeDirectHandle_WasmInstanceObject {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> DirectHandle_WasmInstanceObject {
        DirectHandle_WasmInstanceObject::new_WasmInstanceObject(self.handle_.ToHandleChecked())
    }
}

impl MaybeDirectHandle_WasmModuleObject {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> DirectHandle_WasmModuleObject {
        DirectHandle_WasmModuleObject::new_WasmModuleObject(self.handle_.ToHandleChecked())
    }
}

impl MaybeDirectHandle_WasmTrustedInstanceData {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> DirectHandle_WasmTrustedInstanceData {
        DirectHandle_WasmTrustedInstanceData::new_WasmTrustedInstanceData(self.handle_.ToHandleChecked())
    }
}

impl MaybeDirectHandle_AllocationSite {
    #[inline(always)]
    pub unsafe fn ToHandle_AllocationSite(self, out: *mut DirectHandle_AllocationSite) -> bool {
        self.handle_.ToHandle_AllocationSite(out)
    }
}

impl MaybeDirectHandle_ArrayList {
    #[inline(always)]
    pub unsafe fn ToHandle_ArrayList(self, out: *mut DirectHandle_ArrayList) -> bool {
        self.handle_.ToHandle_ArrayList(out)
    }
}

impl MaybeDirectHandle_BigInt {
    #[inline(always)]
    pub unsafe fn ToHandle_BigInt(self, out: *mut DirectHandle_BigInt) -> bool {
        self.handle_.ToHandle_BigInt_DirectHandle_BigInt_ptr(out)
    }

    #[inline(always)]
    pub unsafe fn ToHandle_Object(self, out: *mut DirectHandle_Object) -> bool {
        self.handle_.ToHandle_Object_DirectHandle_Object_ptr(out)
    }
}

impl MaybeDirectHandle_BreakPoint {
    #[inline(always)]
    pub unsafe fn ToHandle_BreakPoint(self, out: *mut DirectHandle_BreakPoint) -> bool {
        self.handle_.ToHandle_BreakPoint(out)
    }
}

impl MaybeDirectHandle_Code {
    #[inline(always)]
    pub unsafe fn ToHandle_Code(self, out: *mut DirectHandle_Code) -> bool {
        self.handle_.ToHandle_Code_DirectHandle_Code_ptr(out)
    }
}

impl MaybeDirectHandle_Context {
    #[inline(always)]
    pub unsafe fn ToHandle_Context(self, out: *mut DirectHandle_Context) -> bool { self.handle_.ToHandle_Context(out) }
}

impl MaybeDirectHandle_CoverageInfo {
    #[inline(always)]
    pub unsafe fn ToHandle_CoverageInfo(self, out: *mut DirectHandle_CoverageInfo) -> bool {
        self.handle_.ToHandle_CoverageInfo(out)
    }
}

impl MaybeDirectHandle_FeedbackCell {
    #[inline(always)]
    pub unsafe fn ToHandle_FeedbackCell(self, out: *mut DirectHandle_FeedbackCell) -> bool {
        self.handle_.ToHandle_FeedbackCell(out)
    }
}

impl MaybeDirectHandle_FixedArray {
    #[inline(always)]
    pub unsafe fn ToHandle_FixedArray(self, out: *mut DirectHandle_FixedArray) -> bool {
        self.handle_.ToHandle_FixedArray_DirectHandle_FixedArray_ptr(out)
    }
}

impl MaybeDirectHandle_FixedArrayBase {
    #[inline(always)]
    pub unsafe fn ToHandle_FixedArrayBase(self, out: *mut DirectHandle_FixedArrayBase) -> bool {
        self.handle_.ToHandle_FixedArrayBase(out)
    }
}

impl MaybeDirectHandle_ForInEnumeratorHolder {
    #[inline(always)]
    pub unsafe fn ToHandle_ForInEnumeratorHolder(self, out: *mut DirectHandle_ForInEnumeratorHolder) -> bool {
        self.handle_.ToHandle_ForInEnumeratorHolder(out)
    }
}

impl MaybeDirectHandle_GlobalDictionary {
    #[inline(always)]
    pub unsafe fn ToHandle_GlobalDictionary(self, out: *mut DirectHandle_GlobalDictionary) -> bool {
        self.handle_.ToHandle_GlobalDictionary_DirectHandle_GlobalDictionary_ptr(out)
    }
}

impl MaybeDirectHandle_HeapObject {
    #[inline(always)]
    pub unsafe fn ToHandle_HeapObject(self, out: *mut DirectHandle_HeapObject) -> bool {
        self.handle_.ToHandle_HeapObject(out)
    }
}

impl MaybeDirectHandle_JSArray {
    #[inline(always)]
    pub unsafe fn ToHandle_JSArray(self, out: *mut DirectHandle_JSArray) -> bool { self.handle_.ToHandle_JSArray(out) }
}

impl MaybeDirectHandle_JSArrayBuffer {
    #[inline(always)]
    pub unsafe fn ToHandle_JSArrayBuffer(self, out: *mut DirectHandle_JSArrayBuffer) -> bool {
        self.handle_.ToHandle_JSArrayBuffer(out)
    }
}

impl MaybeDirectHandle_JSBoundFunction {
    #[inline(always)]
    pub unsafe fn ToHandle_JSBoundFunction(self, out: *mut DirectHandle_JSBoundFunction) -> bool {
        self.handle_.ToHandle_JSBoundFunction(out)
    }
}

impl MaybeDirectHandle_JSCollator {
    #[inline(always)]
    pub unsafe fn ToHandle_JSCollator(self, out: *mut DirectHandle_JSCollator) -> bool {
        self.handle_.ToHandle_JSCollator_DirectHandle_JSCollator_ptr(out)
    }
}

impl MaybeDirectHandle_JSDate {
    #[inline(always)]
    pub unsafe fn ToHandle_JSDate(self, out: *mut DirectHandle_JSDate) -> bool { self.handle_.ToHandle_JSDate(out) }
}

impl MaybeDirectHandle_JSDateTimeFormat {
    #[inline(always)]
    pub unsafe fn ToHandle_JSDateTimeFormat(self, out: *mut DirectHandle_JSDateTimeFormat) -> bool {
        self.handle_.ToHandle_JSDateTimeFormat(out)
    }
}

impl MaybeDirectHandle_JSDisplayNames {
    #[inline(always)]
    pub unsafe fn ToHandle_JSDisplayNames(self, out: *mut DirectHandle_JSDisplayNames) -> bool {
        self.handle_.ToHandle_JSDisplayNames(out)
    }
}

impl MaybeDirectHandle_JSDurationFormat {
    #[inline(always)]
    pub unsafe fn ToHandle_JSDurationFormat(self, out: *mut DirectHandle_JSDurationFormat) -> bool {
        self.handle_.ToHandle_JSDurationFormat(out)
    }
}

impl MaybeDirectHandle_JSFinalizationRegistry {
    #[inline(always)]
    pub unsafe fn ToHandle_JSFinalizationRegistry(self, out: *mut DirectHandle_JSFinalizationRegistry) -> bool {
        self.handle_.ToHandle_JSFinalizationRegistry(out)
    }
}

impl MaybeDirectHandle_JSFunction {
    #[inline(always)]
    pub unsafe fn ToHandle_JSFunction(self, out: *mut DirectHandle_JSFunction) -> bool {
        self.handle_.ToHandle_JSFunction_DirectHandle_JSFunction_ptr(out)
    }

    #[inline(always)]
    pub unsafe fn ToHandle_JSReceiver(self, out: *mut DirectHandle_JSReceiver) -> bool {
        self.handle_.ToHandle_JSReceiver(out)
    }
}

impl MaybeDirectHandle_JSGeneratorObject {
    #[inline(always)]
    pub unsafe fn ToHandle_JSGeneratorObject(self, out: *mut DirectHandle_JSGeneratorObject) -> bool {
        self.handle_.ToHandle_JSGeneratorObject_DirectHandle_JSGeneratorObject_ptr(out)
    }
}

impl MaybeDirectHandle_JSGlobalProxy {
    #[inline(always)]
    pub unsafe fn ToHandle_JSGlobalProxy(self, out: *mut DirectHandle_JSGlobalProxy) -> bool {
        self.handle_.ToHandle_JSGlobalProxy(out)
    }
}

impl MaybeDirectHandle_JSListFormat {
    #[inline(always)]
    pub unsafe fn ToHandle_JSListFormat(self, out: *mut DirectHandle_JSListFormat) -> bool {
        self.handle_.ToHandle_JSListFormat(out)
    }
}

impl MaybeDirectHandle_JSLocale {
    #[inline(always)]
    pub unsafe fn ToHandle_JSLocale(self, out: *mut DirectHandle_JSLocale) -> bool {
        self.handle_.ToHandle_JSLocale(out)
    }
}

impl MaybeDirectHandle_JSMap {
    #[inline(always)]
    pub unsafe fn ToHandle_JSMap(self, out: *mut DirectHandle_JSMap) -> bool { self.handle_.ToHandle_JSMap(out) }
}

impl MaybeDirectHandle_JSNumberFormat {
    #[inline(always)]
    pub unsafe fn ToHandle_JSNumberFormat(self, out: *mut DirectHandle_JSNumberFormat) -> bool {
        self.handle_.ToHandle_JSNumberFormat(out)
    }
}

impl MaybeDirectHandle_JSObject {
    #[inline(always)]
    pub unsafe fn ToHandle_JSObject(self, out: *mut DirectHandle_JSObject) -> bool {
        self.handle_.ToHandle_JSObject_DirectHandle_JSObject_ptr(out)
    }

    #[inline(always)]
    pub unsafe fn ToHandle_Object(self, out: *mut DirectHandle_Object) -> bool { self.handle_.ToHandle_Object(out) }
}

impl MaybeDirectHandle_JSPluralRules {
    #[inline(always)]
    pub unsafe fn ToHandle_JSPluralRules(self, out: *mut DirectHandle_JSPluralRules) -> bool {
        self.handle_.ToHandle_JSPluralRules(out)
    }
}

impl MaybeDirectHandle_JSPromise {
    #[inline(always)]
    pub unsafe fn ToHandle_JSPromise(self, out: *mut DirectHandle_JSPromise) -> bool {
        self.handle_.ToHandle_JSPromise(out)
    }

    #[inline(always)]
    pub unsafe fn ToHandle_Object(self, out: *mut DirectHandle_Object) -> bool { self.handle_.ToHandle_Object(out) }
}

impl MaybeDirectHandle_JSProxy {
    #[inline(always)]
    pub unsafe fn ToHandle_JSProxy(self, out: *mut DirectHandle_JSProxy) -> bool { self.handle_.ToHandle_JSProxy(out) }
}

impl MaybeDirectHandle_JSRawJson {
    #[inline(always)]
    pub unsafe fn ToHandle_JSRawJson(self, out: *mut DirectHandle_JSRawJson) -> bool {
        self.handle_.ToHandle_JSRawJson(out)
    }
}

impl MaybeDirectHandle_JSReceiver {
    #[inline(always)]
    pub unsafe fn ToHandle_JSReceiver(self, out: *mut DirectHandle_JSReceiver) -> bool {
        self.handle_.ToHandle_JSReceiver(out)
    }

    #[inline(always)]
    pub unsafe fn ToHandle_Object(self, out: *mut DirectHandle_Object) -> bool { self.handle_.ToHandle_Object(out) }

    #[inline(always)]
    pub unsafe fn ToHandle_JSAny(self, out: *mut DirectHandle_JSAny) -> bool { self.handle_.ToHandle_JSAny(out) }
}

impl MaybeDirectHandle_JSRegExp {
    #[inline(always)]
    pub unsafe fn ToHandle_JSRegExp(self, out: *mut DirectHandle_JSRegExp) -> bool {
        self.handle_.ToHandle_JSRegExp(out)
    }
}

impl MaybeDirectHandle_JSRelativeTimeFormat {
    #[inline(always)]
    pub unsafe fn ToHandle_JSRelativeTimeFormat(self, out: *mut DirectHandle_JSRelativeTimeFormat) -> bool {
        self.handle_.ToHandle_JSRelativeTimeFormat(out)
    }
}

impl MaybeDirectHandle_JSSegmentDataObject {
    #[inline(always)]
    pub unsafe fn ToHandle_JSSegmentDataObject(self, out: *mut DirectHandle_JSSegmentDataObject) -> bool {
        self.handle_.ToHandle_JSSegmentDataObject(out)
    }
}

impl MaybeDirectHandle_JSSegmentIterator {
    #[inline(always)]
    pub unsafe fn ToHandle_JSSegmentIterator(self, out: *mut DirectHandle_JSSegmentIterator) -> bool {
        self.handle_.ToHandle_JSSegmentIterator(out)
    }
}

impl MaybeDirectHandle_JSSegmenter {
    #[inline(always)]
    pub unsafe fn ToHandle_JSSegmenter(self, out: *mut DirectHandle_JSSegmenter) -> bool {
        self.handle_.ToHandle_JSSegmenter(out)
    }
}

impl MaybeDirectHandle_JSSegments {
    #[inline(always)]
    pub unsafe fn ToHandle_JSSegments(self, out: *mut DirectHandle_JSSegments) -> bool {
        self.handle_.ToHandle_JSSegments(out)
    }
}

impl MaybeDirectHandle_JSSet {
    #[inline(always)]
    pub unsafe fn ToHandle_JSSet(self, out: *mut DirectHandle_JSSet) -> bool { self.handle_.ToHandle_JSSet(out) }
}

impl MaybeDirectHandle_JSTemporalDuration {
    #[inline(always)]
    pub unsafe fn ToHandle_JSTemporalDuration(self, out: *mut DirectHandle_JSTemporalDuration) -> bool {
        self.handle_.ToHandle_JSTemporalDuration(out)
    }
}

impl MaybeDirectHandle_JSTemporalInstant {
    #[inline(always)]
    pub unsafe fn ToHandle_JSTemporalInstant(self, out: *mut DirectHandle_JSTemporalInstant) -> bool {
        self.handle_.ToHandle_JSTemporalInstant(out)
    }
}

impl MaybeDirectHandle_JSTemporalPlainDate {
    #[inline(always)]
    pub unsafe fn ToHandle_JSTemporalPlainDate(self, out: *mut DirectHandle_JSTemporalPlainDate) -> bool {
        self.handle_.ToHandle_JSTemporalPlainDate(out)
    }
}

impl MaybeDirectHandle_JSTemporalPlainDateTime {
    #[inline(always)]
    pub unsafe fn ToHandle_JSTemporalPlainDateTime(self, out: *mut DirectHandle_JSTemporalPlainDateTime) -> bool {
        self.handle_.ToHandle_JSTemporalPlainDateTime(out)
    }
}

impl MaybeDirectHandle_JSTemporalPlainMonthDay {
    #[inline(always)]
    pub unsafe fn ToHandle_JSTemporalPlainMonthDay(self, out: *mut DirectHandle_JSTemporalPlainMonthDay) -> bool {
        self.handle_.ToHandle_JSTemporalPlainMonthDay(out)
    }
}

impl MaybeDirectHandle_JSTemporalPlainTime {
    #[inline(always)]
    pub unsafe fn ToHandle_JSTemporalPlainTime(self, out: *mut DirectHandle_JSTemporalPlainTime) -> bool {
        self.handle_.ToHandle_JSTemporalPlainTime(out)
    }
}

impl MaybeDirectHandle_JSTemporalPlainYearMonth {
    #[inline(always)]
    pub unsafe fn ToHandle_JSTemporalPlainYearMonth(self, out: *mut DirectHandle_JSTemporalPlainYearMonth) -> bool {
        self.handle_.ToHandle_JSTemporalPlainYearMonth(out)
    }
}

impl MaybeDirectHandle_JSTemporalZonedDateTime {
    #[inline(always)]
    pub unsafe fn ToHandle_JSTemporalZonedDateTime(self, out: *mut DirectHandle_JSTemporalZonedDateTime) -> bool {
        self.handle_.ToHandle_JSTemporalZonedDateTime(out)
    }
}

impl MaybeDirectHandle_JSTypedArray {
    #[inline(always)]
    pub unsafe fn ToHandle_JSTypedArray(self, out: *mut DirectHandle_JSTypedArray) -> bool {
        self.handle_.ToHandle_JSTypedArray(out)
    }
}

impl MaybeDirectHandle_JSV8BreakIterator {
    #[inline(always)]
    pub unsafe fn ToHandle_JSV8BreakIterator(self, out: *mut DirectHandle_JSV8BreakIterator) -> bool {
        self.handle_.ToHandle_JSV8BreakIterator(out)
    }
}

impl MaybeDirectHandle_Map {
    #[inline(always)]
    pub unsafe fn ToHandle_Map(self, out: *mut DirectHandle_Map) -> bool {
        self.handle_.ToHandle_Map_DirectHandle_Map_ptr(out)
    }
}

impl MaybeDirectHandle_Name {
    #[inline(always)]
    pub unsafe fn ToHandle_Name(self, out: *mut DirectHandle_Name) -> bool { self.handle_.ToHandle_Name(out) }
}

impl MaybeDirectHandle_NameDictionary {
    #[inline(always)]
    pub unsafe fn ToHandle_NameDictionary(self, out: *mut DirectHandle_NameDictionary) -> bool {
        self.handle_.ToHandle_NameDictionary_DirectHandle_NameDictionary_ptr(out)
    }
}

impl MaybeDirectHandle_NativeContext {
    #[inline(always)]
    pub unsafe fn ToHandle_NativeContext(self, out: *mut DirectHandle_NativeContext) -> bool {
        self.handle_.ToHandle_NativeContext(out)
    }
}

impl MaybeDirectHandle_NumberDictionary {
    #[inline(always)]
    pub unsafe fn ToHandle_NumberDictionary(self, out: *mut DirectHandle_NumberDictionary) -> bool {
        self.handle_.ToHandle_NumberDictionary_DirectHandle_NumberDictionary_ptr(out)
    }
}

impl MaybeDirectHandle_Object {
    #[inline(always)]
    pub unsafe fn ToHandle_Object(self, out: *mut DirectHandle_Object) -> bool {
        self.handle_.ToHandle_Object_DirectHandle_Object_ptr(out)
    }
}

impl MaybeDirectHandle_Oddball {
    #[inline(always)]
    pub unsafe fn ToHandle_Oddball(self, out: *mut DirectHandle_Oddball) -> bool { self.handle_.ToHandle_Oddball(out) }
}

impl MaybeDirectHandle_OrderedHashMap {
    #[inline(always)]
    pub unsafe fn ToHandle_OrderedHashMap(self, out: *mut DirectHandle_OrderedHashMap) -> bool {
        self.handle_.ToHandle_OrderedHashMap_DirectHandle_OrderedHashMap_ptr(out)
    }
}

impl MaybeDirectHandle_OrderedHashSet {
    #[inline(always)]
    pub unsafe fn ToHandle_OrderedHashSet(self, out: *mut DirectHandle_OrderedHashSet) -> bool {
        self.handle_.ToHandle_OrderedHashSet_DirectHandle_OrderedHashSet_ptr(out)
    }
}

impl MaybeDirectHandle_OrderedNameDictionary {
    #[inline(always)]
    pub unsafe fn ToHandle_OrderedNameDictionary(self, out: *mut DirectHandle_OrderedNameDictionary) -> bool {
        self.handle_.ToHandle_OrderedNameDictionary_DirectHandle_OrderedNameDictionary_ptr(out)
    }
}

impl MaybeDirectHandle_PrimitiveHeapObject {
    #[inline(always)]
    pub unsafe fn ToHandle_PrimitiveHeapObject(self, out: *mut DirectHandle_PrimitiveHeapObject) -> bool {
        self.handle_.ToHandle_PrimitiveHeapObject(out)
    }
}

impl MaybeDirectHandle_RegExpData {
    #[inline(always)]
    pub unsafe fn ToHandle_RegExpData(self, out: *mut DirectHandle_RegExpData) -> bool {
        self.handle_.ToHandle_RegExpData(out)
    }
}

impl MaybeDirectHandle_ScopeInfo {
    #[inline(always)]
    pub unsafe fn ToHandle_ScopeInfo(self, out: *mut DirectHandle_ScopeInfo) -> bool {
        self.handle_.ToHandle_ScopeInfo(out)
    }
}

impl MaybeDirectHandle_Script {
    #[inline(always)]
    pub unsafe fn ToHandle_Script(self, out: *mut DirectHandle_Script) -> bool {
        self.handle_.ToHandle_Script_DirectHandle_Script_ptr(out)
    }
}

impl MaybeDirectHandle_SeqOneByteString {
    #[inline(always)]
    pub unsafe fn ToHandle_SeqOneByteString(self, out: *mut DirectHandle_SeqOneByteString) -> bool {
        self.handle_.ToHandle_SeqOneByteString_DirectHandle_SeqOneByteString_ptr(out)
    }
}

impl MaybeDirectHandle_SeqString {
    #[inline(always)]
    pub unsafe fn ToHandle_SeqString(self, out: *mut DirectHandle_SeqString) -> bool {
        self.handle_.ToHandle_SeqString(out)
    }
}

impl MaybeDirectHandle_SeqTwoByteString {
    #[inline(always)]
    pub unsafe fn ToHandle_SeqTwoByteString(self, out: *mut DirectHandle_SeqTwoByteString) -> bool {
        self.handle_.ToHandle_SeqTwoByteString_DirectHandle_SeqTwoByteString_ptr(out)
    }
}

impl MaybeDirectHandle_SharedFunctionInfo {
    #[inline(always)]
    pub unsafe fn ToHandle_SharedFunctionInfo(self, out: *mut DirectHandle_SharedFunctionInfo) -> bool {
        self.handle_.ToHandle_SharedFunctionInfo_DirectHandle_SharedFunctionInfo_ptr(out)
    }
}

impl MaybeDirectHandle_Smi {
    #[inline(always)]
    pub unsafe fn ToHandle_Smi(self, out: *mut DirectHandle_Smi) -> bool { self.handle_.ToHandle_Smi(out) }
}

impl MaybeDirectHandle_String_ {
    #[inline(always)]
    pub unsafe fn ToHandle_Object(self, out: *mut DirectHandle_Object) -> bool {
        self.handle_.ToHandle_Object_DirectHandle_Object_ptr(out)
    }

    #[inline(always)]
    pub unsafe fn ToHandle_String_(self, out: *mut DirectHandle_String_) -> bool {
        self.handle_.ToHandle_String__DirectHandle_String__ptr(out)
    }
}

impl MaybeDirectHandle_TrustedByteArray {
    #[inline(always)]
    pub unsafe fn ToHandle_TrustedByteArray(self, out: *mut DirectHandle_TrustedByteArray) -> bool {
        self.handle_.ToHandle_TrustedByteArray_DirectHandle_TrustedByteArray_ptr(out)
    }
}

impl MaybeDirectHandle_Union_ByteArray_FixedArray {
    #[inline(always)]
    pub unsafe fn ToHandle_Union_ByteArray_FixedArray(self, out: *mut DirectHandle_Union_ByteArray_FixedArray) -> bool {
        self.handle_.ToHandle_Union_ByteArray_FixedArray(out)
    }
}

impl MaybeDirectHandle_JSPrototype {
    #[inline(always)]
    pub unsafe fn ToHandle_Object(self, out: *mut DirectHandle_Object) -> bool { self.handle_.ToHandle_Object(out) }

    #[inline(always)]
    pub unsafe fn ToHandle_JSPrototype(self, out: *mut DirectHandle_JSPrototype) -> bool {
        self.handle_.ToHandle_JSPrototype(out)
    }
}

impl MaybeDirectHandle_cb1e {
    #[inline(always)]
    pub unsafe fn ToHandle_f40f(self, out: *mut DirectHandle_1ed7) -> bool { self.handle_.ToHandle_97cc(out) }
}

impl MaybeDirectHandle_Union_Smi_Cell {
    #[inline(always)]
    pub unsafe fn ToHandle_Union_Smi_Cell(self, out: *mut DirectHandle_Union_Smi_Cell) -> bool {
        self.handle_.ToHandle_Union_Smi_Cell(out)
    }
}

impl MaybeDirectHandle_JSAny {
    #[inline(always)]
    pub unsafe fn ToHandle_Object(self, out: *mut DirectHandle_Object) -> bool {
        self.handle_.ToHandle_Object_DirectHandle_Object_ptr(out)
    }

    #[inline(always)]
    pub unsafe fn ToHandle_JSAny(self, out: *mut DirectHandle_JSAny) -> bool {
        self.handle_.ToHandle_JSAny_DirectHandle_JSAny_ptr(out)
    }
}

impl MaybeDirectHandle_Number {
    #[inline(always)]
    pub unsafe fn ToHandle_Object(self, out: *mut DirectHandle_Object) -> bool {
        self.handle_.ToHandle_Object_DirectHandle_Object_ptr(out)
    }

    #[inline(always)]
    pub unsafe fn ToHandle_Number(self, out: *mut DirectHandle_Number) -> bool { self.handle_.ToHandle_Number(out) }
}

impl MaybeDirectHandle_WasmGlobalObject {
    #[inline(always)]
    pub unsafe fn ToHandle_WasmGlobalObject(self, out: *mut DirectHandle_WasmGlobalObject) -> bool {
        self.handle_.ToHandle_WasmGlobalObject(out)
    }
}

impl MaybeDirectHandle_WasmInstanceObject {
    #[inline(always)]
    pub unsafe fn ToHandle_WasmInstanceObject(self, out: *mut DirectHandle_WasmInstanceObject) -> bool {
        self.handle_.ToHandle_WasmInstanceObject(out)
    }
}

impl MaybeDirectHandle_WasmMemoryObject {
    #[inline(always)]
    pub unsafe fn ToHandle_WasmMemoryObject(self, out: *mut DirectHandle_WasmMemoryObject) -> bool {
        self.handle_.ToHandle_WasmMemoryObject(out)
    }
}

impl MaybeDirectHandle_WasmModuleObject {
    #[inline(always)]
    pub unsafe fn ToHandle_WasmModuleObject(self, out: *mut DirectHandle_WasmModuleObject) -> bool {
        self.handle_.ToHandle_WasmModuleObject(out)
    }
}

impl MaybeDirectHandle_WasmSuspenderObject {
    #[inline(always)]
    pub unsafe fn ToHandle_WasmSuspenderObject(self, out: *mut DirectHandle_WasmSuspenderObject) -> bool {
        self.handle_.ToHandle_WasmSuspenderObject(out)
    }
}

impl MaybeDirectHandle_WasmTagObject {
    #[inline(always)]
    pub unsafe fn ToHandle_WasmTagObject(self, out: *mut DirectHandle_WasmTagObject) -> bool {
        self.handle_.ToHandle_WasmTagObject(out)
    }
}

impl MaybeDirectHandle_WeakFixedArray {
    #[inline(always)]
    pub unsafe fn ToHandle_WeakFixedArray(self, out: *mut DirectHandle_WeakFixedArray) -> bool {
        self.handle_.ToHandle_WeakFixedArray(out)
    }
}

impl MaybeDirectHandle_AllocationSite {
    // Adapter methods to make error handling macros like
    // ASSIGN_RETURN_ON_EXCEPTION work with MaybeDirectHandles.
    #[inline(always)]
    pub unsafe fn To_AllocationSite(self, out: *mut DirectHandle_AllocationSite) -> bool {
        self.ToHandle_AllocationSite(out)
    }
}

impl MaybeDirectHandle_BigInt {
    #[inline(always)]
    pub unsafe fn To_BigInt(self, out: *mut DirectHandle_BigInt) -> bool { self.ToHandle_BigInt(out) }

    #[inline(always)]
    pub unsafe fn To_Object(self, out: *mut DirectHandle_Object) -> bool { self.ToHandle_Object(out) }
}

impl MaybeDirectHandle_FixedArray {
    #[inline(always)]
    pub unsafe fn To_FixedArray(self, out: *mut DirectHandle_FixedArray) -> bool { self.ToHandle_FixedArray(out) }
}

impl MaybeDirectHandle_FixedArrayBase {
    #[inline(always)]
    pub unsafe fn To_FixedArrayBase(self, out: *mut DirectHandle_FixedArrayBase) -> bool {
        self.ToHandle_FixedArrayBase(out)
    }
}

impl MaybeDirectHandle_GlobalDictionary {
    #[inline(always)]
    pub unsafe fn To_GlobalDictionary(self, out: *mut DirectHandle_GlobalDictionary) -> bool {
        self.ToHandle_GlobalDictionary(out)
    }
}

impl MaybeDirectHandle_HeapObject {
    #[inline(always)]
    pub unsafe fn To_HeapObject(self, out: *mut DirectHandle_HeapObject) -> bool { self.ToHandle_HeapObject(out) }
}

impl MaybeDirectHandle_JSArray {
    #[inline(always)]
    pub unsafe fn To_JSArray(self, out: *mut DirectHandle_JSArray) -> bool { self.ToHandle_JSArray(out) }
}

impl MaybeDirectHandle_JSBoundFunction {
    #[inline(always)]
    pub unsafe fn To_JSBoundFunction(self, out: *mut DirectHandle_JSBoundFunction) -> bool {
        self.ToHandle_JSBoundFunction(out)
    }
}

impl MaybeDirectHandle_JSDate {
    #[inline(always)]
    pub unsafe fn To_JSDate(self, out: *mut DirectHandle_JSDate) -> bool { self.ToHandle_JSDate(out) }
}

impl MaybeDirectHandle_JSDateTimeFormat {
    #[inline(always)]
    pub unsafe fn To_JSDateTimeFormat(self, out: *mut DirectHandle_JSDateTimeFormat) -> bool {
        self.ToHandle_JSDateTimeFormat(out)
    }
}

impl MaybeDirectHandle_JSDisplayNames {
    #[inline(always)]
    pub unsafe fn To_JSDisplayNames(self, out: *mut DirectHandle_JSDisplayNames) -> bool {
        self.ToHandle_JSDisplayNames(out)
    }
}

impl MaybeDirectHandle_JSDurationFormat {
    #[inline(always)]
    pub unsafe fn To_JSDurationFormat(self, out: *mut DirectHandle_JSDurationFormat) -> bool {
        self.ToHandle_JSDurationFormat(out)
    }
}

impl MaybeDirectHandle_JSFunction {
    #[inline(always)]
    pub unsafe fn To_JSFunction(self, out: *mut DirectHandle_JSFunction) -> bool { self.ToHandle_JSFunction(out) }
}

impl MaybeDirectHandle_JSListFormat {
    #[inline(always)]
    pub unsafe fn To_JSListFormat(self, out: *mut DirectHandle_JSListFormat) -> bool { self.ToHandle_JSListFormat(out) }
}

impl MaybeDirectHandle_JSLocale {
    #[inline(always)]
    pub unsafe fn To_JSLocale(self, out: *mut DirectHandle_JSLocale) -> bool { self.ToHandle_JSLocale(out) }
}

impl MaybeDirectHandle_JSNumberFormat {
    #[inline(always)]
    pub unsafe fn To_JSNumberFormat(self, out: *mut DirectHandle_JSNumberFormat) -> bool {
        self.ToHandle_JSNumberFormat(out)
    }
}

impl MaybeDirectHandle_JSObject {
    #[inline(always)]
    pub unsafe fn To_JSObject(self, out: *mut DirectHandle_JSObject) -> bool { self.ToHandle_JSObject(out) }

    #[inline(always)]
    pub unsafe fn To_Object(self, out: *mut DirectHandle_Object) -> bool { self.ToHandle_Object(out) }
}

impl MaybeDirectHandle_JSPluralRules {
    #[inline(always)]
    pub unsafe fn To_JSPluralRules(self, out: *mut DirectHandle_JSPluralRules) -> bool {
        self.ToHandle_JSPluralRules(out)
    }
}

impl MaybeDirectHandle_JSPromise {
    #[inline(always)]
    pub unsafe fn To_JSPromise(self, out: *mut DirectHandle_JSPromise) -> bool { self.ToHandle_JSPromise(out) }
}

impl MaybeDirectHandle_JSRawJson {
    #[inline(always)]
    pub unsafe fn To_JSRawJson(self, out: *mut DirectHandle_JSRawJson) -> bool { self.ToHandle_JSRawJson(out) }
}

impl MaybeDirectHandle_JSReceiver {
    #[inline(always)]
    pub unsafe fn To_JSReceiver(self, out: *mut DirectHandle_JSReceiver) -> bool { self.ToHandle_JSReceiver(out) }

    #[inline(always)]
    pub unsafe fn To_Object(self, out: *mut DirectHandle_Object) -> bool { self.ToHandle_Object(out) }

    #[inline(always)]
    pub unsafe fn To_JSAny(self, out: *mut DirectHandle_JSAny) -> bool { self.ToHandle_JSAny(out) }
}

impl MaybeDirectHandle_JSRegExp {
    #[inline(always)]
    pub unsafe fn To_JSRegExp(self, out: *mut DirectHandle_JSRegExp) -> bool { self.ToHandle_JSRegExp(out) }
}

impl MaybeDirectHandle_JSRelativeTimeFormat {
    #[inline(always)]
    pub unsafe fn To_JSRelativeTimeFormat(self, out: *mut DirectHandle_JSRelativeTimeFormat) -> bool {
        self.ToHandle_JSRelativeTimeFormat(out)
    }
}

impl MaybeDirectHandle_JSSegmentDataObject {
    #[inline(always)]
    pub unsafe fn To_JSSegmentDataObject(self, out: *mut DirectHandle_JSSegmentDataObject) -> bool {
        self.ToHandle_JSSegmentDataObject(out)
    }
}

impl MaybeDirectHandle_JSSegmentIterator {
    #[inline(always)]
    pub unsafe fn To_JSSegmentIterator(self, out: *mut DirectHandle_JSSegmentIterator) -> bool {
        self.ToHandle_JSSegmentIterator(out)
    }
}

impl MaybeDirectHandle_JSSegmenter {
    #[inline(always)]
    pub unsafe fn To_JSSegmenter(self, out: *mut DirectHandle_JSSegmenter) -> bool { self.ToHandle_JSSegmenter(out) }
}

impl MaybeDirectHandle_JSSegments {
    #[inline(always)]
    pub unsafe fn To_JSSegments(self, out: *mut DirectHandle_JSSegments) -> bool { self.ToHandle_JSSegments(out) }
}

impl MaybeDirectHandle_JSTemporalDuration {
    #[inline(always)]
    pub unsafe fn To_JSTemporalDuration(self, out: *mut DirectHandle_JSTemporalDuration) -> bool {
        self.ToHandle_JSTemporalDuration(out)
    }
}

impl MaybeDirectHandle_JSTemporalInstant {
    #[inline(always)]
    pub unsafe fn To_JSTemporalInstant(self, out: *mut DirectHandle_JSTemporalInstant) -> bool {
        self.ToHandle_JSTemporalInstant(out)
    }
}

impl MaybeDirectHandle_JSTemporalPlainDate {
    #[inline(always)]
    pub unsafe fn To_JSTemporalPlainDate(self, out: *mut DirectHandle_JSTemporalPlainDate) -> bool {
        self.ToHandle_JSTemporalPlainDate(out)
    }
}

impl MaybeDirectHandle_JSTemporalPlainDateTime {
    #[inline(always)]
    pub unsafe fn To_JSTemporalPlainDateTime(self, out: *mut DirectHandle_JSTemporalPlainDateTime) -> bool {
        self.ToHandle_JSTemporalPlainDateTime(out)
    }
}

impl MaybeDirectHandle_JSTemporalPlainMonthDay {
    #[inline(always)]
    pub unsafe fn To_JSTemporalPlainMonthDay(self, out: *mut DirectHandle_JSTemporalPlainMonthDay) -> bool {
        self.ToHandle_JSTemporalPlainMonthDay(out)
    }
}

impl MaybeDirectHandle_JSTemporalPlainTime {
    #[inline(always)]
    pub unsafe fn To_JSTemporalPlainTime(self, out: *mut DirectHandle_JSTemporalPlainTime) -> bool {
        self.ToHandle_JSTemporalPlainTime(out)
    }
}

impl MaybeDirectHandle_JSTemporalPlainYearMonth {
    #[inline(always)]
    pub unsafe fn To_JSTemporalPlainYearMonth(self, out: *mut DirectHandle_JSTemporalPlainYearMonth) -> bool {
        self.ToHandle_JSTemporalPlainYearMonth(out)
    }
}

impl MaybeDirectHandle_JSTemporalZonedDateTime {
    #[inline(always)]
    pub unsafe fn To_JSTemporalZonedDateTime(self, out: *mut DirectHandle_JSTemporalZonedDateTime) -> bool {
        self.ToHandle_JSTemporalZonedDateTime(out)
    }
}

impl MaybeDirectHandle_JSTypedArray {
    #[inline(always)]
    pub unsafe fn To_JSTypedArray(self, out: *mut DirectHandle_JSTypedArray) -> bool { self.ToHandle_JSTypedArray(out) }
}

impl MaybeDirectHandle_JSV8BreakIterator {
    #[inline(always)]
    pub unsafe fn To_JSV8BreakIterator(self, out: *mut DirectHandle_JSV8BreakIterator) -> bool {
        self.ToHandle_JSV8BreakIterator(out)
    }
}

impl MaybeDirectHandle_Map {
    #[inline(always)]
    pub unsafe fn To_Map(self, out: *mut DirectHandle_Map) -> bool { self.ToHandle_Map(out) }
}

impl MaybeDirectHandle_Name {
    #[inline(always)]
    pub unsafe fn To_Name(self, out: *mut DirectHandle_Name) -> bool { self.ToHandle_Name(out) }
}

impl MaybeDirectHandle_NameDictionary {
    #[inline(always)]
    pub unsafe fn To_NameDictionary(self, out: *mut DirectHandle_NameDictionary) -> bool {
        self.ToHandle_NameDictionary(out)
    }
}

impl MaybeDirectHandle_NativeContext {
    #[inline(always)]
    pub unsafe fn To_NativeContext(self, out: *mut DirectHandle_NativeContext) -> bool {
        self.ToHandle_NativeContext(out)
    }
}

impl MaybeDirectHandle_NumberDictionary {
    #[inline(always)]
    pub unsafe fn To_NumberDictionary(self, out: *mut DirectHandle_NumberDictionary) -> bool {
        self.ToHandle_NumberDictionary(out)
    }
}

impl MaybeDirectHandle_Object {
    #[inline(always)]
    pub unsafe fn To_Object(self, out: *mut DirectHandle_Object) -> bool { self.ToHandle_Object(out) }
}

impl MaybeDirectHandle_Oddball {
    #[inline(always)]
    pub unsafe fn To_Oddball(self, out: *mut DirectHandle_Oddball) -> bool { self.ToHandle_Oddball(out) }
}

impl MaybeDirectHandle_PrimitiveHeapObject {
    #[inline(always)]
    pub unsafe fn To_PrimitiveHeapObject(self, out: *mut DirectHandle_PrimitiveHeapObject) -> bool {
        self.ToHandle_PrimitiveHeapObject(out)
    }
}

impl MaybeDirectHandle_SeqString {
    #[inline(always)]
    pub unsafe fn To_SeqString(self, out: *mut DirectHandle_SeqString) -> bool { self.ToHandle_SeqString(out) }
}

impl MaybeDirectHandle_SharedFunctionInfo {
    #[inline(always)]
    pub unsafe fn To_SharedFunctionInfo(self, out: *mut DirectHandle_SharedFunctionInfo) -> bool {
        self.ToHandle_SharedFunctionInfo(out)
    }
}

impl MaybeDirectHandle_Smi {
    #[inline(always)]
    pub unsafe fn To_Smi(self, out: *mut DirectHandle_Smi) -> bool { self.ToHandle_Smi(out) }
}

impl MaybeDirectHandle_String_ {
    #[inline(always)]
    pub unsafe fn To_Object(self, out: *mut DirectHandle_Object) -> bool { self.ToHandle_Object(out) }

    #[inline(always)]
    pub unsafe fn To_String_(self, out: *mut DirectHandle_String_) -> bool { self.ToHandle_String_(out) }
}

impl MaybeDirectHandle_JSPrototype {
    #[inline(always)]
    pub unsafe fn To_Object(self, out: *mut DirectHandle_Object) -> bool { self.ToHandle_Object(out) }

    #[inline(always)]
    pub unsafe fn To_JSPrototype(self, out: *mut DirectHandle_JSPrototype) -> bool { self.ToHandle_JSPrototype(out) }
}

impl MaybeDirectHandle_cb1e {
    #[inline(always)]
    pub unsafe fn To_ba1a(self, out: *mut DirectHandle_1ed7) -> bool { self.ToHandle_f40f(out) }
}

impl MaybeDirectHandle_JSAny {
    #[inline(always)]
    pub unsafe fn To_Object(self, out: *mut DirectHandle_Object) -> bool { self.ToHandle_Object(out) }

    #[inline(always)]
    pub unsafe fn To_JSAny(self, out: *mut DirectHandle_JSAny) -> bool { self.ToHandle_JSAny(out) }
}

impl MaybeDirectHandle_Number {
    #[inline(always)]
    pub unsafe fn To_Object(self, out: *mut DirectHandle_Object) -> bool { self.ToHandle_Object(out) }

    #[inline(always)]
    pub unsafe fn To_Number(self, out: *mut DirectHandle_Number) -> bool { self.ToHandle_Number(out) }
}

impl MaybeDirectHandle_JSArrayBuffer {
    #[inline]
    pub unsafe fn IsEmpty(self) -> bool { self.is_null() }
}

impl MaybeDirectHandle_JSObject {
    #[inline]
    pub unsafe fn IsEmpty(self) -> bool { self.is_null() }
}

impl MaybeDirectHandle_JSRegExp {
    #[inline]
    pub unsafe fn IsEmpty(self) -> bool { self.is_null() }
}

impl MaybeDirectHandle_Object {
    #[inline]
    pub unsafe fn IsEmpty(self) -> bool { self.is_null() }
}

impl MaybeDirectHandle_String_ {
    #[inline]
    pub unsafe fn IsEmpty(self) -> bool { self.is_null() }
}

impl MaybeDirectHandle_AllocationSite {
    #[inline(always)]
    pub unsafe fn is_null(self) -> bool { self.handle_.base.is_null() }
}

impl MaybeDirectHandle_Code {
    #[inline(always)]
    pub unsafe fn is_null(self) -> bool { self.handle_.base.is_null() }
}

impl MaybeDirectHandle_FieldType {
    #[inline(always)]
    pub unsafe fn is_null(self) -> bool { self.handle_.base.is_null() }
}

impl MaybeDirectHandle_FixedArray {
    #[inline(always)]
    pub unsafe fn is_null(self) -> bool { self.handle_.base.is_null() }
}

impl MaybeDirectHandle_JSArrayBuffer {
    #[inline(always)]
    pub unsafe fn is_null(self) -> bool { self.handle_.base.is_null() }
}

impl MaybeDirectHandle_JSFunction {
    #[inline(always)]
    pub unsafe fn is_null(self) -> bool { self.handle_.base.is_null() }
}

impl MaybeDirectHandle_JSObject {
    #[inline(always)]
    pub unsafe fn is_null(self) -> bool { self.handle_.base.is_null() }
}

impl MaybeDirectHandle_JSPromise {
    #[inline(always)]
    pub unsafe fn is_null(self) -> bool { self.handle_.base.is_null() }
}

impl MaybeDirectHandle_JSReceiver {
    #[inline(always)]
    pub unsafe fn is_null(self) -> bool { self.handle_.base.is_null() }
}

impl MaybeDirectHandle_JSRegExp {
    #[inline(always)]
    pub unsafe fn is_null(self) -> bool { self.handle_.base.is_null() }
}

impl MaybeDirectHandle_Map {
    #[inline(always)]
    pub unsafe fn is_null(self) -> bool { self.handle_.base.is_null() }
}

impl MaybeDirectHandle_Name {
    #[inline(always)]
    pub unsafe fn is_null(self) -> bool { self.handle_.base.is_null() }
}

impl MaybeDirectHandle_Object {
    #[inline(always)]
    pub unsafe fn is_null(self) -> bool { self.handle_.base.is_null() }
}

impl MaybeDirectHandle_ScopeInfo {
    #[inline(always)]
    pub unsafe fn is_null(self) -> bool { self.handle_.base.is_null() }
}

impl MaybeDirectHandle_Script {
    #[inline(always)]
    pub unsafe fn is_null(self) -> bool { self.handle_.base.is_null() }
}

impl MaybeDirectHandle_SharedFunctionInfo {
    #[inline(always)]
    pub unsafe fn is_null(self) -> bool { self.handle_.base.is_null() }
}

impl MaybeDirectHandle_String_ {
    #[inline(always)]
    pub unsafe fn is_null(self) -> bool { self.handle_.base.is_null() }
}

impl MaybeDirectHandle_JSAny {
    #[inline(always)]
    pub unsafe fn is_null(self) -> bool { self.handle_.base.is_null() }
}

impl MaybeDirectHandle_WasmInstanceObject {
    #[inline(always)]
    pub unsafe fn is_null(self) -> bool { self.handle_.base.is_null() }
}

impl MaybeDirectHandle_WasmMemoryObject {
    #[inline(always)]
    pub unsafe fn is_null(self) -> bool { self.handle_.base.is_null() }
}

impl MaybeDirectHandle_WasmModuleObject {
    #[inline(always)]
    pub unsafe fn is_null(self) -> bool { self.handle_.base.is_null() }
}

impl MaybeDirectHandle_WasmTrustedInstanceData {
    #[inline(always)]
    pub unsafe fn is_null(self) -> bool { self.handle_.base.is_null() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeObjectDirectHandle {
    pub reference_type_: HeapObjectReferenceType,
    pub handle_: MaybeDirectHandle_Object,
}

impl MaybeObjectDirectHandle {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { reference_type_: heap_object_reference_type::STRONG, handle_: MaybeDirectHandle_Object::new() }
    }

    #[inline]
    pub unsafe fn new_DirectHandle_Object(object: DirectHandle_Object) -> Self {
        Self {
            reference_type_: heap_object_reference_type::STRONG,
            handle_: MaybeDirectHandle_Object::new_Object_DirectHandle_Object(object),
        }
    }

    #[inline]
    pub unsafe fn Weak(object: DirectHandle_Object) -> Self {
        Self::new_DirectHandle_Object_HeapObjectReferenceType(object, heap_object_reference_type::WEAK)
    }

    #[inline]
    pub unsafe fn object(self) -> DirectHandle_Object { self.handle_.ToHandleChecked() }

    #[inline]
    pub unsafe fn is_null(self) -> bool { self.handle_.is_null() }

    #[inline]
    pub unsafe fn reference_type(self) -> HeapObjectReferenceType { self.reference_type_ }

    #[inline]
    pub unsafe fn new_DirectHandle_Object_HeapObjectReferenceType(
        object: DirectHandle_Object,
        reference_type: HeapObjectReferenceType,
    ) -> Self {
        Self {
            reference_type_: reference_type,
            handle_: MaybeDirectHandle_Object::new_Object_DirectHandle_Object(object),
        }
    }
}
