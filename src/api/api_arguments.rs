// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/api/api-arguments-inl.h, src/api/api-arguments.cc, src/api/api-arguments.h

use std::ptr;
use crate::include::v8_primitive;
use crate::include::v8_container::Array;
use crate::include::v8_exception::ExceptionContext;
use crate::include::v8_function_callback::{FunctionCallbackInfo, PropertyCallbackInfo};
use crate::include::v8_internal::Internals;
use crate::include::v8_maybe::{Maybe, just, nothing};
use crate::include::v8_object::{NONE, PropertyDescriptor};
use crate::include::v8_primitive::Integer;
use crate::include::v8_template::Intercepted;
use crate::include::v8_value::Value;
use crate::src::api::api::Utils;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::vector::Vector;
use crate::src::builtins::builtins_utils::{BuiltinArguments, New};
use crate::src::common::globals::{InterceptorResult, ShouldThrow};
use crate::src::execution::frame_constants::BuiltinExitFrameConstants;
use crate::src::execution::frames::StackFrame;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::vm_state::ExternalCallbackScope;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2, handle};
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::casting::cast;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{AccessorComponent, Object, Relocatable};
use crate::src::objects::oddball::Boolean;
use crate::src::objects::oddball_predicates::is_true;
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::union::{JSAny, JSObjectOrUndefined};
use crate::src::objects::visitors::{Root, RootVisitor};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    include::v8_internal::SMI_TAG, include::v8_internal::SMI_TAG_MASK,
    src::objects::heap_object::is_js_global_object_heap_object,
};

/// This class also serves as a side effects detection scope (JavaScript code
/// execution). It is used for ensuring correctness of the interceptor callback
/// implementations. The idea is that the interceptor callback that does not
/// intercept an operation must not produce side effects. If the callback
/// signals that it has handled the operation (by either returning a respective
/// result or by throwing an exception) then the AcceptSideEffects() method
/// must be called to "accept" the side effects that have happened during the
/// lifetime of the PropertyCallbackArguments object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyCallbackArguments {
    pub base: Relocatable,
    pub values: [usize; PropertyCallbackArguments::FULL_ARGS_LENGTH as usize],
}

rt::derives!(PropertyCallbackArguments, base: Relocatable);

impl PropertyCallbackArguments {
    pub const MANDATORY_ARGS_LENGTH: i32 = PropertyCallbackInfo::<Value>::MANDATORY_ARGS_LENGTH as i32;

    pub const FULL_ARGS_LENGTH: i32 = PropertyCallbackInfo::<Value>::FULL_ARGS_LENGTH as i32;

    pub const CALLBACK_INFO_INDEX: i32 = PropertyCallbackInfo::<Value>::CALLBACK_INFO_INDEX as i32;

    pub const RETURN_VALUE_INDEX: i32 = PropertyCallbackInfo::<Value>::RETURN_VALUE_INDEX as i32;

    pub const PROPERTY_KEY_INDEX: i32 = PropertyCallbackInfo::<Value>::PROPERTY_KEY_INDEX as i32;

    pub const VALUE_INDEX: i32 = PropertyCallbackInfo::<Value>::VALUE_INDEX as i32;

    /// TODO(ishell): cleanup this hack by embedding the PropertyCallbackInfo
    /// into PropertyCallbackArguments object.
    #[inline]
    pub unsafe fn get_property_callback_info<T: Copy>(&self) -> Ptr<PropertyCallbackInfo<T>> {
        self.values[0].p().cast()
    }

    /// Returns InterceptorInfo stored in v8::PropertyCallbackInfo<T>.
    #[inline]
    pub unsafe fn get_interceptor_info<T: Copy>(info: Ptr<PropertyCallbackInfo<T>>) -> DirectHandle<InterceptorInfo> {
        cast::<InterceptorInfo, Object, _, _>(DirectHandle::<Object, Handle<Object>>::from_slot(
            info.args.p().cast::<usize>().offset(Self::CALLBACK_INFO_INDEX as isize),
        ))
    }

    /// Returns whether given v8::PropertyCallbackInfo<T> object is named/indexed.
    #[inline]
    pub unsafe fn is_named_with_info<T: Copy, const N: u32>(info: Ptr<PropertyCallbackInfo<T>>) -> bool {
        info.is_named::<N>()
    }

    /// Returns property name stored in v8::PropertyCallbackInfo<T> (for named
    /// accessors/interceptors).
    #[inline]
    // DCHECK(info.is_named());
    pub unsafe fn get_property_name<T: Copy>(info: Ptr<PropertyCallbackInfo<T>>) -> DirectHandle<Name> {
        cast::<Name, Object, _, _>(DirectHandle::<Object, Handle<Object>>::from_slot(
            info.args[Self::PROPERTY_KEY_INDEX as usize].p(),
        ))
    }

    // Include the non-inl header before the rest of the headers.

    pub unsafe fn get_return_value<T_2: Copy, T: Copy>(&self) -> T
    where
        T: New,
    {
        // Check the ReturnValue.
        let slot = self.slot_at(Self::RETURN_VALUE_INDEX);
        // DCHECK(Is<JSAny>(*slot));
        cast::<T_2, Object, _, _>(Handle::<Object>::with_location(slot.location()))
    }

    /// Returns AccessorInfo stored in v8::PropertyCallbackInfo<T>.
    #[inline]
    pub unsafe fn get_accessor_info(info: Ptr<PropertyCallbackInfo<Value>>) -> DirectHandle<AccessorInfo> {
        cast::<AccessorInfo, Object, _, _>(DirectHandle::<Object, Handle<Object>>::from_slot(
            info.args.p().cast::<usize>().offset(Self::CALLBACK_INFO_INDEX as isize),
        ))
    }

    /// Returns property index stored in v8::PropertyCallbackInfo<T> (for indexed
    /// interceptors).
    #[inline]
    // DCHECK(!info.is_named());
    pub unsafe fn get_property_index(info: Ptr<PropertyCallbackInfo<Value>>) -> u32 {
        info.args[Self::PROPERTY_KEY_INDEX as usize] as u32
    }

