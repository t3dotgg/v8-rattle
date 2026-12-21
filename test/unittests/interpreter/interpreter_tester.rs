// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/interpreter-tester.cc, test/unittests/interpreter/interpreter-tester.h

use std::ptr;
use crate::builtin_definitions::builtin;
use crate::include::v8_isolate;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_function::Function;
use crate::include::v8_local_handle::Local;
use crate::include::v8_message::Message;
use crate::include::v8_primitive::{NewStringType, String};
use crate::include::v8_script::Script;
use crate::include::v8_value::Value;
use crate::lib::memory::allocator;
use crate::lib::string::{add_str, add_string, add_string_string, string};
use crate::src::api::api::Utils;
use crate::src::base::logging::check;
use crate::src::base::vector::Vector;
use crate::src::common::globals::{
    AllocationType, BinaryOperationFeedback, BinaryOperationFeedbackType, BinaryOperationFeedbackTypeIndex,
    CompareOperationFeedback, CompareOperationFeedbackType, CompareOperationFeedbackTypeIndex,
};
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::cast;
use crate::src::objects::feedback_vector::FeedbackMetadata;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::shared_function_info::IsCompiledScope;
use crate::src::objects::tagged::TaggedUnion;
use crate::src::objects::union::JSAny;
use crate::src::parsing::token::TokenValue;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn call_interpreter_with_receiver(
    isolate: Ptr<Isolate>,
    function: DirectHandle<JSFunction>,
    receiver: DirectHandle<Object, Handle<Object>>,
) -> MaybeHandle<Object> {
    // Pad the array with an empty handle to ensure that argv size is at least 1.
    // It avoids MSVC error C2466.
    let mut arguments: [DirectHandle<Object, Handle<Object>>; 1] = [DirectHandle::<Object, Handle<Object>>::new()];
    Execution::call(
        isolate,
        DirectHandle::from_direct_handle_js_function(function),
        receiver,
        Vector::with_data(arguments.p().cast(), 0),
    )
}

pub unsafe fn call_interpreter_with_receiver_with_7_args(
    isolate: Ptr<Isolate>,
    function: DirectHandle<JSFunction>,
    receiver: DirectHandle<Object, Handle<Object>>,
    args: Handle<Object>,
    args_2: Handle<Object>,
    args_3: Handle<Object>,
    args_4: Handle<Object>,
    args_5: Handle<Object>,
    args_6: Handle<Object>,
    args_7: Handle<Object>,
) -> MaybeHandle<Object> {
    // Pad the array with an empty handle to ensure that argv size is at least 1.
    // It avoids MSVC error C2466.
    let mut arguments: [DirectHandle<Object, Handle<Object>>; 8] = [
        DirectHandle::<Object, Handle<Object>>::from_handle(args),
        DirectHandle::<Object, Handle<Object>>::from_handle(args_2),
        DirectHandle::<Object, Handle<Object>>::from_handle(args_3),
        DirectHandle::<Object, Handle<Object>>::from_handle(args_4),
        DirectHandle::<Object, Handle<Object>>::from_handle(args_5),
        DirectHandle::<Object, Handle<Object>>::from_handle(args_6),
        DirectHandle::<Object, Handle<Object>>::from_handle(args_7),
        DirectHandle::<Object, Handle<Object>>::new(),
    ];
    Execution::call(
        isolate,
        DirectHandle::from_direct_handle_js_function(function),
        receiver,
        Vector::with_data(arguments.p().cast(), 7),
    )
}

pub unsafe fn call_interpreter_with_receiver_with_5_args(
    isolate: Ptr<Isolate>,
    function: DirectHandle<JSFunction>,
    receiver: DirectHandle<Object, Handle<Object>>,
    args: Handle<Object>,
    args_2: Handle<Object>,
    args_3: Handle<Object>,
    args_4: Handle<Object>,
    args_5: Handle<Object>,
) -> MaybeHandle<Object> {
    // Pad the array with an empty handle to ensure that argv size is at least 1.
    // It avoids MSVC error C2466.
    let mut arguments: [DirectHandle<Object, Handle<Object>>; 6] = [
        DirectHandle::<Object, Handle<Object>>::from_handle(args),
        DirectHandle::<Object, Handle<Object>>::from_handle(args_2),
        DirectHandle::<Object, Handle<Object>>::from_handle(args_3),
        DirectHandle::<Object, Handle<Object>>::from_handle(args_4),
        DirectHandle::<Object, Handle<Object>>::from_handle(args_5),
        DirectHandle::<Object, Handle<Object>>::new(),
    ];
    Execution::call(
        isolate,
        DirectHandle::from_direct_handle_js_function(function),
        receiver,
        Vector::with_data(arguments.p().cast(), 5),
    )
}

