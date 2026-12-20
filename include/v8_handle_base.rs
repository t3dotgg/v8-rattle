// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-handle-base.h

use crate::include::v8_array_buffer::{ArrayBuffer, ArrayBufferBase, ArrayBufferView, DataView, SharedArrayBuffer};
use crate::include::v8_container::{Array, Map, Set};
use crate::include::v8_context::Context;
use crate::include::v8_cpp_heap_external::CppHeapExternal;
use crate::include::v8_data::{Data, FixedArray};
use crate::include::v8_date::Date;
use crate::include::v8_debug::{StackFrame, StackTrace};
use crate::include::v8_external::External;
use crate::include::v8_function::Function;
use crate::include::v8_internal::ValueHelper;
use crate::include::v8_message::Message;
use crate::include::v8_object::{Object, Private};
use crate::include::v8_primitive::{
    BigInt, Boolean, Int32, Integer, Name, Number, Primitive, PrimitiveArray, String_, Symbol, Uint32,
};
use crate::include::v8_primitive_object::{BigIntObject, BooleanObject, NumberObject, StringObject, SymbolObject};
use crate::include::v8_promise::{Promise, Promise_Resolver};
use crate::include::v8_proxy::Proxy;
use crate::include::v8_regexp::RegExp;
use crate::include::v8_script::{Module, ModuleRequest, Script, UnboundModuleScript, UnboundScript};
use crate::include::v8_template::{FunctionTemplate, ObjectTemplate, Signature};
use crate::include::v8_typed_array::{TypedArray, Uint8Array};
use crate::include::v8_value::Value;
use crate::include::v8_wasm::{WasmMemoryObject, WasmModuleObject};
use crate::src::debug::debug_interface::{
    AccessorPair, EphemeronTable, GeneratorObject, ScriptSource, WasmScript, WasmValueObject,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackAllocated_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackAllocated_0_no_checking_tag {
    pub _empty: u8,
}

impl StackAllocated_0 {
    pub const do_not_check: StackAllocated_0_no_checking_tag = StackAllocated_0_no_checking_tag { _empty: 0 };

    #[inline(always)]
    pub unsafe fn new(p1: StackAllocated_0_no_checking_tag) -> Self { Self { _empty: 0 } }
}

// *
// A base class for abstract handles containing indirect pointers.
// These are useful regardless of whether direct local support is enabled.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndirectHandleBase {
    pub location_: *mut usize,
}

impl IndirectHandleBase {
    #[inline(always)]
    pub unsafe fn IsEmpty(self) -> bool { self.location_.is_null() }

    #[inline(always)]
    pub unsafe fn Clear(this: *mut Self) { (*this).location_ = std::ptr::null_mut::<usize>(); }

    #[inline(always)]
    pub unsafe fn new() -> Self { Self { location_: std::ptr::null_mut::<usize>() } }

    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self { Self { location_: location } }

    #[inline(always)]
    pub unsafe fn ptr(self) -> usize { *self.location_ }

    #[inline(always)]
    pub unsafe fn slot_const(this: *const Self) -> *const *mut usize { &raw const (*this).location_ }

    #[inline(always)]
    pub unsafe fn slot(this: *mut Self) -> *mut *mut usize { &raw mut (*this).location_ }

