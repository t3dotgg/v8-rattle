// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-template.h

use crate::include::v8_container::Array;
use crate::include::v8_data::Data;
use crate::include::v8_function_callback::PropertyCallbackInfo;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::{PropertyAttribute, PropertyDescriptor};
use crate::include::v8_primitive::{Boolean, Integer, NewStringType, String};
use crate::include::v8_value::Value;
use rt::{Place as _, Ptr, Text as _};

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Intrinsic {
    ArrayProto_entries,
    ArrayProto_forEach,
    ArrayProto_keys,
    ArrayProto_values,
    ArrayPrototype,
    AsyncIteratorPrototype,
    ErrorPrototype,
    IteratorPrototype,
    MapIteratorPrototype,
    ObjProto_valueOf,
    SetIteratorPrototype,
}

impl Intrinsic {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::SetIteratorPrototype as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

/// The superclass of object and function templates.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Template {
    pub _empty: u8,
}

impl Intercepted {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::No as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Intercepted {
    No = 1,
    Yes = 0,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ConstructorBehavior {
    Throw,
    Allow,
}

/// A FunctionTemplate is used to create functions at runtime. There
/// can only be one function created from a FunctionTemplate in a
/// context.  The lifetime of the created function is equal to the
/// lifetime of the context.  So in case the embedder needs to create
/// temporary functions that can be collected using Scripts is
/// preferred.
///
/// Any modification of a FunctionTemplate after first instantiation will trigger
/// a crash.
///
/// A FunctionTemplate can have properties, these properties are added to the
/// function object when it is created.
///
/// A FunctionTemplate has a corresponding instance template which is
/// used to create object instances when the function is used as a
/// constructor. Properties added to the instance template are added to
/// each object instance.
///
/// A FunctionTemplate can have a prototype template. The prototype template
/// is used to create the prototype object of the function.
///
/// The following example shows how to use a FunctionTemplate:
///
/// \code
///   v8::Local<v8::FunctionTemplate> t = v8::FunctionTemplate::New(isolate);
///   t->Set(isolate, "func_property", v8::Number::New(isolate, 1));
///
///   v8::Local<v8::Template> proto_t = t->prototype_template();
///   proto_t->Set(isolate,
///                "proto_method",
///                v8::FunctionTemplate::New(isolate, InvokeCallback));
///   proto_t->Set(isolate, "proto_const", v8::Number::New(isolate, 2));
///
///   v8::Local<v8::ObjectTemplate> instance_t = t->instance_template();
///   instance_t->set_native_data_property(
///       String::new_from_utf8_literal(isolate, "instance_accessor"),
///       InstanceAccessorCallback);
///   instance_t->set_handler(
///       NamedPropertyHandlerConfiguration(PropertyHandlerCallback));
///   instance_t->Set(String::new_from_utf8_literal(isolate, "instance_property"),
///                   Number::New(isolate, 3));
///
///   v8::Local<v8::Function> function = t->get_function();
///   v8::Local<v8::Object> instance = function->new_instance();
/// \endcode
///
/// Let's use "function" as the JS variable name of the function object
/// and "instance" for the instance object created above.  The function
/// and the instance will have the following properties:
///
/// \code
///  func_property in function == true;
///  function.func_property == 1;
///
///  function.prototype.proto_method() invokes 'InvokeCallback'
///  function.prototype.proto_const == 2;
///
///  instance instanceof function == true;
///  instance.instance_accessor calls 'InstanceAccessorCallback'
///  instance.instance_property == 3;
/// \endcode
///
/// A FunctionTemplate can inherit from another one by calling the
/// FunctionTemplate::Inherit method.  The following graph illustrates
/// the semantics of inheritance:
///
/// \code
///  FunctionTemplate Parent  -> Parent() . prototype -> { }
///    ^                                                  ^
///    | Inherit(Parent)                                  | .__proto__
///    |                                                  |
///  FunctionTemplate Child   -> Child()  . prototype -> { }
/// \endcode
///
/// A FunctionTemplate 'Child' inherits from 'Parent', the prototype
/// object of the Child() function has __proto__ pointing to the
/// Parent() function's prototype object. An instance of the Child
/// function has all properties on Parent's instance templates.
///
/// Let Parent be the FunctionTemplate initialized in the previous
/// section and create a Child FunctionTemplate by:
///
/// \code
///  Local<FunctionTemplate> parent = t;
///  Local<FunctionTemplate> child = FunctionTemplate::New();
///  child->Inherit(parent);
///
///  Local<Function> child_function = child->get_function();
///  Local<Object> child_instance = child_function->new_instance();
/// \endcode
///
/// The Child function and Child instance will have the following
/// properties:
///
/// \code
///  child_func.prototype.__proto__ == function.prototype;
///  child_instance.instance_accessor calls 'InstanceAccessorCallback'
///  child_instance.instance_property == 3;
/// \endcode
///
/// The additional 'c_function' parameter refers to a fast API call, which
/// must not trigger GC or JavaScript execution, or call into V8 in other
/// ways. For more information how to define them, see
/// include/v8-fast-api-calls.h. Please note that this feature is still
/// experimental.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionTemplate {
    pub _empty: u8,
}

rt::derives!(FunctionTemplate as Template);

/// Configuration flags for v8::NamedPropertyHandlerConfiguration or
/// v8::IndexedPropertyHandlerConfiguration.
pub type PropertyHandlerFlags = i32;
pub mod property_handler_flags {
    /// None.
    pub const NONE: i32 = 0;
    /// Will not call into interceptor for properties on the receiver or prototype
    /// chain, i.e., only call into interceptor for properties that do not exist.
    /// Currently only valid for named interceptors.
    pub const NON_MASKING: i32 = 1;
    /// Will not call into interceptor for symbol lookup.  Only meaningful for
    /// named interceptors.
    pub const ONLY_INTERCEPT_STRINGS: i32 = 1 << 1;
    /// The getter, query, enumerator callbacks do not produce side effects.
    pub const HAS_NO_SIDE_EFFECT: i32 = 1 << 2;
    /// The interceptor may return non-configurable (PropertyAttribute::DONT_DELETE)
    /// properties. When set on a global object's interceptor, it will be consulted
    /// during has_restricted_global_property checks for lexical declarations.
    pub const HAS_DONT_DELETE_PROPERTY: i32 = 1 << 3;
    /// This flag is used to distinguish which callbacks were provided -
    /// GenericNamedPropertyXXXCallback (old signature) or
    /// NamedPropertyXXXCallback (new signature).
    /// DO NOT use this flag, it'll be removed once embedders migrate to new
    /// callbacks signatures.
    pub const INTERNAL_NEW_CALLBACKS_SIGNATURES: i32 = 1 << 10;
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamedPropertyHandlerConfiguration {
    pub getter: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> u32>,
    pub setter: Option<unsafe fn(usize, usize, *const PropertyCallbackInfo<Boolean>) -> u32>,
    pub query: Option<unsafe fn(usize, *const PropertyCallbackInfo<Integer>) -> u32>,
    pub deleter: Option<unsafe fn(usize, *const PropertyCallbackInfo<Boolean>) -> u32>,
    pub enumerator: Option<unsafe fn(*const PropertyCallbackInfo<Array>)>,
    pub definer: Option<unsafe fn(usize, *const PropertyDescriptor, *const PropertyCallbackInfo<Boolean>) -> u32>,
    pub descriptor: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> u32>,
    pub data: Local<Data>,
    pub flags: PropertyHandlerFlags,
}

#[cfg(not(feature = "libv8.so"))]
impl NamedPropertyHandlerConfiguration {
    #[inline]
    pub unsafe fn with_definer_and_descriptor(
        getter: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> u32>,
        setter: Option<unsafe fn(usize, usize, *const PropertyCallbackInfo<Boolean>) -> u32>,
        query: Option<unsafe fn(usize, *const PropertyCallbackInfo<Integer>) -> u32>,
        deleter: Option<unsafe fn(usize, *const PropertyCallbackInfo<Boolean>) -> u32>,
        enumerator: Option<unsafe fn(*const PropertyCallbackInfo<Array>)>,
        definer: Option<unsafe fn(usize, *const PropertyDescriptor, *const PropertyCallbackInfo<Boolean>) -> u32>,
        descriptor: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> u32>,
        data: Local<Data>,
        flags: PropertyHandlerFlags,
    ) -> Self {
        Self { getter, setter, query, deleter, enumerator, definer, descriptor, data, flags }
    }

