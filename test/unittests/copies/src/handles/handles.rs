// Copyright 2006-2008 the V8 project authors. All rights reserved.
// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/handles-inl.h, src/handles/handles.h

use crate::include::v8_handle_base::{StackAllocated_0, StackAllocated_0_no_checking_tag};
use crate::src::base::small_vector::SmallVector_DirectHandleUnchecked_Map_4;
use crate::src::copies::lib::__vector::vector::{vector_DirectHandleUnchecked_Object, vector_DirectHandleUnchecked_String_};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{
    DirectHandleUnchecked_String_, DirectHandleVector_Object, DirectHandleVector_String_, DirectHandle_Boolean,
    DirectHandle_CallbackTask, DirectHandle_Code, DirectHandle_ConsString, DirectHandle_Context,
    DirectHandle_DebugInfo, DirectHandle_DescriptorArray, DirectHandle_EnumCache, DirectHandle_ExtendedMap,
    DirectHandle_ExternalOneByteString, DirectHandle_ExternalString, DirectHandle_ExternalTwoByteString,
    DirectHandle_FixedArray, DirectHandle_FixedArrayBase, DirectHandle_HeapNumber, DirectHandle_HeapObject,
    DirectHandle_InstructionStream, DirectHandle_JSAny, DirectHandle_JSArray, DirectHandle_JSArrayBuffer,
    DirectHandle_JSBoundFunction, DirectHandle_JSFinalizationRegistry, DirectHandle_JSInterceptorMap,
    DirectHandle_JSObject, DirectHandle_JSPromise, DirectHandle_JSProxy, DirectHandle_JSReceiver,
    DirectHandle_JSWeakCollection, DirectHandle_LoadHandler, DirectHandle_Map, DirectHandle_Microtask,
    DirectHandle_Object, DirectHandle_PreparseData, DirectHandle_PromiseFulfillReactionJobTask,
    DirectHandle_PromiseRejectReactionJobTask, DirectHandle_PropertyArray, DirectHandle_ReadOnly_Undefined,
    DirectHandle_StringSet, DirectHandle_String_, DirectHandle_SwissNameDictionary, DirectHandle_TrustedByteArray,
    DirectHandle_TrustedObject, DirectHandle_WasmExportedFunction, DirectHandle_WasmInstanceObject,
    DirectHandle_WasmModuleObject, DirectHandle_WasmTableObject, DirectHandle_WeakCell, HandleBase, HandleScope,
    Handle_Boolean, Handle_BytecodeArray, Handle_CallbackTask, Handle_Code, Handle_ConsString, Handle_Context,
    Handle_DescriptorArray, Handle_DoubleStringCache, Handle_EnumCache, Handle_ExternalOneByteString,
    Handle_ExternalString, Handle_ExternalTwoByteString, Handle_FeedbackMetadata, Handle_FeedbackVector,
    Handle_FixedArray, Handle_FixedArrayBase, Handle_Foreign, Handle_HeapNumber, Handle_HeapObject, Handle_Hole,
    Handle_InstructionStream, Handle_JSAny, Handle_JSArrayBuffer, Handle_JSBoundFunction,
    Handle_JSFinalizationRegistry, Handle_JSFunction, Handle_JSGlobalProxy, Handle_JSInterceptorMap, Handle_JSObject,
    Handle_JSPromise, Handle_JSReceiver, Handle_JSWeakCollection, Handle_JSWeakMap, Handle_JSWeakRef, Handle_Map,
    Handle_Microtask, Handle_Object, Handle_Oddball, Handle_OrderedHashMap, Handle_OrderedHashSet,
    Handle_OrderedNameDictionary, Handle_PreparseData, Handle_PromiseFulfillReactionJobTask,
    Handle_PromiseRejectReactionJobTask, Handle_ProtectedFixedArray, Handle_ProtectedWeakFixedArray,
    Handle_ReadOnly_FixedArray, Handle_ReadOnly_InternalizedString, Handle_ReadOnly_Undefined, Handle_Script,
    Handle_ScriptContextTable, Handle_SmallOrderedHashMap, Handle_SmallOrderedHashSet, Handle_Smi,
    Handle_SmiStringCache, Handle_StringSet, Handle_String_, Handle_TheHole, Handle_TransitionArray, Handle_True,
    Handle_TrustedByteArray, Handle_TrustedFixedArray, Handle_TrustedForeign, Handle_TrustedObject,
    Handle_TrustedWeakFixedArray, Handle_Undefined, Handle_UninitializedHole, Handle_WasmCustomMap,
    Handle_WasmDispatchTable, Handle_WasmExportedFunction, Handle_WasmInstanceObject, Handle_WasmModuleObject,
    Handle_WasmTableObject, Handle_WeakArrayList, Handle_WeakFixedArray, Handle_fe3d, MapHandles,
};
use crate::src::heap::local_heap::LocalHeap;
use crate::src::objects::tagged::{
    Tagged_BytecodeArray, Tagged_Code, Tagged_Context, Tagged_DebugInfo, Tagged_DescriptorArray, Tagged_EnumCache,
    Tagged_ExternalString, Tagged_ExternalTwoByteString, Tagged_HeapNumber, Tagged_InstructionStream,
    Tagged_JSFunction, Tagged_JSInterceptorMap, Tagged_JSWeakCollection, Tagged_JSWeakRef, Tagged_JSWeakSet,
    Tagged_LoadHandler, Tagged_Map, Tagged_OrderedNameDictionary, Tagged_PreparseData, Tagged_ReadOnly_FixedArray,
    Tagged_ReadOnly_InternalizedString, Tagged_Script, Tagged_ScriptContextTable, Tagged_Smi, Tagged_StringSet,
    Tagged_WasmTableObject, Tagged_WeakArrayList, Tagged_WeakCell, Tagged_WeakFixedArray,
};
use crate::test_::unittests::copies::include::v8_internal::{
    WrappedIterator_1dcb, WrappedIterator_4d69, WrappedIterator_7896, WrappedIterator_8bc9, WrappedIterator_c67b,
    WrappedIterator_f9fe,
};
use crate::test_::unittests::copies::lib::__vector::vector::{
    vector_DirectHandleUnchecked_HeapNumber, vector_DirectHandleUnchecked_JSObject,
};
use crate::test_::unittests::copies::src::base::small_vector::{
    SmallVector_DirectHandleUnchecked_String__10, SmallVector_cae6,
};
use crate::test_::unittests::copies::src::objects::tagged::{
    Tagged_CppGCManaged_DeleteCounter, Tagged_CppGCManaged_DeleteNative, Tagged_Managed_WithSharedManagedTag,
    Tagged_TrustedManaged_DeleteCounter,
};

#[inline]
pub unsafe fn Is_TrustedByteArray_TrustedObject(value: Handle_TrustedObject) -> bool {
    crate::src::objects::casting::Is_TrustedByteArray_TrustedObject(value.op_deref())
}

#[inline]
pub unsafe fn UncheckedCast_ConsString_ConsString(value: Handle_ConsString) -> Handle_ConsString {
    Handle_ConsString::new(value.base.location())
}

#[inline]
pub unsafe fn UncheckedCast_ExternalOneByteString_String_(value: Handle_String_) -> Handle_ExternalOneByteString {
    Handle_ExternalOneByteString::new(value.base.location())
}

#[inline]
pub unsafe fn UncheckedCast_ExternalString_String_(value: Handle_String_) -> Handle_ExternalString {
    Handle_ExternalString::new(value.base.location())
}

#[inline]
pub unsafe fn UncheckedCast_ExternalTwoByteString_String_(value: Handle_String_) -> Handle_ExternalTwoByteString {
    Handle_ExternalTwoByteString::new(value.base.location())
}

#[inline]
pub unsafe fn UncheckedCast_FeedbackVector_FeedbackVector(value: Handle_FeedbackVector) -> Handle_FeedbackVector {
    Handle_FeedbackVector::new_usize_ptr(value.base.location())
}

#[inline]
pub unsafe fn UncheckedCast_JSArrayBuffer_JSArrayBuffer(value: Handle_JSArrayBuffer) -> Handle_JSArrayBuffer {
    Handle_JSArrayBuffer::new_usize_ptr(value.base.location())
}

#[inline]
pub unsafe fn UncheckedCast_JSFinalizationRegistry_JSObject(value: Handle_JSObject) -> Handle_JSFinalizationRegistry {
    Handle_JSFinalizationRegistry::new_usize_ptr(value.base.location())
}

#[inline]
pub unsafe fn UncheckedCast_JSInterceptorMap_Map(value: Handle_Map) -> Handle_JSInterceptorMap {
    Handle_JSInterceptorMap::new_usize_ptr(value.base.location())
}

#[inline]
pub unsafe fn UncheckedCast_JSObject_WasmModuleObject(value: Handle_WasmModuleObject) -> Handle_JSObject {
    Handle_JSObject::new_usize_ptr(value.base.location())
}

