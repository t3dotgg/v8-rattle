// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/interpreter-tester.cc, test/unittests/interpreter/interpreter-tester.h

use crate::builtin_definitions::builtin;
use crate::include::{v8_isolate, v8_object};
use crate::include::v8_context::Context;
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_function::Function;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_message::{Message, ScriptOrigin};
use crate::include::v8_primitive::{NewStringType, String};
use crate::include::v8_script::Script;
use crate::include::v8_value::Value;
use crate::lib::memory::allocator;
use crate::lib::string::{add_move_move, add_move_str, add_str_move, basic_string};
use crate::src::api::api::Utils;
use crate::src::base::logging::check;
use crate::src::base::vector::ConstVector;
use crate::src::builtins::builtins::Builtins;
use crate::src::common::globals::{
    AllocationType, BinaryOperationFeedback, BinaryOperationFeedbackType, BinaryOperationFeedbackTypeIndex,
    CompareOperationFeedback, CompareOperationFeedbackType, CompareOperationFeedbackTypeIndex,
};
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::string;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::cast;
use crate::src::objects::feedback_vector::FeedbackMetadata;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::shared_function_info::{IsCompiledScope, SharedFunctionInfo};
use crate::src::objects::string_table::StringTable;
use crate::src::objects::tagged::TaggedUnion;
use crate::src::objects::union::{UnionFeedbackMetadata, UnionHeapNumberBigInt};
use crate::src::parsing::token::TokenValue;

pub unsafe fn call_interpreter_with_receiver(
    isolate: *mut Isolate,
    function: DirectHandle<JSFunction>,
    receiver: DirectHandle<Object>,
) -> MaybeHandle<Object> {
    // Pad the array with an empty handle to ensure that argv size is at least 1.
    // It avoids MSVC error C2466.
    let mut arguments: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::new()];
    Execution::call(
        isolate,
        DirectHandle::<Object>::from_direct_handle_js_function(function),
        receiver,
        ConstVector::<DirectHandle<Object>>::with_data(&raw mut arguments as *const DirectHandle<Object>, 0),
    )
}

pub unsafe fn call_interpreter_with_receiver_object_handle_object(
    isolate: *mut Isolate,
    function: DirectHandle<JSFunction>,
    receiver: DirectHandle<Object>,
    args: Handle<Object>,
    args_5: Handle<Object>,
    args_6: Handle<Object>,
    args_7: Handle<Object>,
    args_8: Handle<Object>,
    args_9: Handle<Object>,
    args_10: Handle<Object>,
) -> MaybeHandle<Object> {
    // Pad the array with an empty handle to ensure that argv size is at least 1.
    // It avoids MSVC error C2466.
    let mut arguments: [DirectHandle<Object>; 8] = [
        DirectHandle::<Object>::from_handle(args),
        DirectHandle::<Object>::from_handle(args_5),
        DirectHandle::<Object>::from_handle(args_6),
        DirectHandle::<Object>::from_handle(args_7),
        DirectHandle::<Object>::from_handle(args_8),
        DirectHandle::<Object>::from_handle(args_9),
        DirectHandle::<Object>::from_handle(args_10),
        DirectHandle::<Object>::new(),
    ];
    Execution::call(
        isolate,
        DirectHandle::<Object>::from_direct_handle_js_function(function),
        receiver,
        ConstVector::<DirectHandle<Object>>::with_data(&raw mut arguments as *const DirectHandle<Object>, 7),
    )
}

pub unsafe fn call_interpreter_with_receiver_object_handle_isolate(
    isolate: *mut Isolate,
    function: DirectHandle<JSFunction>,
    receiver: DirectHandle<Object>,
    args: Handle<Object>,
    args_5: Handle<Object>,
    args_6: Handle<Object>,
    args_7: Handle<Object>,
    args_8: Handle<Object>,
) -> MaybeHandle<Object> {
    // Pad the array with an empty handle to ensure that argv size is at least 1.
    // It avoids MSVC error C2466.
    let mut arguments: [DirectHandle<Object>; 6] = [
        DirectHandle::<Object>::from_handle(args),
        DirectHandle::<Object>::from_handle(args_5),
        DirectHandle::<Object>::from_handle(args_6),
        DirectHandle::<Object>::from_handle(args_7),
        DirectHandle::<Object>::from_handle(args_8),
        DirectHandle::<Object>::new(),
    ];
    Execution::call(
        isolate,
        DirectHandle::<Object>::from_direct_handle_js_function(function),
        receiver,
        ConstVector::<DirectHandle<Object>>::with_data(&raw mut arguments as *const DirectHandle<Object>, 5),
    )
}

pub unsafe fn call_interpreter_with_receiver_object_handle_js_function(
    isolate: *mut Isolate,
    function: DirectHandle<JSFunction>,
    receiver: DirectHandle<Object>,
    args: Handle<Object>,
    args_5: Handle<Object>,
    args_6: Handle<Object>,
    args_7: Handle<Object>,
) -> MaybeHandle<Object> {
    // Pad the array with an empty handle to ensure that argv size is at least 1.
    // It avoids MSVC error C2466.
    let mut arguments: [DirectHandle<Object>; 5] = [
        DirectHandle::<Object>::from_handle(args),
        DirectHandle::<Object>::from_handle(args_5),
        DirectHandle::<Object>::from_handle(args_6),
        DirectHandle::<Object>::from_handle(args_7),
        DirectHandle::<Object>::new(),
    ];
    Execution::call(
        isolate,
        DirectHandle::<Object>::from_direct_handle_js_function(function),
        receiver,
        ConstVector::<DirectHandle<Object>>::with_data(&raw mut arguments as *const DirectHandle<Object>, 4),
    )
}

