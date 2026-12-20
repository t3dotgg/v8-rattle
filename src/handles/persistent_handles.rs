// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/persistent-handles.cc, src/handles/persistent-handles.h

use crate::lib::string_view::string_view;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::synchronization_point_support::SynchronizationPointSupport;
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_PersistentHandles;
use crate::src::copies::lib::__vector::vector::vector_usize_ptr;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handle_scope_implementer::{HandleScopeImplementer, kHandleBlockSize};
use crate::src::handles::handles::{
    Handle_4195, Handle_4efa, Handle_5bfd, Handle_7884, Handle_82b7, Handle_9ed8, Handle_AllocationSite,
    Handle_ArrayBoilerplateDescription, Handle_BytecodeArray, Handle_Cell, Handle_ClosureFeedbackCellArray,
    Handle_Code, Handle_Context, Handle_CoverageInfo, Handle_DeoptimizationData, Handle_DescriptorArray,
    Handle_FeedbackCell, Handle_FieldType, Handle_FixedArray, Handle_FixedArrayBase, Handle_FunctionTemplateInfo,
    Handle_HeapNumber, Handle_HeapObject, Handle_InternalizedString, Handle_JSAny, Handle_JSArray, Handle_JSCallable,
    Handle_JSFunction, Handle_JSGlobalObject, Handle_JSGlobalProxy, Handle_JSModuleNamespace, Handle_JSObject,
    Handle_JSPrototype, Handle_Map, Handle_Name, Handle_NativeContext, Handle_Number, Handle_Object,
    Handle_ObjectBoilerplateDescription, Handle_PropertyCell, Handle_PrototypeInfo,
    Handle_RegExpBoilerplateDescription, Handle_ScopeInfo, Handle_Script, Handle_ScriptContextTable,
    Handle_SeqOneByteString, Handle_SeqTwoByteString, Handle_SharedFunctionInfo, Handle_Smi, Handle_String_,
    Handle_TemplateObjectDescription, Handle_TrustedByteArray, Handle_TrustedObject, Handle_Union_Smi_AllocationSite,
    Handle_Union_TheHole_JSObject, Handle_WasmInternalFunction, Handle_WasmTrustedInstanceData,
    Handle_WeakHomomorphicFixedArray, Handle_c4ac, Handle_dedd,
};
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::tagged::{
    Tagged_1f9b, Tagged_466b, Tagged_5e7b, Tagged_69f1, Tagged_8a87, Tagged_AllocationSite,
    Tagged_ArrayBoilerplateDescription, Tagged_BytecodeArray, Tagged_Cell, Tagged_ClosureFeedbackCellArray,
    Tagged_Code, Tagged_Context, Tagged_CoverageInfo, Tagged_DeoptimizationData, Tagged_DescriptorArray,
    Tagged_FeedbackCell, Tagged_FieldType, Tagged_FixedArray, Tagged_FixedArrayBase, Tagged_FunctionTemplateInfo,
    Tagged_HeapNumber, Tagged_HeapObject, Tagged_InternalizedString, Tagged_JSAny, Tagged_JSArray, Tagged_JSCallable,
    Tagged_JSFunction, Tagged_JSGlobalObject, Tagged_JSGlobalProxy, Tagged_JSModuleNamespace, Tagged_JSObject,
    Tagged_JSPrototype, Tagged_Map, Tagged_Name, Tagged_NativeContext, Tagged_Number, Tagged_Object,
    Tagged_ObjectBoilerplateDescription, Tagged_PropertyCell, Tagged_PrototypeInfo,
    Tagged_RegExpBoilerplateDescription, Tagged_ScopeInfo, Tagged_Script, Tagged_ScriptContextTable,
    Tagged_SeqOneByteString, Tagged_SeqTwoByteString, Tagged_SharedFunctionInfo, Tagged_Smi, Tagged_String_,
    Tagged_TemplateObjectDescription, Tagged_TrustedByteArray, Tagged_TrustedObject, Tagged_Union_Smi_AllocationSite,
    Tagged_Union_TheHole_JSObject, Tagged_WasmInternalFunction, Tagged_WasmTrustedInstanceData,
    Tagged_WeakHomomorphicFixedArray, Tagged_accb, Tagged_b0e7, Tagged_c912,
};
use crate::src::objects::visitors::{RootVisitor, RootVisitor_vtable, root};
use crate::src::utils::allocation::{DeleteArray_usize, NewArray_usize};
use crate::src::utils::detachable_vector::DetachableVector_usize_ptr;

