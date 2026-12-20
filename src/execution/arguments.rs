// Copyright 2012 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/arguments-inl.h, src/execution/arguments.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{arguments_type, kSystemPointerSize};
use crate::src::copies::base::logging::{CmpLEImpl_u32_u32, CmpLTImpl_u32_u32};
use crate::src::copies::lib::__optional::optional::optional_DisallowSandboxAccess;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandle_Object, Handle_AccessorInfo, Handle_AccessorPair, Handle_ArrayBoilerplateDescription, Handle_BigInt,
    Handle_Boolean, Handle_ClassBoilerplate, Handle_ClosureFeedbackCellArray, Handle_Context, Handle_FeedbackCell,
    Handle_FeedbackVector, Handle_FixedArray, Handle_HeapObject, Handle_InterceptorInfo, Handle_JSAny,
    Handle_JSArrayBuffer, Handle_JSDisposableStackBase, Handle_JSFinalizationRegistry, Handle_JSFunction,
    Handle_JSGeneratorObject, Handle_JSListFormat, Handle_JSMap, Handle_JSModuleNamespace, Handle_JSObject,
    Handle_JSPromise, Handle_JSReceiver, Handle_JSRegExp, Handle_JSSet, Handle_JSTypedArray, Handle_JSWeakCollection,
    Handle_Map, Handle_Name, Handle_NameDictionary, Handle_NativeContext, Handle_Object,
    Handle_ObjectBoilerplateDescription, Handle_OrderedHashMap, Handle_OrderedHashSet, Handle_RegExpMatchInfo,
    Handle_ScopeInfo, Handle_SharedFunctionInfo, Handle_Smi, Handle_String_, Handle_SwissNameDictionary, Handle_Symbol,
    Handle_TemplateObjectDescription, Handle_WasmExceptionPackage, Handle_WasmInstanceObject, Handle_WeakCell,
    direct_handle_Object,
};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::casting::{
    Cast_062c, Cast_09a7, Cast_653c, Cast_AccessorInfo_Object_Handle, Cast_AccessorPair_Object_Handle,
    Cast_BigInt_Object_Handle, Cast_Boolean_Object_Handle, Cast_ClassBoilerplate_Object_Handle,
    Cast_Context_Object_Handle, Cast_FeedbackCell_Object_Handle, Cast_FeedbackVector_Object_Handle,
    Cast_FixedArray_Object_Handle, Cast_HeapObject_Object_Handle, Cast_InterceptorInfo_Object_Handle,
    Cast_JSAny_Object_Handle, Cast_JSArrayBuffer_Object_Handle, Cast_JSFunction_Object_Handle,
    Cast_JSGeneratorObject_Object_Handle, Cast_JSListFormat_Object_Handle, Cast_JSMap_Object_Handle,
    Cast_JSModuleNamespace_Object_Handle, Cast_JSObject_Object_Handle, Cast_JSPromise_Object_Handle,
    Cast_JSReceiver_Object_Handle, Cast_JSRegExp_Object_Handle, Cast_JSSet_Object_Handle,
    Cast_JSTypedArray_Object_Handle, Cast_JSWeakCollection_Object_Handle, Cast_Map_Object_Handle,
    Cast_NameDictionary_Object_Handle, Cast_Name_Object_Handle, Cast_NativeContext_Object_Handle,
    Cast_Object_Object_Handle, Cast_Object_Undefined_Handle, Cast_OrderedHashMap_Object_Handle,
    Cast_OrderedHashSet_Object_Handle, Cast_RegExpMatchInfo_Object_Handle, Cast_ScopeInfo_Object_Handle,
    Cast_SharedFunctionInfo_Object_Handle, Cast_Smi_Object_Handle, Cast_String__Object_Handle,
    Cast_Symbol_Object_Handle, Cast_TaggedIndex_Object_Tagged, Cast_WasmInstanceObject_Object_Handle,
    Cast_WeakCell_Object_Handle, Cast_a60a, Cast_b4f5, Cast_b6e5, Cast_c983, Cast_f1f1,
};
use crate::src::objects::objects::Object;
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::Tagged_Object;