pub unsafe fn call_interpreter_with_receiver_with_4_args(
    isolate: Ptr<Isolate>,
    function: DirectHandle<JSFunction>,
    receiver: DirectHandle<Object, Handle<Object>>,
    args: Handle<Object>,
    args_2: Handle<Object>,
    args_3: Handle<Object>,
    args_4: Handle<Object>,
) -> MaybeHandle<Object> {
    // Pad the array with an empty handle to ensure that argv size is at least 1.
    // It avoids MSVC error C2466.
    let mut arguments: [DirectHandle<Object, Handle<Object>>; 5] = [
        DirectHandle::<Object, Handle<Object>>::from_handle(args),
        DirectHandle::<Object, Handle<Object>>::from_handle(args_2),
        DirectHandle::<Object, Handle<Object>>::from_handle(args_3),
        DirectHandle::<Object, Handle<Object>>::from_handle(args_4),
        DirectHandle::<Object, Handle<Object>>::new(),
    ];
    Execution::call(
        isolate,
        DirectHandle::from_direct_handle_js_function(function),
        receiver,
        Vector::with_data(arguments.p().cast(), 4),
    )
}

pub unsafe fn call_interpreter_with_receiver_with_3_args(
    isolate: Ptr<Isolate>,
    function: DirectHandle<JSFunction>,
    receiver: DirectHandle<Object, Handle<Object>>,
    args: Handle<Object>,
    args_2: Handle<Object>,
    args_3: Handle<Object>,
) -> MaybeHandle<Object> {
    // Pad the array with an empty handle to ensure that argv size is at least 1.
    // It avoids MSVC error C2466.
    let mut arguments: [DirectHandle<Object, Handle<Object>>; 4] = [
        DirectHandle::<Object, Handle<Object>>::from_handle(args),
        DirectHandle::<Object, Handle<Object>>::from_handle(args_2),
        DirectHandle::<Object, Handle<Object>>::from_handle(args_3),
        DirectHandle::<Object, Handle<Object>>::new(),
    ];
    Execution::call(
        isolate,
        DirectHandle::from_direct_handle_js_function(function),
        receiver,
        Vector::with_data(arguments.p().cast(), 3),
    )
}

pub unsafe fn call_interpreter_with_receiver_with_2_args(
    isolate: Ptr<Isolate>,
    function: DirectHandle<JSFunction>,
    receiver: DirectHandle<Object, Handle<Object>>,
    args: Handle<Object>,
    args_2: Handle<Object>,
) -> MaybeHandle<Object> {
    // Pad the array with an empty handle to ensure that argv size is at least 1.
    // It avoids MSVC error C2466.
    let mut arguments: [DirectHandle<Object, Handle<Object>>; 3] = [
        DirectHandle::<Object, Handle<Object>>::from_handle(args),
        DirectHandle::<Object, Handle<Object>>::from_handle(args_2),
        DirectHandle::<Object, Handle<Object>>::new(),
    ];
    Execution::call(
        isolate,
        DirectHandle::from_direct_handle_js_function(function),
        receiver,
        Vector::with_data(arguments.p().cast(), 2),
    )
}