    // Returns the handler's "value" (direct or indirect pointer, depending on
    // whether direct local support is enabled).
    #[inline(always)]
    pub unsafe fn value_Array_0(this: *const Self) -> *mut Array {
        ValueHelper::SlotAsValue_Array_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_ArrayBuffer_0(this: *const Self) -> *mut ArrayBuffer {
        ValueHelper::SlotAsValue_ArrayBuffer_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_ArrayBuffer_1(this: *const Self) -> *mut ArrayBuffer {
        ValueHelper::SlotAsValue_ArrayBuffer_1_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_ArrayBufferBase_0(this: *const Self) -> *mut ArrayBufferBase {
        ValueHelper::SlotAsValue_ArrayBufferBase_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_ArrayBufferView_0(this: *const Self) -> *mut ArrayBufferView {
        ValueHelper::SlotAsValue_ArrayBufferView_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_BigInt_0(this: *const Self) -> *mut BigInt {
        ValueHelper::SlotAsValue_BigInt_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_BigIntObject_0(this: *const Self) -> *mut BigIntObject {
        ValueHelper::SlotAsValue_BigIntObject_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_Boolean_0(this: *const Self) -> *mut Boolean {
        ValueHelper::SlotAsValue_Boolean_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_BooleanObject_0(this: *const Self) -> *mut BooleanObject {
        ValueHelper::SlotAsValue_BooleanObject_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_Context_0(this: *const Self) -> *mut Context {
        ValueHelper::SlotAsValue_Context_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_Context_1(this: *const Self) -> *mut Context {
        ValueHelper::SlotAsValue_Context_1_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_CppHeapExternal_0(this: *const Self) -> *mut CppHeapExternal {
        ValueHelper::SlotAsValue_CppHeapExternal_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_Data_0(this: *const Self) -> *mut Data {
        ValueHelper::SlotAsValue_Data_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_DataView_0(this: *const Self) -> *mut DataView {
        ValueHelper::SlotAsValue_DataView_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_Date_0(this: *const Self) -> *mut Date {
        ValueHelper::SlotAsValue_Date_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_External_0(this: *const Self) -> *mut External {
        ValueHelper::SlotAsValue_External_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_FixedArray_0(this: *const Self) -> *mut FixedArray {
        ValueHelper::SlotAsValue_FixedArray_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_FixedArray_1(this: *const Self) -> *mut FixedArray {
        ValueHelper::SlotAsValue_FixedArray_1_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_Function_0(this: *const Self) -> *mut Function {
        ValueHelper::SlotAsValue_Function_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_Function_1(this: *const Self) -> *mut Function {
        ValueHelper::SlotAsValue_Function_1_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_FunctionTemplate_0(this: *const Self) -> *mut FunctionTemplate {
        ValueHelper::SlotAsValue_FunctionTemplate_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_FunctionTemplate_1(this: *const Self) -> *mut FunctionTemplate {
        ValueHelper::SlotAsValue_FunctionTemplate_1_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_Int32_0(this: *const Self) -> *mut Int32 {
        ValueHelper::SlotAsValue_Int32_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_Integer_0(this: *const Self) -> *mut Integer {
        ValueHelper::SlotAsValue_Integer_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_Map_0(this: *const Self) -> *mut Map {
        ValueHelper::SlotAsValue_Map_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_Message_0(this: *const Self) -> *mut Message {
        ValueHelper::SlotAsValue_Message_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_Module_0(this: *const Self) -> *mut Module {
        ValueHelper::SlotAsValue_Module_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_Module_1(this: *const Self) -> *mut Module {
        ValueHelper::SlotAsValue_Module_1_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_ModuleRequest_0(this: *const Self) -> *mut ModuleRequest {
        ValueHelper::SlotAsValue_ModuleRequest_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_Name_0(this: *const Self) -> *mut Name {
        ValueHelper::SlotAsValue_Name_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_Number_0(this: *const Self) -> *mut Number {
        ValueHelper::SlotAsValue_Number_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_NumberObject_0(this: *const Self) -> *mut NumberObject {
        ValueHelper::SlotAsValue_NumberObject_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_Object_0(this: *const Self) -> *mut Object {
        ValueHelper::SlotAsValue_Object_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_Object_1(this: *const Self) -> *mut Object {
        ValueHelper::SlotAsValue_Object_1_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_ObjectTemplate_0(this: *const Self) -> *mut ObjectTemplate {
        ValueHelper::SlotAsValue_ObjectTemplate_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_ObjectTemplate_1(this: *const Self) -> *mut ObjectTemplate {
        ValueHelper::SlotAsValue_ObjectTemplate_1_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_Primitive_0(this: *const Self) -> *mut Primitive {
        ValueHelper::SlotAsValue_Primitive_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_PrimitiveArray_0(this: *const Self) -> *mut PrimitiveArray {
        ValueHelper::SlotAsValue_PrimitiveArray_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_PrimitiveArray_1(this: *const Self) -> *mut PrimitiveArray {
        ValueHelper::SlotAsValue_PrimitiveArray_1_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_Private_0(this: *const Self) -> *mut Private {
        ValueHelper::SlotAsValue_Private_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_Private_1(this: *const Self) -> *mut Private {
        ValueHelper::SlotAsValue_Private_1_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_Promise_0(this: *const Self) -> *mut Promise {
        ValueHelper::SlotAsValue_Promise_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_Promise_1(this: *const Self) -> *mut Promise {
        ValueHelper::SlotAsValue_Promise_1_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_Resolver_0(this: *const Self) -> *mut Promise_Resolver {
        ValueHelper::SlotAsValue_Resolver_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_Resolver_1(this: *const Self) -> *mut Promise_Resolver {
        ValueHelper::SlotAsValue_Resolver_1_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_Proxy_0(this: *const Self) -> *mut Proxy {
        ValueHelper::SlotAsValue_Proxy_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_RegExp_0(this: *const Self) -> *mut RegExp {
        ValueHelper::SlotAsValue_RegExp_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_RegExp_1(this: *const Self) -> *mut RegExp {
        ValueHelper::SlotAsValue_RegExp_1_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn api_internal_value_Script_0_const_89_101e2(this: *const Self) -> *mut Script {
        ValueHelper::internal_SlotAsValue_Script_0_usize_usize_ptr_1847_5d2a7(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn api_internal_value_Script_1_const_89_04d1f(this: *const Self) -> *mut Script {
        ValueHelper::internal_SlotAsValue_Script_1_usize_usize_ptr_1847_1e72f(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_Set_0(this: *const Self) -> *mut Set {
        ValueHelper::SlotAsValue_Set_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_SharedArrayBuffer_0(this: *const Self) -> *mut SharedArrayBuffer {
        ValueHelper::SlotAsValue_SharedArrayBuffer_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_Signature_0(this: *const Self) -> *mut Signature {
        ValueHelper::SlotAsValue_Signature_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_StackFrame_0(this: *const Self) -> *mut StackFrame {
        ValueHelper::SlotAsValue_StackFrame_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_StackTrace_0(this: *const Self) -> *mut StackTrace {
        ValueHelper::SlotAsValue_StackTrace_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_String__0(this: *const Self) -> *mut String_ {
        ValueHelper::SlotAsValue_String__0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_String__1(this: *const Self) -> *mut String_ {
        ValueHelper::SlotAsValue_String__1_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_StringObject_0(this: *const Self) -> *mut StringObject {
        ValueHelper::SlotAsValue_StringObject_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_Symbol_0(this: *const Self) -> *mut Symbol {
        ValueHelper::SlotAsValue_Symbol_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_SymbolObject_0(this: *const Self) -> *mut SymbolObject {
        ValueHelper::SlotAsValue_SymbolObject_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_TypedArray_0(this: *const Self) -> *mut TypedArray {
        ValueHelper::SlotAsValue_TypedArray_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_Uint32_0(this: *const Self) -> *mut Uint32 {
        ValueHelper::SlotAsValue_Uint32_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_Uint8Array_0(this: *const Self) -> *mut Uint8Array {
        ValueHelper::SlotAsValue_Uint8Array_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_UnboundModuleScript_0(this: *const Self) -> *mut UnboundModuleScript {
        ValueHelper::SlotAsValue_UnboundModuleScript_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_UnboundScript_0(this: *const Self) -> *mut UnboundScript {
        ValueHelper::SlotAsValue_UnboundScript_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_Value_0(this: *const Self) -> *mut Value {
        ValueHelper::SlotAsValue_Value_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_Value_1(this: *const Self) -> *mut Value {
        ValueHelper::SlotAsValue_Value_1_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_WasmMemoryObject_0(this: *const Self) -> *mut WasmMemoryObject {
        ValueHelper::SlotAsValue_WasmMemoryObject_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_WasmMemoryObject_1(this: *const Self) -> *mut WasmMemoryObject {
        ValueHelper::SlotAsValue_WasmMemoryObject_1_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_WasmModuleObject_0(this: *const Self) -> *mut WasmModuleObject {
        ValueHelper::SlotAsValue_WasmModuleObject_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_AccessorPair_0(this: *const Self) -> *mut AccessorPair {
        ValueHelper::SlotAsValue_AccessorPair_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_EphemeronTable_0(this: *const Self) -> *mut EphemeronTable {
        ValueHelper::SlotAsValue_EphemeronTable_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_EphemeronTable_1(this: *const Self) -> *mut EphemeronTable {
        ValueHelper::SlotAsValue_EphemeronTable_1_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_GeneratorObject_0(this: *const Self) -> *mut GeneratorObject {
        ValueHelper::SlotAsValue_GeneratorObject_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn api_internal_value_Script_0_const_89_f0a64(
        this: *const Self,
    ) -> *mut crate::src::debug::debug_interface::Script {
        ValueHelper::internal_SlotAsValue_Script_0_usize_usize_ptr_1847_51302(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn api_internal_value_Script_1_const_89_879fe(
        this: *const Self,
    ) -> *mut crate::src::debug::debug_interface::Script {
        ValueHelper::internal_SlotAsValue_Script_1_usize_usize_ptr_1847_b99ea(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_ScriptSource_0(this: *const Self) -> *mut ScriptSource {
        ValueHelper::SlotAsValue_ScriptSource_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_ScriptSource_1(this: *const Self) -> *mut ScriptSource {
        ValueHelper::SlotAsValue_ScriptSource_1_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_WasmScript_0(this: *const Self) -> *mut WasmScript {
        ValueHelper::SlotAsValue_WasmScript_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_WasmValueObject_0(this: *const Self) -> *mut WasmValueObject {
        ValueHelper::SlotAsValue_WasmValueObject_0_usize(*Self::slot_const(this))
    }
}
