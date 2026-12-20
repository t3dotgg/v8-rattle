// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-local-handle.h

use crate::include::v8_cpp_heap_external::CppHeapExternal;
use crate::include::v8_external::External;
use crate::include::v8_internal::HandleHelper;
use crate::include::v8_local_handle::{
    LocalBase_ArrayBuffer, LocalBase_Map, LocalBase_Primitive, LocalBase_Proxy, LocalBase_RegExp, LocalBase_Set,
    LocalBase_SharedArrayBuffer, LocalBase_Symbol, LocalBase_Value, Local_Array, Local_ArrayBuffer, Local_Boolean,
    Local_CppHeapExternal, Local_External, Local_Int32, Local_Map, Local_Object, Local_Primitive, Local_Promise,
    Local_Proxy, Local_RegExp, Local_Set, Local_SharedArrayBuffer, Local_String_, Local_Symbol, Local_Uint32,
    Local_UnboundScript, Local_Value, MaybeLocal_Array, MaybeLocal_Int32, MaybeLocal_Promise, MaybeLocal_RegExp,
    MaybeLocal_Uint32, MaybeLocal_UnboundScript, MaybeLocal_Value,
};
use crate::include::v8_primitive::Boolean;
use crate::src::api::api::ToLocalEmpty;

impl LocalBase_Primitive {
    #[inline(always)]
    pub unsafe fn new_Symbol(other: LocalBase_Symbol) -> Self { Self { base: other.base } }
}

impl LocalBase_RegExp {
    #[inline(always)]
    pub unsafe fn new_Value(other: LocalBase_Value) -> Self { Self { base: other.base } }
}

impl LocalBase_Value {
    #[inline(always)]
    pub unsafe fn new_ArrayBuffer(other: LocalBase_ArrayBuffer) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Map(other: LocalBase_Map) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Proxy(other: LocalBase_Proxy) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_Set(other: LocalBase_Set) -> Self { Self { base: other.base } }

    #[inline(always)]
    pub unsafe fn new_SharedArrayBuffer(other: LocalBase_SharedArrayBuffer) -> Self { Self { base: other.base } }
}

impl Local_Primitive {
    // *
    // Constructor for handling automatic up casting.
    // Ex. Local<Object> can be passed when Local<Value> is expected but not
    // the other way round.
    #[inline(always)]
    pub unsafe fn new_Symbol(that: Local_Symbol) -> Self { Self { base: LocalBase_Primitive::new_Symbol(that.base) } }
}

impl Local_Value {
    #[inline(always)]
    pub unsafe fn new_ArrayBuffer(that: Local_ArrayBuffer) -> Self {
        Self { base: LocalBase_Value::new_ArrayBuffer(that.base) }
    }

    #[inline(always)]
    pub unsafe fn new_Map(that: Local_Map) -> Self { Self { base: LocalBase_Value::new_Map(that.base) } }

    #[inline(always)]
    pub unsafe fn new_Proxy(that: Local_Proxy) -> Self { Self { base: LocalBase_Value::new_Proxy(that.base) } }

    #[inline(always)]
    pub unsafe fn new_Set(that: Local_Set) -> Self { Self { base: LocalBase_Value::new_Set(that.base) } }

    #[inline(always)]
    pub unsafe fn new_SharedArrayBuffer(that: Local_SharedArrayBuffer) -> Self {
        Self { base: LocalBase_Value::new_SharedArrayBuffer(that.base) }
    }
}

impl Local_Boolean {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut Boolean { Self::op_arrow(this) }
}

impl Local_CppHeapExternal {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut CppHeapExternal { Self::op_arrow(this) }
}

impl Local_External {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut External { Self::op_arrow(this) }
}

impl Local_Object {
    #[inline(always)]
    pub unsafe fn op_eq_Value(this: *const Self, that: *const Local_Value) -> bool {
        HandleHelper::EqualHandles_Local_Object_Local_Value(*this, that)
    }
}

impl Local_Value {
    #[inline(always)]
    pub unsafe fn op_eq_Primitive(this: *const Self, that: *const Local_Primitive) -> bool {
        HandleHelper::EqualHandles_Local_Value_Local_Primitive(*this, that)
    }
}

impl Local_RegExp {
    // *
    // Cast a handle to a subclass, e.g. Local<Value> to Local<Object>.
    // This is only valid if the handle actually refers to a value of the
    // target type or if the handle is empty.
    #[inline(always)]
    pub unsafe fn Cast_Value(that: Local_Value) -> Self {
        Self::new_LocalBase_RegExp_ref(LocalBase_RegExp::new_Value(that.base))
    }
}

impl Local_Value {
    // *
    // Calling this is equivalent to Local<S>::Cast().
    // In particular, this is only valid if the handle actually refers to a value
    // of the target type or if the handle is empty.
    #[inline(always)]
    pub unsafe fn As_RegExp(self) -> Local_RegExp { Local_RegExp::Cast_Value(self) }
}

impl MaybeLocal_Value {
    // *
    // Implicitly construct MaybeLocal from Local.
    #[inline(always)]
    pub unsafe fn new_String_(that: Local_String_) -> Self { Self { local_: Local_Value::new_String_(that) } }
}

impl MaybeLocal_Array {
    #[inline(always)]
    pub unsafe fn ToLocalChecked(this: *mut Self) -> Local_Array {
        if (*this).IsEmpty() {
            ToLocalEmpty();
        }
        (*this).local_
    }
}

impl MaybeLocal_Int32 {
    #[inline(always)]
    pub unsafe fn ToLocalChecked(this: *mut Self) -> Local_Int32 {
        if (*this).IsEmpty() {
            ToLocalEmpty();
        }
        (*this).local_
    }
}

impl MaybeLocal_Promise {
    #[inline(always)]
    pub unsafe fn ToLocalChecked(this: *mut Self) -> Local_Promise {
        if (*this).IsEmpty() {
            ToLocalEmpty();
        }
        (*this).local_
    }
}

impl MaybeLocal_RegExp {
    #[inline(always)]
    pub unsafe fn ToLocalChecked(this: *mut Self) -> Local_RegExp {
        if (*this).IsEmpty() {
            ToLocalEmpty();
        }
        (*this).local_
    }
}

impl MaybeLocal_Uint32 {
    #[inline(always)]
    pub unsafe fn ToLocalChecked(this: *mut Self) -> Local_Uint32 {
        if (*this).IsEmpty() {
            ToLocalEmpty();
        }
        (*this).local_
    }
}

impl MaybeLocal_UnboundScript {
    #[inline(always)]
    pub unsafe fn ToLocalChecked(this: *mut Self) -> Local_UnboundScript {
        if (*this).IsEmpty() {
            ToLocalEmpty();
        }
        (*this).local_
    }
}
