// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/maybe-handles-inl.h, src/handles/maybe-handles.h

use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::heap_object_reference_type;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandle_Context, DirectHandle_HeapObject, DirectHandle_JSArray, DirectHandle_Number,
    DirectHandle_SharedFunctionInfo, DirectHandle_TrustedByteArray, DirectHandle_TrustedObject,
    DirectHandle_WasmExportedFunction, HandleBase, Handle_Context, Handle_FeedbackMetadata, Handle_HeapObject,
    Handle_JSArray, Handle_JSCollator, Handle_Number, Handle_Script, Handle_TrustedObject, Handle_WasmExportedFunction,
    direct_handle_Object, direct_handle_Smi,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle_Context, MaybeDirectHandle_HeapObject, MaybeDirectHandle_JSArray, MaybeDirectHandle_JSObject,
    MaybeDirectHandle_Number, MaybeDirectHandle_Object, MaybeDirectHandle_Script, MaybeDirectHandle_SharedFunctionInfo,
    MaybeDirectHandle_TrustedByteArray, MaybeDirectHandle_WasmModuleObject, MaybeHandle_Context,
    MaybeHandle_HeapObject, MaybeHandle_JSArray, MaybeHandle_JSCollator, MaybeHandle_JSObject, MaybeHandle_Number,
    MaybeHandle_Script, MaybeHandle_TrustedByteArray, MaybeHandle_WasmModuleObject, MaybeObjectDirectHandle,
};
use crate::src::objects::tagged::{Tagged_Object, Tagged_Smi};
use crate::test_::common::copies::src::handles::maybe_handles::{
    MaybeDirectHandle_WasmExportedFunction, MaybeHandle_WasmExportedFunction,
};

#[inline]
pub unsafe fn UncheckedCast_TrustedByteArray_HeapObject(value: MaybeHandle_HeapObject) -> MaybeHandle_TrustedByteArray {
    MaybeHandle_TrustedByteArray::new_usize_ptr(value.base.location())
}

#[inline]
pub unsafe fn UncheckedCast_TrustedByteArray_TrustedObject(
    value: MaybeHandle_TrustedObject,
) -> MaybeHandle_TrustedByteArray {
    MaybeHandle_TrustedByteArray::new_usize_ptr(value.base.location())
}

impl MaybeHandle_TrustedObject {
    #[inline(always)]
    pub unsafe fn ToHandle_TrustedObject_DirectHandle_TrustedObject_ptr(
        self,
        out: *mut DirectHandle_TrustedObject,
    ) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_TrustedObject::null();
            false
        } else {
            *out =
                DirectHandle_TrustedObject::new_TrustedObject(Handle_TrustedObject::new_usize_ptr(self.base.location_));
            true
        }
    }
}

#[inline]
pub unsafe fn UncheckedCast_TrustedByteArray_HeapObject_MaybeDirectHandle_HeapObject(
    value: MaybeDirectHandle_HeapObject,
) -> MaybeDirectHandle_TrustedByteArray {
    MaybeDirectHandle_TrustedByteArray::new_TrustedByteArray(UncheckedCast_TrustedByteArray_HeapObject(value.handle_))
}

#[inline]
pub unsafe fn UncheckedCast_TrustedByteArray_TrustedObject_MaybeDirectHandle_TrustedObject(
    value: MaybeDirectHandle_TrustedObject,
) -> MaybeDirectHandle_TrustedByteArray {
    MaybeDirectHandle_TrustedByteArray::new_TrustedByteArray(UncheckedCast_TrustedByteArray_TrustedObject(
        value.handle_,
    ))
}

impl MaybeObjectDirectHandle {
    #[inline]
    pub unsafe fn new_Object(object: Tagged_Object, isolate: *mut Isolate) -> Self {
        let mut this = Self { reference_type_: 0, handle_: MaybeDirectHandle_Object::new() };
        this.handle_ = MaybeDirectHandle_Object::new_Object_DirectHandle_Object(direct_handle_Object(object, isolate));
        this.reference_type_ = heap_object_reference_type::STRONG;
        this
    }