    #[inline]
    pub unsafe fn new(
        getter: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> u32>,
        setter: Option<unsafe fn(usize, usize, *const PropertyCallbackInfo<Boolean>) -> u32>,
        query: Option<unsafe fn(usize, *const PropertyCallbackInfo<Integer>) -> u32>,
        deleter: Option<unsafe fn(usize, *const PropertyCallbackInfo<Boolean>) -> u32>,
        enumerator: Option<unsafe fn(*const PropertyCallbackInfo<Array>)>,
        data: Local<Data>,
        flags: PropertyHandlerFlags,
    ) -> Self {
        Self { getter, setter, query, deleter, enumerator, definer: None, descriptor: None, data, flags }
    }

    #[inline]
    pub unsafe fn with_definer(
        getter: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> u32>,
        setter: Option<unsafe fn(usize, usize, *const PropertyCallbackInfo<Boolean>) -> u32>,
        descriptor: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> u32>,
        deleter: Option<unsafe fn(usize, *const PropertyCallbackInfo<Boolean>) -> u32>,
        enumerator: Option<unsafe fn(*const PropertyCallbackInfo<Array>)>,
        definer: Option<unsafe fn(usize, *const PropertyDescriptor, *const PropertyCallbackInfo<Boolean>) -> u32>,
        data: Local<Data>,
        flags: PropertyHandlerFlags,
    ) -> Self {
        Self { getter, setter, query: None, deleter, enumerator, definer, descriptor, data, flags }
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexedPropertyHandlerConfiguration {
    pub getter: Option<unsafe fn(u32, *const PropertyCallbackInfo<Value>) -> u32>,
    pub setter: Option<unsafe fn(u32, usize, *const PropertyCallbackInfo<Boolean>) -> u32>,
    pub query: Option<unsafe fn(u32, *const PropertyCallbackInfo<Integer>) -> u32>,
    pub deleter: Option<unsafe fn(u32, *const PropertyCallbackInfo<Boolean>) -> u32>,
    pub enumerator: Option<unsafe fn(*const PropertyCallbackInfo<Array>)>,
    pub definer: Option<unsafe fn(u32, *const PropertyDescriptor, *const PropertyCallbackInfo<Boolean>) -> u32>,
    pub descriptor: Option<unsafe fn(u32, *const PropertyCallbackInfo<Value>) -> u32>,
    pub index_of: Option<unsafe fn(usize, u32, u32, *mut u32, *const PropertyCallbackInfo<()>) -> u32>,
    pub iterable_to_list: Option<unsafe fn(*const PropertyCallbackInfo<Value>)>,
    pub data: Local<Data>,
    pub flags: PropertyHandlerFlags,
}

#[cfg(not(feature = "libv8.so"))]
impl IndexedPropertyHandlerConfiguration {
    #[inline]
    pub unsafe fn with_definer_and_descriptor(
        getter: Option<unsafe fn(u32, *const PropertyCallbackInfo<Value>) -> u32>,
        setter: Option<unsafe fn(u32, usize, *const PropertyCallbackInfo<Boolean>) -> u32>,
        query: Option<unsafe fn(u32, *const PropertyCallbackInfo<Integer>) -> u32>,
        deleter: Option<unsafe fn(u32, *const PropertyCallbackInfo<Boolean>) -> u32>,
        enumerator: Option<unsafe fn(*const PropertyCallbackInfo<Array>)>,
        definer: Option<unsafe fn(u32, *const PropertyDescriptor, *const PropertyCallbackInfo<Boolean>) -> u32>,
        descriptor: Option<unsafe fn(u32, *const PropertyCallbackInfo<Value>) -> u32>,
        data: Local<Data>,
        flags: PropertyHandlerFlags,
    ) -> Self {
        Self {
            getter,
            setter,
            query,
            deleter,
            enumerator,
            definer,
            descriptor,
            index_of: None,
            iterable_to_list: None,
            data,
            flags,
        }
    }

    #[inline]
    pub unsafe fn new(
        getter: Option<unsafe fn(u32, *const PropertyCallbackInfo<Value>) -> u32>,
        setter: Option<unsafe fn(u32, usize, *const PropertyCallbackInfo<Boolean>) -> u32>,
        query: Option<unsafe fn(u32, *const PropertyCallbackInfo<Integer>) -> u32>,
        deleter: Option<unsafe fn(u32, *const PropertyCallbackInfo<Boolean>) -> u32>,
        enumerator: Option<unsafe fn(*const PropertyCallbackInfo<Array>)>,
        data: Local<Data>,
        flags: PropertyHandlerFlags,
    ) -> Self {
        Self {
            getter,
            setter,
            query,
            deleter,
            enumerator,
            definer: None,
            descriptor: None,
            index_of: None,
            iterable_to_list: None,
            data,
            flags,
        }
    }

    #[inline]
    pub unsafe fn with_definer(
        getter: Option<unsafe fn(u32, *const PropertyCallbackInfo<Value>) -> u32>,
        setter: Option<unsafe fn(u32, usize, *const PropertyCallbackInfo<Boolean>) -> u32>,
        descriptor: Option<unsafe fn(u32, *const PropertyCallbackInfo<Value>) -> u32>,
        deleter: Option<unsafe fn(u32, *const PropertyCallbackInfo<Boolean>) -> u32>,
        enumerator: Option<unsafe fn(*const PropertyCallbackInfo<Array>)>,
        definer: Option<unsafe fn(u32, *const PropertyDescriptor, *const PropertyCallbackInfo<Boolean>) -> u32>,
        data: Local<Data>,
        flags: PropertyHandlerFlags,
    ) -> Self {
        Self {
            getter,
            setter,
            query: None,
            deleter,
            enumerator,
            definer,
            descriptor,
            index_of: None,
            iterable_to_list: None,
            data,
            flags,
        }
    }

    #[inline]
    pub unsafe fn with_definer_and_descriptor_and_index_of(
        getter: Option<unsafe fn(u32, *const PropertyCallbackInfo<Value>) -> u32>,
        setter: Option<unsafe fn(u32, usize, *const PropertyCallbackInfo<Boolean>) -> u32>,
        query: Option<unsafe fn(u32, *const PropertyCallbackInfo<Integer>) -> u32>,
        deleter: Option<unsafe fn(u32, *const PropertyCallbackInfo<Boolean>) -> u32>,
        enumerator: Option<unsafe fn(*const PropertyCallbackInfo<Array>)>,
        definer: Option<unsafe fn(u32, *const PropertyDescriptor, *const PropertyCallbackInfo<Boolean>) -> u32>,
        descriptor: Option<unsafe fn(u32, *const PropertyCallbackInfo<Value>) -> u32>,
        index_of: Option<unsafe fn(usize, u32, u32, *mut u32, *const PropertyCallbackInfo<()>) -> u32>,
        iterable_to_list: Option<unsafe fn(*const PropertyCallbackInfo<Value>)>,
        data: Local<Data>,
        flags: PropertyHandlerFlags,
    ) -> Self {
        Self {
            getter,
            setter,
            query,
            deleter,
            enumerator,
            definer,
            descriptor,
            index_of,
            iterable_to_list,
            data,
            flags,
        }
    }
}

/// An ObjectTemplate is used to create objects at runtime.
///
/// Properties added to an ObjectTemplate are added to each object
/// created from the ObjectTemplate.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTemplate {
    pub _empty: u8,
}

rt::derives!(ObjectTemplate as Template);

/// A template to create dictionary objects at runtime.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTemplate {
    pub _empty: u8,
}

/// A Signature specifies which receiver is valid for a function.
///
/// A receiver matches a given signature if the receiver (or any of its
/// hidden prototypes) was created from the signature's FunctionTemplate, or
/// from a FunctionTemplate that inherits directly or indirectly from the
/// signature's FunctionTemplate.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Signature {
    pub _empty: u8,
}

impl Template {
    // --- Implementation ---

    #[inline(always)]
    pub unsafe fn set_isolate(
        &self,
        isolate: Ptr<Isolate>,
        name: Ptr<i8>,
        value: Local<Data>,
        attributes: PropertyAttribute,
    ) {
        self.set(
            Local::from_local(
                Ptr::to(&mut String::new_from_utf8(isolate, name, NewStringType::Internalized, -1)).to_local_checked(),
            ),
            value,
            attributes,
        );
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../embed/include/v8_template.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