pub unsafe fn call_interpreter_with_receiver_with_arg(
    isolate: Ptr<Isolate>,
    function: DirectHandle<JSFunction>,
    receiver: DirectHandle<Object, Handle<Object>>,
    args: Handle<Object>,
) -> MaybeHandle<Object> {
    // Pad the array with an empty handle to ensure that argv size is at least 1.
    // It avoids MSVC error C2466.
    let mut arguments: [DirectHandle<Object, Handle<Object>>; 2] =
        [DirectHandle::<Object, Handle<Object>>::from_handle(args), DirectHandle::<Object, Handle<Object>>::new()];
    Execution::call(
        isolate,
        DirectHandle::from_direct_handle_js_function(function),
        receiver,
        Vector::with_data(arguments.p().cast(), 1),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallable {
    pub vptr: Ptr<rt::Table>,
    pub isolate: Ptr<Isolate>,
    pub function: Handle_2<JSFunction>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableObjectHandleObjectHandleHandle {
    pub vptr: Ptr<rt::Table>,
    pub isolate: Ptr<Isolate>,
    pub function: Handle_2<JSFunction>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableObjectHandleObjectHandle {
    pub vptr: Ptr<rt::Table>,
    pub isolate: Ptr<Isolate>,
    pub function: Handle_2<JSFunction>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableObjectHandleObjectHandle_2 {
    pub vptr: Ptr<rt::Table>,
    pub isolate: Ptr<Isolate>,
    pub function: Handle_2<JSFunction>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableObjectHandleObject {
    pub vptr: Ptr<rt::Table>,
    pub isolate: Ptr<Isolate>,
    pub function: Handle_2<JSFunction>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableObjectHandle {
    pub vptr: Ptr<rt::Table>,
    pub isolate: Ptr<Isolate>,
    pub function: Handle_2<JSFunction>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableObject {
    pub vptr: Ptr<rt::Table>,
    pub isolate: Ptr<Isolate>,
    pub function: Handle_2<JSFunction>,
}

impl InterpreterCallable {
    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, function: Handle_2<JSFunction>) -> Self {
        Self { vptr: Ptr::new(rt::table!(INTERPRETER_CALLABLE_VTABLE)), isolate, function }
    }
}

impl InterpreterCallableObjectHandleObjectHandleHandle {
    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, function: Handle_2<JSFunction>) -> Self {
        Self {
            vptr: Ptr::new(rt::table!(INTERPRETER_CALLABLE_OBJECT_HANDLE_OBJECT_HANDLE_HANDLE_VTABLE)),
            isolate,
            function,
        }
    }
}

impl InterpreterCallableObjectHandleObjectHandle {
    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, function: Handle_2<JSFunction>) -> Self {
        Self {
            vptr: Ptr::new(rt::table!(INTERPRETER_CALLABLE_OBJECT_HANDLE_OBJECT_HANDLE_HANDLE_2_VTABLE)),
            isolate,
            function,
        }
    }
}

impl InterpreterCallableObjectHandleObjectHandle_2 {
    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, function: Handle_2<JSFunction>) -> Self {
        Self { vptr: Ptr::new(rt::table!(INTERPRETER_CALLABLE_OBJECT_HANDLE_OBJECT_HANDLE_VTABLE)), isolate, function }
    }
}

impl InterpreterCallableObjectHandleObject {
    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, function: Handle_2<JSFunction>) -> Self {
        Self { vptr: Ptr::new(rt::table!(INTERPRETER_CALLABLE_OBJECT_HANDLE_OBJECT_VTABLE)), isolate, function }
    }
}

impl InterpreterCallableObjectHandle {
    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, function: Handle_2<JSFunction>) -> Self {
        Self { vptr: Ptr::new(rt::table!(INTERPRETER_CALLABLE_OBJECT_HANDLE_VTABLE)), isolate, function }
    }
}

impl InterpreterCallableObject {
    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, function: Handle_2<JSFunction>) -> Self {
        Self { vptr: Ptr::new(rt::table!(INTERPRETER_CALLABLE_OBJECT_VTABLE)), isolate, function }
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
        type_info: ptr::null(),
        slots: InterpreterCallableVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableObjectHandleObjectHandleHandleVtable {
    pub destroy: unsafe fn(*mut InterpreterCallableObjectHandleObjectHandleHandle),
    pub delete: unsafe fn(*mut InterpreterCallableObjectHandleObjectHandleHandle),
}

pub static INTERPRETER_CALLABLE_OBJECT_HANDLE_OBJECT_HANDLE_HANDLE_VTABLE: rt::Const<(
    rt::VTable<InterpreterCallableObjectHandleObjectHandleHandleVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterCallableObjectHandleObjectHandleHandleVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableObjectHandleObjectHandleVtable {
    pub destroy: unsafe fn(*mut InterpreterCallableObjectHandleObjectHandle),
    pub delete: unsafe fn(*mut InterpreterCallableObjectHandleObjectHandle),
}

pub static INTERPRETER_CALLABLE_OBJECT_HANDLE_OBJECT_HANDLE_HANDLE_2_VTABLE: rt::Const<(
    rt::VTable<InterpreterCallableObjectHandleObjectHandleVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterCallableObjectHandleObjectHandleVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableObjectHandleObjectHandleVtable_2 {
    pub destroy: unsafe fn(*mut InterpreterCallableObjectHandleObjectHandle_2),
    pub delete: unsafe fn(*mut InterpreterCallableObjectHandleObjectHandle_2),
}

pub static INTERPRETER_CALLABLE_OBJECT_HANDLE_OBJECT_HANDLE_VTABLE: rt::Const<(
    rt::VTable<InterpreterCallableObjectHandleObjectHandleVtable_2>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterCallableObjectHandleObjectHandleVtable_2 {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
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
    type_info: ptr::null(),
    slots: InterpreterCallableObjectHandleObjectVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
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
        type_info: ptr::null(),
        slots: InterpreterCallableObjectHandleVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableObjectVtable {
    pub destroy: unsafe fn(*mut InterpreterCallableObject),
    pub delete: unsafe fn(*mut InterpreterCallableObject),
}

pub static INTERPRETER_CALLABLE_OBJECT_VTABLE: rt::Const<(rt::VTable<InterpreterCallableObjectVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: InterpreterCallableObjectVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableUndefinedReceiver {
    pub base: InterpreterCallable,
}

rt::derives!(InterpreterCallableUndefinedReceiver, base: InterpreterCallable);

impl InterpreterCallableUndefinedReceiver {
    #[inline]
    pub unsafe fn destroy(&self) { InterpreterCallable::destroy(self); }

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, function: Handle_2<JSFunction>) -> Self {
        let mut this = Self { base: InterpreterCallable::new(isolate, function) };
        this.vptr = Ptr::new(rt::table!(INTERPRETER_CALLABLE_UNDEFINED_RECEIVER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn call(&self) -> MaybeHandle<Object> {
        call_interpreter_with_receiver(
            self.isolate,
            DirectHandle::from_handle(self.function),
            DirectHandle::from_handle_undefined(self.isolate.factory().undefined_value()),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableUndefinedReceiverObjectHandleObjectHandle {
    pub base: InterpreterCallableObjectHandleObjectHandle,
}

rt::derives!(InterpreterCallableUndefinedReceiverObjectHandleObjectHandle, base: InterpreterCallableObjectHandleObjectHandle);

impl InterpreterCallableUndefinedReceiverObjectHandleObjectHandle {
    #[inline]
    pub unsafe fn destroy(&self) { InterpreterCallableObjectHandleObjectHandle::destroy(self); }

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, function: Handle_2<JSFunction>) -> Self {
        let mut this = Self { base: InterpreterCallableObjectHandleObjectHandle::new(isolate, function) };
        this.vptr =
            Ptr::new(rt::table!(INTERPRETER_CALLABLE_UNDEFINED_RECEIVER_OBJECT_HANDLE_OBJECT_HANDLE_HANDLE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn call(
        &self,
        args: Handle<Object>,
        args_2: Handle<Object>,
        args_3: Handle<Object>,
        args_4: Handle<Object>,
        args_5: Handle<Object>,
    ) -> MaybeHandle<Object> {
        call_interpreter_with_receiver_with_5_args(
            self.isolate,
            DirectHandle::from_handle(self.function),
            DirectHandle::from_handle_undefined(self.isolate.factory().undefined_value()),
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
pub struct InterpreterCallableUndefinedReceiverObjectHandleObjectHandle_2 {
    pub base: InterpreterCallableObjectHandleObjectHandle_2,
}

rt::derives!(InterpreterCallableUndefinedReceiverObjectHandleObjectHandle_2, base: InterpreterCallableObjectHandleObjectHandle_2);

impl InterpreterCallableUndefinedReceiverObjectHandleObjectHandle_2 {
    #[inline]
    pub unsafe fn destroy(&self) { InterpreterCallableObjectHandleObjectHandle_2::destroy(self); }

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, function: Handle_2<JSFunction>) -> Self {
        let mut this = Self { base: InterpreterCallableObjectHandleObjectHandle_2::new(isolate, function) };
        this.vptr = Ptr::new(rt::table!(INTERPRETER_CALLABLE_UNDEFINED_RECEIVER_OBJECT_HANDLE_OBJECT_HANDLE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn call(
        &self,
        args: Handle<Object>,
        args_2: Handle<Object>,
        args_3: Handle<Object>,
        args_4: Handle<Object>,
    ) -> MaybeHandle<Object> {
        call_interpreter_with_receiver_with_4_args(
            self.isolate,
            DirectHandle::from_handle(self.function),
            DirectHandle::from_handle_undefined(self.isolate.factory().undefined_value()),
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

rt::derives!(InterpreterCallableUndefinedReceiverObjectHandleObject, base: InterpreterCallableObjectHandleObject);

impl InterpreterCallableUndefinedReceiverObjectHandleObject {
    #[inline]
    pub unsafe fn destroy(&self) { InterpreterCallableObjectHandleObject::destroy(self); }

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, function: Handle_2<JSFunction>) -> Self {
        let mut this = Self { base: InterpreterCallableObjectHandleObject::new(isolate, function) };
        this.vptr = Ptr::new(rt::table!(INTERPRETER_CALLABLE_UNDEFINED_RECEIVER_OBJECT_HANDLE_OBJECT_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn call(
        &self,
        args: Handle<Object>,
        args_2: Handle<Object>,
        args_3: Handle<Object>,
    ) -> MaybeHandle<Object> {
        call_interpreter_with_receiver_with_3_args(
            self.isolate,
            DirectHandle::from_handle(self.function),
            DirectHandle::from_handle_undefined(self.isolate.factory().undefined_value()),
            args,
            args_2,
            args_3,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableUndefinedReceiverObjectHandle {
    pub base: InterpreterCallableObjectHandle,
}

rt::derives!(InterpreterCallableUndefinedReceiverObjectHandle, base: InterpreterCallableObjectHandle);

impl InterpreterCallableUndefinedReceiverObjectHandle {
    #[inline]
    pub unsafe fn destroy(&self) { InterpreterCallableObjectHandle::destroy(self); }

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, function: Handle_2<JSFunction>) -> Self {
        let mut this = Self { base: InterpreterCallableObjectHandle::new(isolate, function) };
        this.vptr = Ptr::new(rt::table!(INTERPRETER_CALLABLE_UNDEFINED_RECEIVER_OBJECT_HANDLE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn call(&self, args: Handle<Object>, args_2: Handle<Object>) -> MaybeHandle<Object> {
        call_interpreter_with_receiver_with_2_args(
            self.isolate,
            DirectHandle::from_handle(self.function),
            DirectHandle::from_handle_undefined(self.isolate.factory().undefined_value()),
            args,
            args_2,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableUndefinedReceiverObject {
    pub base: InterpreterCallableObject,
}

rt::derives!(InterpreterCallableUndefinedReceiverObject, base: InterpreterCallableObject);

impl InterpreterCallableUndefinedReceiverObject {
    #[inline]
    pub unsafe fn destroy(&self) { InterpreterCallableObject::destroy(self); }

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, function: Handle_2<JSFunction>) -> Self {
        let mut this = Self { base: InterpreterCallableObject::new(isolate, function) };
        this.vptr = Ptr::new(rt::table!(INTERPRETER_CALLABLE_UNDEFINED_RECEIVER_OBJECT_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn call(&self, args: Handle<Object>) -> MaybeHandle<Object> {
        call_interpreter_with_receiver_with_arg(
            self.isolate,
            DirectHandle::from_handle(self.function),
            DirectHandle::from_handle_undefined(self.isolate.factory().undefined_value()),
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
        InterpreterCallableUndefinedReceiver::destroy(&*this)
    }
}

pub static INTERPRETER_CALLABLE_UNDEFINED_RECEIVER_VTABLE: rt::Const<(
    rt::VTable<InterpreterCallableUndefinedReceiverVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterCallableUndefinedReceiverVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableUndefinedReceiverObjectHandleObjectHandleVtable {
    pub destroy: unsafe fn(*mut InterpreterCallableUndefinedReceiverObjectHandleObjectHandle),
    pub delete: unsafe fn(*mut InterpreterCallableUndefinedReceiverObjectHandleObjectHandle),
}

pub static INTERPRETER_CALLABLE_UNDEFINED_RECEIVER_OBJECT_HANDLE_OBJECT_HANDLE_HANDLE_VTABLE: rt::Const<(
    rt::VTable<InterpreterCallableUndefinedReceiverObjectHandleObjectHandleVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterCallableUndefinedReceiverObjectHandleObjectHandleVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableUndefinedReceiverObjectHandleObjectHandleVtable_2 {
    pub destroy: unsafe fn(*mut InterpreterCallableUndefinedReceiverObjectHandleObjectHandle_2),
    pub delete: unsafe fn(*mut InterpreterCallableUndefinedReceiverObjectHandleObjectHandle_2),
}

pub static INTERPRETER_CALLABLE_UNDEFINED_RECEIVER_OBJECT_HANDLE_OBJECT_HANDLE_VTABLE: rt::Const<(
    rt::VTable<InterpreterCallableUndefinedReceiverObjectHandleObjectHandleVtable_2>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterCallableUndefinedReceiverObjectHandleObjectHandleVtable_2 {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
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
    type_info: ptr::null(),
    slots: InterpreterCallableUndefinedReceiverObjectHandleObjectVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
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
    type_info: ptr::null(),
    slots: InterpreterCallableUndefinedReceiverObjectHandleVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableUndefinedReceiverObjectVtable {
    pub destroy: unsafe fn(*mut InterpreterCallableUndefinedReceiverObject),
    pub delete: unsafe fn(*mut InterpreterCallableUndefinedReceiverObject),
}

pub static INTERPRETER_CALLABLE_UNDEFINED_RECEIVER_OBJECT_VTABLE: rt::Const<(
    rt::VTable<InterpreterCallableUndefinedReceiverObjectVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterCallableUndefinedReceiverObjectVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

rt::forward!(InterpreterCallableUndefinedReceiver as New: new(isolate: Ptr<Isolate>, function: Handle_2<JSFunction>) -> Self = Self::new);
rt::forward!(InterpreterCallableUndefinedReceiverObjectHandleObjectHandle as New: new(isolate: Ptr<Isolate>, function: Handle_2<JSFunction>) -> Self = Self::new);
rt::forward!(InterpreterCallableUndefinedReceiverObjectHandleObjectHandle_2 as New: new(isolate: Ptr<Isolate>, function: Handle_2<JSFunction>) -> Self = Self::new);
rt::forward!(InterpreterCallableUndefinedReceiverObjectHandleObject as New: new(isolate: Ptr<Isolate>, function: Handle_2<JSFunction>) -> Self = Self::new);
rt::forward!(InterpreterCallableUndefinedReceiverObjectHandle as New: new(isolate: Ptr<Isolate>, function: Handle_2<JSFunction>) -> Self = Self::new);
rt::forward!(InterpreterCallableUndefinedReceiverObject as New: new(isolate: Ptr<Isolate>, function: Handle_2<JSFunction>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableWithReceiver {
    pub base: InterpreterCallable,
}

rt::derives!(InterpreterCallableWithReceiver, base: InterpreterCallable);

impl InterpreterCallableWithReceiver {
    #[inline]
    pub unsafe fn destroy(&self) { InterpreterCallable::destroy(self); }

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, function: Handle_2<JSFunction>) -> Self {
        let mut this = Self { base: InterpreterCallable::new(isolate, function) };
        this.vptr = Ptr::new(rt::table!(INTERPRETER_CALLABLE_WITH_RECEIVER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn call(&self, receiver: DirectHandle<Object, Handle<Object>>) -> MaybeHandle<Object> {
        call_interpreter_with_receiver(self.isolate, DirectHandle::from_handle(self.function), receiver)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCallableWithReceiverObject {
    pub base: InterpreterCallableObjectHandleObjectHandleHandle,
}

rt::derives!(InterpreterCallableWithReceiverObject, base: InterpreterCallableObjectHandleObjectHandleHandle);

impl InterpreterCallableWithReceiverObject {
    #[inline]
    pub unsafe fn destroy(&self) { InterpreterCallableObjectHandleObjectHandleHandle::destroy(self); }

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, function: Handle_2<JSFunction>) -> Self {
        let mut this = Self { base: InterpreterCallableObjectHandleObjectHandleHandle::new(isolate, function) };
        this.vptr = Ptr::new(rt::table!(INTERPRETER_CALLABLE_WITH_RECEIVER_OBJECT_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn call(
        &self,
        receiver: DirectHandle<Object, Handle<Object>>,
        args: Handle<Object>,
        args_2: Handle<Object>,
        args_3: Handle<Object>,
        args_4: Handle<Object>,
        args_5: Handle<Object>,
        args_6: Handle<Object>,
        args_7: Handle<Object>,
    ) -> MaybeHandle<Object> {
        call_interpreter_with_receiver_with_7_args(
            self.isolate,
            DirectHandle::from_handle(self.function),
            receiver,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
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
        type_info: ptr::null(),
        slots: InterpreterCallableWithReceiverVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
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
    type_info: ptr::null(),
    slots: InterpreterCallableWithReceiverObjectVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

rt::forward!(InterpreterCallableWithReceiver as New_2: new(isolate: Ptr<Isolate>, function: Handle_2<JSFunction>) -> Self = Self::new);
rt::forward!(InterpreterCallableWithReceiverObject as New_2: new(isolate: Ptr<Isolate>, function: Handle_2<JSFunction>) -> Self = Self::new);

#[inline]
pub unsafe fn compile_run(source: Ptr<i8>) -> Local<Value> {
    let isolate = v8_isolate::Isolate::get_current();
    let context = isolate.get_current_context();
    let script = Ptr::to(&mut Script::compile(
        context,
        Ptr::to(&mut String::new_from_utf8(isolate, source, NewStringType::Normal, -1)).to_local_checked(),
        Ptr::null(),
    ))
    .to_local_checked();
    Ptr::to(&mut script.run(context)).to_local_checked()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTester {
    pub vptr: Ptr<rt::Table>,
    pub isolate: Ptr<Isolate>,
    pub source: Ptr<i8>,
    pub bytecode: MaybeHandle<BytecodeArray>,
    pub feedback_metadata: MaybeHandle<FeedbackMetadata>,
}

impl InterpreterTester {
    #[inline]
    pub unsafe fn get_callable<T: Copy, const N: i32>(&self, ret: Ptr<T>)
    where
        T: New,
    {
        *ret.m() = <T as New>::new(self.isolate, self.get_bytecode_function::<N>());
    }

    #[inline]
    pub unsafe fn get_callable_with_receiver<T: Copy, const N: i32>(&self, ret: Ptr<T>)
    where
        T: New_2,
    {
        *ret.m() = <T as New_2>::new(self.isolate, self.get_bytecode_function::<N>());
    }

    #[inline]
    pub unsafe fn get_bytecode_function<const N: i32>(&self) -> Handle_2<JSFunction> {
        let isolate = self.isolate.cast::<v8_isolate::Isolate>();
        let function: Handle_2<JSFunction>;
        let mut is_compiled_scope: IsCompiledScope;
        if !self.source.is_null() {
            compile_run(self.source);
            let context = isolate.get_current_context();
            let api_function = Local::<Function>::cast(
                Ptr::to(
                    &mut context.global().get(
                        context,
                        Local::from_local(
                            Ptr::to(&mut String::new_from_utf8(
                                isolate,
                                FUNCTION_NAME.p().cast(),
                                NewStringType::Normal,
                                -1,
                            ))
                            .to_local_checked(),
                        ),
                    ),
                )
                .to_local_checked(),
            );
            function = cast::<JSFunction, JSReceiver, _, Handle_2<JSFunction>>(Utils::open_handle_function(
                api_function.deref(),
            ));
            is_compiled_scope = function.shared().is_compiled_scope_isolate(self.isolate);
        } else {
            let arg_count: i32 = N;
            let mut source = rt::room!(string);
            {
                rt::object!(string, t = Self::function_name());
                rt::object!(string, t_2 = add_str(c"(function ".p(), t));
                add_string(source.p(), t_2, c"(".p());
            }
            let _source = rt::guard(source.p());
            for i in 0..arg_count {
                source.add_assign_2(if i == 0 { c"a".p() } else { c", a".p() });
            }
            source.add_assign_2(c"){})".p());
            function = cast::<JSFunction, JSReceiver, _, Handle_2<JSFunction>>(Utils::open_handle_function(
                Local::<Function>::cast(compile_run(source.c_str())).deref(),
            ));
            function.update_code(
                self.isolate,
                self.isolate.builtins().code_handle(builtin::InterpreterEntryTrampoline).deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            is_compiled_scope = function.shared().is_compiled_scope_isolate(self.isolate);
        }
        if !self.bytecode.is_null() {
            function.shared().overwrite_bytecode_array(self.bytecode.to_handle_checked().deref());
            is_compiled_scope = function.shared().is_compiled_scope_isolate(self.isolate);
        }
        if self.has_feedback_metadata() {
            function.set_raw_feedback_cell(
                self.isolate.factory().many_closures_cell().deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            // Set the raw feedback metadata to circumvent checks that we are not
            // overwriting existing metadata.
            function.shared().set_raw_outer_scope_info_or_feedback_metadata(
                TaggedUnion::from_tagged(self.feedback_metadata.to_handle_checked().deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            JSFunction::ensure_feedback_vector(
                self.isolate,
                DirectHandle::from_handle(function),
                is_compiled_scope.p(),
            );
        }
        function
    }

    #[inline]
    pub unsafe fn has_feedback_metadata(&self) -> bool { !self.feedback_metadata.is_null() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterTesterVtable {
    pub destroy: unsafe fn(*mut InterpreterTester),
    pub delete: unsafe fn(*mut InterpreterTester),
}

impl rt::Destroy for InterpreterTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut InterpreterTester) { InterpreterTester::destroy(&*this) }
}

pub static INTERPRETER_TESTER_VTABLE: rt::Const<(rt::VTable<InterpreterTesterVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: InterpreterTesterVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

pub trait New: Sized {
    unsafe fn new(isolate: Ptr<Isolate>, function: Handle_2<JSFunction>) -> Self;
}

pub trait New_2: Sized {
    unsafe fn new(isolate: Ptr<Isolate>, function: Handle_2<JSFunction>) -> Self;
}

pub unsafe fn call_interpreter(isolate: Ptr<Isolate>, function: DirectHandle<JSFunction>) -> MaybeDirectHandle<Object> {
    MaybeDirectHandle::from_maybe_handle(Execution::call(
        isolate,
        DirectHandle::from_direct_handle_js_function(function),
        DirectHandle::from_handle_undefined(isolate.factory().undefined_value()),
        Vector::new(),
    ))
}

impl InterpreterTester {
    pub unsafe fn construct_with_bytecode_and_source(
        &self,
        isolate: Ptr<Isolate>,
        source: Ptr<i8>,
        bytecode: MaybeHandle<BytecodeArray>,
        feedback_metadata: MaybeHandle<FeedbackMetadata>,
        filter: Ptr<i8>,
    ) {
        self.m().vptr = Ptr::new(rt::table!(INTERPRETER_TESTER_VTABLE));
        self.m().isolate = isolate;
        self.m().source = source;
        self.m().bytecode = bytecode;
        self.m().feedback_metadata = feedback_metadata;
    }

    pub unsafe fn construct_with_bytecode(
        &self,
        isolate: Ptr<Isolate>,
        bytecode: Handle_2<BytecodeArray>,
        feedback_metadata: MaybeHandle<FeedbackMetadata>,
        filter: Ptr<i8>,
    ) {
        self.construct_with_bytecode_and_source(
            isolate,
            Ptr::null(),
            MaybeHandle::from_handle(bytecode),
            feedback_metadata,
            filter,
        );
    }

    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, source: Ptr<i8>, filter: Ptr<i8>) {
        self.construct_with_bytecode_and_source(isolate, source, MaybeHandle::new(), MaybeHandle::new(), filter);
    }

    pub unsafe fn destroy(&self) { self.m().vptr = Ptr::new(rt::table!(INTERPRETER_TESTER_VTABLE)); }

    pub unsafe fn check_throws_return_message(&self) -> Local<Message> {
        rt::object!(try_catch = TryCatch::construct(self.isolate.cast()));
        rt::local!(InterpreterCallableUndefinedReceiver, mut callable = self.get_callable::<InterpreterCallableUndefinedReceiver, 0>());
        let no_result = MaybeDirectHandle::from_maybe_handle(callable.call());
        check!(self.isolate.has_exception(), c"isolate_->has_exception()");
        check!(try_catch.has_caught(), c"try_catch.HasCaught()");
        check!(no_result.is_null(), c"no_result.is_null()");
        check!(!try_catch.message().base.is_empty(), c"!try_catch.Message().IsEmpty()");
        try_catch.message()
    }

    pub unsafe fn new_object(script: Ptr<i8>) -> Handle<JSAny> {
        cast::<JSAny, Object, _, _>(Utils::open_handle_data(compile_run(script).deref().cast()))
    }

    pub unsafe fn get_name(isolate: Ptr<Isolate>, name: Ptr<i8>) -> DirectHandle<crate::src::objects::string::String> {
        let result = <DirectHandle<crate::src::objects::string::String>>::from_handle(
            isolate.factory().new_string_from_ascii_checked(name, AllocationType::Young),
        );
        DirectHandle::from_direct_handle_internalized_string(isolate.string_table().lookup_string(isolate, result))
    }

    pub unsafe fn source_for_body(ret: Ptr<string>, body: Ptr<i8>) {
        rt::object!(string, t = Self::function_name());
        rt::object!(string, t_3 = add_str(c"function ".p(), t));
        rt::object!(string, t_2 = add_string(t_3, c"() {\n".p()));
        rt::scoped!(string, t_4 = string::with_value(body, rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_5 = add_string_string(t_2, t_4.p()));
        add_string(ret, t_5, c"\n}".p());
    }

    pub unsafe fn function_name(ret: Ptr<string>) {
        *ret.m() = string::with_value(FUNCTION_NAME.p().cast(), rt::zeroed!(allocator<i8>));
    }
}

pub static FUNCTION_NAME: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"f"));

impl InterpreterTester {
    pub unsafe fn get_embedded_feedback_binary_operation_feedback(
        &self,
        token: TokenValue,
        bytecode_offset: usize,
        feedback_value_offset: i32,
    ) -> BinaryOperationFeedbackType {
        // DCHECK(Token::is_binary_op_with_embedded_feedback(token) || Token::is_unary_op_with_embedded_feedback(token));
        let bytecode_array = self.bytecode.to_handle_checked();
        let feedback_index = bytecode_array.get((bytecode_offset as i32).wrapping_add(feedback_value_offset));
        BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::from_raw(feedback_index))
    }

    pub unsafe fn get_embedded_feedback_compare_operation_feedback(
        &self,
        token: TokenValue,
        bytecode_offset: usize,
        feedback_value_offset: i32,
    ) -> CompareOperationFeedbackType {
        // DCHECK(Token::IsCompareOpWithEmbeddedFeedback(token));
        let bytecode_array = self.bytecode.to_handle_checked();
        let feedback_index = bytecode_array.get((bytecode_offset as i32).wrapping_add(feedback_value_offset));
        CompareOperationFeedback::decode_type_index(CompareOperationFeedbackTypeIndex::from_raw(feedback_index))
    }
}
