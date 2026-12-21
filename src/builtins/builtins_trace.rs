// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-trace.cc

use std::ptr;
use crate::include::v8_platform::ConvertableToTraceFormat;
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray, default_delete, make_unique_with_n, unique_ptr};
use crate::lib::string::string;
use crate::src::base::flags::Flags;
use crate::src::base::logging::check_eq;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::{Isolate, assign_return_failure_on_exception_5, throw_new_error_return_failure};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::json::json_stringifier::json_stringify;
use crate::src::numbers::conversions::double_to_int32;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::is_string;
use crate::src::objects::object_predicates::is_number;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball_predicates::{is_null_or_undefined, is_undefined_object};
use crate::src::objects::string::{String, Utf8EncodingFlag};
use crate::src::objects::tagged::TaggedObject;
use crate::src::objects::union::{JSAny, Number};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::tracing::trace_event::{NO_ID, TraceEventHelper, add_trace_event_impl, set_trace_value_unique_ptr};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeUtf8 {
    /// In the most common cases, the buffer here will be stack allocated.
    /// A heap allocation will only occur if the data is more than MAX_STACK_LENGTH
    /// Given that this is used primarily for trace event categories and names,
    /// the MAX_STACK_LENGTH should be more than enough.
    pub buf: Ptr<u8>,
    pub data: [u8; 100],
    pub allocated: UniquePtrArray<DefaultDeleteArray<[u8; 0]>, u8>,
}

impl MaybeUtf8 {
    #[inline]
    pub unsafe fn destroy(&self) { self.allocated.destroy(); }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, string: DirectHandle<String>) {
        self.m().buf = self.data.p().cast();
        self.m().allocated = UniquePtrArray::<DefaultDeleteArray<[u8; 0]>, u8>::new();
        // String::utf8_length will also flatten the string if necessary.
        let len = String::utf8_length(isolate, string).wrapping_add(1);
        self.allocate_sufficient_space(len);
        let written_length = String::write_utf8(
            isolate,
            string,
            self.buf.cast(),
            len,
            <Flags<Utf8EncodingFlag, i32>>::from_flag_utf8_encoding_flag(Utf8EncodingFlag::NullTerminate),
            Ptr::null(),
        );
        check_eq!(written_length, len, c"written_length == len");
    }

    #[inline]
    pub unsafe fn deref(&self) -> Ptr<i8> { self.buf.cast() }

    #[inline]
    pub unsafe fn allocate_sufficient_space(&self, len: usize) {
        if len.wrapping_add(1) > 100 {
            self.allocated.assign_move(Ptr::to(&mut rt::scoped(make_unique_with_n::<u8>(len.wrapping_add(1))).0));
            self.m().buf = self.allocated.get();
        }
    }
}

impl rt::Destroy for MaybeUtf8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MaybeUtf8) { MaybeUtf8::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonTraceValue {
    pub base: ConvertableToTraceFormat,
    pub data: string,
}

rt::derives!(JsonTraceValue, base: ConvertableToTraceFormat);

impl JsonTraceValue {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<JsonTraceValueVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(JSON_TRACE_VALUE_VTABLE));
        self.data.destroy();
        ConvertableToTraceFormat::destroy(self);
    }

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, object: DirectHandle<String>) -> Self {
        let mut this = Self { base: ConvertableToTraceFormat::new(), data: string::new() };
        this.vptr = Ptr::new(rt::table!(JSON_TRACE_VALUE_VTABLE));
        // object is a JSON string serialized using JSON.stringify() from within
        // the BUILTIN(Trace) method. This may (likely) contain UTF8 values so
        // to grab the appropriate buffer data we have to serialize it out. We
        // hold on to the bits until the append_as_trace_format method is called.
        rt::object!(data = MaybeUtf8::construct(isolate, object));
        this.data.assign_str_2((*data).deref());
        this
    }

    #[inline]
    pub unsafe fn append_as_trace_format(&self, out: Ptr<string>) { out.add_assign(self.data.p()); }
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
    type_info: ptr::null(),
    slots: JsonTraceValueVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        append_as_trace_format: |p0, p1| unsafe { (*p0).append_as_trace_format(Ptr::new(p1)) },
    },
},));

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn get_category_group_enabled(isolate: Ptr<Isolate>, string: DirectHandle<String>) -> Ptr<u8> {
    rt::object!(category = MaybeUtf8::construct(isolate, string));
    TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled((*category).deref())
}

/// Builins::kIsTraceCategoryEnabled(category) : bool
pub unsafe fn builtin_impl_is_trace_category_enabled(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let category = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    if V8_FLAGS.fuzzing.to_value() {
        // Category handling has many CHECKs we don't want to hit.
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base);
    }
    if !is_string(category.deref_object()) {
        throw_new_error_return_failure!(isolate, new_type_error(MessageTemplate::TraceEventCategoryError));
    }
    let enabled = *get_category_group_enabled(isolate, cast::<String, Object, _, _>(category)) != 0;
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).boolean_value(enabled).base.base.base)
}