pub unsafe fn call_interpreter_with_receiver_isolate(
    isolate: *mut Isolate,
    function: DirectHandle<JSFunction>,
    receiver: DirectHandle<Object>,
    args: Handle<Object>,
    args_5: Handle<Object>,
    args_6: Handle<Object>,
) -> MaybeHandle<Object> {
    // Pad the array with an empty handle to ensure that argv size is at least 1.
    // It avoids MSVC error C2466.
    let mut arguments: [DirectHandle<Object>; 4] = [
        DirectHandle::<Object>::from_handle(args),
        DirectHandle::<Object>::from_handle(args_5),
        DirectHandle::<Object>::from_handle(args_6),
        DirectHandle::<Object>::new(),
    ];
    Execution::call(
        isolate,
        DirectHandle::<Object>::from_direct_handle_js_function(function),
        receiver,
        ConstVector::<DirectHandle<Object>>::with_data(&raw mut arguments as *const DirectHandle<Object>, 3),
    )
}

pub unsafe fn call_interpreter_with_receiver_js_function(
    isolate: *mut Isolate,
    function: DirectHandle<JSFunction>,
    receiver: DirectHandle<Object>,
    args: Handle<Object>,
    args_5: Handle<Object>,
) -> MaybeHandle<Object> {
    // Pad the array with an empty handle to ensure that argv size is at least 1.
    // It avoids MSVC error C2466.
    let mut arguments: [DirectHandle<Object>; 3] = [
        DirectHandle::<Object>::from_handle(args),
        DirectHandle::<Object>::from_handle(args_5),
        DirectHandle::<Object>::new(),
    ];
    Execution::call(
        isolate,
        DirectHandle::<Object>::from_direct_handle_js_function(function),
        receiver,
        ConstVector::<DirectHandle<Object>>::with_data(&raw mut arguments as *const DirectHandle<Object>, 2),
    )
}