impl PersistentHandles {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        (*this).blocks_ = vector_usize_ptr::new();
        (*this).block_next_ = std::ptr::null_mut::<usize>();
        (*this).block_limit_ = std::ptr::null_mut::<usize>();
        (*this).prev_ = std::ptr::null_mut::<Self>();
        (*this).next_ = std::ptr::null_mut::<Self>();
        PersistentHandlesList::Add(Isolate::persistent_handles_list(isolate), this);
    }

    pub unsafe fn dtor(this: *mut Self) {
        PersistentHandlesList::Remove(Isolate::persistent_handles_list((*this).isolate_), this);
        for block_start in rt::values(
            vector_usize_ptr::begin(&raw mut (*this).blocks_).__i_,
            vector_usize_ptr::end(&raw mut (*this).blocks_).__i_,
        ) {
            DeleteArray_usize(block_start);
        }
        vector_usize_ptr::dtor(&raw mut (*this).blocks_);
    }

    pub unsafe fn AddBlock(this: *mut Self) {
        let block_start = NewArray_usize(kHandleBlockSize as usize);
        vector_usize_ptr::push_back(&raw mut (*this).blocks_, &raw const block_start);
        (*this).block_next_ = block_start;
        (*this).block_limit_ = block_start.offset(kHandleBlockSize as isize);
    }

    pub unsafe fn GetHandle(this: *mut Self, value: usize) -> *mut usize {
        if (*this).block_next_ == (*this).block_limit_ {
            Self::AddBlock(this);
        }
        *(*this).block_next_ = value;
        let v_1 = (*this).block_next_;
        (*this).block_next_ = v_1.add(1);
        v_1
    }

    pub unsafe fn Iterate(this: *mut Self, visitor: *mut RootVisitor) {
        let mut i: i32 = 0;
        while i < (vector_usize_ptr::size(&raw const (*this).blocks_) as i32).wrapping_sub(1) {
            let block_start = *vector_usize_ptr::op_index(&raw mut (*this).blocks_, i as usize);
            let block_end: *mut usize = block_start.offset(kHandleBlockSize as isize);
            ((**(visitor as *const *const RootVisitor_vtable)).VisitRootPointers)(
                visitor,
                root::kHandleScope,
                std::ptr::null::<i8>(),
                rt::same_bytes(FullObjectSlot::new_usize_ptr(block_start)),
                rt::same_bytes(FullObjectSlot::new_usize_ptr(block_end)),
            );
            i = i.wrapping_add(1);
        }
        if !vector_usize_ptr::empty(&raw const (*this).blocks_) {
            let block_start = *vector_usize_ptr::back(&raw mut (*this).blocks_);
            ((**(visitor as *const *const RootVisitor_vtable)).VisitRootPointers)(
                visitor,
                root::kHandleScope,
                std::ptr::null::<i8>(),
                rt::same_bytes(FullObjectSlot::new_usize_ptr(block_start)),
                rt::same_bytes(FullObjectSlot::new_usize_ptr((*this).block_next_)),
            );
        }
    }
}