#[inline]
pub unsafe fn UncheckedCast_JSReceiver_JSBoundFunction(value: Handle_JSBoundFunction) -> Handle_JSReceiver {
    Handle_JSReceiver::new_usize_ptr(value.base.location())
}

#[inline]
pub unsafe fn UncheckedCast_JSReceiver_JSPromise(value: Handle_JSPromise) -> Handle_JSReceiver {
    Handle_JSReceiver::new_usize_ptr(value.base.location())
}

#[inline]
pub unsafe fn UncheckedCast_JSWeakRef_JSObject(value: Handle_JSObject) -> Handle_JSWeakRef {
    Handle_JSWeakRef::new_usize_ptr(value.base.location())
}

#[inline]
pub unsafe fn UncheckedCast_2912(value: Handle_Foreign) -> Handle_Managed_WithSharedManagedTag {
    Handle_Managed_WithSharedManagedTag::new_usize_ptr(value.base.location())
}

#[inline]
pub unsafe fn UncheckedCast_3618(value: Handle_Object) -> Handle_Managed_WithSharedManagedTag {
    Handle_Managed_WithSharedManagedTag::new_usize_ptr(value.base.location())
}

#[inline]
pub unsafe fn UncheckedCast_Object_FixedArray(value: Handle_FixedArray) -> Handle_Object {
    Handle_Object::new_usize_ptr(value.base.location())
}

#[inline]
pub unsafe fn UncheckedCast_Object_FixedArrayBase(value: Handle_FixedArrayBase) -> Handle_Object {
    Handle_Object::new_usize_ptr(value.base.location())
}

#[inline]
pub unsafe fn UncheckedCast_Object_JSObject(value: Handle_JSObject) -> Handle_Object {
    Handle_Object::new_usize_ptr(value.base.location())
}

#[inline]
pub unsafe fn UncheckedCast_e51e(value: Handle_Microtask) -> Handle_PromiseFulfillReactionJobTask {
    Handle_PromiseFulfillReactionJobTask::new(value.base.location())
}

#[inline]
pub unsafe fn UncheckedCast_a2dc(value: Handle_Microtask) -> Handle_PromiseRejectReactionJobTask {
    Handle_PromiseRejectReactionJobTask::new(value.base.location())
}

#[inline]
pub unsafe fn UncheckedCast_TrustedByteArray_HeapObject(value: Handle_HeapObject) -> Handle_TrustedByteArray {
    Handle_TrustedByteArray::new_usize_ptr(value.base.location())
}

#[inline]
pub unsafe fn UncheckedCast_TrustedByteArray_Object(value: Handle_Object) -> Handle_TrustedByteArray {
    Handle_TrustedByteArray::new_usize_ptr(value.base.location())
}

#[inline]
pub unsafe fn UncheckedCast_TrustedByteArray_TrustedObject(value: Handle_TrustedObject) -> Handle_TrustedByteArray {
    Handle_TrustedByteArray::new_usize_ptr(value.base.location())
}

#[inline]
pub unsafe fn UncheckedCast_7d0a(value: Handle_TrustedForeign) -> Handle_TrustedManaged_DeleteCounter {
    Handle_TrustedManaged_DeleteCounter::new(value.base.location())
}

impl Handle_CppGCManaged_DeleteNative {
    #[inline(always)]
    pub unsafe fn new(object: Tagged_CppGCManaged_DeleteNative, isolate: *mut Isolate) -> Self {
        Self { base: HandleBase::new_usize_Isolate_ptr(object.base.base.ptr(), isolate) }
    }
}

impl Handle_CppGCManaged_DeleteCounter {
    #[inline(always)]
    pub unsafe fn new(object: Tagged_CppGCManaged_DeleteCounter, isolate: *mut Isolate) -> Self {
        Self { base: HandleBase::new_usize_Isolate_ptr(object.base.base.ptr(), isolate) }
    }
}

impl Handle_JSWeakCollection {
    #[inline(always)]
    pub unsafe fn new_Tagged_JSWeakCollection(object: Tagged_JSWeakCollection, isolate: *mut Isolate) -> Self {
        Self { base: HandleBase::new_usize_Isolate_ptr(object.base.base.ptr(), isolate) }
    }
}

impl Handle_JSWeakRef {
    #[inline(always)]
    pub unsafe fn new_Tagged_JSWeakRef(object: Tagged_JSWeakRef, isolate: *mut Isolate) -> Self {
        Self { base: HandleBase::new_usize_Isolate_ptr(object.base.base.ptr(), isolate) }
    }
}

impl Handle_JSWeakSet {
    #[inline(always)]
    pub unsafe fn new(object: Tagged_JSWeakSet, isolate: *mut Isolate) -> Self {
        Self { base: HandleBase::new_usize_Isolate_ptr(object.base.base.ptr(), isolate) }
    }
}

impl Handle_Managed_WithSharedManagedTag {
    #[inline(always)]
    pub unsafe fn new_Tagged_Managed_WithSharedManagedTag(
        object: Tagged_Managed_WithSharedManagedTag,
        isolate: *mut Isolate,
    ) -> Self {
        Self { base: HandleBase::new_usize_Isolate_ptr(object.base.base.ptr(), isolate) }
    }
}

impl Handle_OrderedNameDictionary {
    #[inline(always)]
    pub unsafe fn new_Tagged_OrderedNameDictionary(
        object: Tagged_OrderedNameDictionary,
        isolate: *mut Isolate,
    ) -> Self {
        Self { base: HandleBase::new_usize_Isolate_ptr(object.base.base.ptr(), isolate) }
    }
}

impl Handle_ReadOnly_FixedArray {
    #[inline(always)]
    pub unsafe fn new_Tagged_ReadOnly_FixedArray(object: Tagged_ReadOnly_FixedArray, isolate: *mut Isolate) -> Self {
        Self { base: HandleBase::new_usize_Isolate_ptr(object.base.base.base.ptr(), isolate) }
    }
}

impl Handle_ReadOnly_InternalizedString {
    #[inline(always)]
    pub unsafe fn new_Tagged_ReadOnly_InternalizedString(
        object: Tagged_ReadOnly_InternalizedString,
        isolate: *mut Isolate,
    ) -> Self {
        Self { base: HandleBase::new_usize_Isolate_ptr(object.base.base.base.ptr(), isolate) }
    }
}

impl Handle_Context {
    #[inline(always)]
    pub unsafe fn new_Tagged_Context_LocalHeap_ptr(object: Tagged_Context, local_heap: *mut LocalHeap) -> Self {
        Self { base: HandleBase::new_usize_LocalHeap_ptr(object.base.base.ptr(), local_heap) }
    }
}

impl Handle_DescriptorArray {
    #[inline(always)]
    pub unsafe fn new_Tagged_DescriptorArray_LocalHeap_ptr(
        object: Tagged_DescriptorArray,
        local_heap: *mut LocalHeap,
    ) -> Self {
        Self { base: HandleBase::new_usize_LocalHeap_ptr(object.base.base.ptr(), local_heap) }
    }
}

impl Handle_HeapNumber {
    #[inline(always)]
    pub unsafe fn new_Tagged_HeapNumber_LocalHeap_ptr(object: Tagged_HeapNumber, local_heap: *mut LocalHeap) -> Self {
        Self { base: HandleBase::new_usize_LocalHeap_ptr(object.base.base.ptr(), local_heap) }
    }
}

impl Handle_ScriptContextTable {
    #[inline(always)]
    pub unsafe fn new_Tagged_ScriptContextTable_LocalHeap_ptr(
        object: Tagged_ScriptContextTable,
        local_heap: *mut LocalHeap,
    ) -> Self {
        Self { base: HandleBase::new_usize_LocalHeap_ptr(object.base.base.ptr(), local_heap) }
    }
}

impl Handle_Smi {
    #[inline(always)]
    pub unsafe fn new_Tagged_Smi_LocalHeap_ptr(object: Tagged_Smi, local_heap: *mut LocalHeap) -> Self {
        Self { base: HandleBase::new_usize_LocalHeap_ptr(object.base.ptr(), local_heap) }
    }
}

#[inline(always)]
pub unsafe fn handle_CppGCManaged_DeleteNative(
    object: Tagged_CppGCManaged_DeleteNative,
    isolate: *mut Isolate,
) -> Handle_CppGCManaged_DeleteNative {
    Handle_CppGCManaged_DeleteNative::new(object, isolate)
}

#[inline(always)]
pub unsafe fn handle_CppGCManaged_DeleteCounter(
    object: Tagged_CppGCManaged_DeleteCounter,
    isolate: *mut Isolate,
) -> Handle_CppGCManaged_DeleteCounter {
    Handle_CppGCManaged_DeleteCounter::new(object, isolate)
}

