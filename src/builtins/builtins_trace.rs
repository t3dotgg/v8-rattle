// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-trace.cc

use crate::include::v8_platform::ConvertableToTraceFormat;
use crate::lib::memory::{UniquePtrArray_2, default_delete, make_unique_with_n, unique_ptr};
use crate::lib::string::string;
use crate::src::base::flags::Flags;
use crate::src::base::logging::check_eq_3;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::{Isolate, assign_return_failure_on_exception};
use crate::src::execution::messages::MessageLocation;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::json::json_stringifier::json_stringify;
use crate::src::numbers::conversions::double_to_int32;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::is_string;
use crate::src::objects::object_predicates::is_number;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::{is_null_or_undefined, is_undefined_object};
use crate::src::objects::string::{String, Utf8EncodingFlag};
use crate::src::objects::tagged::{TaggedObject, TaggedUnion};
use crate::src::objects::union::{JSAny, Number};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::tracing::trace_event::{NO_ID, TraceEventHelper, add_trace_event_impl, set_trace_value_unique_ptr};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_platform::TracingController;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::Delete;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeUtf8 {
    /// In the most common cases, the buffer here will be stack allocated.
    /// A heap allocation will only occur if the data is more than MAX_STACK_LENGTH
    /// Given that this is used primarily for trace event categories and names,
    /// the MAX_STACK_LENGTH should be more than enough.
    pub buf: *mut u8,
    pub data: [u8; 100],
    pub allocated: UniquePtrArray_2<[u8; 0], *mut u8>,
}

impl MaybeUtf8 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrArray_2::<[u8; 0], *mut u8>::destroy(&raw mut (*this).allocated);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, string: DirectHandle<String>) {
        (*this).buf = &raw mut (*this).data as *mut u8;
        (*this).allocated = UniquePtrArray_2::<[u8; 0], *mut u8>::new();
        // String::utf8_length will also flatten the string if necessary.
        let len = String::utf8_length(isolate, string).wrapping_add(1);
        Self::allocate_sufficient_space(this, len);
        let written_length = String::write_utf8(
            isolate,
            string,
            (*this).buf as *mut i8,
            len,
            <Flags<Utf8EncodingFlag, i32>>::from_flag_utf8_encoding_flag(Utf8EncodingFlag::NullTerminate),
            std::ptr::null_mut::<usize>(),
        );
        check_eq_3!(written_length, len, c"written_length == len");
    }

    #[inline]
    pub unsafe fn deref(this: *const Self) -> *const i8 { (*this).buf as *const i8 }

    #[inline]
    pub unsafe fn allocate_sufficient_space(this: *mut Self, len: usize) {
        if len.wrapping_add(1) > 100 {
            UniquePtrArray_2::<[u8; 0], *mut u8>::assign_move(
                &raw mut (*this).allocated,
                &mut rt::scoped(make_unique_with_n::<u8>(len.wrapping_add(1))).0,
            );
            (*this).buf = (*this).allocated.get();
        }
    }
}

impl rt::Destroy for MaybeUtf8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MaybeUtf8) { MaybeUtf8::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonTraceValue {
    pub base: ConvertableToTraceFormat,
    pub data: string,
}

impl JsonTraceValue {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const JsonTraceValueVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(JSON_TRACE_VALUE_VTABLE);
        string::destroy(&raw mut (*this).data);
        ConvertableToTraceFormat::destroy(this as *mut ConvertableToTraceFormat);
    }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(JsonTraceValue as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl JsonTraceValue {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, object: DirectHandle<String>) -> Self {
        let mut this = Self { base: ConvertableToTraceFormat::new(), data: string::new() };
        this.base.vptr = rt::table!(JSON_TRACE_VALUE_VTABLE);
        // object is a JSON string serialized using JSON.stringify() from within
        // the BUILTIN(Trace) method. This may (likely) contain UTF8 values so
        // to grab the appropriate buffer data we have to serialize it out. We
        // hold on to the bits until the append_as_trace_format method is called.
        rt::object!(data = MaybeUtf8::construct(isolate, object));
        string::assign_str_2(&raw mut this.data, MaybeUtf8::deref(data));
        this
    }

    #[inline]
    pub unsafe fn append_as_trace_format(this: *const Self, out: *mut string) {
        string::add_assign(out, &raw const (*this).data);
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonTraceValueVtable {
    pub destroy: unsafe fn(*mut JsonTraceValue),
    pub delete: unsafe fn(*mut JsonTraceValue),
    pub append_as_trace_format: unsafe fn(*const JsonTraceValue, *mut string),
}

#[cfg(not(feature = "libv8.so"))]
pub static JSON_TRACE_VALUE_VTABLE: rt::Const<(rt::VTable<JsonTraceValueVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonTraceValueVtable {
        destroy: JsonTraceValue::destroy,
        delete: |p0| unsafe {
            JsonTraceValue::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        append_as_trace_format: JsonTraceValue::append_as_trace_format,
    },
},));

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn get_category_group_enabled(isolate: *mut Isolate, string: DirectHandle<String>) -> *const u8 {
    rt::object!(category = MaybeUtf8::construct(isolate, string));
    TracingController::dyn_get_category_group_enabled(
        TraceEventHelper::get_tracing_controller(),
        MaybeUtf8::deref(category),
    )
}

/// Builins::kIsTraceCategoryEnabled(category) : bool
pub unsafe fn builtin_impl_is_trace_category_enabled(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let category = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    if V8_FLAGS.fuzzing.to_bool() {
        // Category handling has many CHECKs we don't want to hit.
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base);
    }
    if !is_string(category.deref_object()) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::TraceEventCategoryError)
                    .deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let enabled = *get_category_group_enabled(
        isolate,
        cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(category),
    ) != 0;
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).boolean_value(enabled).base.base.base)
}