pub unsafe fn call_interpreter_with_receiver_object_direct_handle(
    isolate: *mut Isolate,
    function: DirectHandle<JSFunction>,
    receiver: DirectHandle<Object>,
    args: Handle<Object>,
) -> MaybeHandle<Object> {
    // Pad the array with an empty handle to ensure that argv size is at least 1.
    // It avoids MSVC error C2466.
    let mut arguments: [DirectHandle<Object>; 2] =
        [DirectHandle::<Object>::from_handle(args), DirectHandle::<Object>::new()];
    Execution::call(
        isolate,
        DirectHandle::<Object>::from_direct_handle_js_function(function),
        receiver,
        ConstVector::<DirectHandle<Object>>::with_data(&raw mut arguments as *const DirectHandle<Object>, 1),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallable {
    pub vptr: *const rt::Table,
    pub isolate: *mut Isolate,
    pub function: Handle<JSFunction>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableObjectHandleObjectHandleObject {
    pub vptr: *const rt::Table,
    pub isolate: *mut Isolate,
    pub function: Handle<JSFunction>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableObjectHandleObjectHandle {
    pub vptr: *const rt::Table,
    pub isolate: *mut Isolate,
    pub function: Handle<JSFunction>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableObjectHandle {
    pub vptr: *const rt::Table,
    pub isolate: *mut Isolate,
    pub function: Handle<JSFunction>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableObjectHandleObject {
    pub vptr: *const rt::Table,
    pub isolate: *mut Isolate,
    pub function: Handle<JSFunction>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableObject {
    pub vptr: *const rt::Table,
    pub isolate: *mut Isolate,
    pub function: Handle<JSFunction>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableObject_2 {
    pub vptr: *const rt::Table,
    pub isolate: *mut Isolate,
    pub function: Handle<JSFunction>,
}

impl InterpreterCallable {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self {
        Self { vptr: &raw const INTERPRETER_CALLABLE_VTABLE.0.0.slots as *const rt::Table, isolate, function }
    }
}

impl InterpreterCallableObjectHandleObjectHandleObject {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self {
        Self {
            vptr: &raw const INTERPRETER_CALLABLE_OBJECT_HANDLE_OBJECT_HANDLE_OBJECT_VTABLE.0.0.slots
                as *const rt::Table,
            isolate,
            function,
        }
    }
}

impl InterpreterCallableObjectHandleObjectHandle {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self {
        Self {
            vptr: &raw const INTERPRETER_CALLABLE_OBJECT_HANDLE_OBJECT_HANDLE_VTABLE.0.0.slots as *const rt::Table,
            isolate,
            function,
        }
    }
}

impl InterpreterCallableObjectHandle {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self {
        Self {
            vptr: &raw const INTERPRETER_CALLABLE_OBJECT_HANDLE_VTABLE.0.0.slots as *const rt::Table,
            isolate,
            function,
        }
    }
}

impl InterpreterCallableObjectHandleObject {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self {
        Self {
            vptr: &raw const INTERPRETER_CALLABLE_OBJECT_HANDLE_OBJECT_VTABLE.0.0.slots as *const rt::Table,
            isolate,
            function,
        }
    }
}

impl InterpreterCallableObject {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self {
        Self {
            vptr: &raw const INTERPRETER_CALLABLE_OBJECT_OBJECT_VTABLE.0.0.slots as *const rt::Table,
            isolate,
            function,
        }
    }
}

impl InterpreterCallableObject_2 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self {
        Self { vptr: &raw const INTERPRETER_CALLABLE_OBJECT_VTABLE.0.0.slots as *const rt::Table, isolate, function }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableVtable {
    pub destroy: unsafe fn(*mut InterpreterCallable),
    pub delete: unsafe fn(*mut InterpreterCallable),
}

pub static INTERPRETER_CALLABLE_VTABLE: rt::Const<(rt::VTable<InterpreterCallableVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InterpreterCallableVtable {
            destroy: InterpreterCallable::destroy,
            delete: |p0| unsafe {
                InterpreterCallable::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableObjectHandleObjectHandleObjectVtable {
    pub destroy: unsafe fn(*mut InterpreterCallableObjectHandleObjectHandleObject),
    pub delete: unsafe fn(*mut InterpreterCallableObjectHandleObjectHandleObject),
}

pub static INTERPRETER_CALLABLE_OBJECT_HANDLE_OBJECT_HANDLE_OBJECT_VTABLE: rt::Const<(
    rt::VTable<InterpreterCallableObjectHandleObjectHandleObjectVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterpreterCallableObjectHandleObjectHandleObjectVtable {
        destroy: InterpreterCallableObjectHandleObjectHandleObject::destroy,
        delete: |p0| unsafe {
            InterpreterCallableObjectHandleObjectHandleObject::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableObjectHandleObjectHandleVtable {
    pub destroy: unsafe fn(*mut InterpreterCallableObjectHandleObjectHandle),
    pub delete: unsafe fn(*mut InterpreterCallableObjectHandleObjectHandle),
}

pub static INTERPRETER_CALLABLE_OBJECT_HANDLE_OBJECT_HANDLE_VTABLE: rt::Const<(
    rt::VTable<InterpreterCallableObjectHandleObjectHandleVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterpreterCallableObjectHandleObjectHandleVtable {
        destroy: InterpreterCallableObjectHandleObjectHandle::destroy,
        delete: |p0| unsafe {
            InterpreterCallableObjectHandleObjectHandle::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableObjectHandleVtable {
    pub destroy: unsafe fn(*mut InterpreterCallableObjectHandle),
    pub delete: unsafe fn(*mut InterpreterCallableObjectHandle),
}

pub static INTERPRETER_CALLABLE_OBJECT_HANDLE_VTABLE: rt::Const<(rt::VTable<InterpreterCallableObjectHandleVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InterpreterCallableObjectHandleVtable {
            destroy: InterpreterCallableObjectHandle::destroy,
            delete: |p0| unsafe {
                InterpreterCallableObjectHandle::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableObjectHandleObjectVtable {
    pub destroy: unsafe fn(*mut InterpreterCallableObjectHandleObject),
    pub delete: unsafe fn(*mut InterpreterCallableObjectHandleObject),
}

pub static INTERPRETER_CALLABLE_OBJECT_HANDLE_OBJECT_VTABLE: rt::Const<(
    rt::VTable<InterpreterCallableObjectHandleObjectVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterpreterCallableObjectHandleObjectVtable {
        destroy: InterpreterCallableObjectHandleObject::destroy,
        delete: |p0| unsafe {
            InterpreterCallableObjectHandleObject::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableObjectVtable {
    pub destroy: unsafe fn(*mut InterpreterCallableObject),
    pub delete: unsafe fn(*mut InterpreterCallableObject),
}

pub static INTERPRETER_CALLABLE_OBJECT_OBJECT_VTABLE: rt::Const<(rt::VTable<InterpreterCallableObjectVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InterpreterCallableObjectVtable {
            destroy: InterpreterCallableObject::destroy,
            delete: |p0| unsafe {
                InterpreterCallableObject::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableObjectVtable_2 {
    pub destroy: unsafe fn(*mut InterpreterCallableObject_2),
    pub delete: unsafe fn(*mut InterpreterCallableObject_2),
}

pub static INTERPRETER_CALLABLE_OBJECT_VTABLE: rt::Const<(rt::VTable<InterpreterCallableObjectVtable_2>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InterpreterCallableObjectVtable_2 {
            destroy: InterpreterCallableObject_2::destroy,
            delete: |p0| unsafe {
                InterpreterCallableObject_2::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableUndefinedReceiver {
    pub base: InterpreterCallable,
}

impl InterpreterCallableUndefinedReceiver {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterCallable::destroy(this as *mut InterpreterCallable); }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self {
        let mut this = Self { base: InterpreterCallable::new(isolate, function) };
        this.base.vptr = &raw const INTERPRETER_CALLABLE_UNDEFINED_RECEIVER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn call(this: *mut Self) -> MaybeHandle<Object> {
        call_interpreter_with_receiver(
            (*this).base.isolate,
            DirectHandle::<JSFunction>::from_handle((*this).base.function),
            DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(Isolate::factory(
                (*this).base.isolate,
            )
                as *mut FactoryBase<Factory>)),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableUndefinedReceiverObjectHandleObjectHandle {
    pub base: InterpreterCallableObjectHandleObjectHandle,
}

impl InterpreterCallableUndefinedReceiverObjectHandleObjectHandle {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterCallableObjectHandleObjectHandle::destroy(this as *mut InterpreterCallableObjectHandleObjectHandle);
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self {
        let mut this = Self { base: InterpreterCallableObjectHandleObjectHandle::new(isolate, function) };
        this.base.vptr = &raw const INTERPRETER_CALLABLE_UNDEFINED_RECEIVER_OBJECT_HANDLE_OBJECT_HANDLE_VTABLE.0.0.slots
            as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn call(
        this: *mut Self,
        args: Handle<Object>,
        args_2: Handle<Object>,
        args_3: Handle<Object>,
        args_4: Handle<Object>,
        args_5: Handle<Object>,
    ) -> MaybeHandle<Object> {
        call_interpreter_with_receiver_object_handle_isolate(
            (*this).base.isolate,
            DirectHandle::<JSFunction>::from_handle((*this).base.function),
            DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(Isolate::factory(
                (*this).base.isolate,
            )
                as *mut FactoryBase<Factory>)),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableUndefinedReceiverObjectHandle {
    pub base: InterpreterCallableObjectHandle,
}

impl InterpreterCallableUndefinedReceiverObjectHandle {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterCallableObjectHandle::destroy(this as *mut InterpreterCallableObjectHandle);
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self {
        let mut this = Self { base: InterpreterCallableObjectHandle::new(isolate, function) };
        this.base.vptr =
            &raw const INTERPRETER_CALLABLE_UNDEFINED_RECEIVER_OBJECT_HANDLE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn call(
        this: *mut Self,
        args: Handle<Object>,
        args_2: Handle<Object>,
        args_3: Handle<Object>,
        args_4: Handle<Object>,
    ) -> MaybeHandle<Object> {
        call_interpreter_with_receiver_object_handle_js_function(
            (*this).base.isolate,
            DirectHandle::<JSFunction>::from_handle((*this).base.function),
            DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(Isolate::factory(
                (*this).base.isolate,
            )
                as *mut FactoryBase<Factory>)),
            args,
            args_2,
            args_3,
            args_4,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableUndefinedReceiverObjectHandleObject {
    pub base: InterpreterCallableObjectHandleObject,
}

impl InterpreterCallableUndefinedReceiverObjectHandleObject {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterCallableObjectHandleObject::destroy(this as *mut InterpreterCallableObjectHandleObject);
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self {
        let mut this = Self { base: InterpreterCallableObjectHandleObject::new(isolate, function) };
        this.base.vptr = &raw const INTERPRETER_CALLABLE_UNDEFINED_RECEIVER_OBJECT_HANDLE_OBJECT_VTABLE.0.0.slots
            as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn call(
        this: *mut Self,
        args: Handle<Object>,
        args_2: Handle<Object>,
        args_3: Handle<Object>,
    ) -> MaybeHandle<Object> {
        call_interpreter_with_receiver_isolate(
            (*this).base.isolate,
            DirectHandle::<JSFunction>::from_handle((*this).base.function),
            DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(Isolate::factory(
                (*this).base.isolate,
            )
                as *mut FactoryBase<Factory>)),
            args,
            args_2,
            args_3,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableUndefinedReceiverObject_2 {
    pub base: InterpreterCallableObject,
}

impl InterpreterCallableUndefinedReceiverObject_2 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterCallableObject::destroy(this as *mut InterpreterCallableObject);
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self {
        let mut this = Self { base: InterpreterCallableObject::new(isolate, function) };
        this.base.vptr =
            &raw const INTERPRETER_CALLABLE_UNDEFINED_RECEIVER_OBJECT_OBJECT_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: Handle<Object>, args_2: Handle<Object>) -> MaybeHandle<Object> {
        call_interpreter_with_receiver_js_function(
            (*this).base.isolate,
            DirectHandle::<JSFunction>::from_handle((*this).base.function),
            DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(Isolate::factory(
                (*this).base.isolate,
            )
                as *mut FactoryBase<Factory>)),
            args,
            args_2,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableUndefinedReceiverObject {
    pub base: InterpreterCallableObject_2,
}

impl InterpreterCallableUndefinedReceiverObject {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterCallableObject_2::destroy(this as *mut InterpreterCallableObject_2);
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self {
        let mut this = Self { base: InterpreterCallableObject_2::new(isolate, function) };
        this.base.vptr = &raw const INTERPRETER_CALLABLE_UNDEFINED_RECEIVER_OBJECT_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: Handle<Object>) -> MaybeHandle<Object> {
        call_interpreter_with_receiver_object_direct_handle(
            (*this).base.isolate,
            DirectHandle::<JSFunction>::from_handle((*this).base.function),
            DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(Isolate::factory(
                (*this).base.isolate,
            )
                as *mut FactoryBase<Factory>)),
            args,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableUndefinedReceiverVtable {
    pub destroy: unsafe fn(*mut InterpreterCallableUndefinedReceiver),
    pub delete: unsafe fn(*mut InterpreterCallableUndefinedReceiver),
}

impl rt::Destroy for InterpreterCallableUndefinedReceiver {
    #[inline(always)]
    unsafe fn destroy(this: *mut InterpreterCallableUndefinedReceiver) {
        InterpreterCallableUndefinedReceiver::destroy(this)
    }
}

pub static INTERPRETER_CALLABLE_UNDEFINED_RECEIVER_VTABLE: rt::Const<(
    rt::VTable<InterpreterCallableUndefinedReceiverVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterpreterCallableUndefinedReceiverVtable {
        destroy: InterpreterCallableUndefinedReceiver::destroy,
        delete: |p0| unsafe {
            InterpreterCallableUndefinedReceiver::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableUndefinedReceiverObjectHandleObjectHandleVtable {
    pub destroy: unsafe fn(*mut InterpreterCallableUndefinedReceiverObjectHandleObjectHandle),
    pub delete: unsafe fn(*mut InterpreterCallableUndefinedReceiverObjectHandleObjectHandle),
}

pub static INTERPRETER_CALLABLE_UNDEFINED_RECEIVER_OBJECT_HANDLE_OBJECT_HANDLE_VTABLE: rt::Const<(
    rt::VTable<InterpreterCallableUndefinedReceiverObjectHandleObjectHandleVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterpreterCallableUndefinedReceiverObjectHandleObjectHandleVtable {
        destroy: InterpreterCallableUndefinedReceiverObjectHandleObjectHandle::destroy,
        delete: |p0| unsafe {
            InterpreterCallableUndefinedReceiverObjectHandleObjectHandle::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableUndefinedReceiverObjectHandleVtable {
    pub destroy: unsafe fn(*mut InterpreterCallableUndefinedReceiverObjectHandle),
    pub delete: unsafe fn(*mut InterpreterCallableUndefinedReceiverObjectHandle),
}

pub static INTERPRETER_CALLABLE_UNDEFINED_RECEIVER_OBJECT_HANDLE_VTABLE: rt::Const<(
    rt::VTable<InterpreterCallableUndefinedReceiverObjectHandleVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterpreterCallableUndefinedReceiverObjectHandleVtable {
        destroy: InterpreterCallableUndefinedReceiverObjectHandle::destroy,
        delete: |p0| unsafe {
            InterpreterCallableUndefinedReceiverObjectHandle::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableUndefinedReceiverObjectHandleObjectVtable {
    pub destroy: unsafe fn(*mut InterpreterCallableUndefinedReceiverObjectHandleObject),
    pub delete: unsafe fn(*mut InterpreterCallableUndefinedReceiverObjectHandleObject),
}

pub static INTERPRETER_CALLABLE_UNDEFINED_RECEIVER_OBJECT_HANDLE_OBJECT_VTABLE: rt::Const<(
    rt::VTable<InterpreterCallableUndefinedReceiverObjectHandleObjectVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterpreterCallableUndefinedReceiverObjectHandleObjectVtable {
        destroy: InterpreterCallableUndefinedReceiverObjectHandleObject::destroy,
        delete: |p0| unsafe {
            InterpreterCallableUndefinedReceiverObjectHandleObject::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableUndefinedReceiverObjectVtable {
    pub destroy: unsafe fn(*mut InterpreterCallableUndefinedReceiverObject_2),
    pub delete: unsafe fn(*mut InterpreterCallableUndefinedReceiverObject_2),
}

pub static INTERPRETER_CALLABLE_UNDEFINED_RECEIVER_OBJECT_OBJECT_VTABLE: rt::Const<(
    rt::VTable<InterpreterCallableUndefinedReceiverObjectVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterpreterCallableUndefinedReceiverObjectVtable {
        destroy: InterpreterCallableUndefinedReceiverObject_2::destroy,
        delete: |p0| unsafe {
            InterpreterCallableUndefinedReceiverObject_2::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableUndefinedReceiverObjectVtable_2 {
    pub destroy: unsafe fn(*mut InterpreterCallableUndefinedReceiverObject),
    pub delete: unsafe fn(*mut InterpreterCallableUndefinedReceiverObject),
}

pub static INTERPRETER_CALLABLE_UNDEFINED_RECEIVER_OBJECT_VTABLE: rt::Const<(
    rt::VTable<InterpreterCallableUndefinedReceiverObjectVtable_2>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterpreterCallableUndefinedReceiverObjectVtable_2 {
        destroy: InterpreterCallableUndefinedReceiverObject::destroy,
        delete: |p0| unsafe {
            InterpreterCallableUndefinedReceiverObject::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

pub trait New: Sized {
    unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self;
}

impl New for InterpreterCallableUndefinedReceiver {
    #[inline(always)]
    unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self {
        InterpreterCallableUndefinedReceiver::new(isolate, function)
    }
}

impl New for InterpreterCallableUndefinedReceiverObjectHandleObjectHandle {
    #[inline(always)]
    unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self {
        InterpreterCallableUndefinedReceiverObjectHandleObjectHandle::new(isolate, function)
    }
}

impl New for InterpreterCallableUndefinedReceiverObjectHandle {
    #[inline(always)]
    unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self {
        InterpreterCallableUndefinedReceiverObjectHandle::new(isolate, function)
    }
}

impl New for InterpreterCallableUndefinedReceiverObjectHandleObject {
    #[inline(always)]
    unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self {
        InterpreterCallableUndefinedReceiverObjectHandleObject::new(isolate, function)
    }
}

impl New for InterpreterCallableUndefinedReceiverObject_2 {
    #[inline(always)]
    unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self {
        InterpreterCallableUndefinedReceiverObject_2::new(isolate, function)
    }
}

impl New for InterpreterCallableUndefinedReceiverObject {
    #[inline(always)]
    unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self {
        InterpreterCallableUndefinedReceiverObject::new(isolate, function)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableWithReceiver {
    pub base: InterpreterCallable,
}

impl InterpreterCallableWithReceiver {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterCallable::destroy(this as *mut InterpreterCallable); }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self {
        let mut this = Self { base: InterpreterCallable::new(isolate, function) };
        this.base.vptr = &raw const INTERPRETER_CALLABLE_WITH_RECEIVER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, receiver: DirectHandle<Object>) -> MaybeHandle<Object> {
        call_interpreter_with_receiver(
            (*this).base.isolate,
            DirectHandle::<JSFunction>::from_handle((*this).base.function),
            receiver,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableWithReceiverObject {
    pub base: InterpreterCallableObjectHandleObjectHandleObject,
}

impl InterpreterCallableWithReceiverObject {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InterpreterCallableObjectHandleObjectHandleObject::destroy(
            this as *mut InterpreterCallableObjectHandleObjectHandleObject,
        );
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self {
        let mut this = Self { base: InterpreterCallableObjectHandleObjectHandleObject::new(isolate, function) };
        this.base.vptr = &raw const INTERPRETER_CALLABLE_WITH_RECEIVER_OBJECT_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn call(
        this: *mut Self,
        receiver: DirectHandle<Object>,
        args: Handle<Object>,
        args_3: Handle<Object>,
        args_4: Handle<Object>,
        args_5: Handle<Object>,
        args_6: Handle<Object>,
        args_7: Handle<Object>,
        args_8: Handle<Object>,
    ) -> MaybeHandle<Object> {
        call_interpreter_with_receiver_object_handle_object(
            (*this).base.isolate,
            DirectHandle::<JSFunction>::from_handle((*this).base.function),
            receiver,
            args,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableWithReceiverVtable {
    pub destroy: unsafe fn(*mut InterpreterCallableWithReceiver),
    pub delete: unsafe fn(*mut InterpreterCallableWithReceiver),
}

pub static INTERPRETER_CALLABLE_WITH_RECEIVER_VTABLE: rt::Const<(rt::VTable<InterpreterCallableWithReceiverVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InterpreterCallableWithReceiverVtable {
            destroy: InterpreterCallableWithReceiver::destroy,
            delete: |p0| unsafe {
                InterpreterCallableWithReceiver::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableWithReceiverObjectVtable {
    pub destroy: unsafe fn(*mut InterpreterCallableWithReceiverObject),
    pub delete: unsafe fn(*mut InterpreterCallableWithReceiverObject),
}

pub static INTERPRETER_CALLABLE_WITH_RECEIVER_OBJECT_VTABLE: rt::Const<(
    rt::VTable<InterpreterCallableWithReceiverObjectVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterpreterCallableWithReceiverObjectVtable {
        destroy: InterpreterCallableWithReceiverObject::destroy,
        delete: |p0| unsafe {
            InterpreterCallableWithReceiverObject::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

pub trait New_2: Sized {
    unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self;
}

impl New_2 for InterpreterCallableWithReceiver {
    #[inline(always)]
    unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self {
        InterpreterCallableWithReceiver::new(isolate, function)
    }
}

impl New_2 for InterpreterCallableWithReceiverObject {
    #[inline(always)]
    unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self {
        InterpreterCallableWithReceiverObject::new(isolate, function)
    }
}

#[inline]
pub unsafe fn compile_run(source: *const i8) -> Local<Value> {
    let isolate = v8_isolate::Isolate::get_current();
    let context = v8_isolate::Isolate::get_current_context(isolate);
    let script = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
        context,
        MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(isolate, source, NewStringType::Normal, -1)),
        std::ptr::null_mut::<ScriptOrigin>(),
    ));
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(Local::<Script>::arrow(&raw const script), context))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTester {
    pub vptr: *const rt::Table,
    pub isolate: *mut Isolate,
    pub source: *const i8,
    pub bytecode: MaybeHandle<BytecodeArray>,
    pub feedback_metadata: MaybeHandle<FeedbackMetadata>,
}

impl InterpreterTester {
    #[inline]
    pub unsafe fn get_callable<T: Copy, const N: i32>(ret: *mut T, this: *mut Self)
    where
        T: New,
    {
        *ret = <T as New>::new((*this).isolate, Self::get_bytecode_function::<N>(this));
    }

    #[inline]
    pub unsafe fn get_callable_with_receiver<T: Copy, const N: i32>(ret: *mut T, this: *mut Self)
    where
        T: New_2,
    {
        *ret = <T as New_2>::new((*this).isolate, Self::get_bytecode_function::<N>(this));
    }

    #[inline]
    pub unsafe fn get_bytecode_function<const N: i32>(this: *mut Self) -> Handle<JSFunction> {
        let isolate = (*this).isolate as *mut v8_isolate::Isolate;
        let function: Handle<JSFunction>;
        let mut is_compiled_scope: IsCompiledScope;
        if !(*this).source.is_null() {
            compile_run((*this).source);
            let context = v8_isolate::Isolate::get_current_context(isolate);
            let api_function =
                Local::<Function>::cast(MaybeLocal::<Value>::to_local_checked(&mut v8_object::Object::get(
                    Local::<v8_object::Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
                    context,
                    Local::<Value>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                        isolate,
                        FUNCTION_NAME.p() as *const i8,
                        NewStringType::Normal,
                        -1,
                    ))),
                )));
            function = cast::<Handle<JSReceiver>, Handle<JSFunction>, JSFunction, JSReceiver>(
                Utils::open_handle_function(Local::<Function>::deref(&raw const api_function)),
            );
            is_compiled_scope = SharedFunctionInfo::is_compiled_scope_isolate(
                JSFunction::shared(function.arrow().arrow()).arrow(),
                (*this).isolate,
            );
        } else {
            let arg_count: i32 = N;
            let mut source = rt::room!(basic_string<i8>);
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                add_str_move(t_2.p(), c"(function ".as_ptr(), {
                    Self::function_name(t.p());
                    t.live()
                });
                add_move_str(&raw mut source, t_2.live(), c"(".as_ptr());
            }
            let _source = rt::guard(&raw mut source);
            for i in 0..arg_count {
                <basic_string<i8>>::add_assign_2(&raw mut source, if i == 0 { c"a".as_ptr() } else { c", a".as_ptr() });
            }
            <basic_string<i8>>::add_assign_2(&raw mut source, c"){})".as_ptr());
            function = cast::<Handle<JSReceiver>, Handle<JSFunction>, JSFunction, JSReceiver>(
                Utils::open_handle_function(Local::<Function>::deref(&Local::<Function>::cast(compile_run(
                    <basic_string<i8>>::c_str(&raw const source),
                )))),
            );
            JSFunction::update_code(
                function.arrow().arrow(),
                (*this).isolate,
                Builtins::code_handle(Isolate::builtins((*this).isolate), builtin::InterpreterEntryTrampoline).deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            is_compiled_scope = SharedFunctionInfo::is_compiled_scope_isolate(
                JSFunction::shared(function.arrow().arrow()).arrow(),
                (*this).isolate,
            );
        }
        if !(*this).bytecode.base.is_null() {
            SharedFunctionInfo::overwrite_bytecode_array(
                JSFunction::shared(function.arrow().arrow()).arrow(),
                (*this).bytecode.to_handle_checked().deref(),
            );
            is_compiled_scope = SharedFunctionInfo::is_compiled_scope_isolate(
                JSFunction::shared(function.arrow().arrow()).arrow(),
                (*this).isolate,
            );
        }
        if Self::has_feedback_metadata(this) {
            JSFunction::set_raw_feedback_cell(
                function.arrow().arrow(),
                FactoryBase::<Factory>::many_closures_cell::<Isolate>(
                    Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>
                )
                .deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            // Set the raw feedback metadata to circumvent checks that we are not
            // overwriting existing metadata.
            SharedFunctionInfo::set_raw_outer_scope_info_or_feedback_metadata(
                JSFunction::shared(function.arrow().arrow()).arrow(),
                <TaggedUnion<UnionFeedbackMetadata>>::from_tagged::<FeedbackMetadata>(
                    (*this).feedback_metadata.to_handle_checked().deref(),
                ),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            JSFunction::ensure_feedback_vector(
                (*this).isolate,
                DirectHandle::<JSFunction>::from_handle(function),
                &raw mut is_compiled_scope,
            );
        }
        function
    }

    #[inline]
    pub unsafe fn has_feedback_metadata(this: *mut Self) -> bool { !(*this).feedback_metadata.base.is_null() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTesterVtable {
    pub destroy: unsafe fn(*mut InterpreterTester),
    pub delete: unsafe fn(*mut InterpreterTester),
}

impl rt::Destroy for InterpreterTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut InterpreterTester) { InterpreterTester::destroy(this) }
}

pub static INTERPRETER_TESTER_VTABLE: rt::Const<(rt::VTable<InterpreterTesterVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InterpreterTesterVtable {
            destroy: InterpreterTester::destroy,
            delete: |p0| unsafe {
                InterpreterTester::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

pub unsafe fn call_interpreter(isolate: *mut Isolate, function: DirectHandle<JSFunction>) -> MaybeDirectHandle<Object> {
    MaybeDirectHandle::from_maybe_handle(Execution::call(
        isolate,
        DirectHandle::<Object>::from_direct_handle_js_function(function),
        DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        ConstVector::<DirectHandle<Object>>::new(),
    ))
}

impl InterpreterTester {
    pub unsafe fn construct_with_bytecode_and_source(
        this: *mut Self,
        isolate: *mut Isolate,
        source: *const i8,
        bytecode: MaybeHandle<BytecodeArray>,
        feedback_metadata: MaybeHandle<FeedbackMetadata>,
        filter: *const i8,
    ) {
        (*this).vptr = &raw const INTERPRETER_TESTER_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate = isolate;
        (*this).source = source;
        (*this).bytecode = bytecode;
        (*this).feedback_metadata = feedback_metadata;
    }

    pub unsafe fn construct_with_bytecode(
        this: *mut Self,
        isolate: *mut Isolate,
        bytecode: Handle<BytecodeArray>,
        feedback_metadata: MaybeHandle<FeedbackMetadata>,
        filter: *const i8,
    ) {
        Self::construct_with_bytecode_and_source(
            this,
            isolate,
            std::ptr::null::<i8>(),
            MaybeHandle::<BytecodeArray>::from_handle::<BytecodeArray>(bytecode),
            feedback_metadata,
            filter,
        );
    }

    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, source: *const i8, filter: *const i8) {
        Self::construct_with_bytecode_and_source(
            this,
            isolate,
            source,
            MaybeHandle::<BytecodeArray>::new(),
            MaybeHandle::<FeedbackMetadata>::new(),
            filter,
        );
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = &raw const INTERPRETER_TESTER_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn check_throws_return_message(this: *mut Self) -> Local<Message> {
        rt::object!(try_catch = TryCatch::construct((*this).isolate as *mut v8_isolate::Isolate));
        let mut callable = rt::room!(InterpreterCallableUndefinedReceiver);
        Self::get_callable::<InterpreterCallableUndefinedReceiver, 0>(&raw mut callable, this);
        let no_result = MaybeDirectHandle::<Object>::from_maybe_handle(InterpreterCallableUndefinedReceiver::call(
            &raw mut callable,
        ));
        check!(Isolate::has_exception((*this).isolate), c"isolate_->has_exception()");
        check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
        check!(no_result.is_null(), c"no_result.is_null()");
        check!(!TryCatch::message(try_catch).base.base.is_empty(), c"!try_catch.Message().IsEmpty()");
        TryCatch::message(try_catch)
    }

    pub unsafe fn new_object(script: *const i8) -> Handle<UnionHeapNumberBigInt> {
        cast::<Handle<Object>, Handle<UnionHeapNumberBigInt>, UnionHeapNumberBigInt, Object>(Utils::open_handle_data(
            Local::<Value>::deref(&compile_run(script)) as *const Data,
        ))
    }

    pub unsafe fn get_name(isolate: *mut Isolate, name: *const i8) -> DirectHandle<string::String> {
        let result =
            DirectHandle::<string::String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                name,
                AllocationType::Young,
            ));
        DirectHandle::from_direct_handle_internalized_string(StringTable::lookup_string(
            Isolate::string_table(isolate),
            isolate,
            result,
        ))
    }

    pub unsafe fn source_for_body(ret: *mut basic_string<i8>, body: *const i8) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            add_move_move(
                t_5.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            add_str_move(t_3.p(), c"function ".as_ptr(), {
                                Self::function_name(t.p());
                                t.live()
                            });
                            t_3.live()
                        },
                        c"() {\n".as_ptr(),
                    );
                    t_2.live()
                },
                {
                    <basic_string<i8>>::construct_with_s(t_4.p(), body, rt::zeroed!(allocator<i8>));
                    t_4.live()
                },
            );
            add_move_str(ret, t_5.live(), c"\n}".as_ptr());
        }
    }

    pub unsafe fn function_name(ret: *mut basic_string<i8>) {
        <basic_string<i8>>::construct_with_s(ret, FUNCTION_NAME.p() as *const i8, rt::zeroed!(allocator<i8>));
    }
}

pub static FUNCTION_NAME: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"f"));

impl InterpreterTester {
    pub unsafe fn get_embedded_feedback_binary_operation_feedback(
        this: *mut Self,
        token: TokenValue,
        bytecode_offset: usize,
        feedback_value_offset: i32,
    ) -> BinaryOperationFeedbackType {
        let bytecode_array = (*this).bytecode.to_handle_checked();
        let feedback_index = BytecodeArray::get(
            bytecode_array.arrow().arrow(),
            (bytecode_offset as i32).wrapping_add(feedback_value_offset),
        );
        BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::type_index(feedback_index))
    }

    pub unsafe fn get_embedded_feedback_compare_operation_feedback(
        this: *mut Self,
        token: TokenValue,
        bytecode_offset: usize,
        feedback_value_offset: i32,
    ) -> CompareOperationFeedbackType {
        let bytecode_array = (*this).bytecode.to_handle_checked();
        let feedback_index = BytecodeArray::get(
            bytecode_array.arrow().arrow(),
            (bytecode_offset as i32).wrapping_add(feedback_value_offset),
        );
        CompareOperationFeedback::decode_type_index(CompareOperationFeedbackTypeIndex::type_index(feedback_index))
    }
}