#[inline(always)]
pub unsafe fn handle_InstructionStream(
    object: Tagged_InstructionStream,
    isolate: *mut Isolate,
) -> Handle_InstructionStream {
    Handle_InstructionStream::new_Tagged_InstructionStream_Isolate_ptr(object, isolate)
}

#[inline(always)]
pub unsafe fn handle_ReadOnly_InternalizedString(
    object: Tagged_ReadOnly_InternalizedString,
    isolate: *mut Isolate,
) -> Handle_ReadOnly_InternalizedString {
    Handle_ReadOnly_InternalizedString::new_Tagged_ReadOnly_InternalizedString(object, isolate)
}

#[inline(always)]
pub unsafe fn handle_WasmTableObject(object: Tagged_WasmTableObject, isolate: *mut Isolate) -> Handle_WasmTableObject {
    Handle_WasmTableObject::new_Tagged_WasmTableObject(object, isolate)
}

#[inline(always)]
pub unsafe fn handle_HeapNumber(object: Tagged_HeapNumber, local_heap: *mut LocalHeap) -> Handle_HeapNumber {
    Handle_HeapNumber::new_Tagged_HeapNumber_LocalHeap_ptr(object, local_heap)
}

#[inline(always)]
pub unsafe fn handle_Smi(object: Tagged_Smi, local_heap: *mut LocalHeap) -> Handle_Smi {
    Handle_Smi::new_Tagged_Smi_LocalHeap_ptr(object, local_heap)
}

#[inline]
pub unsafe fn Is_TrustedByteArray_TrustedObject_DirectHandle_TrustedObject(value: DirectHandle_TrustedObject) -> bool {
    crate::src::objects::casting::Is_TrustedByteArray_TrustedObject(value.op_deref())
}

#[inline]
pub unsafe fn UncheckedCast_Boolean_Object(value: DirectHandle_Object) -> DirectHandle_Boolean {
    DirectHandle_Boolean::new_Boolean(crate::src::handles::handles::UncheckedCast_Boolean_Object(value.handle_))
}

#[inline]
pub unsafe fn UncheckedCast_Code_Object(value: DirectHandle_Object) -> DirectHandle_Code {
    DirectHandle_Code::new_Code(crate::src::handles::handles::UncheckedCast_Code_Object(value.handle_))
}

#[inline]
pub unsafe fn UncheckedCast_ConsString_ConsString_DirectHandle_ConsString(
    value: DirectHandle_ConsString,
) -> DirectHandle_ConsString {
    DirectHandle_ConsString::new_ConsString(UncheckedCast_ConsString_ConsString(value.handle_))
}

#[inline]
pub unsafe fn UncheckedCast_ExtendedMap_Map(value: DirectHandle_Map) -> DirectHandle_ExtendedMap {
    DirectHandle_ExtendedMap::new_ExtendedMap(crate::src::handles::handles::UncheckedCast_ExtendedMap_Map(
        value.handle_,
    ))
}

#[inline]
pub unsafe fn UncheckedCast_ExternalOneByteString_String__DirectHandle_String_(
    value: DirectHandle_String_,
) -> DirectHandle_ExternalOneByteString {
    DirectHandle_ExternalOneByteString::new_ExternalOneByteString(UncheckedCast_ExternalOneByteString_String_(
        value.handle_,
    ))
}

#[inline]
pub unsafe fn UncheckedCast_ExternalString_String__DirectHandle_String_(
    value: DirectHandle_String_,
) -> DirectHandle_ExternalString {
    DirectHandle_ExternalString::new_ExternalString(UncheckedCast_ExternalString_String_(value.handle_))
}

#[inline]
pub unsafe fn UncheckedCast_ExternalTwoByteString_String__DirectHandle_String_(
    value: DirectHandle_String_,
) -> DirectHandle_ExternalTwoByteString {
    DirectHandle_ExternalTwoByteString::new_ExternalTwoByteString(UncheckedCast_ExternalTwoByteString_String_(
        value.handle_,
    ))
}

#[inline]
pub unsafe fn UncheckedCast_JSArrayBuffer_JSArrayBuffer_DirectHandle_JSArrayBuffer(
    value: DirectHandle_JSArrayBuffer,
) -> DirectHandle_JSArrayBuffer {
    DirectHandle_JSArrayBuffer::new_JSArrayBuffer(UncheckedCast_JSArrayBuffer_JSArrayBuffer(value.handle_))
}

#[inline]
pub unsafe fn UncheckedCast_JSInterceptorMap_Map_DirectHandle_Map(
    value: DirectHandle_Map,
) -> DirectHandle_JSInterceptorMap {
    DirectHandle_JSInterceptorMap::new_JSInterceptorMap(UncheckedCast_JSInterceptorMap_Map(value.handle_))
}

#[inline]
pub unsafe fn UncheckedCast_JSObject_WasmModuleObject_DirectHandle_WasmModuleObject(
    value: DirectHandle_WasmModuleObject,
) -> DirectHandle_JSObject {
    DirectHandle_JSObject::new_JSObject(UncheckedCast_JSObject_WasmModuleObject(value.handle_))
}

#[inline]
pub unsafe fn UncheckedCast_JSReceiver_JSBoundFunction_DirectHandle_JSBoundFunction(
    value: DirectHandle_JSBoundFunction,
) -> DirectHandle_JSReceiver {
    DirectHandle_JSReceiver::new_JSReceiver(UncheckedCast_JSReceiver_JSBoundFunction(value.handle_))
}

#[inline]
pub unsafe fn UncheckedCast_JSReceiver_JSPromise_DirectHandle_JSPromise(
    value: DirectHandle_JSPromise,
) -> DirectHandle_JSReceiver {
    DirectHandle_JSReceiver::new_JSReceiver(UncheckedCast_JSReceiver_JSPromise(value.handle_))
}

#[inline]
pub unsafe fn UncheckedCast_Object_FixedArray_DirectHandle_FixedArray(
    value: DirectHandle_FixedArray,
) -> DirectHandle_Object {
    DirectHandle_Object::new_Object(UncheckedCast_Object_FixedArray(value.handle_))
}

#[inline]
pub unsafe fn UncheckedCast_Object_FixedArrayBase_DirectHandle_FixedArrayBase(
    value: DirectHandle_FixedArrayBase,
) -> DirectHandle_Object {
    DirectHandle_Object::new_Object(UncheckedCast_Object_FixedArrayBase(value.handle_))
}

#[inline]
pub unsafe fn UncheckedCast_Object_PropertyArray(value: DirectHandle_PropertyArray) -> DirectHandle_Object {
    DirectHandle_Object::new_Object(crate::src::handles::handles::UncheckedCast_Object_PropertyArray(value.handle_))
}

#[inline]
pub unsafe fn UncheckedCast_e5fc(value: DirectHandle_Microtask) -> DirectHandle_PromiseFulfillReactionJobTask {
    DirectHandle_PromiseFulfillReactionJobTask::new_PromiseFulfillReactionJobTask(UncheckedCast_e51e(value.handle_))
}

#[inline]
pub unsafe fn UncheckedCast_7385(value: DirectHandle_Microtask) -> DirectHandle_PromiseRejectReactionJobTask {
    DirectHandle_PromiseRejectReactionJobTask::new_PromiseRejectReactionJobTask(UncheckedCast_a2dc(value.handle_))
}

#[inline]
pub unsafe fn UncheckedCast_SwissNameDictionary_Object(value: DirectHandle_Object) -> DirectHandle_SwissNameDictionary {
    DirectHandle_SwissNameDictionary::new_SwissNameDictionary(
        crate::src::handles::handles::UncheckedCast_SwissNameDictionary_Object(value.handle_),
    )
}

#[inline]
pub unsafe fn UncheckedCast_TrustedByteArray_HeapObject_DirectHandle_HeapObject(
    value: DirectHandle_HeapObject,
) -> DirectHandle_TrustedByteArray {
    DirectHandle_TrustedByteArray::new_TrustedByteArray(UncheckedCast_TrustedByteArray_HeapObject(value.handle_))
}

#[inline]
pub unsafe fn UncheckedCast_TrustedByteArray_TrustedObject_DirectHandle_TrustedObject(
    value: DirectHandle_TrustedObject,
) -> DirectHandle_TrustedByteArray {
    DirectHandle_TrustedByteArray::new_TrustedByteArray(UncheckedCast_TrustedByteArray_TrustedObject(value.handle_))
}

#[inline(always)]
pub unsafe fn direct_handle_PreparseData(
    object: Tagged_PreparseData,
    isolate: *mut Isolate,
) -> DirectHandle_PreparseData {
    DirectHandle_PreparseData::new(object, isolate)
}

#[inline(always)]
pub unsafe fn direct_handle_ReadOnly_FixedArray(
    object: Tagged_ReadOnly_FixedArray,
    isolate: *mut Isolate,
) -> DirectHandle_ReadOnly_FixedArray {
    DirectHandle_ReadOnly_FixedArray::new(object, isolate)
}