    #[inline]
    pub unsafe fn new_Smi(object: Tagged_Smi, isolate: *mut Isolate) -> Self {
        let mut this = Self { reference_type_: 0, handle_: MaybeDirectHandle_Object::new() };
        this.handle_ = MaybeDirectHandle_Object::new_Smi(direct_handle_Smi(object, isolate));
        this.reference_type_ = heap_object_reference_type::STRONG;
        this
    }
}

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
pub struct MaybeHandle_FeedbackMetadata {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_TrustedObject {
    pub base: HandleBase,
}

impl MaybeHandle_FeedbackMetadata {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_TrustedObject {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl MaybeHandle_FeedbackMetadata {
    // Constructor for handling automatic up casting from Handle.
    // Ex. Handle<JSArray> can be passed when MaybeHandle<Object> is expected.
    #[inline(always)]
    pub unsafe fn new_FeedbackMetadata(handle: Handle_FeedbackMetadata) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_TrustedObject {
    #[inline(always)]
    pub unsafe fn new_TrustedObject(handle: Handle_TrustedObject) -> Self { Self { base: handle.base } }
}

impl MaybeHandle_JSObject {
    // Constructor for handling automatic up casting.
    // Ex. MaybeHandle<JSArray> can be passed when MaybeHandle<Object> is
    // expected.
    #[inline(always)]
    pub unsafe fn new_WasmModuleObject(maybe_handle: MaybeHandle_WasmModuleObject) -> Self {
        Self { base: maybe_handle.base }
    }
}

impl MaybeHandle_Context {
    #[inline(always)]
    pub unsafe fn Check(self) {
        rt::check!(!self.base.is_null(), V8_Fatal, c"!is_null()");
    }
}

impl MaybeHandle_FeedbackMetadata {
    #[inline(always)]
    pub unsafe fn Check(self) {
        rt::check!(!self.base.is_null(), V8_Fatal, c"!is_null()");
    }
}

impl MaybeHandle_HeapObject {
    #[inline(always)]
    pub unsafe fn Check(self) {
        rt::check!(!self.base.is_null(), V8_Fatal, c"!is_null()");
    }
}

impl MaybeHandle_JSArray {
    #[inline(always)]
    pub unsafe fn Check(self) {
        rt::check!(!self.base.is_null(), V8_Fatal, c"!is_null()");
    }
}

impl MaybeHandle_JSCollator {
    #[inline(always)]
    pub unsafe fn Check(self) {
        rt::check!(!self.base.is_null(), V8_Fatal, c"!is_null()");
    }
}

impl MaybeHandle_Number {
    #[inline(always)]
    pub unsafe fn Check(self) {
        rt::check!(!self.base.is_null(), V8_Fatal, c"!is_null()");
    }
}

impl MaybeHandle_WasmExportedFunction {
    #[inline(always)]
    pub unsafe fn Check(self) {
        rt::check!(!self.base.is_null(), V8_Fatal, c"!is_null()");
    }
}

impl MaybeHandle_Context {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> Handle_Context {
        self.Check();
        Handle_Context::new_usize_ptr(self.base.location_)
    }
}

impl MaybeHandle_FeedbackMetadata {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> Handle_FeedbackMetadata {
        self.Check();
        Handle_FeedbackMetadata::new_usize_ptr(self.base.location_)
    }
}

impl MaybeHandle_HeapObject {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> Handle_HeapObject {
        self.Check();
        Handle_HeapObject::new_usize_ptr(self.base.location_)
    }
}

impl MaybeHandle_JSArray {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> Handle_JSArray {
        self.Check();
        Handle_JSArray::new_usize_ptr(self.base.location_)
    }
}

impl MaybeHandle_JSCollator {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> Handle_JSCollator {
        self.Check();
        Handle_JSCollator::new_usize_ptr(self.base.location_)
    }
}

impl MaybeHandle_Number {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> Handle_Number {
        self.Check();
        Handle_Number::new_usize_ptr(self.base.location_)
    }
}

impl MaybeHandle_WasmExportedFunction {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> Handle_WasmExportedFunction {
        self.Check();
        Handle_WasmExportedFunction::new_usize_ptr(self.base.location_)
    }
}

impl MaybeHandle_TrustedObject {
    // Convert to a Handle with a type that can be upcasted to.
    #[inline(always)]
    pub unsafe fn ToHandle_TrustedObject(self, out: *mut Handle_TrustedObject) -> bool {
        if self.base.is_null() {
            *out = Handle_TrustedObject::null();
            false
        } else {
            *out = Handle_TrustedObject::new_usize_ptr(self.base.location_);
            true
        }
    }
}

impl MaybeHandle_TrustedByteArray {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self { Self { base: HandleBase::new(location) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_TrustedObject {
    pub handle_: MaybeHandle_TrustedObject,
}

impl MaybeDirectHandle_TrustedObject {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_TrustedObject::new() } }