impl JavaScriptArguments_ChangeValueScope {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, args: *mut JavaScriptArguments, index: i32, value: Tagged_Object) -> Self {
        let mut this = Self {
            location_: JavaScriptArguments::address_of_arg_at(args, index),
            old_value_: DirectHandle_Object::new(),
        };
        this.old_value_ = direct_handle_Object(Tagged_Object::new_usize(*this.location_), isolate);
        *this.location_ = value.base.ptr();
        this
    }
}

impl RuntimeArguments_ChangeValueScope {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, args: *mut RuntimeArguments, index: i32, value: Tagged_Object) -> Self {
        let mut this = Self {
            location_: RuntimeArguments::address_of_arg_at(args, index),
            old_value_: DirectHandle_Object::new(),
        };
        this.old_value_ = direct_handle_Object(Tagged_Object::new_usize(*this.location_), isolate);
        *this.location_ = value.base.ptr();
        this
    }
}

impl RuntimeArguments {
    #[inline(always)]
    pub unsafe fn smi_value_at(this: *const Self, index: i32) -> i32 {
        let obj = Self::op_index(this, index);
        let value = Smi::ToInt(obj);
        value
    }

    #[inline(always)]
    pub unsafe fn positive_smi_value_at(this: *const Self, index: i32) -> u32 {
        let value = Self::smi_value_at(this, index);
        value as u32
    }

    #[inline(always)]
    pub unsafe fn tagged_index_value_at(this: *const Self, index: i32) -> i32 {
        Cast_TaggedIndex_Object_Tagged(Self::op_index(this, index), SourceLocation::CurrentIfDebug()).value() as i32
    }

    #[inline(always)]
    pub unsafe fn number_value_at(this: *const Self, index: i32) -> f64 {
        Object::NumberValue_Tagged_Object(Self::op_index(this, index))
    }

    #[inline(always)]
    pub unsafe fn atOrUndefined(this: *const Self, isolate: *mut Isolate, index: i32) -> Handle_Object {
        if index as isize >= (*this).length_ {
            return Cast_Object_Undefined_Handle(
                FactoryBase_Factory::undefined_value(Isolate::factory(isolate) as *mut FactoryBase_Factory),
                SourceLocation::CurrentIfDebug(),
            );
        }
        Self::at_Object(this, index)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JavaScriptArguments {
    pub length_: isize,
    pub arguments_: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeArguments {
    pub length_: isize,
    pub arguments_: *mut usize,
}

// Scope to temporarily change the value of an argument.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JavaScriptArguments_ChangeValueScope {
    pub location_: *mut usize,
    pub old_value_: DirectHandle_Object,
}

impl rt::Destroy for JavaScriptArguments_ChangeValueScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut JavaScriptArguments_ChangeValueScope) {
        JavaScriptArguments_ChangeValueScope::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeArguments_ChangeValueScope {
    pub location_: *mut usize,
    pub old_value_: DirectHandle_Object,
}

impl rt::Destroy for RuntimeArguments_ChangeValueScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut RuntimeArguments_ChangeValueScope) { RuntimeArguments_ChangeValueScope::dtor(this) }
}

impl JavaScriptArguments_ChangeValueScope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { *(*this).location_ = (*this).old_value_.op_deref().base.ptr(); }
}

impl RuntimeArguments_ChangeValueScope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { *(*this).location_ = (*this).old_value_.op_deref().base.ptr(); }
}

impl JavaScriptArguments {
    #[inline]
    pub unsafe fn new(length: i32, arguments: *mut usize) -> Self {
        Self { length_: length as isize, arguments_: arguments }
    }
}

impl RuntimeArguments {
    #[inline]
    pub unsafe fn new(length: i32, arguments: *mut usize) -> Self {
        Self { length_: length as isize, arguments_: arguments }
    }
}