#[inline(always)]
pub unsafe fn direct_handle_ReadOnly_InternalizedString(
    object: Tagged_ReadOnly_InternalizedString,
    isolate: *mut Isolate,
) -> DirectHandle_ReadOnly_InternalizedString {
    DirectHandle_ReadOnly_InternalizedString::new(object, isolate)
}

#[inline(always)]
pub unsafe fn direct_handle_WeakCell(object: Tagged_WeakCell, isolate: *mut Isolate) -> DirectHandle_WeakCell {
    DirectHandle_WeakCell::new(object, isolate)
}

#[inline(always)]
pub unsafe fn direct_handle_HeapNumber(
    object: Tagged_HeapNumber,
    local_heap: *mut LocalHeap,
) -> DirectHandle_HeapNumber {
    DirectHandle_HeapNumber::new(object, local_heap)
}

impl HandleScope {
    pub unsafe fn CloseAndEscape_BytecodeArray_Handle(
        this: *mut Self,
        handle_value: Handle_BytecodeArray,
    ) -> Handle_BytecodeArray {
        let current = Isolate::handle_scope_data((*this).isolate_);
        let value: Tagged_BytecodeArray = handle_value.op_deref();
        // Throw away all handles in the current scope.
        Self::CloseScope((*this).isolate_, (*this).prev_next_, (*this).prev_limit_);
        let result = Handle_BytecodeArray::new_Tagged_BytecodeArray_Isolate_ptr(value, (*this).isolate_);
        // Reinitialize the current scope (so that it's ready
        // to be used or closed again).
        (*this).prev_next_ = (*current).next;
        (*this).prev_limit_ = (*current).limit;
        (*current).level_ = (*current).level_.wrapping_add(1);
        result
    }

    pub unsafe fn CloseAndEscape_Code_DirectHandle(
        this: *mut Self,
        handle_value: DirectHandle_Code,
    ) -> DirectHandle_Code {
        let current = Isolate::handle_scope_data((*this).isolate_);
        let value: Tagged_Code = handle_value.op_deref();
        // Throw away all handles in the current scope.
        Self::CloseScope((*this).isolate_, (*this).prev_next_, (*this).prev_limit_);
        let result = DirectHandle_Code::new_Tagged_Code_Isolate_ptr(value, (*this).isolate_);
        // Reinitialize the current scope (so that it's ready
        // to be used or closed again).
        (*this).prev_next_ = (*current).next;
        (*this).prev_limit_ = (*current).limit;
        (*current).level_ = (*current).level_.wrapping_add(1);
        result
    }

    pub unsafe fn CloseAndEscape_InstructionStream_Handle(
        this: *mut Self,
        handle_value: Handle_InstructionStream,
    ) -> Handle_InstructionStream {
        let current = Isolate::handle_scope_data((*this).isolate_);
        let value: Tagged_InstructionStream = handle_value.op_deref();
        // Throw away all handles in the current scope.
        Self::CloseScope((*this).isolate_, (*this).prev_next_, (*this).prev_limit_);
        let result = Handle_InstructionStream::new_Tagged_InstructionStream_Isolate_ptr(value, (*this).isolate_);
        // Reinitialize the current scope (so that it's ready
        // to be used or closed again).
        (*this).prev_next_ = (*current).next;
        (*this).prev_limit_ = (*current).limit;
        (*current).level_ = (*current).level_.wrapping_add(1);
        result
    }

    pub unsafe fn CloseAndEscape_JSInterceptorMap_DirectHandle(
        this: *mut Self,
        handle_value: DirectHandle_JSInterceptorMap,
    ) -> DirectHandle_JSInterceptorMap {
        let current = Isolate::handle_scope_data((*this).isolate_);
        let value: Tagged_JSInterceptorMap = handle_value.op_deref();
        // Throw away all handles in the current scope.
        Self::CloseScope((*this).isolate_, (*this).prev_next_, (*this).prev_limit_);
        let result = DirectHandle_JSInterceptorMap::new_Tagged_JSInterceptorMap(value, (*this).isolate_);
        // Reinitialize the current scope (so that it's ready
        // to be used or closed again).
        (*this).prev_next_ = (*current).next;
        (*this).prev_limit_ = (*current).limit;
        (*current).level_ = (*current).level_.wrapping_add(1);
        result
    }

    pub unsafe fn CloseAndEscape_JSWeakRef_Handle(this: *mut Self, handle_value: Handle_JSWeakRef) -> Handle_JSWeakRef {
        let current = Isolate::handle_scope_data((*this).isolate_);
        let value: Tagged_JSWeakRef = handle_value.op_deref();
        // Throw away all handles in the current scope.
        Self::CloseScope((*this).isolate_, (*this).prev_next_, (*this).prev_limit_);
        let result = Handle_JSWeakRef::new_Tagged_JSWeakRef(value, (*this).isolate_);
        // Reinitialize the current scope (so that it's ready
        // to be used or closed again).
        (*this).prev_next_ = (*current).next;
        (*this).prev_limit_ = (*current).limit;
        (*current).level_ = (*current).level_.wrapping_add(1);
        result
    }

    pub unsafe fn CloseAndEscape_Script_Handle(this: *mut Self, handle_value: Handle_Script) -> Handle_Script {
        let current = Isolate::handle_scope_data((*this).isolate_);
        let value: Tagged_Script = handle_value.op_deref();
        // Throw away all handles in the current scope.
        Self::CloseScope((*this).isolate_, (*this).prev_next_, (*this).prev_limit_);
        let result = Handle_Script::new_Tagged_Script_Isolate_ptr(value, (*this).isolate_);
        // Reinitialize the current scope (so that it's ready
        // to be used or closed again).
        (*this).prev_next_ = (*current).next;
        (*this).prev_limit_ = (*current).limit;
        (*current).level_ = (*current).level_.wrapping_add(1);
        result
    }

    pub unsafe fn CloseAndEscape_WeakArrayList_Handle(
        this: *mut Self,
        handle_value: Handle_WeakArrayList,
    ) -> Handle_WeakArrayList {
        let current = Isolate::handle_scope_data((*this).isolate_);
        let value: Tagged_WeakArrayList = handle_value.op_deref();
        // Throw away all handles in the current scope.
        Self::CloseScope((*this).isolate_, (*this).prev_next_, (*this).prev_limit_);
        let result = Handle_WeakArrayList::new_Tagged_WeakArrayList_Isolate_ptr(value, (*this).isolate_);
        // Reinitialize the current scope (so that it's ready
        // to be used or closed again).
        (*this).prev_next_ = (*current).next;
        (*this).prev_limit_ = (*current).limit;
        (*current).level_ = (*current).level_.wrapping_add(1);
        result
    }

    pub unsafe fn CloseAndEscape_WeakFixedArray_Handle(
        this: *mut Self,
        handle_value: Handle_WeakFixedArray,
    ) -> Handle_WeakFixedArray {
        let current = Isolate::handle_scope_data((*this).isolate_);
        let value: Tagged_WeakFixedArray = handle_value.op_deref();
        // Throw away all handles in the current scope.
        Self::CloseScope((*this).isolate_, (*this).prev_next_, (*this).prev_limit_);
        let result = Handle_WeakFixedArray::new_Tagged_WeakFixedArray_Isolate_ptr(value, (*this).isolate_);
        // Reinitialize the current scope (so that it's ready
        // to be used or closed again).
        (*this).prev_next_ = (*current).next;
        (*this).prev_limit_ = (*current).limit;
        (*current).level_ = (*current).level_.wrapping_add(1);
        result
    }
}

// ----------------------------------------------------------------------------
// A Handle provides a reference to an object that survives relocation by
// the garbage collector.
//
// Handles are only valid within a HandleScope. When a handle is created
// for an object a cell is allocated in the current HandleScope.
//
// Also note that Handles do not provide default equality comparison or hashing
// operators on purpose. Such operators would be misleading, because intended
// semantics is ambiguous between Handle location and object identity. Instead
// use either {is_identical_to} or {location} explicitly.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Handle_CppGCManaged_DeleteNative {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Handle_CppGCManaged_DeleteCounter {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Handle_JSWeakSet {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Handle_Managed_WithSharedManagedTag {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Handle_TrustedManaged_DeleteCounter {
    pub base: HandleBase,
}