    #[inline(always)]
    pub unsafe fn new_TrustedObject(handle: DirectHandle_TrustedObject) -> Self {
        Self { handle_: MaybeHandle_TrustedObject::new_TrustedObject(handle.handle_) }
    }
}

impl MaybeDirectHandle_Script {
    #[inline(always)]
    pub unsafe fn new_Script(handle: Handle_Script) -> Self { Self { handle_: MaybeHandle_Script::new_Script(handle) } }
}

impl MaybeDirectHandle_JSObject {
    #[inline(always)]
    pub unsafe fn new_WasmModuleObject(handle: MaybeDirectHandle_WasmModuleObject) -> Self {
        Self { handle_: MaybeHandle_JSObject::new_WasmModuleObject(handle.handle_) }
    }
}

impl MaybeDirectHandle_JSArray {
    #[inline(always)]
    pub unsafe fn new_JSArray_MaybeHandle_JSArray(handle: MaybeHandle_JSArray) -> Self { Self { handle_: handle } }
}

impl MaybeDirectHandle_TrustedByteArray {
    #[inline(always)]
    pub unsafe fn new_TrustedByteArray(handle: MaybeHandle_TrustedByteArray) -> Self { Self { handle_: handle } }
}

impl MaybeDirectHandle_Context {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> DirectHandle_Context {
        DirectHandle_Context::new_Context(self.handle_.ToHandleChecked())
    }
}

impl MaybeDirectHandle_HeapObject {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> DirectHandle_HeapObject {
        DirectHandle_HeapObject::new_HeapObject(self.handle_.ToHandleChecked())
    }
}

impl MaybeDirectHandle_JSArray {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> DirectHandle_JSArray {
        DirectHandle_JSArray::new_JSArray(self.handle_.ToHandleChecked())
    }
}

impl MaybeDirectHandle_SharedFunctionInfo {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> DirectHandle_SharedFunctionInfo {
        DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(self.handle_.ToHandleChecked())
    }
}

impl MaybeDirectHandle_TrustedByteArray {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> DirectHandle_TrustedByteArray {
        DirectHandle_TrustedByteArray::new_TrustedByteArray(self.handle_.ToHandleChecked())
    }
}

impl MaybeDirectHandle_Number {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> DirectHandle_Number {
        DirectHandle_Number::new_Number(self.handle_.ToHandleChecked())
    }
}

impl MaybeDirectHandle_WasmExportedFunction {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> DirectHandle_WasmExportedFunction {
        DirectHandle_WasmExportedFunction::new_WasmExportedFunction(self.handle_.ToHandleChecked())
    }
}

impl MaybeDirectHandle_TrustedObject {
    #[inline(always)]
    pub unsafe fn ToHandle_TrustedObject(self, out: *mut DirectHandle_TrustedObject) -> bool {
        self.handle_.ToHandle_TrustedObject_DirectHandle_TrustedObject_ptr(out)
    }
}

impl MaybeDirectHandle_HeapObject {
    #[inline(always)]
    pub unsafe fn is_null(self) -> bool { self.handle_.base.is_null() }
}

impl MaybeDirectHandle_JSArray {
    #[inline(always)]
    pub unsafe fn is_null(self) -> bool { self.handle_.base.is_null() }
}

impl MaybeDirectHandle_TrustedByteArray {
    #[inline(always)]
    pub unsafe fn is_null(self) -> bool { self.handle_.base.is_null() }
}