impl JavaScriptArguments {
    #[inline(always)]
    pub unsafe fn op_index(this: *const Self, index: i32) -> Tagged_Object {
        Tagged_Object::new_usize(*Self::address_of_arg_at(this, index))
    }
}

impl RuntimeArguments {
    #[inline(always)]
    pub unsafe fn op_index(this: *const Self, index: i32) -> Tagged_Object {
        Tagged_Object::new_usize(*Self::address_of_arg_at(this, index))
    }
}

impl JavaScriptArguments {
    #[inline(always)]
    pub unsafe fn address_of_arg_at(this: *const Self, index: i32) -> *mut usize {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpLTImpl_u32_u32(index as u32, (*this).length_ as u32);
        rt::check!(_cmp, V8_Fatal, c"static_cast<uint32_t>(index) < static_cast<uint32_t>(length_)");
        (*this).address_of_arg_at_unchecked(index)
    }
}

impl RuntimeArguments {
    #[inline(always)]
    pub unsafe fn address_of_arg_at(this: *const Self, index: i32) -> *mut usize {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpLTImpl_u32_u32(index as u32, (*this).length_ as u32);
        rt::check!(_cmp, V8_Fatal, c"static_cast<uint32_t>(index) < static_cast<uint32_t>(length_)");
        (*this).address_of_arg_at_unchecked(index)
    }
}

impl JavaScriptArguments {
    #[inline(always)]
    pub unsafe fn address_of_arg_at_or_end(this: *const Self, index: i32) -> *mut usize {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpLEImpl_u32_u32(index as u32, (*this).length_ as u32);
        rt::check!(_cmp, V8_Fatal, c"static_cast<uint32_t>(index) <= static_cast<uint32_t>(length_)");
        (*this).address_of_arg_at_unchecked(index)
    }

    #[inline(always)]
    pub unsafe fn length(self) -> i32 { self.length_ as i32 }
}

impl RuntimeArguments {
    #[inline(always)]
    pub unsafe fn length(self) -> i32 { self.length_ as i32 }
}

impl JavaScriptArguments {
    #[inline(always)]
    pub unsafe fn ulength(self) -> u32 { self.length_ as u32 }

    #[inline(always)]
    pub unsafe fn address_of_arg_at_unchecked(self, index: i32) -> *mut usize {
        let mut offset = index.wrapping_mul(kSystemPointerSize) as usize;
        if 1 == arguments_type::kJS {
            offset = self.length_.wrapping_sub(index as isize).wrapping_sub(1).wrapping_mul(kSystemPointerSize as isize)
                as usize;
        }
        (self.arguments_ as usize).wrapping_sub(offset) as *mut usize
    }
}

impl RuntimeArguments {
    #[inline(always)]
    pub unsafe fn address_of_arg_at_unchecked(self, index: i32) -> *mut usize {
        let mut offset = index.wrapping_mul(kSystemPointerSize) as usize;
        if 0 == arguments_type::kJS {
            offset = self.length_.wrapping_sub(index as isize).wrapping_sub(1).wrapping_mul(kSystemPointerSize as isize)
                as usize;
        }
        (self.arguments_ as usize).wrapping_sub(offset) as *mut usize
    }
}

impl JavaScriptArguments {
    #[inline(always)]
    pub unsafe fn at_Object(this: *const Self, index: i32) -> Handle_Object {
        let obj = Handle_Object::new_usize_ptr(Self::address_of_arg_at(this, index));
        Cast_Object_Object_Handle(obj, SourceLocation::CurrentIfDebug())
    }
}

impl RuntimeArguments {
    #[inline(always)]
    pub unsafe fn at_AccessorInfo(this: *const Self, index: i32) -> Handle_AccessorInfo {
        let obj = Handle_Object::new_usize_ptr(Self::address_of_arg_at(this, index));
        Cast_AccessorInfo_Object_Handle(obj, SourceLocation::CurrentIfDebug())
    }

    #[inline(always)]
    pub unsafe fn at_AccessorPair(this: *const Self, index: i32) -> Handle_AccessorPair {
        let obj = Handle_Object::new_usize_ptr(Self::address_of_arg_at(this, index));
        Cast_AccessorPair_Object_Handle(obj, SourceLocation::CurrentIfDebug())
    }