    #[inline]
    pub unsafe fn slot_at(&self, index: i32) -> FullObjectSlot {
        // This allows index == FULL_ARGS_LENGTH so "one past the end" slots
        // can be retrieved for iterating purposes.
        rt::dcheck!(index as u32 <= Self::FULL_ARGS_LENGTH as u32);
        FullObjectSlot::with_ptr_ptr(self.values.p().cast::<usize>().offset(index as isize))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyCallbackArgumentsVtable {
    pub destroy: unsafe fn(*mut PropertyCallbackArguments),
    pub delete: unsafe fn(*mut PropertyCallbackArguments),
    pub iterate_instance: unsafe fn(*mut PropertyCallbackArguments, *mut RootVisitor),
    pub post_garbage_collection: unsafe fn(*mut PropertyCallbackArguments),
}

impl rt::Destroy for PropertyCallbackArguments {
    #[inline(always)]
    unsafe fn destroy(this: *mut PropertyCallbackArguments) { PropertyCallbackArguments::destroy(&*this) }
}

pub static PROPERTY_CALLBACK_ARGUMENTS_VTABLE: rt::Const<(rt::VTable<PropertyCallbackArgumentsVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PropertyCallbackArgumentsVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            iterate_instance: |p0, p1| unsafe { (*p0).iterate_instance(Ptr::new(p1)) },
            post_garbage_collection: |p0| unsafe { Ptr::new(p0 as *mut Relocatable).post_garbage_collection() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionCallbackArguments {
    pub base: Relocatable,
    /// This default size is enough for passing up to 4 JS arguments.
    pub values: SmallVector<usize, 16>,
}

rt::derives!(FunctionCallbackArguments, base: Relocatable);

impl FunctionCallbackArguments {
    /// Frame arguments block, the values are located on stack in the frame.
    pub const ARGC_INDEX: i32 = FunctionCallbackInfo::<Value>::ARGC_INDEX;

    /// Api arguments block, the values are located on stack right above PC.
    pub const ISOLATE_INDEX: i32 = FunctionCallbackInfo::<Value>::ISOLATE_INDEX;

    pub const TARGET_INDEX: i32 = FunctionCallbackInfo::<Value>::TARGET_INDEX;

    pub const FIRST_JS_ARGUMENT_INDEX: i32 = FunctionCallbackInfo::<Value>::FIRST_JS_ARGUMENT_INDEX;

    /// Unofficial way of getting target FunctionTemplateInfo from
    /// v8::FunctionCallbackInfo<T>.
    #[inline]
    pub unsafe fn get_target(info: Ptr<FunctionCallbackInfo<Value>>) -> TaggedObject {
        TaggedObject::with_usize(*info.values.p().cast::<usize>().offset(Self::TARGET_INDEX as isize))
    }

    #[inline]
    pub unsafe fn slot_at(&self, mut index: u32) -> FullObjectSlot {
        // Shift index to accommodate for unconditionally allocated "optional" part.
        index = index.wrapping_add(FunctionCallbackInfo::<Value>::OPTIONAL_ARGS_LENGTH as u32);
        // This allows index == values.size() so "one past the end" slots
        // can be retrieved for iterating purposes.
        // DCHECK_LE(index, values.size());
        // Don't use operator[] because it doesn't allow one past end index.
        FullObjectSlot::with_ptr_ptr(self.values.data().offset(index as isize))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionCallbackArgumentsVtable {
    pub destroy: unsafe fn(*mut FunctionCallbackArguments),
    pub delete: unsafe fn(*mut FunctionCallbackArguments),
    pub iterate_instance: unsafe fn(*mut FunctionCallbackArguments, *mut RootVisitor),
    pub post_garbage_collection: unsafe fn(*mut FunctionCallbackArguments),
}

impl rt::Destroy for FunctionCallbackArguments {
    #[inline(always)]
    unsafe fn destroy(this: *mut FunctionCallbackArguments) { FunctionCallbackArguments::destroy(&*this) }
}

pub static FUNCTION_CALLBACK_ARGUMENTS_VTABLE: rt::Const<(rt::VTable<FunctionCallbackArgumentsVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: FunctionCallbackArgumentsVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            iterate_instance: |p0, p1| unsafe { (*p0).iterate_instance(Ptr::new(p1)) },
            post_garbage_collection: |p0| unsafe { Ptr::new(p0 as *mut Relocatable).post_garbage_collection() },
        },
    },));

const _: () = assert!(BuiltinArguments::NUM_EXTRA_ARGS == BuiltinExitFrameConstants::NUM_EXTRA_ARGS);

const _: () =
    assert!(BuiltinArguments::NUM_EXTRA_ARGS_WITH_RECEIVER == BuiltinExitFrameConstants::NUM_EXTRA_ARGS_WITH_RECEIVER);

impl PropertyCallbackArguments {
    /// Returns true if it's an arguments object for named callback, otherwise
    /// it's one for an indexed callback.
    #[inline]
    pub unsafe fn is_named(&self) -> bool {
        let frame_type = Smi::to_int(TaggedObject::with_usize(
            self.values[PropertyCallbackInfo::<Value>::FRAME_TYPE_INDEX as usize],
        ));
        rt::dcheck!(
            frame_type == StackFrame::API_NAMED_ACCESSOR_EXIT as i32
                || frame_type == StackFrame::API_INDEXED_ACCESSOR_EXIT as i32
        );
        frame_type == StackFrame::API_NAMED_ACCESSOR_EXIT as i32
    }

    /// Set property key and a respective frame type (named vs. indexed).
    #[inline]
    pub unsafe fn set_property_key(&self, name: Tagged<Name>) {
        self.m().values[PropertyCallbackInfo::<Value>::PROPERTY_KEY_INDEX as usize] = name.ptr();
        self.m().values[PropertyCallbackInfo::<Value>::FRAME_TYPE_INDEX as usize] =
            Smi::from_int(StackFrame::API_NAMED_ACCESSOR_EXIT as i32).ptr();
    }

    #[inline]
    pub unsafe fn set_property_key_u32(&self, index: u32) {
        self.m().values[PropertyCallbackInfo::<Value>::PROPERTY_KEY_INDEX as usize] = index as usize;
        self.m().values[PropertyCallbackInfo::<Value>::FRAME_TYPE_INDEX as usize] =
            Smi::from_int(StackFrame::API_INDEXED_ACCESSOR_EXIT as i32).ptr();
    }

    #[inline]
    pub unsafe fn holder(&self) -> DirectHandle<JSObject> {
        DirectHandle::from_slot(self.slot_at(PropertyCallbackInfo::<Value>::HOLDER_INDEX as i32).location())
    }
}

impl FunctionCallbackArguments {
    /// Arguments for [[Call]] operation.
    #[inline]
    pub unsafe fn construct<ArgT: Copy>(
        &self,
        isolate: Ptr<Isolate>,
        target: Tagged<FunctionTemplateInfo>,
        receiver: TaggedObject,
        args: Vector<ArgT>,
    ) where
        Self: Initialize<ArgT>,
    {
        Relocatable::construct(self, isolate);
        self.m().vptr = Ptr::new(rt::table!(FUNCTION_CALLBACK_ARGUMENTS_VTABLE));
        self.values.construct();
        <Self as Initialize<ArgT>>::initialize(
            self,
            isolate,
            target,
            TaggedObject::from_tagged_impl(Smi::zero().base),
            receiver,
            args,
        );
    }

    /// Arguments for [[Construct]] operation.
    #[inline]
    pub unsafe fn construct_with_new_target<ArgT: Copy>(
        &self,
        isolate: Ptr<Isolate>,
        target: Tagged<FunctionTemplateInfo>,
        new_target: TaggedHeapObject,
        receiver: TaggedObject,
        args: Vector<ArgT>,
    ) where
        Self: Initialize_2<ArgT>,
    {
        Relocatable::construct(self, isolate);
        self.m().vptr = Ptr::new(rt::table!(FUNCTION_CALLBACK_ARGUMENTS_VTABLE));
        self.values.construct();
        <Self as Initialize_2<ArgT>>::initialize(
            self,
            isolate,
            target,
            TaggedObject::from_tagged_impl(new_target.base),
            receiver,
            args,
        );
    }
}

pub trait Initialize<ArgT>: Sized {
    unsafe fn initialize(
        &self,
        isolate: Ptr<Isolate>,
        target: Tagged<FunctionTemplateInfo>,
        new_target: TaggedObject,
        receiver: TaggedObject,
        args: Vector<ArgT>,
    );
}

pub trait Initialize_2<ArgT>: Sized {
    unsafe fn initialize(
        &self,
        isolate: Ptr<Isolate>,
        target: Tagged<FunctionTemplateInfo>,
        new_target: TaggedObject,
        receiver: TaggedObject,
        args: Vector<ArgT>,
    );
}

impl FunctionCallbackArguments {
    #[inline]
    pub unsafe fn initialize_no_is_construct_usize(
        &self,
        isolate: Ptr<Isolate>,
        target: Tagged<FunctionTemplateInfo>,
        new_target: TaggedObject,
        receiver: TaggedObject,
        args: Vector<usize>,
    ) {
        let argc = args.size() as u32;
        self.values.resize(
            argc.wrapping_add(FunctionCallbackInfo::<Value>::ARGS_LENGTH as u32)
                .wrapping_add(FunctionCallbackInfo::<Value>::OPTIONAL_ARGS_LENGTH as u32) as usize,
        );
        let values = self.values.data_mut().offset(FunctionCallbackInfo::<Value>::OPTIONAL_ARGS_LENGTH as isize);
        // Initialize frame part.
        *values.offset(FunctionCallbackInfo::<Value>::NEW_TARGET_INDEX as isize).m() = 0;
        *values.offset(FunctionCallbackInfo::<Value>::ARGC_INDEX as isize).m() = argc as usize;
        *values.offset(FunctionCallbackInfo::<Value>::FRAME_TYPE_INDEX as isize).m() =
            Smi::from_int(StackFrame::API_CALLBACK_EXIT as i32).ptr();
        // Initialize Api arguments part.
        *values.offset(FunctionCallbackInfo::<Value>::TARGET_INDEX as isize).m() = target.base.base.ptr();
        *values.offset(FunctionCallbackInfo::<Value>::ISOLATE_INDEX as isize).m() = isolate.raw() as usize;
        *values.offset(FunctionCallbackInfo::<Value>::RETURN_VALUE_INDEX as isize).m() =
            ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base.ptr();
        *values.offset(FunctionCallbackInfo::<Value>::CONTEXT_INDEX as isize).m() = isolate.context().base.base.ptr();
        // Make sure the Isolate slot is safe to visit by GC (Isolate pointer
        // is guaranteed to be page aligned).
        // DCHECK(HAS_SMI_TAG(values[T::ISOLATE_INDEX]));
        // Initialize JS arguments part.
        *values.offset(FunctionCallbackInfo::<Value>::RECEIVER_INDEX as isize).m() = receiver.ptr();
        for i in 0..argc {
            *values
                .offset((FunctionCallbackInfo::<Value>::FIRST_JS_ARGUMENT_INDEX as u32).wrapping_add(i) as isize)
                .m() = *args.index(i as usize);
        }
    }

    #[inline]
    pub unsafe fn initialize_no_is_construct_object(
        &self,
        isolate: Ptr<Isolate>,
        target: Tagged<FunctionTemplateInfo>,
        new_target: TaggedObject,
        receiver: TaggedObject,
        args: Vector<DirectHandle<Object, Handle<Object>>>,
    ) {
        let argc = args.size() as u32;
        self.values.resize(
            argc.wrapping_add(FunctionCallbackInfo::<Value>::ARGS_LENGTH as u32)
                .wrapping_add(FunctionCallbackInfo::<Value>::OPTIONAL_ARGS_LENGTH as u32) as usize,
        );
        let values = self.values.data_mut().offset(FunctionCallbackInfo::<Value>::OPTIONAL_ARGS_LENGTH as isize);
        // Initialize frame part.
        *values.offset(FunctionCallbackInfo::<Value>::NEW_TARGET_INDEX as isize).m() = 0;
        *values.offset(FunctionCallbackInfo::<Value>::ARGC_INDEX as isize).m() = argc as usize;
        *values.offset(FunctionCallbackInfo::<Value>::FRAME_TYPE_INDEX as isize).m() =
            Smi::from_int(StackFrame::API_CALLBACK_EXIT as i32).ptr();
        // Initialize Api arguments part.
        *values.offset(FunctionCallbackInfo::<Value>::TARGET_INDEX as isize).m() = target.base.base.ptr();
        *values.offset(FunctionCallbackInfo::<Value>::ISOLATE_INDEX as isize).m() = isolate.raw() as usize;
        *values.offset(FunctionCallbackInfo::<Value>::RETURN_VALUE_INDEX as isize).m() =
            ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base.ptr();
        *values.offset(FunctionCallbackInfo::<Value>::CONTEXT_INDEX as isize).m() = isolate.context().base.base.ptr();
        // Make sure the Isolate slot is safe to visit by GC (Isolate pointer
        // is guaranteed to be page aligned).
        // DCHECK(HAS_SMI_TAG(values[T::ISOLATE_INDEX]));
        // Initialize JS arguments part.
        *values.offset(FunctionCallbackInfo::<Value>::RECEIVER_INDEX as isize).m() = receiver.ptr();
        for i in 0..argc {
            *values
                .offset((FunctionCallbackInfo::<Value>::FIRST_JS_ARGUMENT_INDEX as u32).wrapping_add(i) as isize)
                .m() = (*args.index(i as usize)).deref_object().ptr();
        }
    }

    #[inline]
    pub unsafe fn initialize_is_construct_usize(
        &self,
        isolate: Ptr<Isolate>,
        target: Tagged<FunctionTemplateInfo>,
        new_target: TaggedObject,
        receiver: TaggedObject,
        args: Vector<usize>,
    ) {
        let argc = args.size() as u32;
        self.values.resize(
            argc.wrapping_add(FunctionCallbackInfo::<Value>::ARGS_LENGTH as u32)
                .wrapping_add(FunctionCallbackInfo::<Value>::OPTIONAL_ARGS_LENGTH as u32) as usize,
        );
        let values = self.values.data_mut().offset(FunctionCallbackInfo::<Value>::OPTIONAL_ARGS_LENGTH as isize);
        // Initialize frame part.
        *values.offset(FunctionCallbackInfo::<Value>::NEW_TARGET_INDEX as isize).m() = new_target.ptr();
        *values.offset(FunctionCallbackInfo::<Value>::ARGC_INDEX as isize).m() = argc as usize;
        *values.offset(FunctionCallbackInfo::<Value>::FRAME_TYPE_INDEX as isize).m() =
            Smi::from_int(StackFrame::API_CONSTRUCT_EXIT as i32).ptr();
        // Initialize Api arguments part.
        *values.offset(FunctionCallbackInfo::<Value>::TARGET_INDEX as isize).m() = target.base.base.ptr();
        *values.offset(FunctionCallbackInfo::<Value>::ISOLATE_INDEX as isize).m() = isolate.raw() as usize;
        *values.offset(FunctionCallbackInfo::<Value>::RETURN_VALUE_INDEX as isize).m() =
            ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base.ptr();
        *values.offset(FunctionCallbackInfo::<Value>::CONTEXT_INDEX as isize).m() = isolate.context().base.base.ptr();
        // Make sure the Isolate slot is safe to visit by GC (Isolate pointer
        // is guaranteed to be page aligned).
        // DCHECK(HAS_SMI_TAG(values[T::ISOLATE_INDEX]));
        // Initialize JS arguments part.
        *values.offset(FunctionCallbackInfo::<Value>::RECEIVER_INDEX as isize).m() = receiver.ptr();
        for i in 0..argc {
            *values
                .offset((FunctionCallbackInfo::<Value>::FIRST_JS_ARGUMENT_INDEX as u32).wrapping_add(i) as isize)
                .m() = *args.index(i as usize);
        }
    }

    #[inline]
    pub unsafe fn initialize_is_construct_object(
        &self,
        isolate: Ptr<Isolate>,
        target: Tagged<FunctionTemplateInfo>,
        new_target: TaggedObject,
        receiver: TaggedObject,
        args: Vector<DirectHandle<Object, Handle<Object>>>,
    ) {
        let argc = args.size() as u32;
        self.values.resize(
            argc.wrapping_add(FunctionCallbackInfo::<Value>::ARGS_LENGTH as u32)
                .wrapping_add(FunctionCallbackInfo::<Value>::OPTIONAL_ARGS_LENGTH as u32) as usize,
        );
        let values = self.values.data_mut().offset(FunctionCallbackInfo::<Value>::OPTIONAL_ARGS_LENGTH as isize);
        // Initialize frame part.
        *values.offset(FunctionCallbackInfo::<Value>::NEW_TARGET_INDEX as isize).m() = new_target.ptr();
        *values.offset(FunctionCallbackInfo::<Value>::ARGC_INDEX as isize).m() = argc as usize;
        *values.offset(FunctionCallbackInfo::<Value>::FRAME_TYPE_INDEX as isize).m() =
            Smi::from_int(StackFrame::API_CONSTRUCT_EXIT as i32).ptr();
        // Initialize Api arguments part.
        *values.offset(FunctionCallbackInfo::<Value>::TARGET_INDEX as isize).m() = target.base.base.ptr();
        *values.offset(FunctionCallbackInfo::<Value>::ISOLATE_INDEX as isize).m() = isolate.raw() as usize;
        *values.offset(FunctionCallbackInfo::<Value>::RETURN_VALUE_INDEX as isize).m() =
            ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base.ptr();
        *values.offset(FunctionCallbackInfo::<Value>::CONTEXT_INDEX as isize).m() = isolate.context().base.base.ptr();
        // Make sure the Isolate slot is safe to visit by GC (Isolate pointer
        // is guaranteed to be page aligned).
        // DCHECK(HAS_SMI_TAG(values[T::ISOLATE_INDEX]));
        // Initialize JS arguments part.
        *values.offset(FunctionCallbackInfo::<Value>::RECEIVER_INDEX as isize).m() = receiver.ptr();
        for i in 0..argc {
            *values
                .offset((FunctionCallbackInfo::<Value>::FIRST_JS_ARGUMENT_INDEX as u32).wrapping_add(i) as isize)
                .m() = (*args.index(i as usize)).deref_object().ptr();
        }
    }
}

rt::forward!(FunctionCallbackArguments as Initialize<usize>: initialize(&self, isolate: Ptr<Isolate>, target: Tagged<FunctionTemplateInfo>, new_target: TaggedObject, receiver: TaggedObject, args: Vector<usize>) = Self::initialize_no_is_construct_usize);
rt::forward!(FunctionCallbackArguments as Initialize<DirectHandle<Object, Handle<Object>>>: initialize(&self, isolate: Ptr<Isolate>, target: Tagged<FunctionTemplateInfo>, new_target: TaggedObject, receiver: TaggedObject, args: Vector<DirectHandle<Object, Handle<Object>>>) = Self::initialize_no_is_construct_object);
rt::forward!(FunctionCallbackArguments as Initialize_2<usize>: initialize(&self, isolate: Ptr<Isolate>, target: Tagged<FunctionTemplateInfo>, new_target: TaggedObject, receiver: TaggedObject, args: Vector<usize>) = Self::initialize_is_construct_usize);
rt::forward!(FunctionCallbackArguments as Initialize_2<DirectHandle<Object, Handle<Object>>>: initialize(&self, isolate: Ptr<Isolate>, target: Tagged<FunctionTemplateInfo>, new_target: TaggedObject, receiver: TaggedObject, args: Vector<DirectHandle<Object, Handle<Object>>>) = Self::initialize_is_construct_object);

impl FunctionCallbackArguments {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(FUNCTION_CALLBACK_ARGUMENTS_VTABLE));
        self.values.destroy();
        Relocatable::destroy(self);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Performs [[Call]] of [[Construct]] operation for a given function
    /// and new_target.
    /// Exception is supposed to be checked by the caller.
    /// It explicitly returns raw value in order to enforce the caller to create
    /// a handle if necessary.
    #[inline]
    pub unsafe fn call_or_construct(
        &self,
        isolate: Ptr<Isolate>,
        function: Tagged<FunctionTemplateInfo>,
        is_construct: bool,
    ) -> TaggedUnion<JSAny, TaggedObject> {
        let f: Option<unsafe fn(*const FunctionCallbackInfo<Value>)> =
            rt::fn_from_address(function.callback(IsolateForSandbox::from_isolate(isolate)));
        if isolate.should_check_side_effects()
            && !isolate.debug().perform_side_effect_check_for_callback(handle(function, isolate))
        {
            return TaggedUnion::new();
        }
        // v8::FunctionCallbackInfo structure might start at different positions in
        // values array depending on whether it's a construct call or not.
        let info = self.slot_at(0).location().cast::<FunctionCallbackInfo<Value>>();
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                if is_construct { ExceptionContext::Constructor } else { ExceptionContext::Operation },
                info.cast()
            )
        );
        rt::known(f)(info.raw());
        let result = self.slot_at(FunctionCallbackInfo::<Value>::RETURN_VALUE_INDEX as u32).deref();
        // DCHECK(Is<JSAny>(result));
        cast::<JSAny, Object, _, _>(result)
    }
}