impl PersistentHandlesList {
    pub unsafe fn Add(this: *mut Self, persistent_handles: *mut PersistentHandles) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).persistent_handles_mutex_));
        if !(*this).persistent_handles_head_.is_null() {
            (*(*this).persistent_handles_head_).prev_ = persistent_handles;
        }
        (*persistent_handles).prev_ = std::ptr::null_mut::<PersistentHandles>();
        (*persistent_handles).next_ = (*this).persistent_handles_head_;
        (*this).persistent_handles_head_ = persistent_handles;
    }

    pub unsafe fn Remove(this: *mut Self, persistent_handles: *mut PersistentHandles) {
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            string_view { __data_: c"RemovePersistentHandles".as_ptr(), __size_: 23 },
        );
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).persistent_handles_mutex_));
        if !(*persistent_handles).next_.is_null() {
            (*(*persistent_handles).next_).prev_ = (*persistent_handles).prev_;
        }
        if !(*persistent_handles).prev_.is_null() {
            (*(*persistent_handles).prev_).next_ = (*persistent_handles).next_;
        } else {
            (*this).persistent_handles_head_ = (*persistent_handles).next_;
        }
    }

    pub unsafe fn Iterate(this: *mut Self, visitor: *mut RootVisitor, isolate: *mut Isolate) {
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            string_view { __data_: c"IteratePersistentHandles".as_ptr(), __size_: 24 },
        );
        // Use the lock here because PersistentHandles could be dropped from threads
        // without a LocalHeap.
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).persistent_handles_mutex_));
        let mut current = (*this).persistent_handles_head_;
        while !current.is_null() {
            PersistentHandles::Iterate(current, visitor);
            current = (*current).next_;
        }
    }
}

impl PersistentHandlesScope {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).impl_ = Isolate::handle_scope_implementer(isolate);
        HandleScopeImplementer::BeginPersistentScope((*this).impl_);
        let data = Isolate::handle_scope_data(Isolate::FromHandleScopeImplementer((*this).impl_));
        let new_next = HandleScopeImplementer::GetSpareOrNewBlock((*this).impl_);
        let new_limit: *mut usize = new_next.offset(kHandleBlockSize as isize);
        DetachableVector_usize_ptr::push_back(HandleScopeImplementer::blocks((*this).impl_), &raw const new_next);
        (*data).level_ = (*data).level_.wrapping_add(1);
        (*this).first_block_ = new_next;
        (*this).prev_limit_ = (*data).limit;
        (*this).prev_next_ = (*data).next;
        (*data).next = new_next;
        (*data).limit = new_limit;
    }

    pub unsafe fn dtor(this: *mut Self) {
        let p_1 = &raw mut (*Isolate::handle_scope_data(Isolate::FromHandleScopeImplementer((*this).impl_))).level_;
        *p_1 = (*p_1).wrapping_sub(1);
    }

    pub unsafe fn Detach(this: *mut Self) -> unique_ptr_PersistentHandles {
        let mut ph = HandleScopeImplementer::DetachPersistent((*this).impl_, (*this).first_block_);
        let _ph = rt::guard(&raw mut ph);
        let data = Isolate::handle_scope_data(Isolate::FromHandleScopeImplementer((*this).impl_));
        (*data).next = (*this).prev_next_;
        (*data).limit = (*this).prev_limit_;
        _ph.forget();
        ph
    }

    // static
    pub unsafe fn IsActive(isolate: *mut Isolate) -> bool {
        HandleScopeImplementer::HasPersistentScope(Isolate::handle_scope_implementer(isolate))
    }
}

// PersistentHandles serves as a container for handles that can be passed back
// and forth between threads. Allocation and deallocation of this class is
// thread-safe and the isolate tracks all PersistentHandles containers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandles {
    pub isolate_: *mut Isolate,
    pub blocks_: vector_usize_ptr,
    pub block_next_: *mut usize,
    pub block_limit_: *mut usize,
    pub prev_: *mut PersistentHandles,
    pub next_: *mut PersistentHandles,
}