    #[inline(always)]
    pub unsafe fn at_ArrayBoilerplateDescription(this: *const Self, index: i32) -> Handle_ArrayBoilerplateDescription {
        let obj = Handle_Object::new_usize_ptr(Self::address_of_arg_at(this, index));
        Cast_b4f5(obj, SourceLocation::CurrentIfDebug())
    }

    #[inline(always)]
    pub unsafe fn at_BigInt(this: *const Self, index: i32) -> Handle_BigInt {
        let obj = Handle_Object::new_usize_ptr(Self::address_of_arg_at(this, index));
        Cast_BigInt_Object_Handle(obj, SourceLocation::CurrentIfDebug())
    }

    #[inline(always)]
    pub unsafe fn at_Boolean(this: *const Self, index: i32) -> Handle_Boolean {
        let obj = Handle_Object::new_usize_ptr(Self::address_of_arg_at(this, index));
        Cast_Boolean_Object_Handle(obj, SourceLocation::CurrentIfDebug())
    }

    #[inline(always)]
    pub unsafe fn at_ClassBoilerplate(this: *const Self, index: i32) -> Handle_ClassBoilerplate {
        let obj = Handle_Object::new_usize_ptr(Self::address_of_arg_at(this, index));
        Cast_ClassBoilerplate_Object_Handle(obj, SourceLocation::CurrentIfDebug())
    }

    #[inline(always)]
    pub unsafe fn at_ClosureFeedbackCellArray(this: *const Self, index: i32) -> Handle_ClosureFeedbackCellArray {
        let obj = Handle_Object::new_usize_ptr(Self::address_of_arg_at(this, index));
        Cast_09a7(obj, SourceLocation::CurrentIfDebug())
    }

    #[inline(always)]
    pub unsafe fn at_Context(this: *const Self, index: i32) -> Handle_Context {
        let obj = Handle_Object::new_usize_ptr(Self::address_of_arg_at(this, index));
        Cast_Context_Object_Handle(obj, SourceLocation::CurrentIfDebug())
    }

    #[inline(always)]
    pub unsafe fn at_FeedbackCell(this: *const Self, index: i32) -> Handle_FeedbackCell {
        let obj = Handle_Object::new_usize_ptr(Self::address_of_arg_at(this, index));
        Cast_FeedbackCell_Object_Handle(obj, SourceLocation::CurrentIfDebug())
    }

    #[inline(always)]
    pub unsafe fn at_FeedbackVector(this: *const Self, index: i32) -> Handle_FeedbackVector {
        let obj = Handle_Object::new_usize_ptr(Self::address_of_arg_at(this, index));
        Cast_FeedbackVector_Object_Handle(obj, SourceLocation::CurrentIfDebug())
    }

    #[inline(always)]
    pub unsafe fn at_FixedArray(this: *const Self, index: i32) -> Handle_FixedArray {
        let obj = Handle_Object::new_usize_ptr(Self::address_of_arg_at(this, index));
        Cast_FixedArray_Object_Handle(obj, SourceLocation::CurrentIfDebug())
    }

    #[inline(always)]
    pub unsafe fn at_HeapObject(this: *const Self, index: i32) -> Handle_HeapObject {
        let obj = Handle_Object::new_usize_ptr(Self::address_of_arg_at(this, index));
        Cast_HeapObject_Object_Handle(obj, SourceLocation::CurrentIfDebug())
    }

    #[inline(always)]
    pub unsafe fn at_InterceptorInfo(this: *const Self, index: i32) -> Handle_InterceptorInfo {
        let obj = Handle_Object::new_usize_ptr(Self::address_of_arg_at(this, index));
        Cast_InterceptorInfo_Object_Handle(obj, SourceLocation::CurrentIfDebug())
    }