impl PropertyCallbackArguments {
    /// This constructor leaves PROPERTY_KEY_INDEX, RETURN_VALUE_INDEX and
    /// CALLBACK_INFO_INDEX slots uninitialized in order to let them be
    /// initialized by the subsequent CallXXX(..) and avoid double initialization.
    /// As a consequence, there must be no GC call between this constructor and
    /// CallXXX(..). In debug mode these slots are zapped, so GC should be able
    /// to detect misuse of this object.
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, holder: Tagged<JSObject>) {
        Relocatable::construct(self, isolate);
        self.m().vptr = Ptr::new(rt::table!(PROPERTY_CALLBACK_ARGUMENTS_VTABLE));
        self.initialize(isolate, holder);
    }

    #[inline]
    pub unsafe fn construct_with_should_throw(
        &self,
        isolate: Ptr<Isolate>,
        holder: Tagged<JSObject>,
        should_throw: Maybe<ShouldThrow>,
    ) {
        Relocatable::construct(self, isolate);
        self.m().vptr = Ptr::new(rt::table!(PROPERTY_CALLBACK_ARGUMENTS_VTABLE));
        self.initialize(isolate, holder);
        let mut value = Internals::INFER_SHOULD_THROW_MODE;
        if should_throw.is_just() {
            value = should_throw.from_just() as i32;
        }
        self.slot_at(PropertyCallbackInfo::<Value>::SHOULD_THROW_ON_ERROR_INDEX as i32)
            .store(TaggedObject::from_tagged_impl(Smi::from_int(value).base));
    }

    #[inline]
    pub unsafe fn initialize(&self, isolate: Ptr<Isolate>, holder: Tagged<JSObject>) {
        self.m().values[PropertyCallbackInfo::<Value>::ISOLATE_INDEX as usize] = isolate.raw() as usize;
        self.m().values[PropertyCallbackInfo::<Value>::HOLDER_INDEX as usize] = holder.base.base.ptr();
        rt::dcheck!(!is_js_global_object_heap_object(holder.base));
        // Make sure the Isolate slot is safe to visit by GC (Isolate pointer
        // is guaranteed to be page aligned).
        rt::dcheck!(
            (self.values[PropertyCallbackInfo::<Value>::ISOLATE_INDEX as usize] as u32 as isize & SMI_TAG_MASK)
                == SMI_TAG as isize
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { Relocatable::destroy(self); }

    /// Converts the result of Setter/Definer/Deleter interceptor callback to
    /// Maybe<InterceptorResult>.
    /// Currently, in certain scenarios the actual boolean result returned by
    /// the Setter/Definer operation is ignored and thus we don't need to process
    /// the actual return value.
    #[inline]
    pub unsafe fn get_boolean_return_value(
        &self,
        isolate: Ptr<Isolate>,
        intercepted: Intercepted,
        callback_kind_for_error_message: Ptr<i8>,
        ignore_return_value: bool,
    ) -> Maybe<InterceptorResult> {
        if isolate.has_exception() {
            // TODO(ishell, 328490288): fix Node.js which has Setter/Definer
            // interceptor callbacks not returning v8::Intercepted::Yes on exceptions.
            return nothing::<InterceptorResult>();
        }
        if matches!(intercepted, Intercepted::No) {
            // Not intercepted, there must be no side effects including exceptions.
            rt::dcheck!(!isolate.has_exception());
            return just(InterceptorResult::NotIntercepted);
        }
        rt::dcheck!(matches!(intercepted, Intercepted::Yes));
        if ignore_return_value {
            return just(InterceptorResult::True);
        }
        let result = is_true(self.get_return_value::<Boolean, Handle_2<Boolean>>().deref().base);
        just::<InterceptorResult>(if result { InterceptorResult::True } else { InterceptorResult::False })
    }

    // -------------------------------------------------------------------------
    // Named Interceptor callbacks.

    /// Returns JSArray-like object with property names or undefined.
    #[inline]
    // DCHECK(!is_setter_definer_deleter);
    // DCHECK(interceptor->is_named());
    pub unsafe fn call_named_enumerator(
        &self,
        isolate: Ptr<Isolate>,
        interceptor: DirectHandle<InterceptorInfo>,
    ) -> DirectHandle<JSObjectOrUndefined, Handle<JSObjectOrUndefined>> {
        self.call_property_enumerator(isolate, interceptor)
    }

    // -------------------------------------------------------------------------
    // Named Interceptor Callbacks

    #[cfg(not(feature = "libv8.so"))]
    /// Empty handle means that the request was not intercepted.
    /// Pending exception handling should be done by the caller.
    /// TODO(ishell): return std::optional<PropertyAttributes>.
    #[inline]
    pub unsafe fn call_named_query(
        &self,
        isolate: Ptr<Isolate>,
        interceptor: DirectHandle<InterceptorInfo>,
        name: DirectHandle<Name>,
    ) -> DirectHandle<Object, Handle<Object>> {
        // DCHECK(!is_setter_definer_deleter);
        // DCHECK_NAME_COMPATIBLE(interceptor, name);
        // DCHECK_NAME_COMPATIBLE(interceptor, name);
        // DCHECK_NAME_COMPATIBLE(interceptor, name);
        self.set_property_key(name.deref());
        self.slot_at(Self::CALLBACK_INFO_INDEX).store(TaggedObject::from_tagged_impl(interceptor.deref().base.base));
        self.slot_at(Self::RETURN_VALUE_INDEX).store(TaggedObject::from_tagged_impl(Smi::from_int(NONE as i32).base));
        let f: Option<unsafe fn(usize, *const PropertyCallbackInfo<Integer>) -> u32> =
            rt::fn_from_address(interceptor.named_query(IsolateForSandbox::from_isolate(isolate)));
        if isolate.should_check_side_effects()
            && !isolate.debug().perform_side_effect_check_for_interceptor(interceptor)
        {
            return DirectHandle::new();
        }
        let callback_info = self.get_property_callback_info::<Integer>();
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                ExceptionContext::NamedQuery,
                callback_info.cast()
            )
        );
        let intercepted =
            Intercepted::from_raw(rt::known(f)(rt::same_bytes(Utils::to_local_name(name)), callback_info.raw()));
        if matches!(intercepted, Intercepted::No) {
            return DirectHandle::new();
        }
        DirectHandle::from_handle(self.get_return_value::<Object, Handle<Object>>())
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn call_named_getter(
        &self,
        isolate: Ptr<Isolate>,
        interceptor: DirectHandle<InterceptorInfo>,
        name: DirectHandle<Name>,
    ) -> DirectHandle<JSAny, Handle<JSAny>> {
        // DCHECK(!is_setter_definer_deleter);
        // DCHECK_NAME_COMPATIBLE(interceptor, name);
        // DCHECK_NAME_COMPATIBLE(interceptor, name);
        // DCHECK_NAME_COMPATIBLE(interceptor, name);
        self.set_property_key(name.deref());
        self.slot_at(Self::CALLBACK_INFO_INDEX).store(TaggedObject::from_tagged_impl(interceptor.deref().base.base));
        self.slot_at(Self::RETURN_VALUE_INDEX).store(TaggedObject::from_tagged_impl(
            ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
        ));
        let f: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> u32> =
            rt::fn_from_address(interceptor.named_getter(IsolateForSandbox::from_isolate(isolate)));
        if isolate.should_check_side_effects()
            && !isolate.debug().perform_side_effect_check_for_interceptor(interceptor)
        {
            return DirectHandle::new();
        }
        let callback_info = self.get_property_callback_info::<Value>();
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                ExceptionContext::NamedGetter,
                callback_info.cast()
            )
        );
        let intercepted =
            Intercepted::from_raw(rt::known(f)(rt::same_bytes(Utils::to_local_name(name)), callback_info.raw()));
        if matches!(intercepted, Intercepted::No) {
            return DirectHandle::new();
        }
        DirectHandle::from_handle(self.get_return_value::<JSAny, Handle<JSAny>>())
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Empty handle means that the request was not intercepted.
    /// Pending exception handling should be done by the caller.
    #[inline]
    pub unsafe fn call_named_descriptor(
        &self,
        isolate: Ptr<Isolate>,
        interceptor: DirectHandle<InterceptorInfo>,
        name: DirectHandle<Name>,
    ) -> Handle<JSAny> {
        // DCHECK(!is_setter_definer_deleter);
        // DCHECK_NAME_COMPATIBLE(interceptor, name);
        // DCHECK_NAME_COMPATIBLE(interceptor, name);
        // DCHECK_NAME_COMPATIBLE(interceptor, name);
        self.set_property_key(name.deref());
        self.slot_at(Self::CALLBACK_INFO_INDEX).store(TaggedObject::from_tagged_impl(interceptor.deref().base.base));
        self.slot_at(Self::RETURN_VALUE_INDEX).store(TaggedObject::from_tagged_impl(
            ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
        ));
        let f: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> u32> =
            rt::fn_from_address(interceptor.named_descriptor(IsolateForSandbox::from_isolate(isolate)));
        if isolate.should_check_side_effects()
            && !isolate.debug().perform_side_effect_check_for_interceptor(interceptor)
        {
            return Handle::new();
        }
        let callback_info = self.get_property_callback_info::<Value>();
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                ExceptionContext::NamedDescriptor,
                callback_info.cast()
            )
        );
        let intercepted =
            Intercepted::from_raw(rt::known(f)(rt::same_bytes(Utils::to_local_name(name)), callback_info.raw()));
        if matches!(intercepted, Intercepted::No) {
            return Handle::new();
        }
        self.get_return_value::<JSAny, Handle<JSAny>>()
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Calls Setter/Definer/Deleter callback and returns whether the request
    /// was intercepted.
    /// Pending exception handling and interpretation of the result should be
    /// done by the caller using get_boolean_return_value(..).
    #[inline]
    pub unsafe fn call_named_setter(
        &self,
        isolate: Ptr<Isolate>,
        interceptor: DirectHandle<InterceptorInfo>,
        name: DirectHandle<Name>,
        value: DirectHandle<Object, Handle<Object>>,
    ) -> Intercepted {
        // DCHECK(is_setter_definer_deleter);
        // DCHECK_NAME_COMPATIBLE(interceptor, name);
        // DCHECK_NAME_COMPATIBLE(interceptor, name);
        // DCHECK_NAME_COMPATIBLE(interceptor, name);
        self.set_property_key(name.deref());
        self.slot_at(Self::CALLBACK_INFO_INDEX).store(TaggedObject::from_tagged_impl(interceptor.deref().base.base));
        self.slot_at(Self::RETURN_VALUE_INDEX)
            .store(TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).true_value().base.base.base));
        let f: Option<unsafe fn(usize, usize, *const PropertyCallbackInfo<v8_primitive::Boolean>) -> u32> =
            rt::fn_from_address(interceptor.named_setter(IsolateForSandbox::from_isolate(isolate)));
        let has_side_effects = <DirectHandle<InterceptorInfo>>::new();
        if isolate.should_check_side_effects()
            && !isolate.debug().perform_side_effect_check_for_interceptor(has_side_effects)
        {
            return Intercepted::Yes;
        }
        let callback_info = self.get_property_callback_info::<v8_primitive::Boolean>();
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                ExceptionContext::NamedSetter,
                callback_info.cast()
            )
        );
        let intercepted = Intercepted::from_raw(rt::known(f)(
            rt::same_bytes(Utils::to_local_name(name)),
            rt::same_bytes(Utils::to_local_object(value)),
            callback_info.raw(),
        ));
        intercepted
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn call_named_definer(
        &self,
        isolate: Ptr<Isolate>,
        interceptor: DirectHandle<InterceptorInfo>,
        name: DirectHandle<Name>,
        desc: Ptr<PropertyDescriptor>,
    ) -> Intercepted {
        // DCHECK(is_setter_definer_deleter);
        // DCHECK_NAME_COMPATIBLE(interceptor, name);
        // DCHECK_NAME_COMPATIBLE(interceptor, name);
        // DCHECK_NAME_COMPATIBLE(interceptor, name);
        self.set_property_key(name.deref());
        self.slot_at(Self::CALLBACK_INFO_INDEX).store(TaggedObject::from_tagged_impl(interceptor.deref().base.base));
        self.slot_at(Self::RETURN_VALUE_INDEX)
            .store(TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).true_value().base.base.base));
        let f: Option<
            unsafe fn(usize, *const PropertyDescriptor, *const PropertyCallbackInfo<v8_primitive::Boolean>) -> u32,
        > = rt::fn_from_address(interceptor.named_definer(IsolateForSandbox::from_isolate(isolate)));
        let has_side_effects = <DirectHandle<InterceptorInfo>>::new();
        if isolate.should_check_side_effects()
            && !isolate.debug().perform_side_effect_check_for_interceptor(has_side_effects)
        {
            return Intercepted::Yes;
        }
        let callback_info = self.get_property_callback_info::<v8_primitive::Boolean>();
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                ExceptionContext::NamedDefiner,
                callback_info.cast()
            )
        );
        let intercepted = Intercepted::from_raw(rt::known(f)(
            rt::same_bytes(Utils::to_local_name(name)),
            desc.raw(),
            callback_info.raw(),
        ));
        intercepted
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn call_named_deleter(
        &self,
        isolate: Ptr<Isolate>,
        interceptor: DirectHandle<InterceptorInfo>,
        name: DirectHandle<Name>,
    ) -> Intercepted {
        // DCHECK(is_setter_definer_deleter);
        // DCHECK_NAME_COMPATIBLE(interceptor, name);
        // DCHECK_NAME_COMPATIBLE(interceptor, name);
        // DCHECK_NAME_COMPATIBLE(interceptor, name);
        self.set_property_key(name.deref());
        self.slot_at(Self::CALLBACK_INFO_INDEX).store(TaggedObject::from_tagged_impl(interceptor.deref().base.base));
        self.slot_at(Self::RETURN_VALUE_INDEX)
            .store(TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).true_value().base.base.base));
        let f: Option<unsafe fn(usize, *const PropertyCallbackInfo<v8_primitive::Boolean>) -> u32> =
            rt::fn_from_address(interceptor.named_deleter(IsolateForSandbox::from_isolate(isolate)));
        let has_side_effects = <DirectHandle<InterceptorInfo>>::new();
        if isolate.should_check_side_effects()
            && !isolate.debug().perform_side_effect_check_for_interceptor(has_side_effects)
        {
            return Intercepted::Yes;
        }
        let callback_info = self.get_property_callback_info::<v8_primitive::Boolean>();
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                ExceptionContext::NamedDeleter,
                callback_info.cast()
            )
        );
        let intercepted =
            Intercepted::from_raw(rt::known(f)(rt::same_bytes(Utils::to_local_name(name)), callback_info.raw()));
        intercepted
    }

    // -------------------------------------------------------------------------
    // Indexed Interceptor callbacks.

    /// Returns JSArray-like object with property names or undefined.
    #[inline]
    // DCHECK(!is_setter_definer_deleter);
    // DCHECK(!interceptor->is_named());
    pub unsafe fn call_indexed_enumerator(
        &self,
        isolate: Ptr<Isolate>,
        interceptor: DirectHandle<InterceptorInfo>,
    ) -> DirectHandle<JSObjectOrUndefined, Handle<JSObjectOrUndefined>> {
        self.call_property_enumerator(isolate, interceptor)
    }

    // -------------------------------------------------------------------------
    // Indexed Interceptor Callbacks

    #[cfg(not(feature = "libv8.so"))]
    /// Empty handle means that the request was not intercepted.
    /// Pending exception handling should be done by the caller.
    /// TODO(ishell): return std::optional<PropertyAttributes>.
    #[inline]
    pub unsafe fn call_indexed_query(
        &self,
        isolate: Ptr<Isolate>,
        interceptor: DirectHandle<InterceptorInfo>,
        index: u32,
    ) -> DirectHandle<Object, Handle<Object>> {
        // DCHECK(!is_setter_definer_deleter);
        // DCHECK(!interceptor->is_named());
        self.set_property_key_u32(index);
        self.slot_at(Self::CALLBACK_INFO_INDEX).store(TaggedObject::from_tagged_impl(interceptor.deref().base.base));
        self.slot_at(Self::RETURN_VALUE_INDEX).store(TaggedObject::from_tagged_impl(Smi::from_int(NONE as i32).base));
        let f: Option<unsafe fn(u32, *const PropertyCallbackInfo<Integer>) -> u32> =
            rt::fn_from_address(interceptor.indexed_query(IsolateForSandbox::from_isolate(isolate)));
        if isolate.should_check_side_effects()
            && !isolate.debug().perform_side_effect_check_for_interceptor(interceptor)
        {
            return DirectHandle::new();
        }
        let callback_info = self.get_property_callback_info::<Integer>();
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                ExceptionContext::IndexedQuery,
                callback_info.cast()
            )
        );
        let intercepted = Intercepted::from_raw(rt::known(f)(index, callback_info.raw()));
        if matches!(intercepted, Intercepted::No) {
            return DirectHandle::new();
        }
        DirectHandle::from_handle(self.get_return_value::<Object, Handle<Object>>())
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn call_indexed_getter(
        &self,
        isolate: Ptr<Isolate>,
        interceptor: DirectHandle<InterceptorInfo>,
        index: u32,
    ) -> DirectHandle<JSAny, Handle<JSAny>> {
        // DCHECK(!is_setter_definer_deleter);
        // DCHECK(!interceptor->is_named());
        self.set_property_key_u32(index);
        self.slot_at(Self::CALLBACK_INFO_INDEX).store(TaggedObject::from_tagged_impl(interceptor.deref().base.base));
        self.slot_at(Self::RETURN_VALUE_INDEX).store(TaggedObject::from_tagged_impl(
            ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
        ));
        let f: Option<unsafe fn(u32, *const PropertyCallbackInfo<Value>) -> u32> =
            rt::fn_from_address(interceptor.indexed_getter(IsolateForSandbox::from_isolate(isolate)));
        if isolate.should_check_side_effects()
            && !isolate.debug().perform_side_effect_check_for_interceptor(interceptor)
        {
            return DirectHandle::new();
        }
        let callback_info = self.get_property_callback_info::<Value>();
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                ExceptionContext::IndexedGetter,
                callback_info.cast()
            )
        );
        let intercepted = Intercepted::from_raw(rt::known(f)(index, callback_info.raw()));
        if matches!(intercepted, Intercepted::No) {
            return DirectHandle::new();
        }
        DirectHandle::from_handle(self.get_return_value::<JSAny, Handle<JSAny>>())
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Empty handle means that the request was not intercepted.
    /// Pending exception handling should be done by the caller.
    #[inline]
    pub unsafe fn call_indexed_descriptor(
        &self,
        isolate: Ptr<Isolate>,
        interceptor: DirectHandle<InterceptorInfo>,
        index: u32,
    ) -> Handle<JSAny> {
        // DCHECK(!is_setter_definer_deleter);
        // DCHECK(!interceptor->is_named());
        self.set_property_key_u32(index);
        self.slot_at(Self::CALLBACK_INFO_INDEX).store(TaggedObject::from_tagged_impl(interceptor.deref().base.base));
        self.slot_at(Self::RETURN_VALUE_INDEX).store(TaggedObject::from_tagged_impl(
            ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
        ));
        let f: Option<unsafe fn(u32, *const PropertyCallbackInfo<Value>) -> u32> =
            rt::fn_from_address(interceptor.indexed_descriptor(IsolateForSandbox::from_isolate(isolate)));
        if isolate.should_check_side_effects()
            && !isolate.debug().perform_side_effect_check_for_interceptor(interceptor)
        {
            return Handle::new();
        }
        let callback_info = self.get_property_callback_info::<Value>();
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                ExceptionContext::IndexedDescriptor,
                callback_info.cast()
            )
        );
        let intercepted = Intercepted::from_raw(rt::known(f)(index, callback_info.raw()));
        if matches!(intercepted, Intercepted::No) {
            return Handle::new();
        }
        self.get_return_value::<JSAny, Handle<JSAny>>()
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Calls Setter/Definer/Deleter callback and returns whether the request
    /// was intercepted.
    /// Pending exception handling and interpretation of the result should be
    /// done by the caller using get_boolean_return_value(..).
    #[inline]
    pub unsafe fn call_indexed_setter(
        &self,
        isolate: Ptr<Isolate>,
        interceptor: DirectHandle<InterceptorInfo>,
        index: u32,
        value: DirectHandle<Object, Handle<Object>>,
    ) -> Intercepted {
        // DCHECK(is_setter_definer_deleter);
        // DCHECK(!interceptor->is_named());
        self.set_property_key_u32(index);
        self.slot_at(Self::CALLBACK_INFO_INDEX).store(TaggedObject::from_tagged_impl(interceptor.deref().base.base));
        self.slot_at(Self::RETURN_VALUE_INDEX)
            .store(TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).true_value().base.base.base));
        let f: Option<unsafe fn(u32, usize, *const PropertyCallbackInfo<v8_primitive::Boolean>) -> u32> =
            rt::fn_from_address(interceptor.indexed_setter(IsolateForSandbox::from_isolate(isolate)));
        let has_side_effects = <DirectHandle<InterceptorInfo>>::new();
        if isolate.should_check_side_effects()
            && !isolate.debug().perform_side_effect_check_for_interceptor(has_side_effects)
        {
            return Intercepted::Yes;
        }
        let callback_info = self.get_property_callback_info::<v8_primitive::Boolean>();
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                ExceptionContext::IndexedSetter,
                callback_info.cast()
            )
        );
        let intercepted = Intercepted::from_raw(rt::known(f)(
            index,
            rt::same_bytes(Utils::to_local_object(value)),
            callback_info.raw(),
        ));
        intercepted
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn call_indexed_definer(
        &self,
        isolate: Ptr<Isolate>,
        interceptor: DirectHandle<InterceptorInfo>,
        index: u32,
        desc: Ptr<PropertyDescriptor>,
    ) -> Intercepted {
        // DCHECK(is_setter_definer_deleter);
        // DCHECK(!interceptor->is_named());
        self.set_property_key_u32(index);
        self.slot_at(Self::CALLBACK_INFO_INDEX).store(TaggedObject::from_tagged_impl(interceptor.deref().base.base));
        self.slot_at(Self::RETURN_VALUE_INDEX)
            .store(TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).true_value().base.base.base));
        let f: Option<
            unsafe fn(u32, *const PropertyDescriptor, *const PropertyCallbackInfo<v8_primitive::Boolean>) -> u32,
        > = rt::fn_from_address(interceptor.indexed_definer(IsolateForSandbox::from_isolate(isolate)));
        let has_side_effects = <DirectHandle<InterceptorInfo>>::new();
        if isolate.should_check_side_effects()
            && !isolate.debug().perform_side_effect_check_for_interceptor(has_side_effects)
        {
            return Intercepted::Yes;
        }
        let callback_info = self.get_property_callback_info::<v8_primitive::Boolean>();
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                ExceptionContext::IndexedDefiner,
                callback_info.cast()
            )
        );
        let intercepted = Intercepted::from_raw(rt::known(f)(index, desc.raw(), callback_info.raw()));
        intercepted
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn call_indexed_deleter(
        &self,
        isolate: Ptr<Isolate>,
        interceptor: DirectHandle<InterceptorInfo>,
        index: u32,
    ) -> Intercepted {
        // DCHECK(is_setter_definer_deleter);
        // DCHECK(!interceptor->is_named());
        self.set_property_key_u32(index);
        self.slot_at(Self::CALLBACK_INFO_INDEX).store(TaggedObject::from_tagged_impl(interceptor.deref().base.base));
        self.slot_at(Self::RETURN_VALUE_INDEX)
            .store(TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).true_value().base.base.base));
        let f: Option<unsafe fn(u32, *const PropertyCallbackInfo<v8_primitive::Boolean>) -> u32> =
            rt::fn_from_address(interceptor.indexed_deleter(IsolateForSandbox::from_isolate(isolate)));
        if isolate.should_check_side_effects()
            && !isolate.debug().perform_side_effect_check_for_interceptor(interceptor)
        {
            return Intercepted::Yes;
        }
        let callback_info = self.get_property_callback_info::<v8_primitive::Boolean>();
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                ExceptionContext::IndexedDeleter,
                callback_info.cast()
            )
        );
        let intercepted = Intercepted::from_raw(rt::known(f)(index, callback_info.raw()));
        intercepted
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Returns JSArray-like object with property names or undefined.
    #[inline]
    pub unsafe fn call_property_enumerator(
        &self,
        isolate: Ptr<Isolate>,
        interceptor: DirectHandle<InterceptorInfo>,
    ) -> DirectHandle<JSObjectOrUndefined, Handle<JSObjectOrUndefined>> {
        // Named and indexed enumerator callbacks have same signatures.
        // DCHECK(!is_setter_definer_deleter);
        // The actual property key is not relevant for this callback.
        self.set_property_key_u32(0);
        self.slot_at(Self::CALLBACK_INFO_INDEX).store(TaggedObject::from_tagged_impl(interceptor.deref().base.base));
        // Enumerator callback's return value is initialized with undefined even
        // though it's supposed to return v8::Array.
        self.slot_at(Self::RETURN_VALUE_INDEX).store(TaggedObject::from_tagged_impl(
            ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
        ));
        // TODO(ishell): consider making it return v8::Intercepted to indicate
        // whether the result was set or not.
        let f: Option<unsafe fn(*const PropertyCallbackInfo<Array>)> = if interceptor.is_named() {
            rt::fn_from_address(interceptor.named_enumerator(IsolateForSandbox::from_isolate(isolate)))
        } else {
            rt::fn_from_address(interceptor.indexed_enumerator(IsolateForSandbox::from_isolate(isolate)))
        };
        if isolate.should_check_side_effects()
            && !isolate.debug().perform_side_effect_check_for_interceptor(interceptor)
        {
            return DirectHandle::new();
        }
        let callback_info = self.get_property_callback_info::<Array>();
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                ExceptionContext::NamedEnumerator,
                callback_info.cast()
            )
        );
        rt::known(f)(callback_info.raw());
        let result = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(self.get_return_value::<JSAny, Handle<JSAny>>());
        // DCHECK(IsUndefined(*result) || is_js_array(*result));
        cast::<JSObjectOrUndefined, JSAny, _, _>(result)
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Pending exception handling should be done by the caller.
    #[inline]
    pub unsafe fn call_indexed_index_of(
        &self,
        isolate: Ptr<Isolate>,
        interceptor: DirectHandle<InterceptorInfo>,
        value: DirectHandle<Object, Handle<Object>>,
        start_index: u32,
        end_index: u32,
        in_out_length: Ptr<u32>,
    ) -> u32 {
        // DCHECK(!is_setter_definer_deleter);
        // The actual property key is not relevant for this callback.
        self.set_property_key_u32(0);
        self.slot_at(Self::CALLBACK_INFO_INDEX).store(TaggedObject::from_tagged_impl(interceptor.deref().base.base));
        // index_of callback doesn't use return value.
        self.slot_at(Self::RETURN_VALUE_INDEX).store(TaggedObject::from_tagged_impl(
            ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
        ));
        let f: Option<unsafe fn(usize, u32, u32, *mut u32, *const PropertyCallbackInfo<()>) -> u32> =
            rt::fn_from_address(interceptor.indexed_index_of(IsolateForSandbox::from_isolate(isolate)));
        if isolate.should_check_side_effects()
            && !isolate.debug().perform_side_effect_check_for_interceptor(interceptor)
        {
            return 0;
        }
        let callback_info = self.get_property_callback_info::<()>();
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                ExceptionContext::Unknown,
                callback_info.cast()
            )
        );
        rt::known(f)(
            rt::same_bytes(Utils::to_local_object(value)),
            start_index,
            end_index,
            in_out_length.raw(),
            callback_info.raw(),
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Pending exception handling should be done by the caller.
    #[inline]
    pub unsafe fn call_indexed_iterable_to_list(
        &self,
        isolate: Ptr<Isolate>,
        interceptor: DirectHandle<InterceptorInfo>,
    ) -> DirectHandle<JSAny, Handle<JSAny>> {
        // DCHECK(!is_setter_definer_deleter);
        self.set_property_key_u32(0);
        self.slot_at(Self::CALLBACK_INFO_INDEX).store(TaggedObject::from_tagged_impl(interceptor.deref().base.base));
        self.slot_at(Self::RETURN_VALUE_INDEX).store(TaggedObject::from_tagged_impl(
            ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
        ));
        let f: Option<unsafe fn(*const PropertyCallbackInfo<Value>)> =
            rt::fn_from_address(interceptor.indexed_iterable_to_list(IsolateForSandbox::from_isolate(isolate)));
        if isolate.should_check_side_effects()
            && !isolate.debug().perform_side_effect_check_for_interceptor(interceptor)
        {
            return DirectHandle::new();
        }
        let callback_info = self.get_property_callback_info::<Value>();
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                ExceptionContext::Unknown,
                callback_info.cast()
            )
        );
        rt::known(f)(callback_info.raw());
        DirectHandle::from_handle(self.get_return_value::<JSAny, Handle<JSAny>>())
    }

    // -------------------------------------------------------------------------
    // Accessor Callbacks

    // -------------------------------------------------------------------------
    // Accessors

    #[cfg(not(feature = "libv8.so"))]
    /// Returns the result of [[Get]] operation or throws an exception.
    /// In case of exception empty handle is returned.
    /// TODO(ishell, 328490288): stop returning empty handles.
    #[inline]
    pub unsafe fn call_accessor_getter(
        &self,
        isolate: Ptr<Isolate>,
        accessor_info: DirectHandle<AccessorInfo>,
        name: DirectHandle<Name>,
    ) -> DirectHandle<JSAny, Handle<JSAny>> {
        // DCHECK(!is_setter_definer_deleter);
        // Unlike interceptor callbacks we know that the property exists, so
        // the callback is allowed to have side effects.
        self.set_property_key(name.deref());
        self.slot_at(Self::CALLBACK_INFO_INDEX).store(TaggedObject::from_tagged_impl(accessor_info.deref().base.base));
        self.slot_at(Self::RETURN_VALUE_INDEX).store(TaggedObject::from_tagged_impl(
            ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
        ));
        let f: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>)> =
            rt::fn_from_address(accessor_info.getter(IsolateForSandbox::from_isolate(isolate)));
        if isolate.should_check_side_effects()
            && !isolate.debug().perform_side_effect_check_for_accessor(
                accessor_info,
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_object(self.holder()),
                AccessorComponent::ACCESSOR_GETTER,
            )
        {
            return DirectHandle::new();
        }
        let callback_info = self.get_property_callback_info::<Value>();
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                ExceptionContext::AttributeGet,
                callback_info.cast()
            )
        );
        rt::known(f)(rt::same_bytes(Utils::to_local_name(name)), callback_info.raw());
        DirectHandle::from_handle(self.get_return_value::<JSAny, Handle<JSAny>>())
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Returns the result of [[Set]] operation or throws an exception.
    #[inline]
    pub unsafe fn call_accessor_setter(
        &self,
        isolate: Ptr<Isolate>,
        accessor_info: DirectHandle<AccessorInfo>,
        name: DirectHandle<Name>,
        value: DirectHandle<Object, Handle<Object>>,
    ) -> bool {
        // DCHECK(is_setter_definer_deleter);
        // Unlike interceptor callbacks we know that the property exists, so
        // the callback is allowed to have side effects.
        self.set_property_key(name.deref());
        self.slot_at(Self::CALLBACK_INFO_INDEX).store(TaggedObject::from_tagged_impl(accessor_info.deref().base.base));
        self.slot_at(Self::RETURN_VALUE_INDEX)
            .store(TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).true_value().base.base.base));
        // The actual type of setter callback is either
        // v8::AccessorNameSetterCallback or
        // i::Accessors::AccessorNameBooleanSetterCallback, depending on whether the
        // AccessorInfo was created by the API or internally (see accessors.cc).
        // Here we handle both cases using the AccessorNameSetterCallback signature
        // and checking whether the returned result is set to default value
        // (the undefined value).
        let f: Option<unsafe fn(usize, usize, *const PropertyCallbackInfo<v8_primitive::Boolean>)> =
            rt::fn_from_address(accessor_info.setter(IsolateForSandbox::from_isolate(isolate)));
        if isolate.should_check_side_effects()
            && !isolate.debug().perform_side_effect_check_for_accessor(
                accessor_info,
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_object(self.holder()),
                AccessorComponent::ACCESSOR_SETTER,
            )
        {
            return false;
        }
        let callback_info = self.get_property_callback_info::<v8_primitive::Boolean>();
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                rt::fn_address(f),
                ExceptionContext::AttributeSet,
                callback_info.cast()
            )
        );
        rt::known(f)(
            rt::same_bytes(Utils::to_local_name(name)),
            rt::same_bytes(Utils::to_local_object(value)),
            callback_info.raw(),
        );
        // Historically, in case of v8::AccessorNameSetterCallback it wasn't allowed
        // to set the result and not setting the result was treated as successful
        // execution.
        // During interceptors Api refactoring it was temporarily allowed to call
        // v8::ReturnValue<void>::Set[NonEmpty](Local<S>) and the result was just
        // converted to v8::Boolean which was then treated as a result of [[Set]].
        // In case of AccessorNameBooleanSetterCallback, the result is always
        // set to v8::Boolean or an exception is be thrown (in which case the
        // result is ignored anyway). So, regardless of whether the signature was
        // v8::AccessorNameSetterCallback or AccessorNameBooleanSetterCallback
        // the result is guaranteed to be v8::Boolean value indicating success or
        // failure.
        let result = <DirectHandle<Boolean>>::from_handle(self.get_return_value::<Boolean, Handle_2<Boolean>>());
        is_true(result.deref().base)
    }
}