impl PersistentHandles {
    #[inline]
    pub unsafe fn NewHandle_AllocationSite(this: *mut Self, obj: Tagged_AllocationSite) -> Handle_AllocationSite {
        Handle_AllocationSite::new_usize_ptr(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_ArrayBoilerplateDescription(
        this: *mut Self,
        obj: Tagged_ArrayBoilerplateDescription,
    ) -> Handle_ArrayBoilerplateDescription {
        Handle_ArrayBoilerplateDescription::new_usize_ptr(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_BytecodeArray(this: *mut Self, obj: Tagged_BytecodeArray) -> Handle_BytecodeArray {
        Handle_BytecodeArray::new_usize_ptr(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_Cell(this: *mut Self, obj: Tagged_Cell) -> Handle_Cell {
        Handle_Cell::new_usize_ptr(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_ClosureFeedbackCellArray(
        this: *mut Self,
        obj: Tagged_ClosureFeedbackCellArray,
    ) -> Handle_ClosureFeedbackCellArray {
        Handle_ClosureFeedbackCellArray::new(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_Code(this: *mut Self, obj: Tagged_Code) -> Handle_Code {
        Handle_Code::new_usize_ptr(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_Context(this: *mut Self, obj: Tagged_Context) -> Handle_Context {
        Handle_Context::new_usize_ptr(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_CoverageInfo(this: *mut Self, obj: Tagged_CoverageInfo) -> Handle_CoverageInfo {
        Handle_CoverageInfo::new_usize_ptr(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_DeoptimizationData(
        this: *mut Self,
        obj: Tagged_DeoptimizationData,
    ) -> Handle_DeoptimizationData {
        Handle_DeoptimizationData::new_usize_ptr(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_DescriptorArray(this: *mut Self, obj: Tagged_DescriptorArray) -> Handle_DescriptorArray {
        Handle_DescriptorArray::new_usize_ptr(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_FeedbackCell(this: *mut Self, obj: Tagged_FeedbackCell) -> Handle_FeedbackCell {
        Handle_FeedbackCell::new_usize_ptr(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_FieldType(this: *mut Self, obj: Tagged_FieldType) -> Handle_FieldType {
        Handle_FieldType::new_usize_ptr(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_FixedArray(this: *mut Self, obj: Tagged_FixedArray) -> Handle_FixedArray {
        Handle_FixedArray::new_usize_ptr(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_FixedArrayBase(this: *mut Self, obj: Tagged_FixedArrayBase) -> Handle_FixedArrayBase {
        Handle_FixedArrayBase::new_usize_ptr(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_FunctionTemplateInfo(
        this: *mut Self,
        obj: Tagged_FunctionTemplateInfo,
    ) -> Handle_FunctionTemplateInfo {
        Handle_FunctionTemplateInfo::new_usize_ptr(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_HeapNumber_Tagged_HeapNumber(this: *mut Self, obj: Tagged_HeapNumber) -> Handle_HeapNumber {
        Handle_HeapNumber::new_usize_ptr(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_HeapObject(this: *mut Self, obj: Tagged_HeapObject) -> Handle_HeapObject {
        Handle_HeapObject::new_usize_ptr(Self::GetHandle(this, obj.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_InternalizedString(
        this: *mut Self,
        obj: Tagged_InternalizedString,
    ) -> Handle_InternalizedString {
        Handle_InternalizedString::new_usize_ptr(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_JSArray_Tagged_JSArray(this: *mut Self, obj: Tagged_JSArray) -> Handle_JSArray {
        Handle_JSArray::new_usize_ptr(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_JSFunction(this: *mut Self, obj: Tagged_JSFunction) -> Handle_JSFunction {
        Handle_JSFunction::new_usize_ptr(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_JSGlobalObject(this: *mut Self, obj: Tagged_JSGlobalObject) -> Handle_JSGlobalObject {
        Handle_JSGlobalObject::new(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_JSGlobalProxy(this: *mut Self, obj: Tagged_JSGlobalProxy) -> Handle_JSGlobalProxy {
        Handle_JSGlobalProxy::new_usize_ptr(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_JSModuleNamespace(
        this: *mut Self,
        obj: Tagged_JSModuleNamespace,
    ) -> Handle_JSModuleNamespace {
        Handle_JSModuleNamespace::new(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_JSObject_Tagged_JSObject(this: *mut Self, obj: Tagged_JSObject) -> Handle_JSObject {
        Handle_JSObject::new_usize_ptr(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_Map_Tagged_Map(this: *mut Self, obj: Tagged_Map) -> Handle_Map {
        Handle_Map::new_usize_ptr(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_Name(this: *mut Self, obj: Tagged_Name) -> Handle_Name {
        Handle_Name::new_usize_ptr(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_NativeContext_Tagged_NativeContext(
        this: *mut Self,
        obj: Tagged_NativeContext,
    ) -> Handle_NativeContext {
        Handle_NativeContext::new_usize_ptr(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_Object(this: *mut Self, obj: Tagged_Object) -> Handle_Object {
        Handle_Object::new_usize_ptr(Self::GetHandle(this, obj.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_ObjectBoilerplateDescription(
        this: *mut Self,
        obj: Tagged_ObjectBoilerplateDescription,
    ) -> Handle_ObjectBoilerplateDescription {
        Handle_ObjectBoilerplateDescription::new_usize_ptr(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_PropertyCell(this: *mut Self, obj: Tagged_PropertyCell) -> Handle_PropertyCell {
        Handle_PropertyCell::new(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_PrototypeInfo(this: *mut Self, obj: Tagged_PrototypeInfo) -> Handle_PrototypeInfo {
        Handle_PrototypeInfo::new_usize_ptr(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_RegExpBoilerplateDescription(
        this: *mut Self,
        obj: Tagged_RegExpBoilerplateDescription,
    ) -> Handle_RegExpBoilerplateDescription {
        Handle_RegExpBoilerplateDescription::new(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_ScopeInfo(this: *mut Self, obj: Tagged_ScopeInfo) -> Handle_ScopeInfo {
        Handle_ScopeInfo::new_usize_ptr(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_Script(this: *mut Self, obj: Tagged_Script) -> Handle_Script {
        Handle_Script::new_usize_ptr(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_ScriptContextTable_Tagged_ScriptContextTable(
        this: *mut Self,
        obj: Tagged_ScriptContextTable,
    ) -> Handle_ScriptContextTable {
        Handle_ScriptContextTable::new(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_SeqOneByteString(this: *mut Self, obj: Tagged_SeqOneByteString) -> Handle_SeqOneByteString {
        Handle_SeqOneByteString::new_usize_ptr(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_SeqTwoByteString(this: *mut Self, obj: Tagged_SeqTwoByteString) -> Handle_SeqTwoByteString {
        Handle_SeqTwoByteString::new_usize_ptr(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_SharedFunctionInfo_Tagged_SharedFunctionInfo(
        this: *mut Self,
        obj: Tagged_SharedFunctionInfo,
    ) -> Handle_SharedFunctionInfo {
        Handle_SharedFunctionInfo::new_usize_ptr(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_Smi(this: *mut Self, obj: Tagged_Smi) -> Handle_Smi {
        Handle_Smi::new_usize_ptr(Self::GetHandle(this, obj.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_String__Tagged_String_(this: *mut Self, obj: Tagged_String_) -> Handle_String_ {
        Handle_String_::new_usize_ptr(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_TemplateObjectDescription(
        this: *mut Self,
        obj: Tagged_TemplateObjectDescription,
    ) -> Handle_TemplateObjectDescription {
        Handle_TemplateObjectDescription::new(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_TrustedByteArray(this: *mut Self, obj: Tagged_TrustedByteArray) -> Handle_TrustedByteArray {
        Handle_TrustedByteArray::new_usize_ptr(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_TrustedObject(this: *mut Self, obj: Tagged_TrustedObject) -> Handle_TrustedObject {
        Handle_TrustedObject::new_usize_ptr(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_6a1a(this: *mut Self, obj: Tagged_466b) -> Handle_82b7 {
        Handle_82b7::new(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_0c79(this: *mut Self, obj: Tagged_c912) -> Handle_4195 {
        Handle_4195::new(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_JSCallable(this: *mut Self, obj: Tagged_JSCallable) -> Handle_JSCallable {
        Handle_JSCallable::new(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_2e84(this: *mut Self, obj: Tagged_5e7b) -> Handle_c4ac {
        Handle_c4ac::new(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_JSPrototype(this: *mut Self, obj: Tagged_JSPrototype) -> Handle_JSPrototype {
        Handle_JSPrototype::new_usize_ptr(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_Union_Smi_AllocationSite(
        this: *mut Self,
        obj: Tagged_Union_Smi_AllocationSite,
    ) -> Handle_Union_Smi_AllocationSite {
        Handle_Union_Smi_AllocationSite::new(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_52dd(this: *mut Self, obj: Tagged_accb) -> Handle_9ed8 {
        Handle_9ed8::new(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_JSAny(this: *mut Self, obj: Tagged_JSAny) -> Handle_JSAny {
        Handle_JSAny::new_usize_ptr(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_Number(this: *mut Self, obj: Tagged_Number) -> Handle_Number {
        Handle_Number::new_usize_ptr(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_4277(this: *mut Self, obj: Tagged_b0e7) -> Handle_5bfd {
        Handle_5bfd::new(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_9fd5(this: *mut Self, obj: Tagged_1f9b) -> Handle_4efa {
        Handle_4efa::new(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_Union_TheHole_JSObject(
        this: *mut Self,
        obj: Tagged_Union_TheHole_JSObject,
    ) -> Handle_Union_TheHole_JSObject {
        Handle_Union_TheHole_JSObject::new(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_9e85(this: *mut Self, obj: Tagged_69f1) -> Handle_dedd {
        Handle_dedd::new(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_b9ef(this: *mut Self, obj: Tagged_8a87) -> Handle_7884 {
        Handle_7884::new(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_WasmInternalFunction(
        this: *mut Self,
        obj: Tagged_WasmInternalFunction,
    ) -> Handle_WasmInternalFunction {
        Handle_WasmInternalFunction::new_usize_ptr(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_WasmTrustedInstanceData(
        this: *mut Self,
        obj: Tagged_WasmTrustedInstanceData,
    ) -> Handle_WasmTrustedInstanceData {
        Handle_WasmTrustedInstanceData::new_usize_ptr(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_WeakHomomorphicFixedArray(
        this: *mut Self,
        obj: Tagged_WeakHomomorphicFixedArray,
    ) -> Handle_WeakHomomorphicFixedArray {
        Handle_WeakHomomorphicFixedArray::new(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_SharedFunctionInfo(
        this: *mut Self,
        obj: Handle_SharedFunctionInfo,
    ) -> Handle_SharedFunctionInfo {
        Self::NewHandle_SharedFunctionInfo_Tagged_SharedFunctionInfo(this, obj.op_deref())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandlesList {
    pub persistent_handles_mutex_: Mutex,
    pub persistent_handles_head_: *mut PersistentHandles,
}

impl PersistentHandlesList {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Mutex::dtor(&raw mut (*this).persistent_handles_mutex_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).persistent_handles_mutex_);
        (*this).persistent_handles_head_ = std::ptr::null_mut::<PersistentHandles>();
    }
}

// PersistentHandlesScope sets up a scope in which all created main thread
// handles become persistent handles that can be sent to another thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandlesScope {
    pub first_block_: *mut usize,
    pub prev_limit_: *mut usize,
    pub prev_next_: *mut usize,
    pub impl_: *mut HandleScopeImplementer,
}

impl rt::Destroy for PersistentHandlesScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut PersistentHandlesScope) { PersistentHandlesScope::dtor(this) }
}