impl Handle_JSInterceptorMap {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl Handle_JSWeakRef {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl Handle_Managed_WithSharedManagedTag {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl Handle_FeedbackMetadata {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self { Self { base: HandleBase::new(location) } }
}

impl Handle_Managed_WithSharedManagedTag {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self { Self { base: HandleBase::new(location) } }
}

impl Handle_TrustedManaged_DeleteCounter {
    #[inline(always)]
    pub unsafe fn new(location: *mut usize) -> Self { Self { base: HandleBase::new(location) } }
}

impl Handle_Boolean {
    // Constructor for handling automatic up casting.
    // Ex. Handle<JSFunction> can be passed when Handle<Object> is expected.
    #[inline(always)]
    pub unsafe fn new_True(handle: Handle_True) -> Self { Self { base: handle.base } }
}

impl Handle_HeapObject {
    #[inline(always)]
    pub unsafe fn new_ReadOnly_Undefined(handle: Handle_ReadOnly_Undefined) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_SmallOrderedHashMap(handle: Handle_SmallOrderedHashMap) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_SmallOrderedHashSet(handle: Handle_SmallOrderedHashSet) -> Self { Self { base: handle.base } }
}

impl Handle_Hole {
    #[inline(always)]
    pub unsafe fn new_TheHole(handle: Handle_TheHole) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_UninitializedHole(handle: Handle_UninitializedHole) -> Self { Self { base: handle.base } }
}

impl Handle_JSReceiver {
    #[inline(always)]
    pub unsafe fn new_JSBoundFunction(handle: Handle_JSBoundFunction) -> Self { Self { base: handle.base } }
}

impl Handle_JSWeakCollection {
    #[inline(always)]
    pub unsafe fn new_JSWeakSet(handle: Handle_JSWeakSet) -> Self { Self { base: handle.base } }
}

impl Handle_Microtask {
    #[inline(always)]
    pub unsafe fn new_CallbackTask(handle: Handle_CallbackTask) -> Self { Self { base: handle.base } }
}

impl Handle_Object {
    #[inline(always)]
    pub unsafe fn new_DoubleStringCache(handle: Handle_DoubleStringCache) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_Hole(handle: Handle_Hole) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_JSFinalizationRegistry(handle: Handle_JSFinalizationRegistry) -> Self {
        Self { base: handle.base }
    }

    #[inline(always)]
    pub unsafe fn new_Managed_WithSharedManagedTag(handle: Handle_Managed_WithSharedManagedTag) -> Self {
        Self { base: handle.base }
    }

    #[inline(always)]
    pub unsafe fn new_Oddball(handle: Handle_Oddball) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_ProtectedFixedArray(handle: Handle_ProtectedFixedArray) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_ProtectedWeakFixedArray(handle: Handle_ProtectedWeakFixedArray) -> Self {
        Self { base: handle.base }
    }

    #[inline(always)]
    pub unsafe fn new_SmiStringCache(handle: Handle_SmiStringCache) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_TrustedByteArray(handle: Handle_TrustedByteArray) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_TrustedFixedArray(handle: Handle_TrustedFixedArray) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_TrustedWeakFixedArray(handle: Handle_TrustedWeakFixedArray) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_85aa(handle: Handle_fe3d) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_WasmDispatchTable(handle: Handle_WasmDispatchTable) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_WasmTableObject(handle: Handle_WasmTableObject) -> Self { Self { base: handle.base } }
}

impl Handle_Oddball {
    #[inline(always)]
    pub unsafe fn new_Undefined(handle: Handle_Undefined) -> Self { Self { base: handle.base } }
}

impl Handle_String_ {
    #[inline(always)]
    pub unsafe fn new_ExternalString(handle: Handle_ExternalString) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_InternalizedString(handle: Handle_ReadOnly_InternalizedString) -> Self {
        Self { base: handle.base }
    }
}

impl Handle_TrustedObject {
    #[inline(always)]
    pub unsafe fn new_TrustedByteArray(handle: Handle_TrustedByteArray) -> Self { Self { base: handle.base } }
}

impl Handle_JSAny {
    #[inline(always)]
    pub unsafe fn new_JSFinalizationRegistry(handle: Handle_JSFinalizationRegistry) -> Self {
        Self { base: handle.base }
    }