impl CppBuiltin {
    pub unsafe fn IsTraceCategoryEnabled(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // Builins::kIsTraceCategoryEnabled(category) : bool
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_is_trace_category_enabled(args, isolate).ptr()
    }
}

/// Builtin::Trace(phase, category, name, id, data) : bool
pub unsafe fn builtin_impl_trace(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let phase_arg = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 1));
    let category = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 2));
    let name_arg = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 3));
    let id_arg = DirectHandle::<Object, Handle<Object>>::from_handle(args.at_or_undefined(isolate, 4));
    let data_arg = cast::<JSAny, Object, _, Handle<JSAny>>(args.at_or_undefined(isolate, 5));
    if V8_FLAGS.fuzzing.to_value() {
        // Category handling has many CHECKs we don't want to hit.
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base);
    }
    if !is_string(category.deref_object()) {
        throw_new_error_return_failure!(isolate, new_type_error(MessageTemplate::TraceEventCategoryError));
    }
    let category_group_enabled = get_category_group_enabled(isolate, cast::<String, Object, _, _>(category));
    if *category_group_enabled == 0 {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base);
    }
    if !is_number(phase_arg.deref_object()) {
        throw_new_error_return_failure!(isolate, new_type_error(MessageTemplate::TraceEventPhaseError));
    }
    let phase = double_to_int32(Object::number_value(cast::<Number, Object, _, _>(phase_arg.deref_object()))) as i8;
    if !is_string(name_arg.deref_object()) {
        throw_new_error_return_failure!(isolate, new_type_error(MessageTemplate::TraceEventNameError));
    }
    let mut flags: u32 = 1 << 0;
    let mut id: i32 = 0;
    if !is_null_or_undefined(id_arg.deref_object()) {
        if !is_number(id_arg.deref_object()) {
            throw_new_error_return_failure!(isolate, new_type_error(MessageTemplate::TraceEventIDError));
        }
        flags |= 1 << 1;
        id = double_to_int32(Object::number_value(cast::<Number, Object, _, _>(id_arg.deref_object())));
    }
    let name_str = cast::<String, Object, _, DirectHandle<String>>(name_arg);
    if name_str.length() == 0 {
        throw_new_error_return_failure!(isolate, new_type_error(MessageTemplate::TraceEventNameLengthError));
    }
    rt::object!(name = MaybeUtf8::construct(isolate, name_str));
    // We support passing one additional trace event argument with the
    // name "data". Any JSON serializable value may be passed.
    let mut arg_json = DirectHandle::<Object, Handle<Object>>::new();
    let mut has_arg = false;
    if !is_undefined_object(data_arg.deref().base) {
        // Serializes the data argument as a JSON string, which is then
        // copied into an object. This eliminates duplicated code but
        // could have perf costs. It is also subject to all the same
        // limitations as JSON.stringify() as it relates to circular
        // references and value limitations (e.g. BigInt is not supported).
        assign_return_failure_on_exception_5!(
            isolate,
            arg_json.p(),
            json_stringify(
                isolate,
                data_arg,
                Handle::from_handle(isolate.factory().undefined_value()),
                Handle::from_handle(isolate.factory().undefined_value())
            )
        );
        if is_string(arg_json.deref_object()) {
            has_arg = true;
        }
    }
    let mut arg_type: u8 = 0;
    let mut arg_value: usize = 0;
    if has_arg {
        rt::scoped!(unique_ptr<JsonTraceValue, default_delete<JsonTraceValue>>, traced_value = unique_ptr::<JsonTraceValue, default_delete<JsonTraceValue>>::with_ptr(rt::new_at(rt::operator_new(size_of::<JsonTraceValue>()).cast::<JsonTraceValue>(), JsonTraceValue::new(isolate, cast::<String, Object, _, _>(arg_json)))));
        set_trace_value_unique_ptr(unique_ptr::new_move(traced_value.p()), arg_type.p(), arg_value.p());
    }
    let num_args: i32 = if has_arg { 1 } else { 0 };
    add_trace_event_impl(
        phase,
        category_group_enabled,
        (*name).deref(),
        Ptr::null(),
        id as usize,
        NO_ID,
        num_args,
        ARG_NAME.p(),
        arg_type.p(),
        arg_value.p(),
        flags,
    );
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).true_value().base.base.base)
}

impl CppBuiltin {
    pub unsafe fn Trace(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // Builtin::Trace(phase, category, name, id, data) : bool
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_trace(args, isolate).ptr()
    }
}

/// We support passing one additional trace event argument with the
/// name "data". Any JSON serializable value may be passed.
pub static ARG_NAME: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"data".as_ptr()));

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/builtins/builtins_trace.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