    #[inline(always)]
    pub unsafe fn at_JSArrayBuffer(this: *const Self, index: i32) -> Handle_JSArrayBuffer {
        let obj = Handle_Object::new_usize_ptr(Self::address_of_arg_at(this, index));
        Cast_JSArrayBuffer_Object_Handle(obj, SourceLocation::CurrentIfDebug())
    }

    #[inline(always)]
    pub unsafe fn at_JSDisposableStackBase(this: *const Self, index: i32) -> Handle_JSDisposableStackBase {
        let obj = Handle_Object::new_usize_ptr(Self::address_of_arg_at(this, index));
        Cast_f1f1(obj, SourceLocation::CurrentIfDebug())
    }

    #[inline(always)]
    pub unsafe fn at_JSFinalizationRegistry(this: *const Self, index: i32) -> Handle_JSFinalizationRegistry {
        let obj = Handle_Object::new_usize_ptr(Self::address_of_arg_at(this, index));
        Cast_a60a(obj, SourceLocation::CurrentIfDebug())
    }

    #[inline(always)]
    pub unsafe fn at_JSFunction(this: *const Self, index: i32) -> Handle_JSFunction {
        let obj = Handle_Object::new_usize_ptr(Self::address_of_arg_at(this, index));
        Cast_JSFunction_Object_Handle(obj, SourceLocation::CurrentIfDebug())
    }

    #[inline(always)]
    pub unsafe fn at_JSGeneratorObject(this: *const Self, index: i32) -> Handle_JSGeneratorObject {
        let obj = Handle_Object::new_usize_ptr(Self::address_of_arg_at(this, index));
        Cast_JSGeneratorObject_Object_Handle(obj, SourceLocation::CurrentIfDebug())
    }

    #[inline(always)]
    pub unsafe fn at_JSListFormat(this: *const Self, index: i32) -> Handle_JSListFormat {
        let obj = Handle_Object::new_usize_ptr(Self::address_of_arg_at(this, index));
        Cast_JSListFormat_Object_Handle(obj, SourceLocation::CurrentIfDebug())
    }

    #[inline(always)]
    pub unsafe fn at_JSMap(this: *const Self, index: i32) -> Handle_JSMap {
        let obj = Handle_Object::new_usize_ptr(Self::address_of_arg_at(this, index));
        Cast_JSMap_Object_Handle(obj, SourceLocation::CurrentIfDebug())
    }

    #[inline(always)]
    pub unsafe fn at_JSModuleNamespace(this: *const Self, index: i32) -> Handle_JSModuleNamespace {
        let obj = Handle_Object::new_usize_ptr(Self::address_of_arg_at(this, index));
        Cast_JSModuleNamespace_Object_Handle(obj, SourceLocation::CurrentIfDebug())
    }

    #[inline(always)]
    pub unsafe fn at_JSObject(this: *const Self, index: i32) -> Handle_JSObject {
        let obj = Handle_Object::new_usize_ptr(Self::address_of_arg_at(this, index));
        Cast_JSObject_Object_Handle(obj, SourceLocation::CurrentIfDebug())
    }

    #[inline(always)]
    pub unsafe fn at_JSPromise(this: *const Self, index: i32) -> Handle_JSPromise {
        let obj = Handle_Object::new_usize_ptr(Self::address_of_arg_at(this, index));
        Cast_JSPromise_Object_Handle(obj, SourceLocation::CurrentIfDebug())
    }

    #[inline(always)]
    pub unsafe fn at_JSReceiver(this: *const Self, index: i32) -> Handle_JSReceiver {
        let obj = Handle_Object::new_usize_ptr(Self::address_of_arg_at(this, index));
        Cast_JSReceiver_Object_Handle(obj, SourceLocation::CurrentIfDebug())
    }

    #[inline(always)]
    pub unsafe fn at_JSRegExp(this: *const Self, index: i32) -> Handle_JSRegExp {
        let obj = Handle_Object::new_usize_ptr(Self::address_of_arg_at(this, index));
        Cast_JSRegExp_Object_Handle(obj, SourceLocation::CurrentIfDebug())
    }