impl CppBuiltin {
    pub unsafe fn IsTraceCategoryEnabled(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // Builins::kIsTraceCategoryEnabled(category) : bool
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_is_trace_category_enabled(args, isolate).base.ptr()
    }
}

/// Builtin::Trace(phase, category, name, id, data) : bool
pub unsafe fn builtin_impl_trace(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let phase_arg = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1));
    let category = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 2));
    let name_arg = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 3));
    let id_arg = DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 4));
    let data_arg = cast::<Handle<Object>, Handle<JSAny>, JSAny, Object>(args.at_or_undefined(isolate, 5));
    if V8_FLAGS.fuzzing.to_bool() {
        // Category handling has many CHECKs we don't want to hit.
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base);
    }
    if !is_string(category.deref_object()) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::TraceEventCategoryError)
                    .deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let category_group_enabled = get_category_group_enabled(
        isolate,
        cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(category),
    );
    if *category_group_enabled == 0 {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base);
    }
    if !is_number(phase_arg.deref_object()) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::TraceEventPhaseError)
                    .deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let phase =
        double_to_int32(Object::number_value(cast::<TaggedObject, TaggedUnion<Number, TaggedObject>, Number, Object>(
            phase_arg.deref_object(),
        ))) as i8;
    if !is_string(name_arg.deref_object()) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::TraceEventNameError)
                    .deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let mut flags: u32 = 1 << 0;
    let mut id: i32 = 0;
    if !is_null_or_undefined(id_arg.deref_object()) {
        if !is_number(id_arg.deref_object()) {
            return Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::TraceEventIDError)
                        .deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        flags |= 1 << 1;
        id = double_to_int32(Object::number_value(cast::<
            TaggedObject,
            TaggedUnion<Number, TaggedObject>,
            Number,
            Object,
        >(id_arg.deref_object())));
    }
    let name_str = cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(name_arg);
    if String::length(name_str.arrow().arrow().arrow()) == 0 {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::TraceEventNameLengthError)
                    .deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    rt::object!(name = MaybeUtf8::construct(isolate, name_str));
    // We support passing one additional trace event argument with the
    // name "data". Any JSON serializable value may be passed.
    let mut arg_json = DirectHandle::<Object>::new();
    let mut has_arg = false;
    if !is_undefined_object(data_arg.deref_2().base) {
        // Serializes the data argument as a JSON string, which is then
        // copied into an object. This eliminates duplicated code but
        // could have perf costs. It is also subject to all the same
        // limitations as JSON.stringify() as it relates to circular
        // references and value limitations (e.g. BigInt is not supported).
        assign_return_failure_on_exception!(
            &raw mut arg_json,
            json_stringify(
                isolate,
                data_arg,
                Handle::<JSAny>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(Isolate::factory(
                    isolate
                )
                    as *mut FactoryBase<Factory>)),
                Handle::<Object>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(Isolate::factory(
                    isolate
                )
                    as *mut FactoryBase<Factory>))
            ),
            isolate
        );
        if is_string(arg_json.deref_object()) {
            has_arg = true;
        }
    }
    let mut arg_type: u8 = 0;
    let mut arg_value: usize = 0;
    if has_arg {
        rt::scoped!(unique_ptr<JsonTraceValue, default_delete<JsonTraceValue>>, traced_value = unique_ptr::<JsonTraceValue, default_delete<JsonTraceValue>>::with_p(rt::new_at(rt::operator_new(size_of::<JsonTraceValue>()) as *mut JsonTraceValue, JsonTraceValue::new(isolate, cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(arg_json)))));
        set_trace_value_unique_ptr::<JsonTraceValue>(
            unique_ptr::<JsonTraceValue, default_delete<JsonTraceValue>>::new_move(&raw mut traced_value),
            &raw mut arg_type,
            &raw mut arg_value,
        );
    }
    let num_args: i32 = if has_arg { 1 } else { 0 };
    add_trace_event_impl(
        phase,
        category_group_enabled,
        MaybeUtf8::deref(name),
        std::ptr::null::<i8>(),
        id as usize,
        NO_ID,
        num_args,
        ARG_NAME.p(),
        &raw const arg_type,
        &raw const arg_value,
        flags,
    );
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).true_value().base.base.base)
}

impl CppBuiltin {
    pub unsafe fn Trace(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // Builtin::Trace(phase, category, name, id, data) : bool
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_trace(args, isolate).base.ptr()
    }
}

/// We support passing one additional trace event argument with the
/// name "data". Any JSON serializable value may be passed.
pub static ARG_NAME: rt::Global<*const i8> = rt::Global::new(c"data".as_ptr());

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/builtins/builtins_trace.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