impl FunctionCallbackArguments {
    pub unsafe fn iterate_instance(&self, v: Ptr<RootVisitor>) {
        // Visit newTargetSlot which is located in the frame.
        v.dyn_visit_root_pointer(
            Root::Relocatable,
            Ptr::null(),
            self.slot_at(FunctionCallbackInfo::<Value>::NEW_TARGET_INDEX as u32),
        );
        // Visit all slots above "pc" in this artificial Api callback frame object.
        v.visit_root_pointers(
            Root::Relocatable,
            Ptr::null(),
            self.slot_at(FunctionCallbackInfo::<Value>::FIRST_API_ARGUMENT_INDEX as u32),
            FullObjectSlot::with_ptr_ptr(self.values.end_mut()),
        );
    }
}

impl PropertyCallbackArguments {
    pub unsafe fn iterate_instance(&self, v: Ptr<RootVisitor>) {
        // Visit property key slot for named case (for indexed case it contains
        // raw uint32_t value).
        if self.is_named() {
            v.dyn_visit_root_pointer(
                Root::Relocatable,
                Ptr::null(),
                self.slot_at(PropertyCallbackInfo::<Value>::PROPERTY_KEY_INDEX as i32),
            );
        }
        // It's not necessary to visit the optional part because it doesn't contain
        // tagged values (the VALUE_INDEX slot is used as a handle storage only
        // by CallApiSetter builtin).
        v.visit_root_pointers(
            Root::Relocatable,
            Ptr::null(),
            self.slot_at(PropertyCallbackInfo::<Value>::FIRST_API_ARGUMENT_INDEX as i32),
            self.slot_at(Self::MANDATORY_ARGS_LENGTH),
        );
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/api/api_arguments.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