    #[inline(always)]
    pub unsafe fn at_JSSet(this: *const Self, index: i32) -> Handle_JSSet {
        let obj = Handle_Object::new_usize_ptr(Self::address_of_arg_at(this, index));
        Cast_JSSet_Object_Handle(obj, SourceLocation::CurrentIfDebug())
    }

    #[inline(always)]
    pub unsafe fn at_JSTypedArray(this: *const Self, index: i32) -> Handle_JSTypedArray {
        let obj = Handle_Object::new_usize_ptr(Self::address_of_arg_at(this, index));
        Cast_JSTypedArray_Object_Handle(obj, SourceLocation::CurrentIfDebug())
    }

    #[inline(always)]
    pub unsafe fn at_JSWeakCollection(this: *const Self, index: i32) -> Handle_JSWeakCollection {
        let obj = Handle_Object::new_usize_ptr(Self::address_of_arg_at(this, index));
        Cast_JSWeakCollection_Object_Handle(obj, SourceLocation::CurrentIfDebug())
    }

    #[inline(always)]
    pub unsafe fn at_Map(this: *const Self, index: i32) -> Handle_Map {
        let obj = Handle_Object::new_usize_ptr(Self::address_of_arg_at(this, index));
        Cast_Map_Object_Handle(obj, SourceLocation::CurrentIfDebug())
    }

    #[inline(always)]
    pub unsafe fn at_Name(this: *const Self, index: i32) -> Handle_Name {
        let obj = Handle_Object::new_usize_ptr(Self::address_of_arg_at(this, index));
        Cast_Name_Object_Handle(obj, SourceLocation::CurrentIfDebug())
    }

    #[inline(always)]
    pub unsafe fn at_NameDictionary(this: *const Self, index: i32) -> Handle_NameDictionary {
        let obj = Handle_Object::new_usize_ptr(Self::address_of_arg_at(this, index));
        Cast_NameDictionary_Object_Handle(obj, SourceLocation::CurrentIfDebug())
    }

    #[inline(always)]
    pub unsafe fn at_NativeContext(this: *const Self, index: i32) -> Handle_NativeContext {
        let obj = Handle_Object::new_usize_ptr(Self::address_of_arg_at(this, index));
        Cast_NativeContext_Object_Handle(obj, SourceLocation::CurrentIfDebug())
    }

    #[inline(always)]
    pub unsafe fn at_Object(this: *const Self, index: i32) -> Handle_Object {
        let obj = Handle_Object::new_usize_ptr(Self::address_of_arg_at(this, index));
        Cast_Object_Object_Handle(obj, SourceLocation::CurrentIfDebug())
    }

    #[inline(always)]
    pub unsafe fn at_ObjectBoilerplateDescription(
        this: *const Self,
        index: i32,
    ) -> Handle_ObjectBoilerplateDescription {
        let obj = Handle_Object::new_usize_ptr(Self::address_of_arg_at(this, index));
        Cast_c983(obj, SourceLocation::CurrentIfDebug())
    }

    #[inline(always)]
    pub unsafe fn at_OrderedHashMap(this: *const Self, index: i32) -> Handle_OrderedHashMap {
        let obj = Handle_Object::new_usize_ptr(Self::address_of_arg_at(this, index));
        Cast_OrderedHashMap_Object_Handle(obj, SourceLocation::CurrentIfDebug())
    }

    #[inline(always)]
    pub unsafe fn at_OrderedHashSet(this: *const Self, index: i32) -> Handle_OrderedHashSet {
        let obj = Handle_Object::new_usize_ptr(Self::address_of_arg_at(this, index));
        Cast_OrderedHashSet_Object_Handle(obj, SourceLocation::CurrentIfDebug())
    }

    #[inline(always)]
    pub unsafe fn at_RegExpMatchInfo(this: *const Self, index: i32) -> Handle_RegExpMatchInfo {
        let obj = Handle_Object::new_usize_ptr(Self::address_of_arg_at(this, index));
        Cast_RegExpMatchInfo_Object_Handle(obj, SourceLocation::CurrentIfDebug())
    }

