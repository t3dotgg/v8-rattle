// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/persistent-handles.h

use crate::src::handles::handles::{
    Handle_FeedbackVector, Handle_HeapNumber, Handle_JSArray, Handle_JSObject, Handle_Map, Handle_NativeContext,
    Handle_ReadOnly_InternalizedString, Handle_ScriptContextTable, Handle_String_,
};
use crate::src::handles::persistent_handles::PersistentHandles;
use crate::src::objects::tagged::{Tagged_FeedbackVector, Tagged_ReadOnly_InternalizedString};

impl PersistentHandles {
    #[inline]
    pub unsafe fn NewHandle_FeedbackVector_Tagged_FeedbackVector(
        this: *mut Self,
        obj: Tagged_FeedbackVector,
    ) -> Handle_FeedbackVector {
        Handle_FeedbackVector::new_usize_ptr(Self::GetHandle(this, obj.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_ReadOnly_InternalizedString(
        this: *mut Self,
        obj: Tagged_ReadOnly_InternalizedString,
    ) -> Handle_ReadOnly_InternalizedString {
        Handle_ReadOnly_InternalizedString::new(Self::GetHandle(this, obj.base.base.base.ptr()))
    }

    #[inline]
    pub unsafe fn NewHandle_FeedbackVector(this: *mut Self, obj: Handle_FeedbackVector) -> Handle_FeedbackVector {
        Self::NewHandle_FeedbackVector_Tagged_FeedbackVector(this, obj.op_deref())
    }

    #[inline]
    pub unsafe fn NewHandle_HeapNumber(this: *mut Self, obj: Handle_HeapNumber) -> Handle_HeapNumber {
        Self::NewHandle_HeapNumber_Tagged_HeapNumber(this, obj.op_deref())
    }

    #[inline]
    pub unsafe fn NewHandle_JSArray(this: *mut Self, obj: Handle_JSArray) -> Handle_JSArray {
        Self::NewHandle_JSArray_Tagged_JSArray(this, obj.op_deref())
    }

    #[inline]
    pub unsafe fn NewHandle_JSObject(this: *mut Self, obj: Handle_JSObject) -> Handle_JSObject {
        Self::NewHandle_JSObject_Tagged_JSObject(this, obj.op_deref())
    }

    #[inline]
    pub unsafe fn NewHandle_Map(this: *mut Self, obj: Handle_Map) -> Handle_Map {
        Self::NewHandle_Map_Tagged_Map(this, obj.op_deref())
    }

    #[inline]
    pub unsafe fn NewHandle_NativeContext(this: *mut Self, obj: Handle_NativeContext) -> Handle_NativeContext {
        Self::NewHandle_NativeContext_Tagged_NativeContext(this, obj.op_deref())
    }

    #[inline]
    pub unsafe fn NewHandle_ScriptContextTable(
        this: *mut Self,
        obj: Handle_ScriptContextTable,
    ) -> Handle_ScriptContextTable {
        Self::NewHandle_ScriptContextTable_Tagged_ScriptContextTable(this, obj.op_deref())
    }

    #[inline]
    pub unsafe fn NewHandle_String_(this: *mut Self, obj: Handle_String_) -> Handle_String_ {
        Self::NewHandle_String__Tagged_String_(this, obj.op_deref())
    }
}