    #[inline(always)]
    pub unsafe fn new_String_(handle: Handle_String_) -> Self { Self { base: handle.base } }
}

impl Handle_EnumCache {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> Tagged_EnumCache {
        // For non-HeapObjects, there's no on-heap object to dereference, so
        // disallow using operator->.
        //
        // If you got an error here and want to access the Tagged<T>, use
        // operator* -- e.g. for `Tagged<Smi>::value()`, use `(*handle).value()`.
        self.op_deref()
    }
}

impl Handle_JSWeakSet {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> Tagged_JSWeakSet {
        // For non-HeapObjects, there's no on-heap object to dereference, so
        // disallow using operator->.
        //
        // If you got an error here and want to access the Tagged<T>, use
        // operator* -- e.g. for `Tagged<Smi>::value()`, use `(*handle).value()`.
        self.op_deref()
    }
}

impl Handle_Managed_WithSharedManagedTag {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> Tagged_Managed_WithSharedManagedTag {
        // For non-HeapObjects, there's no on-heap object to dereference, so
        // disallow using operator->.
        //
        // If you got an error here and want to access the Tagged<T>, use
        // operator* -- e.g. for `Tagged<Smi>::value()`, use `(*handle).value()`.
        self.op_deref()
    }
}

impl Handle_TrustedManaged_DeleteCounter {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> Tagged_TrustedManaged_DeleteCounter {
        // For non-HeapObjects, there's no on-heap object to dereference, so
        // disallow using operator->.
        //
        // If you got an error here and want to access the Tagged<T>, use
        // operator* -- e.g. for `Tagged<Smi>::value()`, use `(*handle).value()`.
        self.op_deref()
    }
}

impl Handle_JSWeakSet {
    #[inline(always)]
    pub unsafe fn op_deref(self) -> Tagged_JSWeakSet {
        // This static type check also fails for forward class declarations. We
        // check on access instead of on construction to allow Handles to forward
        // declared types.
        Tagged_JSWeakSet::new(*self.base.location())
    }
}

impl Handle_Managed_WithSharedManagedTag {
    #[inline(always)]
    pub unsafe fn op_deref(self) -> Tagged_Managed_WithSharedManagedTag {
        // This static type check also fails for forward class declarations. We
        // check on access instead of on construction to allow Handles to forward
        // declared types.
        Tagged_Managed_WithSharedManagedTag::new(*self.base.location())
    }
}

impl Handle_TrustedManaged_DeleteCounter {
    #[inline(always)]
    pub unsafe fn op_deref(self) -> Tagged_TrustedManaged_DeleteCounter {
        // This static type check also fails for forward class declarations. We
        // check on access instead of on construction to allow Handles to forward
        // declared types.
        Tagged_TrustedManaged_DeleteCounter::new(*self.base.location())
    }
}

impl Handle_TrustedObject {
    // Consider declaring values that contain empty handles as
    // MaybeHandle to force validation before being used as handles.
    #[inline]
    pub unsafe fn null() -> Self { Self::new() }
}

impl Handle_JSFunction {
    // Patches this Handle's value, in-place, with a new value. All indirect
    // handles with the same location will see this update.
    #[inline]
    pub unsafe fn PatchValue(this: *mut Self, new_value: Tagged_JSFunction) {
        *(*this).base.location_ = new_value.base.base.ptr();
    }
}

// ----------------------------------------------------------------------------
// When conservative stack scanning is disabled, DirectHandle is a wrapper
// around IndirectHandle (i.e. Handle). To preserve conservative stack scanning
// semantics, DirectHandle be implicitly created from an IndirectHandle, but
// does not implicitly convert to an IndirectHandle.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandle_JSWeakMap {
    pub handle_: Handle_JSWeakMap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandle_JSWeakSet {
    pub handle_: Handle_JSWeakSet,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandle_Managed_WithSharedManagedTag {
    pub handle_: Handle_Managed_WithSharedManagedTag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandle_ReadOnly_FixedArray {
    pub handle_: Handle_ReadOnly_FixedArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandle_ReadOnly_InternalizedString {
    pub handle_: Handle_ReadOnly_InternalizedString,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandle_TrustedManaged_DeleteCounter {
    pub handle_: Handle_TrustedManaged_DeleteCounter,
}

impl DirectHandle_TrustedObject {
    #[inline(always)]
    pub unsafe fn null() -> Self { Self::new_TrustedObject(Handle_TrustedObject::null()) }
}

impl DirectHandle_InstructionStream {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: Handle_InstructionStream::new() } }
}

impl DirectHandle_JSInterceptorMap {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: Handle_JSInterceptorMap::new() } }
}

impl DirectHandle_Managed_WithSharedManagedTag {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: Handle_Managed_WithSharedManagedTag::new() } }
}

impl DirectHandle_ExternalTwoByteString {
    #[inline(always)]
    pub unsafe fn new(object: Tagged_ExternalTwoByteString, isolate: *mut Isolate) -> Self {
        Self { handle_: Handle_ExternalTwoByteString::new_Tagged_ExternalTwoByteString(object, isolate) }
    }
}

impl DirectHandle_JSWeakCollection {
    #[inline(always)]
    pub unsafe fn new(object: Tagged_JSWeakCollection, isolate: *mut Isolate) -> Self {
        Self { handle_: Handle_JSWeakCollection::new_Tagged_JSWeakCollection(object, isolate) }
    }
}

impl DirectHandle_Managed_WithSharedManagedTag {
    #[inline(always)]
    pub unsafe fn new_Tagged_Managed_WithSharedManagedTag(
        object: Tagged_Managed_WithSharedManagedTag,
        isolate: *mut Isolate,
    ) -> Self {
        Self { handle_: Handle_Managed_WithSharedManagedTag::new_Tagged_Managed_WithSharedManagedTag(object, isolate) }
    }
}

impl DirectHandle_PreparseData {
    #[inline(always)]
    pub unsafe fn new(object: Tagged_PreparseData, isolate: *mut Isolate) -> Self {
        Self { handle_: Handle_PreparseData::new(object, isolate) }
    }
}

impl DirectHandle_ReadOnly_FixedArray {
    #[inline(always)]
    pub unsafe fn new(object: Tagged_ReadOnly_FixedArray, isolate: *mut Isolate) -> Self {
        Self { handle_: Handle_ReadOnly_FixedArray::new_Tagged_ReadOnly_FixedArray(object, isolate) }
    }
}

impl DirectHandle_ReadOnly_InternalizedString {
    #[inline(always)]
    pub unsafe fn new(object: Tagged_ReadOnly_InternalizedString, isolate: *mut Isolate) -> Self {
        Self { handle_: Handle_ReadOnly_InternalizedString::new_Tagged_ReadOnly_InternalizedString(object, isolate) }
    }
}

impl DirectHandle_StringSet {
    #[inline(always)]
    pub unsafe fn new_Tagged_StringSet(object: Tagged_StringSet, isolate: *mut Isolate) -> Self {
        Self { handle_: Handle_StringSet::new_Tagged_StringSet(object, isolate) }
    }
}

impl DirectHandle_Context {
    #[inline(always)]
    pub unsafe fn new_Tagged_Context_LocalHeap_ptr(object: Tagged_Context, local_heap: *mut LocalHeap) -> Self {
        Self { handle_: Handle_Context::new_Tagged_Context_LocalHeap_ptr(object, local_heap) }
    }
}

impl DirectHandle_DescriptorArray {
    #[inline(always)]
    pub unsafe fn new_LocalHeap_ptr(object: Tagged_DescriptorArray, local_heap: *mut LocalHeap) -> Self {
        Self { handle_: Handle_DescriptorArray::new_Tagged_DescriptorArray_LocalHeap_ptr(object, local_heap) }
    }
}

impl DirectHandle_HeapNumber {
    #[inline(always)]
    pub unsafe fn new(object: Tagged_HeapNumber, local_heap: *mut LocalHeap) -> Self {
        Self { handle_: Handle_HeapNumber::new_Tagged_HeapNumber_LocalHeap_ptr(object, local_heap) }
    }
}

impl DirectHandle_Map {
    #[inline(always)]
    pub unsafe fn new_Tagged_Map_LocalHeap_ptr(object: Tagged_Map, local_heap: *mut LocalHeap) -> Self {
        Self { handle_: Handle_Map::new_Tagged_Map_LocalHeap_ptr(object, local_heap) }
    }
}

impl DirectHandle_FixedArray {
    #[inline(always)]
    pub unsafe fn new_ReadOnly_FixedArray(handle: DirectHandle_ReadOnly_FixedArray) -> Self {
        Self { handle_: Handle_FixedArray::new_ReadOnly_FixedArray(handle.handle_) }
    }
}

impl DirectHandle_HeapObject {
    #[inline(always)]
    pub unsafe fn new_JSObject(handle: DirectHandle_JSObject) -> Self {
        Self { handle_: Handle_HeapObject::new_JSObject(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_Undefined(handle: DirectHandle_ReadOnly_Undefined) -> Self {
        Self { handle_: Handle_HeapObject::new_ReadOnly_Undefined(handle.handle_) }
    }
}

impl DirectHandle_JSReceiver {
    #[inline(always)]
    pub unsafe fn new_JSBoundFunction(handle: DirectHandle_JSBoundFunction) -> Self {
        Self { handle_: Handle_JSReceiver::new_JSBoundFunction(handle.handle_) }
    }
}

impl DirectHandle_JSWeakCollection {
    #[inline(always)]
    pub unsafe fn new_JSWeakMap_DirectHandle_JSWeakMap(handle: DirectHandle_JSWeakMap) -> Self {
        Self { handle_: Handle_JSWeakCollection::new_JSWeakMap(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_JSWeakSet_DirectHandle_JSWeakSet(handle: DirectHandle_JSWeakSet) -> Self {
        Self { handle_: Handle_JSWeakCollection::new_JSWeakSet(handle.handle_) }
    }
}

impl DirectHandle_Microtask {
    #[inline(always)]
    pub unsafe fn new_CallbackTask(handle: DirectHandle_CallbackTask) -> Self {
        Self { handle_: Handle_Microtask::new_CallbackTask(handle.handle_) }
    }
}

impl DirectHandle_Object {
    #[inline(always)]
    pub unsafe fn new_Boolean_DirectHandle_Boolean(handle: DirectHandle_Boolean) -> Self {
        Self { handle_: Handle_Object::new_Boolean(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_HeapNumber_DirectHandle_HeapNumber(handle: DirectHandle_HeapNumber) -> Self {
        Self { handle_: Handle_Object::new_HeapNumber(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_JSFinalizationRegistry(handle: DirectHandle_JSFinalizationRegistry) -> Self {
        Self { handle_: Handle_Object::new_JSFinalizationRegistry(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_JSProxy_DirectHandle_JSProxy(handle: DirectHandle_JSProxy) -> Self {
        Self { handle_: Handle_Object::new_JSProxy(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_LoadHandler(handle: DirectHandle_LoadHandler) -> Self {
        Self { handle_: Handle_Object::new_LoadHandler(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_SwissNameDictionary(handle: DirectHandle_SwissNameDictionary) -> Self {
        Self { handle_: Handle_Object::new_SwissNameDictionary(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_WasmTableObject(handle: DirectHandle_WasmTableObject) -> Self {
        Self { handle_: Handle_Object::new_WasmTableObject(handle.handle_) }
    }
}

impl DirectHandle_String_ {
    #[inline(always)]
    pub unsafe fn new_ConsString(handle: DirectHandle_ConsString) -> Self {
        Self { handle_: Handle_String_::new_ConsString(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_ExternalString_DirectHandle_ExternalString(handle: DirectHandle_ExternalString) -> Self {
        Self { handle_: Handle_String_::new_ExternalString(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_ReadOnly_InternalizedString(handle: DirectHandle_ReadOnly_InternalizedString) -> Self {
        Self { handle_: Handle_String_::new_ReadOnly_InternalizedString(handle.handle_) }
    }
}

impl DirectHandle_JSAny {
    #[inline(always)]
    pub unsafe fn new_JSFinalizationRegistry(handle: DirectHandle_JSFinalizationRegistry) -> Self {
        Self { handle_: Handle_JSAny::new_JSFinalizationRegistry(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_String_(handle: DirectHandle_String_) -> Self {
        Self { handle_: Handle_JSAny::new_String_(handle.handle_) }
    }
}

impl DirectHandle_Boolean {
    #[inline(always)]
    pub unsafe fn new_True(handle: Handle_True) -> Self { Self { handle_: Handle_Boolean::new_True(handle) } }
}

impl DirectHandle_HeapObject {
    #[inline(always)]
    pub unsafe fn new_FixedArray(handle: Handle_FixedArray) -> Self {
        Self { handle_: Handle_HeapObject::new_FixedArray(handle) }
    }

    #[inline(always)]
    pub unsafe fn new_OrderedHashMap(handle: Handle_OrderedHashMap) -> Self {
        Self { handle_: Handle_HeapObject::new_OrderedHashMap(handle) }
    }

    #[inline(always)]
    pub unsafe fn new_OrderedHashSet(handle: Handle_OrderedHashSet) -> Self {
        Self { handle_: Handle_HeapObject::new_OrderedHashSet(handle) }
    }

    #[inline(always)]
    pub unsafe fn new_SmallOrderedHashMap(handle: Handle_SmallOrderedHashMap) -> Self {
        Self { handle_: Handle_HeapObject::new_SmallOrderedHashMap(handle) }
    }

    #[inline(always)]
    pub unsafe fn new_SmallOrderedHashSet(handle: Handle_SmallOrderedHashSet) -> Self {
        Self { handle_: Handle_HeapObject::new_SmallOrderedHashSet(handle) }
    }
}

impl DirectHandle_JSWeakCollection {
    #[inline(always)]
    pub unsafe fn new_JSWeakSet(handle: Handle_JSWeakSet) -> Self {
        Self { handle_: Handle_JSWeakCollection::new_JSWeakSet(handle) }
    }
}

impl DirectHandle_JSWeakMap {
    #[inline(always)]
    pub unsafe fn new_JSWeakMap(handle: Handle_JSWeakMap) -> Self { Self { handle_: handle } }
}

impl DirectHandle_JSWeakSet {
    #[inline(always)]
    pub unsafe fn new_JSWeakSet(handle: Handle_JSWeakSet) -> Self { Self { handle_: handle } }
}

impl DirectHandle_Managed_WithSharedManagedTag {
    #[inline(always)]
    pub unsafe fn new_Managed_WithSharedManagedTag(handle: Handle_Managed_WithSharedManagedTag) -> Self {
        Self { handle_: handle }
    }
}

impl DirectHandle_Map {
    #[inline(always)]
    pub unsafe fn new_WasmCustomMap(handle: Handle_WasmCustomMap) -> Self {
        Self { handle_: Handle_Map::new_WasmCustomMap(handle) }
    }
}

impl DirectHandle_Object {
    #[inline(always)]
    pub unsafe fn new_Code(handle: Handle_Code) -> Self { Self { handle_: Handle_Object::new_Code(handle) } }

    #[inline(always)]
    pub unsafe fn new_TransitionArray(handle: Handle_TransitionArray) -> Self {
        Self { handle_: Handle_Object::new_TransitionArray(handle) }
    }

    #[inline(always)]
    pub unsafe fn new_202c(handle: Handle_fe3d) -> Self { Self { handle_: Handle_Object::new_85aa(handle) } }
}

impl DirectHandle_String_ {
    #[inline(always)]
    pub unsafe fn new_ExternalString(handle: Handle_ExternalString) -> Self {
        Self { handle_: Handle_String_::new_ExternalString(handle) }
    }
}

impl DirectHandle_TrustedManaged_DeleteCounter {
    #[inline(always)]
    pub unsafe fn new_TrustedManaged_DeleteCounter(handle: Handle_TrustedManaged_DeleteCounter) -> Self {
        Self { handle_: handle }
    }
}

impl DirectHandle_TrustedObject {
    #[inline(always)]
    pub unsafe fn new_TrustedObject(handle: Handle_TrustedObject) -> Self { Self { handle_: handle } }
}

impl DirectHandle_EnumCache {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> Handle_EnumCache { self.handle_ }
}

impl DirectHandle_JSWeakMap {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> Handle_JSWeakMap { self.handle_ }
}

impl DirectHandle_JSWeakSet {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> Handle_JSWeakSet { self.handle_ }
}

impl DirectHandle_Managed_WithSharedManagedTag {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> Handle_Managed_WithSharedManagedTag { self.handle_ }
}

impl DirectHandle_PreparseData {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> Handle_PreparseData { self.handle_ }
}

impl DirectHandle_TrustedManaged_DeleteCounter {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> Handle_TrustedManaged_DeleteCounter { self.handle_ }
}

impl DirectHandle_DebugInfo {
    #[inline(always)]
    pub unsafe fn op_deref(self) -> Tagged_DebugInfo { self.handle_.op_deref() }
}

impl DirectHandle_ExternalString {
    #[inline(always)]
    pub unsafe fn op_deref(self) -> Tagged_ExternalString { self.handle_.op_deref() }
}

impl DirectHandle_JSInterceptorMap {
    #[inline(always)]
    pub unsafe fn op_deref(self) -> Tagged_JSInterceptorMap { self.handle_.op_deref() }
}

impl DirectHandle_LoadHandler {
    #[inline(always)]
    pub unsafe fn op_deref(self) -> Tagged_LoadHandler { self.handle_.op_deref() }
}

impl DirectHandle_Managed_WithSharedManagedTag {
    #[inline(always)]
    pub unsafe fn op_deref(self) -> Tagged_Managed_WithSharedManagedTag { self.handle_.op_deref() }
}

impl DirectHandle_TrustedManaged_DeleteCounter {
    #[inline(always)]
    pub unsafe fn op_deref(self) -> Tagged_TrustedManaged_DeleteCounter { self.handle_.op_deref() }
}

impl DirectHandle_Code {
    #[inline(always)]
    pub unsafe fn is_null(self) -> bool { self.handle_.base.is_null() }
}

impl DirectHandle_HeapNumber {
    #[inline(always)]
    pub unsafe fn is_null(self) -> bool { self.handle_.base.is_null() }
}

impl DirectHandle_JSArray {
    #[inline(always)]
    pub unsafe fn is_null(self) -> bool { self.handle_.base.is_null() }
}

impl DirectHandle_TrustedByteArray {
    #[inline(always)]
    pub unsafe fn is_null(self) -> bool { self.handle_.base.is_null() }
}

impl DirectHandle_TrustedObject {
    #[inline(always)]
    pub unsafe fn is_null(self) -> bool { self.handle_.base.is_null() }
}

impl DirectHandle_WasmInstanceObject {
    #[inline(always)]
    pub unsafe fn is_null(self) -> bool { self.handle_.base.is_null() }
}

impl DirectHandle_String_ {
    #[inline(always)]
    pub unsafe fn equals(self, other: Self) -> bool { self.handle_.equals(other.handle_) }
}

impl DirectHandle_Boolean {
    #[inline(always)]
    pub unsafe fn is_identical_to_True(self, other: Handle_True) -> bool {
        self.handle_.base.is_identical_to(other.base)
    }
}

impl DirectHandle_Object {
    #[inline(always)]
    pub unsafe fn is_identical_to_JSGlobalProxy(self, other: Handle_JSGlobalProxy) -> bool {
        self.handle_.base.is_identical_to(other.base)
    }

    #[inline(always)]
    pub unsafe fn is_identical_to_JSAny(self, other: Handle_JSAny) -> bool {
        self.handle_.base.is_identical_to(other.base)
    }
}

impl DirectHandle_HeapObject {
    #[inline(always)]
    pub unsafe fn is_identical_to_HeapObject(self, other: Self) -> bool {
        self.handle_.base.is_identical_to(other.handle_.base)
    }
}

impl DirectHandle_String_ {
    #[inline]
    pub unsafe fn new_no_checking_tag(do_not_check: StackAllocated_0_no_checking_tag) -> Self {
        _ = StackAllocated_0::new(do_not_check);
        Self { handle_: Handle_String_::new() }
    }
}

impl DirectHandle_HeapNumber {
    #[inline]
    pub unsafe fn new_DirectHandle_HeapNumber_ref(other: Self, do_not_check: StackAllocated_0_no_checking_tag) -> Self {
        _ = StackAllocated_0::new(do_not_check);
        Self { handle_: other.handle_ }
    }
}

impl DirectHandle_JSObject {
    #[inline]
    pub unsafe fn new_DirectHandle_JSObject_ref(other: Self, do_not_check: StackAllocated_0_no_checking_tag) -> Self {
        _ = StackAllocated_0::new(do_not_check);
        Self { handle_: other.handle_ }
    }
}

#[inline(always)]
pub unsafe fn indirect_handle_Code(handle: DirectHandle_Code, isolate: *mut Isolate) -> Handle_Code { handle.handle_ }

#[inline(always)]
pub unsafe fn indirect_handle_Context(handle: DirectHandle_Context, isolate: *mut Isolate) -> Handle_Context {
    handle.handle_
}

#[inline(always)]
pub unsafe fn indirect_handle_WasmExportedFunction(
    handle: DirectHandle_WasmExportedFunction,
    isolate: *mut Isolate,
) -> Handle_WasmExportedFunction {
    handle.handle_
}

#[inline(always)]
pub unsafe fn indirect_handle_WasmInstanceObject(
    handle: DirectHandle_WasmInstanceObject,
    isolate: *mut Isolate,
) -> Handle_WasmInstanceObject {
    handle.handle_
}

// A variant of DirectHandle that is suitable for off-stack allocation.
// Used internally by DirectHandleVector<T>. Not to be used directly!
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandleUnchecked_HeapNumber {
    pub base: DirectHandle_HeapNumber,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandleUnchecked_JSObject {
    pub base: DirectHandle_JSObject,
}

impl DirectHandleUnchecked_String_ {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: DirectHandle_String_::new_no_checking_tag(StackAllocated_0::do_not_check) }
    }
}

impl DirectHandleUnchecked_HeapNumber {
    // Implicit conversion from handles.
    // NOLINTNEXTLINE(runtime/explicit)
    #[inline]
    pub unsafe fn new(other: DirectHandle_HeapNumber) -> Self {
        Self { base: DirectHandle_HeapNumber::new_DirectHandle_HeapNumber_ref(other, StackAllocated_0::do_not_check) }
    }
}

impl DirectHandleUnchecked_JSObject {
    #[inline]
    pub unsafe fn new(other: DirectHandle_JSObject) -> Self {
        Self { base: DirectHandle_JSObject::new_DirectHandle_JSObject_ref(other, StackAllocated_0::do_not_check) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandleVector_HeapNumber {
    pub backing_: vector_DirectHandleUnchecked_HeapNumber,
}

impl rt::Destroy for DirectHandleVector_HeapNumber {
    #[inline(always)]
    unsafe fn destroy(this: *mut DirectHandleVector_HeapNumber) { DirectHandleVector_HeapNumber::dtor(this) }
}

impl DirectHandleVector_HeapNumber {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_DirectHandleUnchecked_HeapNumber::dtor(&raw mut (*this).backing_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandleVector_JSObject {
    pub backing_: vector_DirectHandleUnchecked_JSObject,
}

impl rt::Destroy for DirectHandleVector_JSObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut DirectHandleVector_JSObject) { DirectHandleVector_JSObject::dtor(this) }
}

impl DirectHandleVector_JSObject {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_DirectHandleUnchecked_JSObject::dtor(&raw mut (*this).backing_); }
}

impl DirectHandleVector_HeapNumber {
    #[inline]
    pub unsafe fn new_LocalIsolate(isolate: *mut LocalIsolate) -> Self {
        Self { backing_: vector_DirectHandleUnchecked_HeapNumber::new() }
    }
}

impl DirectHandleVector_JSObject {
    #[inline]
    pub unsafe fn new_Isolate(isolate: *mut Isolate) -> Self {
        Self { backing_: vector_DirectHandleUnchecked_JSObject::new() }
    }
}

impl DirectHandleVector_String_ {
    #[inline]
    pub unsafe fn ctor_Isolate(this: *mut Self, isolate: *mut Isolate, n: usize) {
        vector_DirectHandleUnchecked_String_::ctor(&raw mut (*this).backing_, n);
    }
}

impl DirectHandleVector_HeapNumber {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> WrappedIterator_7896 {
        WrappedIterator_7896::new(vector_DirectHandleUnchecked_HeapNumber::begin(&raw mut (*this).backing_))
    }
}

impl DirectHandleVector_Object {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> WrappedIterator_f9fe {
        WrappedIterator_f9fe::new(vector_DirectHandleUnchecked_Object::begin(&raw mut (*this).backing_))
    }
}

impl DirectHandleVector_String_ {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> WrappedIterator_8bc9 {
        WrappedIterator_8bc9::new(vector_DirectHandleUnchecked_String_::begin(&raw mut (*this).backing_))
    }
}

impl DirectHandleVector_HeapNumber {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> WrappedIterator_7896 {
        WrappedIterator_7896::new(vector_DirectHandleUnchecked_HeapNumber::end(&raw mut (*this).backing_))
    }
}

impl DirectHandleVector_Object {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> WrappedIterator_f9fe {
        WrappedIterator_f9fe::new(vector_DirectHandleUnchecked_Object::end(&raw mut (*this).backing_))
    }
}

impl DirectHandleVector_String_ {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> WrappedIterator_8bc9 {
        WrappedIterator_8bc9::new(vector_DirectHandleUnchecked_String_::end(&raw mut (*this).backing_))
    }
}

impl DirectHandleVector_HeapNumber {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        vector_DirectHandleUnchecked_HeapNumber::size(&raw const (*this).backing_)
    }
}

impl DirectHandleVector_JSObject {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, n: usize) {
        vector_DirectHandleUnchecked_JSObject::reserve(&raw mut (*this).backing_, n);
    }
}

impl DirectHandleVector_HeapNumber {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, n: usize) -> *mut DirectHandle_HeapNumber {
        vector_DirectHandleUnchecked_HeapNumber::op_index(&raw mut (*this).backing_, n) as *mut DirectHandle_HeapNumber
    }

    #[inline]
    pub unsafe fn push_back(this: *mut Self, x: DirectHandle_HeapNumber) {
        vector_DirectHandleUnchecked_HeapNumber::push_back(
            &raw mut (*this).backing_,
            &mut DirectHandleUnchecked_HeapNumber::new(x),
        );
    }
}

impl DirectHandleVector_JSObject {
    #[inline]
    pub unsafe fn emplace_back_Handle_JSObject_ref(this: *mut Self, args: Handle_JSObject) {
        vector_DirectHandleUnchecked_JSObject::push_back(
            &raw mut (*this).backing_,
            &mut DirectHandleUnchecked_JSObject::new(DirectHandle_JSObject::new_JSObject(args)),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandleSmallVector_HeapNumber_10 {
    pub backing_: SmallVector_cae6,
}

impl rt::Destroy for DirectHandleSmallVector_HeapNumber_10 {
    #[inline(always)]
    unsafe fn destroy(this: *mut DirectHandleSmallVector_HeapNumber_10) {
        DirectHandleSmallVector_HeapNumber_10::dtor(this)
    }
}

impl DirectHandleSmallVector_HeapNumber_10 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SmallVector_cae6::dtor(&raw mut (*this).backing_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandleSmallVector_String__10 {
    pub backing_: SmallVector_DirectHandleUnchecked_String__10,
}

impl rt::Destroy for DirectHandleSmallVector_String__10 {
    #[inline(always)]
    unsafe fn destroy(this: *mut DirectHandleSmallVector_String__10) { DirectHandleSmallVector_String__10::dtor(this) }
}

impl DirectHandleSmallVector_String__10 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SmallVector_DirectHandleUnchecked_String__10::dtor(&raw mut (*this).backing_);
    }
}

impl DirectHandleSmallVector_HeapNumber_10 {
    #[inline]
    pub unsafe fn ctor_LocalIsolate(this: *mut Self, isolate: *mut LocalIsolate) {
        (*this).backing_ = rt::zeroed!(SmallVector_cae6);
        SmallVector_cae6::ctor(&raw mut (*this).backing_);
    }
}

impl DirectHandleSmallVector_String__10 {
    #[inline]
    pub unsafe fn ctor_Isolate(this: *mut Self, isolate: *mut Isolate) {
        (*this).backing_ = rt::zeroed!(SmallVector_DirectHandleUnchecked_String__10);
        SmallVector_DirectHandleUnchecked_String__10::ctor(&raw mut (*this).backing_);
    }
}

impl DirectHandleSmallVector_HeapNumber_10 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> WrappedIterator_4d69 {
        WrappedIterator_4d69::new(SmallVector_cae6::begin(&raw mut (*this).backing_))
    }
}

impl MapHandles {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> WrappedIterator_c67b {
        WrappedIterator_c67b::new(SmallVector_DirectHandleUnchecked_Map_4::begin(&raw mut (*this).backing_))
    }
}

impl DirectHandleSmallVector_String__10 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> WrappedIterator_1dcb {
        WrappedIterator_1dcb::new(SmallVector_DirectHandleUnchecked_String__10::begin(&raw mut (*this).backing_))
    }
}

impl DirectHandleSmallVector_HeapNumber_10 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> WrappedIterator_4d69 {
        WrappedIterator_4d69::new(SmallVector_cae6::end(&raw mut (*this).backing_))
    }
}

impl MapHandles {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> WrappedIterator_c67b {
        WrappedIterator_c67b::new(SmallVector_DirectHandleUnchecked_Map_4::end(&raw mut (*this).backing_))
    }
}

impl DirectHandleSmallVector_String__10 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> WrappedIterator_1dcb {
        WrappedIterator_1dcb::new(SmallVector_DirectHandleUnchecked_String__10::end(&raw mut (*this).backing_))
    }
}

impl DirectHandleSmallVector_HeapNumber_10 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { SmallVector_cae6::size(&raw const (*this).backing_) }
}

impl DirectHandleSmallVector_String__10 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        SmallVector_DirectHandleUnchecked_String__10::size(&raw const (*this).backing_)
    }
}

impl DirectHandleSmallVector_HeapNumber_10 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, n: usize) -> *mut DirectHandle_HeapNumber {
        SmallVector_cae6::op_index(&raw mut (*this).backing_, n) as *mut DirectHandle_HeapNumber
    }
}

impl DirectHandleSmallVector_String__10 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, n: usize) -> *mut DirectHandle_String_ {
        SmallVector_DirectHandleUnchecked_String__10::op_index(&raw mut (*this).backing_, n)
            as *mut DirectHandle_String_
    }
}

impl DirectHandleSmallVector_HeapNumber_10 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, x: DirectHandle_HeapNumber) {
        SmallVector_cae6::push_back(&raw mut (*this).backing_, DirectHandleUnchecked_HeapNumber::new(x));
    }
}

impl DirectHandleSmallVector_String__10 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, x: DirectHandle_String_) {
        SmallVector_DirectHandleUnchecked_String__10::push_back(
            &raw mut (*this).backing_,
            DirectHandleUnchecked_String_::new_DirectHandle_String__ref(x),
        );
    }
}