    #[inline(always)]
    pub unsafe fn at_ScopeInfo(this: *const Self, index: i32) -> Handle_ScopeInfo {
        let obj = Handle_Object::new_usize_ptr(Self::address_of_arg_at(this, index));
        Cast_ScopeInfo_Object_Handle(obj, SourceLocation::CurrentIfDebug())
    }

    #[inline(always)]
    pub unsafe fn at_SharedFunctionInfo(this: *const Self, index: i32) -> Handle_SharedFunctionInfo {
        let obj = Handle_Object::new_usize_ptr(Self::address_of_arg_at(this, index));
        Cast_SharedFunctionInfo_Object_Handle(obj, SourceLocation::CurrentIfDebug())
    }

    #[inline(always)]
    pub unsafe fn at_Smi(this: *const Self, index: i32) -> Handle_Smi {
        let obj = Handle_Object::new_usize_ptr(Self::address_of_arg_at(this, index));
        Cast_Smi_Object_Handle(obj, SourceLocation::CurrentIfDebug())
    }

    #[inline(always)]
    pub unsafe fn at_String_(this: *const Self, index: i32) -> Handle_String_ {
        let obj = Handle_Object::new_usize_ptr(Self::address_of_arg_at(this, index));
        Cast_String__Object_Handle(obj, SourceLocation::CurrentIfDebug())
    }

    #[inline(always)]
    pub unsafe fn at_SwissNameDictionary(this: *const Self, index: i32) -> Handle_SwissNameDictionary {
        let obj = Handle_Object::new_usize_ptr(Self::address_of_arg_at(this, index));
        Cast_b6e5(obj, SourceLocation::CurrentIfDebug())
    }

    #[inline(always)]
    pub unsafe fn at_Symbol(this: *const Self, index: i32) -> Handle_Symbol {
        let obj = Handle_Object::new_usize_ptr(Self::address_of_arg_at(this, index));
        Cast_Symbol_Object_Handle(obj, SourceLocation::CurrentIfDebug())
    }

    #[inline(always)]
    pub unsafe fn at_TemplateObjectDescription(this: *const Self, index: i32) -> Handle_TemplateObjectDescription {
        let obj = Handle_Object::new_usize_ptr(Self::address_of_arg_at(this, index));
        Cast_653c(obj, SourceLocation::CurrentIfDebug())
    }

    #[inline(always)]
    pub unsafe fn at_JSAny(this: *const Self, index: i32) -> Handle_JSAny {
        let obj = Handle_Object::new_usize_ptr(Self::address_of_arg_at(this, index));
        Cast_JSAny_Object_Handle(obj, SourceLocation::CurrentIfDebug())
    }

    #[inline(always)]
    pub unsafe fn at_WasmExceptionPackage(this: *const Self, index: i32) -> Handle_WasmExceptionPackage {
        let obj = Handle_Object::new_usize_ptr(Self::address_of_arg_at(this, index));
        Cast_062c(obj, SourceLocation::CurrentIfDebug())
    }

    #[inline(always)]
    pub unsafe fn at_WasmInstanceObject(this: *const Self, index: i32) -> Handle_WasmInstanceObject {
        let obj = Handle_Object::new_usize_ptr(Self::address_of_arg_at(this, index));
        Cast_WasmInstanceObject_Object_Handle(obj, SourceLocation::CurrentIfDebug())
    }

    #[inline(always)]
    pub unsafe fn at_WeakCell(this: *const Self, index: i32) -> Handle_WeakCell {
        let obj = Handle_Object::new_usize_ptr(Self::address_of_arg_at(this, index));
        Cast_WeakCell_Object_Handle(obj, SourceLocation::CurrentIfDebug())
    }

    #[inline(always)]
    pub unsafe fn slot_from_address_at(this: *const Self, index: i32, offset: i32) -> FullObjectSlot {
        let location = *(Self::address_of_arg_at(this, index) as *mut *mut usize);
        FullObjectSlot::new_usize_ptr(location.offset(offset as isize))
    }
}
