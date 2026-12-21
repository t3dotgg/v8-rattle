// Copyright 2006-2008 the V8 project authors. All rights reserved.
// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/messages.cc, src/execution/messages.h

use crate::include::v8_isolate;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::{NULL_MAYBE, just};
use crate::include::v8_value::Value;
use crate::lib::array::array_2;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray};
use crate::lib::string_view::string_view;
use crate::src::api::api::Utils;
use crate::src::ast::prettyprinter::{CallPrinter, ErrorHint, SpreadErrorInArgsHint};
use crate::src::base::logging::{fatal_no_security_impact, unreachable, v8_fatal};
use crate::src::base::macros::{Use, use_2};
use crate::src::base::strong_alias::{AllowAllocation, ReportStatisticsMode};
use crate::src::base::vector::{Vector, vector_of_initializer_list, vector_of_object, vector_of_with_size};
use crate::src::common::assert_scope::DisallowJavascriptExecution;
use crate::src::common::globals::{AllocationHint, AllocationType, NewJSObjectType, ShouldThrow, StoreOrigin};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::execution::Execution;
use crate::src::execution::frames::{FrameSummaries, JavaScriptStackFrameIterator};
use crate::src::execution::isolate::{
    ExceptionScope, Isolate, StackLimitCheck, assign_return_on_exception, assign_return_on_exception_2,
    assign_return_on_exception_3, assign_return_on_exception_6, maybe_return, return_on_exception,
    return_on_exception_2, throw_new_error_4,
};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{
    DirectHandle, Handle, HandleScope, Handle_2, direct_handle_tagged, handle, indirect_handle_with_isolate,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle, indirect_handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::{FactoryBase, NumberCacheMode};
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::call_site_info::{CallSiteInfo, CallSiteInfoFields, serialize_call_site_info};
use crate::src::objects::casting::{CastTraitsImpl, cast, try_cast_direct_handle};
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::debug_objects::{ErrorStackData, StackTraceInfo};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_array::{ArrayList, DEFAULT_MODE, FixedArray};
use crate::src::objects::foreign::Foreign;
use crate::src::objects::heap_object::{
    is_error_stack_data, is_fixed_array, is_js_error, is_js_error_heap_object, is_js_function,
    is_js_global_object_heap_object, is_js_object, is_js_receiver, is_script, is_string,
};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSGlobalObject, JSMessageObject, JSObject, JSReceiver};
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration};
use crate::src::objects::map::is_primitive;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::object_predicates::is_number;
use crate::src::objects::objects::{CastTraitsJSReceiver, Object, WriteBarrierMode, is_access_check_needed_heap_object};
use crate::src::objects::oddball_predicates::{
    is_false_object, is_null_object, is_null_or_undefined, is_the_hole_object, is_true_object, is_undefined,
    is_undefined_object,
};
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::property_details::DONT_ENUM;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::union::{JSAny, UnionStringFunctionTemplateInfo};
use crate::src::parsing::parse_info::{
    ParseInfo, ReusableUnoptimizedCompileState, UnoptimizedCompileFlags, UnoptimizedCompileState,
};
use crate::src::parsing::parsing::parse_any;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::strings::string_builder::IncrementalStringBuilder;
use crate::src::utils::utils::printf;
use rt::{Place as _, Ptr, Text as _};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_internal::MESSAGE_LISTENER_TAG;
#[cfg(not(feature = "libv8.so"))]
use crate::src::api::api::to_c_data;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MessageLocation {
    pub script: Handle_2<Script>,
    pub start_pos: i32,
    pub end_pos: i32,
    pub bytecode_offset: i32,
    pub shared: Handle_2<SharedFunctionInfo>,
}

impl MessageLocation {
    #[inline]
    pub unsafe fn script(&self) -> Handle_2<Script> { self.script }

    #[inline]
    pub unsafe fn start_pos(&self) -> i32 { self.start_pos }

    #[inline]
    pub unsafe fn end_pos(&self) -> i32 { self.end_pos }

    #[inline]
    pub unsafe fn bytecode_offset(&self) -> i32 { self.bytecode_offset }

    #[inline]
    pub unsafe fn shared(&self) -> Handle_2<SharedFunctionInfo> { self.shared }
}

/// Determines how stack trace collection skips frames.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FrameSkipMode {
    /// Unconditionally skips the first frame. Used e.g. when the Error constructor
    /// is called, in which case the first frame is always a BUILTIN_EXIT frame.
    SKIP_FIRST,
    /// Skip all frames until a specified caller function is seen.
    SKIP_UNTIL_SEEN,
    SKIP_NONE,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ErrorUtils {
    pub _empty: u8,
}

/// |kDisabled| is useful when you don't need the stack information at all, for
/// example when creating a deserialized error.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StackTraceCollection {
    Enabled,
    Disabled,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ToStringMessageSource {
    PreferOriginalMessage,
    CurrentMessageProperty,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackPropertyLookupResult {
    /// The holder of the |error_stack_symbol| or empty handle.
    pub error_stack_symbol_holder: MaybeDirectHandle<JSObject>,
    /// The value of the |error_stack_symbol| property or |undefined_value|.
    pub error_stack: Handle<Object>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MessageFormatter {
    pub _empty: u8,
}

/// A message handler is a convenience interface for accessing the list
/// of message listeners registered in an environment
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MessageHandler {
    pub _empty: u8,
}

impl MessageLocation {
    /// Constructors for when source positions are already known.
    /// TODO(delphick): Collapse to a single constructor with a default parameter
    /// when we stop using the GCC that requires this separation.
    pub unsafe fn construct_with_script(&self, script: Handle_2<Script>, start_pos: i32, end_pos: i32) {
        self.m().script = script;
        self.m().start_pos = start_pos;
        self.m().end_pos = end_pos;
        self.m().bytecode_offset = -1;
        self.m().shared = Handle_2::<SharedFunctionInfo>::new();
    }

    pub unsafe fn construct_with_script_and_shared_and_start_pos(
        &self,
        script: Handle_2<Script>,
        start_pos: i32,
        end_pos: i32,
        shared: Handle_2<SharedFunctionInfo>,
    ) {
        self.m().script = script;
        self.m().start_pos = start_pos;
        self.m().end_pos = end_pos;
        self.m().bytecode_offset = -1;
        self.m().shared = shared;
    }

    /// Constructor for when source positions were not collected but which can be
    /// reconstructed from the SharedFunctionInfo and bytecode offset.
    pub unsafe fn construct_with_script_and_shared(
        &self,
        script: Handle_2<Script>,
        shared: Handle_2<SharedFunctionInfo>,
        bytecode_offset: i32,
    ) {
        self.m().script = script;
        self.m().start_pos = -1;
        self.m().end_pos = -1;
        self.m().bytecode_offset = bytecode_offset;
        self.m().shared = shared;
    }

    pub unsafe fn construct(&self) {
        self.m().script = Handle_2::<Script>::new();
        self.m().start_pos = -1;
        self.m().end_pos = -1;
        self.m().bytecode_offset = -1;
        self.m().shared = Handle_2::<SharedFunctionInfo>::new();
    }
}

impl MessageHandler {
    /// If no message listeners have been registered this one is called
    /// by default.
    pub unsafe fn default_message_report(
        isolate: Ptr<Isolate>,
        loc: Ptr<MessageLocation>,
        message_obj: DirectHandle<Object, Handle<Object>>,
    ) {
        rt::scoped!(
            UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
            str_ = Self::get_localized_message(isolate, message_obj)
        );
        if loc.is_null() {
            printf(c"%s\n".p(), rt::va!(str_.get()));
        } else {
            let _scope = rt::scoped(HandleScope::new(isolate));
            let data = DirectHandle::<Object, Handle<Object>>::with_object_object(loc.script().name(), isolate);
            rt::scoped!(
                UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
                data_str = UniquePtrArray::<DefaultDeleteArray<[i8; 0]>, i8>::new()
            );
            if is_string(data.deref_object()) {
                data_str.assign_move(Ptr::to(
                    &mut rt::scoped(cast::<String, Object, _, DirectHandle<String>>(data).to_c_string(Ptr::null())).0,
                ));
            }
            printf(
                c"%s:%i: %s\n".p(),
                rt::va!(
                    if data_str.to_bool() { data_str.get() } else { c"<unknown>".p() },
                    loc.start_pos(),
                    str_.get()
                ),
            );
        }
    }

    pub unsafe fn make_message_object(
        isolate: Ptr<Isolate>,
        message: MessageTemplate,
        location: Ptr<MessageLocation>,
        argument: DirectHandle<Object, Handle<Object>>,
        stack_trace: DirectHandle<StackTraceInfo>,
    ) -> Handle_2<JSMessageObject> {
        let mut start: i32 = -1;
        let mut end: i32 = -1;
        let mut bytecode_offset: i32 = -1;
        let mut script_handle = <DirectHandle<Script>>::from_handle(isolate.factory().empty_script());
        let mut shared_info = <DirectHandle<SharedFunctionInfo>>::new();
        if !location.is_null() && !V8_FLAGS.correctness_fuzzer_suppressions.to_value() {
            start = location.start_pos();
            end = location.end_pos();
            script_handle = <DirectHandle<Script>>::from_handle(location.script());
            bytecode_offset = location.bytecode_offset();
            shared_info = <DirectHandle<SharedFunctionInfo>>::from_handle(location.shared());
        }
        isolate.factory().new_js_message_object(
            message,
            argument,
            start,
            end,
            shared_info,
            bytecode_offset,
            script_handle,
            stack_trace,
        )
    }

    pub unsafe fn report_message(
        isolate: Ptr<Isolate>,
        loc: Ptr<MessageLocation>,
        message: DirectHandle<JSMessageObject>,
    ) {
        let api_message_obj = Utils::message_to_local_object(
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_message_object(message),
        );
        if api_message_obj.error_level() != v8_isolate::Isolate::MESSAGE_ERROR as i32 {
            Self::report_message_no_exceptions(
                isolate,
                loc,
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_message_object(message),
                Local::new(),
            );
            return;
        }
        // We are calling into embedder's code which can throw exceptions.
        // Thus we need to save current exception state, reset it to the clean one
        // and ignore scheduled exceptions callbacks can throw.

        // We pass the exception object into the message handler callback though.
        let mut exception =
            DirectHandle::<Object, Handle<Object>>::from_handle_undefined(isolate.factory().undefined_value());
        if isolate.has_exception() {
            exception = direct_handle_tagged::<Object, _, Handle<Object>>(isolate.exception(), isolate);
        }
        let _exception_scope = rt::scoped(ExceptionScope::new(isolate));
        isolate.clear_pending_message();
        // Turn the exception on the message into a string if it is an object.
        if is_js_object(message.argument()) {
            let _scope = rt::scoped(HandleScope::new(isolate));
            let argument = DirectHandle::<Object, Handle<Object>>::with_object_object(message.argument(), isolate);
            let mut stringified = DirectHandle::<Object, Handle<Object>>::new();
            // Make sure we don't leak uncaught internally generated Error objects.
            let maybe_stringified: MaybeDirectHandle<Object> = if is_js_error(argument.deref_object()) {
                MaybeDirectHandle::<Object>::from_direct_handle_string(Object::no_side_effects_to_string(
                    isolate, argument,
                ))
            } else {
                rt::object!(catcher = TryCatch::construct(isolate.cast()));
                catcher.set_verbose(false);
                catcher.set_capture_message(false);
                MaybeDirectHandle::<Object>::from_maybe_direct_handle(Object::to_string_object_direct_handle(
                    isolate, argument,
                ))
            };
            if !maybe_stringified.to_handle_direct_handle_ptr(stringified.p()) {
                isolate.clear_pending_message();
                stringified = DirectHandle::<Object, Handle<Object>>::from_handle_internalized_string(
                    isolate.factory().exception_string(),
                );
            }
            message.set_argument(stringified.deref_object(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
        let api_exception_obj = Utils::to_local_object(exception);
        Self::report_message_no_exceptions(
            isolate,
            loc,
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_message_object(message),
            api_exception_obj,
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn report_message_no_exceptions(
        isolate: Ptr<Isolate>,
        loc: Ptr<MessageLocation>,
        message: DirectHandle<Object, Handle<Object>>,
        api_exception_obj: Local<Value>,
    ) {
        let api_message_obj = Utils::message_to_local_object(message);
        let error_level = api_message_obj.error_level();
        let global_listeners = <DirectHandle<ArrayList>>::from_handle(isolate.factory().message_listeners());
        let global_length = *Ptr::to(&mut global_listeners.ulength()).value_move();
        if global_length == 0 {
            Self::default_message_report(isolate, loc, message);
        } else {
            for i in 0..global_length {
                let _scope = rt::scoped(HandleScope::new(isolate));
                if is_undefined_object(global_listeners.get(i)) {
                    continue;
                }
                let listener = cast::<FixedArray, Object, _, Tagged<FixedArray>>(global_listeners.get(i));
                let callback_obj = cast::<Foreign, Object, _, Tagged<Foreign>>(listener.get(0));
                let message_levels = Smi::to_int(listener.get(2));
                if (message_levels & error_level) == 0 {
                    continue;
                }
                let callback = to_c_data::<{ MESSAGE_LISTENER_TAG }, usize>(
                    isolate,
                    TaggedObject::from_tagged_impl(callback_obj.base.base),
                );
                let callback_data =
                    DirectHandle::<Object, Handle<Object>>::with_object_object(listener.get(1), isolate);
                // Do not allow exceptions to propagate.
                rt::object!(try_catch = TryCatch::construct(isolate.cast()));
                rt::known(callback)(
                    rt::same_bytes(api_message_obj),
                    rt::same_bytes::<Local<Value>, usize>(if is_undefined_object(callback_data.deref_object()) {
                        api_exception_obj
                    } else {
                        Utils::to_local_object(callback_data)
                    }),
                );
            }
        }
    }

    pub unsafe fn get_message(
        isolate: Ptr<Isolate>,
        data: DirectHandle<Object, Handle<Object>>,
    ) -> DirectHandle<String> {
        let message = cast::<JSMessageObject, Object, _, DirectHandle<JSMessageObject>>(data);
        let arg = DirectHandle::<Object, Handle<Object>>::with_object_object(message.argument(), isolate);
        let mut t = rt::room!([DirectHandle<Object, Handle<Object>>; 1]);
        MessageFormatter::format(
            isolate,
            message.type_(),
            if is_the_hole_object(arg.deref_object()) {
                Vector::<DirectHandle<Object, Handle<Object>>>::new()
            } else {
                t = [arg];
                vector_of_initializer_list(initializer_list::<DirectHandle<Object, Handle<Object>>>::of(t.p().raw()))
            },
        )
    }

    pub unsafe fn get_localized_message(
        isolate: Ptr<Isolate>,
        data: DirectHandle<Object, Handle<Object>>,
    ) -> UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8> {
        let _scope = rt::scoped(HandleScope::new(isolate));
        Self::get_message(isolate, data).to_c_string(Ptr::null())
    }
}

/// Convert the raw frames as written by Isolate::capture_simple_stack_trace into
/// a JSArray of JSCallSite objects.
pub unsafe fn get_stack_frames(
    isolate: Ptr<Isolate>,
    raw_data_for_call_site_infos: DirectHandle<FixedArray>,
) -> MaybeDirectHandle<JSArray> {
    let frame_count =
        *Ptr::to(&mut raw_data_for_call_site_infos.ulength()).value_move() / CallSiteInfoFields::Count as u32;
    let constructor = <DirectHandle<JSFunction>>::from_handle(isolate.callsite_function());
    let sites = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
        frame_count,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    for i in 0..frame_count {
        let frame = CallSiteInfo::construct_from_raw_data(isolate, raw_data_for_call_site_infos, i as i32);
        let mut site = <DirectHandle<JSObject>>::new();
        if !JSObject::make(
            constructor,
            DirectHandle::from_direct_handle_js_function(constructor),
            DirectHandle::from_handle(Handle_2::<AllocationSite>::null()),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        )
        .to_direct_handle_direct_handle_ptr(site.p())
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        return_on_exception!(JSObject::set_own_property_ignore_attributes(
            site,
            DirectHandle::from_handle_symbol(isolate.factory().call_site_info_symbol()),
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_call_site_info(frame),
            DONT_ENUM
        ));
        sites.set_value(i, TaggedObject::from_tagged_impl(site.deref().base.base), DEFAULT_MODE);
    }
    MaybeDirectHandle::from_handle::<JSArray, _>(isolate.factory().new_js_array_with_elements(
        DirectHandle::from_direct_handle_fixed_array(sites),
        ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
        AllocationType::Young,
    ))
}

pub unsafe fn append_error_string(
    isolate: Ptr<Isolate>,
    error: DirectHandle<Object, Handle<Object>>,
    builder: Ptr<IncrementalStringBuilder>,
) -> MaybeDirectHandle<Object> {
    rt::object!(try_catch = TryCatch::construct(isolate.cast()));
    try_catch.set_verbose(false);
    try_catch.set_capture_message(false);
    let mut err_str = MaybeDirectHandle::from_maybe_handle(ErrorUtils::to_string(
        isolate,
        cast::<Object, Object, _, _>(error),
        ToStringMessageSource::PreferOriginalMessage,
    ));
    if err_str.is_null() {
        // Error.toString threw. Try to return a string representation of the thrown
        // exception instead.

        rt::dcheck!(isolate.has_exception());
        if isolate.is_execution_terminating() {
            return MaybeDirectHandle::new();
        }
        let exception = DirectHandle::<Object, Handle<Object>>::with_object_object(isolate.exception(), isolate);
        try_catch.reset();
        err_str = MaybeDirectHandle::from_maybe_handle(ErrorUtils::to_string(
            isolate,
            exception,
            ToStringMessageSource::PreferOriginalMessage,
        ));
        if err_str.is_null() {
            // Formatting the thrown exception threw again, give up.
            rt::dcheck!(isolate.has_exception());
            if isolate.is_execution_terminating() {
                return MaybeDirectHandle::new();
            }
            builder.append_c_string_literal::<8, 8>(Ptr::new(rt::literal(b"<error>\0")));
        } else {
            // Formatted thrown exception successfully, append it.
            builder.append_c_string_literal::<9, 9>(Ptr::new(rt::literal(b"<error: \0")));
            builder.append_string_string(err_str.to_handle_checked());
            builder.append_character(b'>');
        }
    } else {
        builder.append_string_string(err_str.to_handle_checked());
    }
    MaybeDirectHandle::from_direct_handle_2(error)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrepareStackTraceScope {
    pub isolate: Ptr<Isolate>,
}

impl PrepareStackTraceScope {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self {
        let this = Self { isolate };
        rt::dcheck!(!this.isolate.formatting_stack_trace());
        this.isolate.set_formatting_stack_trace(true);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.isolate.set_formatting_stack_trace(false); }
}

impl rt::Destroy for PrepareStackTraceScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut PrepareStackTraceScope) { PrepareStackTraceScope::destroy(&*this) }
}

impl ErrorUtils {
    /// Formats a textual stack trace from the given structured stack trace.
    /// Note that this can call arbitrary JS code through Error.prepareStackTrace.
    pub unsafe fn format_stack_trace(
        isolate: Ptr<Isolate>,
        error: DirectHandle<JSObject>,
        raw_stack: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<JSAny> {
        if V8_FLAGS.correctness_fuzzer_suppressions.to_value() {
            return MaybeDirectHandle::from_handle::<InternalizedString, _>(isolate.factory().empty_string());
        }
        rt::dcheck!(is_fixed_array(raw_stack.deref_object()));
        let raw_data_for_call_site_infos = cast::<FixedArray, Object, _, DirectHandle<FixedArray>>(raw_stack);
        let in_recursion = isolate.formatting_stack_trace();
        let has_overflowed = StackLimitCheck::new(isolate).has_overflowed();
        let mut error_context = <DirectHandle<NativeContext>>::new();
        if !in_recursion
            && !has_overflowed
            && error.get_creation_context_with_isolate(isolate).to_handle(error_context.p())
        {
            if isolate.has_prepare_stack_trace_callback() {
                let _scope = rt::scoped(PrepareStackTraceScope::new(isolate));
                let mut sites = <DirectHandle<JSArray>>::new();
                assign_return_on_exception!(sites.p(), get_stack_frames(isolate, raw_data_for_call_site_infos));
                let mut result = DirectHandle::<Object, Handle<Object>>::new();
                // DCHECK((isolate)->has_exception());
                assign_return_on_exception_6!(
                    result.p(),
                    isolate.run_prepare_stack_trace_callback(error_context, error, sites)
                );
                return MaybeDirectHandle::from_direct_handle_2(cast::<
                    JSAny,
                    Object,
                    _,
                    DirectHandle<JSAny, Handle<JSAny>>,
                >(result));
            } else {
                let global_error = <DirectHandle<JSFunction>>::with_object(error_context.error_function(), isolate);
                // If there's a user-specified "prepareStackTrace" function, call it on
                // the frames and use its result.

                let mut prepare_stack_trace = DirectHandle::<Object, Handle<Object>>::new();
                assign_return_on_exception_2!(
                    prepare_stack_trace.p(),
                    JSReceiver::get_property_str(
                        isolate,
                        DirectHandle::from_direct_handle_js_function(global_error),
                        c"prepareStackTrace".p()
                    )
                );
                if is_js_function(prepare_stack_trace.deref_object()) {
                    let _scope = rt::scoped(PrepareStackTraceScope::new(isolate));
                    isolate.count_usage(UseCounterFeature::ErrorPrepareStackTrace);
                    let mut sites = <DirectHandle<JSArray>>::new();
                    assign_return_on_exception!(sites.p(), get_stack_frames(isolate, raw_data_for_call_site_infos));
                    let mut args = array_2::new();
                    if is_js_global_object_heap_object(error.deref().base) {
                        // Pass global proxy instead of global object.
                        *args.index_mut(0).m() =
                            DirectHandle::from_direct_handle_js_global_proxy(direct_handle_tagged(
                                cast::<JSGlobalObject, JSObject, _, Tagged<JSGlobalObject>>(error.deref())
                                    .global_proxy(),
                                isolate,
                            ));
                    } else {
                        *args.index_mut(0).m() = DirectHandle::from_direct_handle_js_object(error);
                    }
                    *args.index_mut(1).m() = DirectHandle::from_direct_handle_js_array(sites);
                    let mut result = DirectHandle::<Object, Handle<Object>>::new();
                    assign_return_on_exception_2!(
                        result.p(),
                        Execution::call(
                            isolate,
                            prepare_stack_trace,
                            DirectHandle::from_direct_handle_js_function(global_error),
                            vector_of_object(args.p()).to_vector()
                        )
                    );
                    return MaybeDirectHandle::from_direct_handle_2(cast::<
                        JSAny,
                        Object,
                        _,
                        DirectHandle<JSAny, Handle<JSAny>>,
                    >(result));
                }
            }
        }
        // Otherwise, run our internal formatting logic.
        rt::local!(builder = IncrementalStringBuilder::construct(isolate));
        return_on_exception!(append_error_string(isolate, DirectHandle::from_direct_handle_js_object(error), builder));
        let elems_len =
            *Ptr::to(&mut raw_data_for_call_site_infos.ulength()).value_move() / CallSiteInfoFields::Count as u32;
        for i in 0..elems_len {
            builder.append_c_string_literal::<9, 9>(Ptr::new(rt::literal(b"\n    at \0")));
            let frame = CallSiteInfo::construct_from_raw_data(isolate, raw_data_for_call_site_infos, i as i32);
            // TODO(marja): Avoid CallSiteInfo creation since we serialize it right
            // away.
            rt::object!(try_catch = TryCatch::construct(isolate.cast()));
            serialize_call_site_info(isolate, frame, builder);
            if isolate.has_exception() {
                // CallSite.toString threw. Parts of the current frame might have been
                // stringified already regardless. Still, try to append a string
                // representation of the thrown exception.

                let exception =
                    DirectHandle::<Object, Handle<Object>>::with_object_object(isolate.exception(), isolate);
                try_catch.reset();
                let exception_string = MaybeDirectHandle::from_maybe_handle(Self::to_string(
                    isolate,
                    exception,
                    ToStringMessageSource::CurrentMessageProperty,
                ));
                if exception_string.is_null() {
                    // Formatting the thrown exception threw again, give up.

                    builder.append_c_string_literal::<8, 8>(Ptr::new(rt::literal(b"<error>\0")));
                } else {
                    // Formatted thrown exception successfully, append it.
                    builder.append_c_string_literal::<9, 9>(Ptr::new(rt::literal(b"<error: \0")));
                    builder.append_string_string(exception_string.to_handle_checked());
                    builder.append_c_string_literal::<8, 8>(Ptr::new(rt::literal(b"<error>\0")));
                }
            }
        }
        MaybeDirectHandle::from_maybe_direct_handle(builder.finish(ShouldThrow::ThrowOnError))
    }
}

impl MessageFormatter {
    pub unsafe fn format(
        isolate: Ptr<Isolate>,
        index: MessageTemplate,
        args: Vector<DirectHandle<Object, Handle<Object>>>,
    ) -> DirectHandle<String> {
        let mut arg_strings = rt::room!([DirectHandle<String>; 3]);
        rt::construct_array(arg_strings.p().cast::<DirectHandle<String>>(), rt::len(arg_strings.p()), |e_1| {
            *e_1.m() = <DirectHandle<String>>::new()
        });
        // DCHECK_LE(args.size(), MAX_ARGS);
        for i in 0..args.size() {
            // DCHECK(!args[i].is_null());
            *arg_strings.p().cast::<DirectHandle<String>>().add(i).m() =
                Object::no_side_effects_to_string(isolate, *args.index(i));
        }
        rt::object!(try_catch = TryCatch::construct(isolate.cast()));
        try_catch.set_verbose(false);
        try_catch.set_capture_message(false);
        let maybe_result_string = Self::try_format(
            isolate,
            index,
            vector_of_with_size::<DirectHandle<String>>(arg_strings.p().cast(), args.size()).to_vector(),
        );
        let mut result_string = Handle_2::<String>::new();
        if !maybe_result_string.to_handle(result_string.p()) {
            rt::dcheck!(isolate.has_exception());
            return DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::internalize_string(
                &*isolate.factory(),
                string_view::of(c"<error>"),
            ));
        }
        // A string that has been obtained from JS code in this way is
        // likely to be a complicated ConsString of some sort.  We flatten it
        // here to improve the efficiency of converting it to a C string and
        // other operations that are likely to take place (see get_localized_message
        // for example).
        DirectHandle::from_handle(String::flatten_isolate_string_handle(isolate, result_string, AllocationType::Young))
    }

    pub unsafe fn template_string(index: MessageTemplate) -> Ptr<i8> {
        match index {
            MessageTemplate::None => Ptr::new(rt::EMPTY.as_ptr()),
            MessageTemplate::ConflictingPrivateName => c"Operation is ambiguous because there are more than one private name'%' on the object".p(),
            MessageTemplate::CyclicProto => c"Cyclic __proto__ value".p(),
            MessageTemplate::Debugger => c"Debugger: %".p(),
            MessageTemplate::DebuggerLoading => c"Error loading debugger".p(),
            MessageTemplate::DefaultOptionsMissing => c"Internal % error. Default options are missing.".p(),
            MessageTemplate::DeletePrivateField => c"Private fields can not be deleted".p(),
            MessageTemplate::PlaceholderOnly => c"%".p(),
            MessageTemplate::UncaughtException => c"Uncaught %".p(),
            MessageTemplate::Unsupported => c"Not supported".p(),
            MessageTemplate::WrongServiceType => c"Internal error, wrong service type: %".p(),
            MessageTemplate::WrongValueType => c"Internal error. Wrong value type.".p(),
            MessageTemplate::IcuError => c"Internal error. Icu error.".p(),
            MessageTemplate::TargetNonFunction => c"% was called on %, which is % and not a function".p(),
            MessageTemplate::ArgumentsDisallowedInInitializerAndStaticBlock => c"'arguments' is not allowed in class field initializer or static initialization block".p(),
            MessageTemplate::ArgumentIsNonObject => c"% argument must be an object".p(),
            MessageTemplate::ArgumentIsNonString => c"% argument must be a string".p(),
            MessageTemplate::ArrayBufferDetachKeyDoesntMatch => c"Provided key doesn't match [[ArrayBufferDetachKey]]".p(),
            MessageTemplate::ArrayBufferTooShort => c"Derived ArrayBuffer constructor created a buffer which was too small".p(),
            MessageTemplate::ArrayBufferSpeciesThis => c"ArrayBuffer subclass returned this from species constructor".p(),
            MessageTemplate::AwaitNotInAsyncContext => c"await is only valid in async functions and the top level bodies of modules".p(),
            MessageTemplate::AwaitNotInDebugEvaluate => c"await can not be used when evaluating code while paused in the debugger".p(),
            MessageTemplate::AtomicsOperationNotAllowed => c"% cannot be called in this context".p(),
            MessageTemplate::BadRoundingType => c"RoundingType is not fractionDigits".p(),
            MessageTemplate::BadSortComparisonFunction => c"The comparison function must be either a function or undefined: %".p(),
            MessageTemplate::BigIntFromNumber => c"The number % cannot be converted to a BigInt because it is not an integer".p(),
            MessageTemplate::BigIntFromObject => c"Cannot convert % to a BigInt".p(),
            MessageTemplate::BigIntMixedTypes => c"Cannot mix BigInt and other types, use explicit conversions".p(),
            MessageTemplate::BigIntSerializeJSON => c"Do not know how to serialize a BigInt".p(),
            MessageTemplate::BigIntShr => c"BigInts have no unsigned right shift, use >> instead".p(),
            MessageTemplate::BigIntToNumber => c"Cannot convert a BigInt value to a number".p(),
            MessageTemplate::CalledNonCallable => c"% is not a function".p(),
            MessageTemplate::CalledOnNonObject => c"% called on non-object".p(),
            MessageTemplate::CalledOnNullOrUndefined => c"% called on null or undefined".p(),
            MessageTemplate::CallShadowRealmEvaluateThrew => c"ShadowRealm evaluate threw (%)".p(),
            MessageTemplate::CallSiteExpectsFunction => c"CallSite expects wasm object as first or function as second argument, got <%, %>".p(),
            MessageTemplate::CallSiteMethod => c"CallSite method % expects CallSite as receiver".p(),
            MessageTemplate::CallSiteMethodCrossedShadowRealmBoundary => c"CallSite method % cannot access objects across ShadowRealm boundary".p(),
            MessageTemplate::CallWrappedFunctionThrew => c"WrappedFunction threw (%)".p(),
            MessageTemplate::CannotBeShared => c"% cannot be shared".p(),
            MessageTemplate::CannotConvertToPrimitive => c"Cannot convert object to primitive value".p(),
            MessageTemplate::CannotPreventExt => c"Cannot prevent extensions".p(),
            MessageTemplate::CannotFreeze => c"Cannot freeze".p(),
            MessageTemplate::CannotFreezeArrayBufferView => c"Cannot freeze array buffer views with elements".p(),
            MessageTemplate::CannotSeal => c"Cannot seal".p(),
            MessageTemplate::CannotSealArrayBufferView => c"Cannot seal array buffer views with elements".p(),
            MessageTemplate::CannotWrap => c"Cannot wrap target callable (%)".p(),
            MessageTemplate::CircularStructure => c"Converting circular structure to JSON%".p(),
            MessageTemplate::ConstructAbstractClass => c"Abstract class % not directly constructable".p(),
            MessageTemplate::ConstAssign => c"Assignment to constant variable.".p(),
            MessageTemplate::ConstructorClassField => c"Classes may not have a field named 'constructor'".p(),
            MessageTemplate::ConstructorNonCallable => c"Class constructor % cannot be invoked without 'new'".p(),
            MessageTemplate::AnonymousConstructorNonCallable => c"Class constructors cannot be invoked without 'new'".p(),
            MessageTemplate::ConstructorNotFunction => c"Constructor % requires 'new'".p(),
            MessageTemplate::ConstructorNotReceiver => c"The .constructor property is not an object".p(),
            MessageTemplate::CurrencyCode => c"Currency code is required with currency style.".p(),
            MessageTemplate::CyclicModuleDependency => c"Detected cycle while resolving name '%' in '%'".p(),
            MessageTemplate::DataViewNotArrayBuffer => c"First argument to DataView constructor must be an ArrayBuffer".p(),
            MessageTemplate::DateType => c"this is not a Date object.".p(),
            MessageTemplate::DebuggerFrame => c"Debugger: Invalid frame index.".p(),
            MessageTemplate::DebuggerType => c"Debugger: Parameters have wrong types.".p(),
            MessageTemplate::DeclarationMissingInitializer => c"Missing initializer in % declaration".p(),
            MessageTemplate::DefineDisallowed => c"Cannot define property %, object is not extensible".p(),
            MessageTemplate::TypedArrayDetachedErrorOperation => c"Cannot perform % on a detached ArrayBuffer".p(),
            MessageTemplate::TypedArrayOOBErrorOperation => c"Cannot perform % out-of-bounds of the ArrayBuffer".p(),
            MessageTemplate::TypedArrayValidateErrorOperation => c"Cannot perform % on a detached or out-of-bounds ArrayBuffer".p(),
            MessageTemplate::TypedArrayValidateWriteErrorOperation => if V8_FLAGS.js_immutable_arraybuffer.to_value() { c"Cannot perform % on a detached or out-of-bounds or immutable ArrayBuffer".p() } else { c"Cannot perform % on a detached or out-of-bounds ArrayBuffer".p() }
            MessageTemplate::TypedArrayImmutableBufferErrorOperation => c"Cannot perform % on an immutable ArrayBuffer".p(),
            MessageTemplate::DoNotUse => c"Do not use %; %".p(),
            MessageTemplate::DuplicateTemplateProperty => c"Object template has duplicate property '%'".p(),
            MessageTemplate::ExtendsValueNotConstructor => c"Class extends value % is not a constructor or null".p(),
            MessageTemplate::FirstArgumentNotRegExp => c"First argument to % must not be a regular expression".p(),
            MessageTemplate::FunctionBind => c"Bind must be called on a function".p(),
            MessageTemplate::GeneratorRunning => c"Generator is already running".p(),
            MessageTemplate::IllegalInvocation => c"Illegal invocation".p(),
            MessageTemplate::ImmutablePrototypeSet => c"Immutable prototype object '%' cannot have their prototype set".p(),
            MessageTemplate::ImportAttributesDuplicateKey => c"Import attribute has duplicate key '%'".p(),
            MessageTemplate::ImportCallNotNewExpression => c"Cannot use new with import".p(),
            MessageTemplate::ImportOutsideModule => c"Cannot use import statement outside a module".p(),
            MessageTemplate::ImportMetaOutsideModule => c"Cannot use 'import.meta' outside a module".p(),
            MessageTemplate::ImportMissingSpecifier => c"import() requires a specifier".p(),
            MessageTemplate::ImportShadowRealmRejected => c"Cannot import in ShadowRealm (%)".p(),
            MessageTemplate::IncompatibleMethodReceiver => c"Method % called on incompatible receiver %".p(),
            MessageTemplate::InstanceofNonobjectProto => c"Function has non-object prototype '%' in instanceof check".p(),
            MessageTemplate::InvalidArgument => c"invalid_argument".p(),
            MessageTemplate::InvalidArgumentForTemporal => c"Invalid argument for Temporal %".p(),
            MessageTemplate::InvalidOption => c"invalid option %".p(),
            MessageTemplate::InvalidInOperatorUse => c"Cannot use 'in' operator to search for '%' in %".p(),
            MessageTemplate::InvalidRawJsonValue => c"Invalid value for JSON.rawJSON".p(),
            MessageTemplate::InvalidRegExpExecResult => c"RegExp exec method returned something other than an Object or null".p(),
            MessageTemplate::InvalidUnit => c"Invalid unit argument for %() '%'".p(),
            MessageTemplate::IsNotNumber => c"Type of '%' must be 'number', found '%'".p(),
            MessageTemplate::IterableYieldedNonString => c"Iterable yielded % which is not a string".p(),
            MessageTemplate::IteratorReduceNoInitial => c"Reduce of a done iterator with no initial value".p(),
            MessageTemplate::IteratorResultNotAnObject => c"Iterator result % is not an object".p(),
            MessageTemplate::InvalidIteratorZipMode => c"% mode must be 'shortest', 'longest', or 'strict'".p(),
            MessageTemplate::IteratorZipStrictMismatch => c"Iterators passed to % in 'strict' mode must have the same length".p(),
            MessageTemplate::SpreadIteratorSymbolNonCallable => c"Spread syntax requires ...iterable[Symbol.iterator] to be a function".p(),
            MessageTemplate::FirstArgumentIteratorSymbolNonCallable => c"% requires that the property of the first argument, items[Symbol.iterator], when exists, be a function".p(),
            MessageTemplate::FirstArgumentAsyncIteratorSymbolNonCallable => c"% requires that the property of the first argument, items[Symbol.asyncIterator], when exists, be a function".p(),
            MessageTemplate::IteratorValueNotAnObject => c"Iterator value % is not an entry object".p(),
            MessageTemplate::KeysMethodInvalid => c"Result of the keys method is not an object".p(),
            MessageTemplate::LanguageID => c"Language ID should be string or object.".p(),
            MessageTemplate::LocaleNotEmpty => c"First argument to Intl.Locale constructor can't be empty or missing".p(),
            MessageTemplate::LocaleBadParameters => c"Incorrect locale information provided".p(),
            MessageTemplate::ListFormatBadParameters => c"Incorrect ListFormat information provided".p(),
            MessageTemplate::MapperFunctionNonCallable => c"flatMap mapper function is not callable".p(),
            MessageTemplate::MethodInvokedOnWrongType => c"Method invoked on an object that is not %.".p(),
            MessageTemplate::NoAccess => c"no access".p(),
            MessageTemplate::NonCallableInInstanceOfCheck => c"Right-hand side of 'instanceof' is not callable".p(),
            MessageTemplate::NonCoercible => c"Cannot destructure '%' as it is %.".p(),
            MessageTemplate::NonCoercibleWithProperty => c"Cannot destructure property '%' of '%' as it is %.".p(),
            MessageTemplate::NonExtensibleProto => c"% is not extensible".p(),
            MessageTemplate::NonObjectAttributesOption => c"The 'with' option must be an object".p(),
            MessageTemplate::NonObjectInInstanceOfCheck => c"Right-hand side of 'instanceof' is not an object".p(),
            MessageTemplate::NonObjectPrivateNameAccess => c"Cannot access private name % from %".p(),
            MessageTemplate::NonObjectPropertyLoad => c"Cannot read properties of %".p(),
            MessageTemplate::NonObjectPropertyLoadWithProperty => c"Cannot read properties of % (reading '%')".p(),
            MessageTemplate::NonObjectPropertyStore => c"Cannot set properties of %".p(),
            MessageTemplate::NonObjectPropertyStoreWithProperty => c"Cannot set properties of % (setting '%')".p(),
            MessageTemplate::NonObjectImportArgument => c"The second argument to import() must be an object".p(),
            MessageTemplate::NonStringImportAttributeValue => c"Import attribute value must be a string".p(),
            MessageTemplate::NoSetterInCallback => c"Cannot set property % of % which has only a getter".p(),
            MessageTemplate::NotAnIterator => c"% is not an iterator".p(),
            MessageTemplate::NotReadyForSyncExec => c"Deferred module is not ready for sync execution".p(),
            MessageTemplate::PromiseNewTargetUndefined => c"Promise constructor cannot be invoked without 'new'".p(),
            MessageTemplate::NotConstructor => c"% is not a constructor".p(),
            MessageTemplate::NotDateObject => c"this is not a Date object.".p(),
            MessageTemplate::NotGeneric => c"% requires that 'this' be a %".p(),
            MessageTemplate::NotCallable => c"% is not a function".p(),
            MessageTemplate::NotCallableOrIterable => c"% is not a function or its return value is not iterable".p(),
            MessageTemplate::NotCallableOrAsyncIterable => c"% is not a function or its return value is not async iterable".p(),
            MessageTemplate::NotFiniteNumber => c"Value need to be finite number for %()".p(),
            MessageTemplate::NotIterable => c"% is not iterable".p(),
            MessageTemplate::NotIterableNoSymbolLoad => c"% is not iterable (cannot read property %)".p(),
            MessageTemplate::NotAsyncIterable => c"% is not async iterable".p(),
            MessageTemplate::NotPropertyName => c"% is not a valid property name".p(),
            MessageTemplate::NotTypedArray => c"this is not a typed array.".p(),
            MessageTemplate::NotSuperConstructor => c"Super constructor % of % is not a constructor".p(),
            MessageTemplate::NotSuperConstructorAnonymousClass => c"Super constructor % of anonymous class is not a constructor".p(),
            MessageTemplate::NotIntegerTypedArray => c"% is not an integer typed array.".p(),
            MessageTemplate::NotInt32OrBigInt64TypedArray => c"% is not an int32 or BigInt64 typed array.".p(),
            MessageTemplate::NotSharedTypedArray => c"% is not a shared typed array.".p(),
            MessageTemplate::ObjectGetterExpectingFunction => c"Object.prototype.__defineGetter__: Expecting function".p(),
            MessageTemplate::ObjectGetterCallable => c"Getter must be a function: %".p(),
            MessageTemplate::ObjectNotExtensible => c"Cannot add property %, object is not extensible".p(),
            MessageTemplate::ObjectSetterExpectingFunction => c"Object.prototype.__defineSetter__: Expecting function".p(),
            MessageTemplate::ObjectSetterCallable => c"Setter must be a function: %".p(),
            MessageTemplate::OrdinaryFunctionCalledAsConstructor => c"Function object that's not a constructor was created with new".p(),
            MessageTemplate::PromiseCyclic => c"Chaining cycle detected for promise %".p(),
            MessageTemplate::PromiseExecutorAlreadyInvoked => c"Promise executor has already been invoked with non-undefined arguments".p(),
            MessageTemplate::PromiseNonCallable => c"Promise resolve or reject function is not callable".p(),
            MessageTemplate::PropertyDescObject => c"Property description must be an object: %".p(),
            MessageTemplate::PropertyNotFunction => c"'%' returned for property '%' of object '%' is not a function".p(),
            MessageTemplate::ProtoObjectOrNull => c"Object prototype may only be an Object or null: %".p(),
            MessageTemplate::PrototypeParentNotAnObject => c"Class extends value does not have valid prototype property %".p(),
            MessageTemplate::ProxyConstructNonObject => c"'construct' on proxy: trap returned non-object ('%')".p(),
            MessageTemplate::ProxyDefinePropertyNonConfigurable => c"'defineProperty' on proxy: trap returned truish for defining non-configurable property '%' which is either non-existent or configurable in the proxy target".p(),
            MessageTemplate::ProxyDefinePropertyNonConfigurableWritable => c"'defineProperty' on proxy: trap returned truish for defining non-configurable property '%' which cannot be non-writable, unless there exists a corresponding non-configurable, non-writable own property of the target object.".p(),
            MessageTemplate::ProxyDefinePropertyNonExtensible => c"'defineProperty' on proxy: trap returned truish for adding property '%'  to the non-extensible proxy target".p(),
            MessageTemplate::ProxyDefinePropertyIncompatible => c"'defineProperty' on proxy: trap returned truish for adding property '%'  that is incompatible with the existing property in the proxy target".p(),
            MessageTemplate::ProxyDeletePropertyNonConfigurable => c"'deleteProperty' on proxy: trap returned truish for property '%' which is non-configurable in the proxy target".p(),
            MessageTemplate::ProxyDeletePropertyNonExtensible => c"'deleteProperty' on proxy: trap returned truish for property '%' but the proxy target is non-extensible".p(),
            MessageTemplate::ProxyGetNonConfigurableData => c"'get' on proxy: property '%' is a read-only and non-configurable data property on the proxy target but the proxy did not return its actual value (expected '%' but got '%')".p(),
            MessageTemplate::ProxyGetNonConfigurableAccessor => c"'get' on proxy: property '%' is a non-configurable accessor property on the proxy target and does not have a getter function, but the trap did not return 'undefined' (got '%')".p(),
            MessageTemplate::ProxyGetOwnPropertyDescriptorIncompatible => c"'getOwnPropertyDescriptor' on proxy: trap returned descriptor for property '%' that is incompatible with the existing property in the proxy target".p(),
            MessageTemplate::ProxyGetOwnPropertyDescriptorInvalid => c"'getOwnPropertyDescriptor' on proxy: trap returned neither object nor undefined for property '%'".p(),
            MessageTemplate::ProxyGetOwnPropertyDescriptorNonConfigurable => c"'getOwnPropertyDescriptor' on proxy: trap reported non-configurability for property '%' which is either non-existent or configurable in the proxy target".p(),
            MessageTemplate::ProxyGetOwnPropertyDescriptorNonConfigurableWritable => c"'getOwnPropertyDescriptor' on proxy: trap reported non-configurable and non-writable for property '%' which is non-configurable, writable in the proxy target".p(),
            MessageTemplate::ProxyGetOwnPropertyDescriptorNonExtensible => c"'getOwnPropertyDescriptor' on proxy: trap returned undefined for property '%' which exists in the non-extensible proxy target".p(),
            MessageTemplate::ProxyGetOwnPropertyDescriptorUndefined => c"'getOwnPropertyDescriptor' on proxy: trap returned undefined for property '%' which is non-configurable in the proxy target".p(),
            MessageTemplate::ProxyGetPrototypeOfInvalid => c"'getPrototypeOf' on proxy: trap returned neither object nor null".p(),
            MessageTemplate::ProxyGetPrototypeOfNonExtensible => c"'getPrototypeOf' on proxy: proxy target is non-extensible but the trap did not return its actual prototype".p(),
            MessageTemplate::ProxyHasNonConfigurable => c"'has' on proxy: trap returned falsish for property '%' which exists in the proxy target as non-configurable".p(),
            MessageTemplate::ProxyHasNonExtensible => c"'has' on proxy: trap returned falsish for property '%' but the proxy target is not extensible".p(),
            MessageTemplate::ProxyIsExtensibleInconsistent => c"'isExtensible' on proxy: trap result does not reflect extensibility of proxy target (which is '%')".p(),
            MessageTemplate::ProxyNonObject => c"Cannot create proxy with a non-object as target or handler".p(),
            MessageTemplate::ProxyOwnKeysMissing => c"'ownKeys' on proxy: trap result did not include '%'".p(),
            MessageTemplate::ProxyOwnKeysNonExtensible => c"'ownKeys' on proxy: trap returned extra keys but proxy target is non-extensible".p(),
            MessageTemplate::ProxyOwnKeysDuplicateEntries => c"'ownKeys' on proxy: trap returned duplicate entries".p(),
            MessageTemplate::ProxyPreventExtensionsExtensible => c"'preventExtensions' on proxy: trap returned truish but the proxy target is extensible".p(),
            MessageTemplate::ProxyPrivate => c"Cannot pass private property name to proxy trap".p(),
            MessageTemplate::ProxyRevoked => c"Cannot perform '%' on a proxy that has been revoked".p(),
            MessageTemplate::ProxySetFrozenData => c"'set' on proxy: trap returned truish for property '%' which exists in the proxy target as a non-configurable and non-writable data property with a different value".p(),
            MessageTemplate::ProxySetFrozenAccessor => c"'set' on proxy: trap returned truish for property '%' which exists in the proxy target as a non-configurable and non-writable accessor property without a setter".p(),
            MessageTemplate::ProxySetPrototypeOfNonExtensible => c"'setPrototypeOf' on proxy: trap returned truish for setting a new prototype on the non-extensible proxy target".p(),
            MessageTemplate::ProxyTrapReturnedFalsish => c"'%' on proxy: trap returned falsish".p(),
            MessageTemplate::ProxyTrapReturnedFalsishFor => c"'%' on proxy: trap returned falsish for property '%'".p(),
            MessageTemplate::RedefineDisallowed => c"Cannot redefine property: %".p(),
            MessageTemplate::RedefineExternalArray => c"Cannot redefine a property of an object with external array elements".p(),
            MessageTemplate::ReduceNoInitial => c"Reduce of empty array with no initial value".p(),
            MessageTemplate::RegExpFlags => c"Cannot supply flags when constructing one RegExp from another".p(),
            MessageTemplate::RegExpNonObject => c"% getter called on non-object %".p(),
            MessageTemplate::RegExpNonRegExp => c"% getter called on non-RegExp object".p(),
            MessageTemplate::RegExpGlobalInvokedOnNonGlobal => c"% called with a non-global RegExp argument".p(),
            MessageTemplate::RelativeDateTimeFormatterBadParameters => c"Incorrect RelativeDateTimeFormatter provided".p(),
            MessageTemplate::ResolverNotAFunction => c"Promise resolver % is not a function".p(),
            MessageTemplate::ReturnMethodNotCallable => c"The iterator's 'return' method is not callable".p(),
            MessageTemplate::SizeIsNaN => c"The .size property is NaN".p(),
            MessageTemplate::ShadowRealmErrorStackNonString => c"Error stack is not a string in ShadowRealm (%)".p(),
            MessageTemplate::ShadowRealmErrorStackThrows => c"Error stack getter threw in ShadowRealm (%)".p(),
            MessageTemplate::SharedArrayBufferTooShort => c"Derived SharedArrayBuffer constructor created a buffer which was too small".p(),
            MessageTemplate::SharedArrayBufferSpeciesThis => c"SharedArrayBuffer subclass returned this from species constructor".p(),
            MessageTemplate::StaticPrototype => c"Classes may not have a static property named 'prototype'".p(),
            MessageTemplate::StrictCannotCreateProperty => c"Cannot create property '%' on % '%'".p(),
            MessageTemplate::StrictCannotDeleteProperty => c"Cannot delete property '%' of %".p(),
            MessageTemplate::StrictCannotSetProperty => c"Cannot assign to property '%' of %".p(),
            MessageTemplate::StrictPoisonPill => c"'caller', 'callee', and 'arguments' properties may not be accessed on strict mode functions or the arguments objects for calls to them".p(),
            MessageTemplate::StrictReadOnlyProperty => c"Cannot assign to read only property '%' of % '%'".p(),
            MessageTemplate::StringMatchAllNullOrUndefinedFlags => c"The .flags property of the argument to String.prototype.matchAll cannot be null or undefined".p(),
            MessageTemplate::SymbolIteratorInvalid => c"Result of the Symbol.iterator method is not an object".p(),
            MessageTemplate::SymbolAsyncIteratorInvalid => c"Result of the Symbol.asyncIterator method is not an object".p(),
            MessageTemplate::SymbolKeyFor => c"% is not a symbol".p(),
            MessageTemplate::SymbolToNumber => c"Cannot convert a Symbol value to a number".p(),
            MessageTemplate::SymbolToString => c"Cannot convert a Symbol value to a string".p(),
            MessageTemplate::Temporal => c"Temporal error: %".p(),
            MessageTemplate::TemporalWithArg => c"Temporal error: % %.".p(),
            MessageTemplate::ThrowMethodMissing => c"The iterator does not provide a 'throw' method.".p(),
            MessageTemplate::TopLevelAwaitStalled => c"Top-level await promise never resolved".p(),
            MessageTemplate::UndefinedOrNullToObject => c"Cannot convert undefined or null to object".p(),
            MessageTemplate::AwaitUsingAssign => c"Assignment to await using variable.".p(),
            MessageTemplate::UsingAssign => c"Assignment to using variable.".p(),
            MessageTemplate::ValueAndAccessor => c"Invalid property descriptor. Cannot both specify accessors and a value or writable attribute, %".p(),
            MessageTemplate::VarRedeclaration => c"Identifier '%' has already been declared".p(),
            MessageTemplate::VarNotAllowedInEvalScope => c"Identifier '%' cannot be declared with 'var' in current evaluation scope, consider trying 'let' instead".p(),
            MessageTemplate::WrongArgs => c"%: Arguments list has wrong type".p(),
            MessageTemplate::NotDefined => c"% is not defined".p(),
            MessageTemplate::SuperAlreadyCalled => c"Super constructor may only be called once".p(),
            MessageTemplate::AccessedUninitializedVariable => c"Cannot access '%' before initialization".p(),
            MessageTemplate::UnsupportedSuper => c"Unsupported reference to 'super'".p(),
            MessageTemplate::AccessedUnavailableVariable => c"Cannot access '%' from debugger".p(),
            MessageTemplate::DisposableStackIsDisposed => c"Cannot call % on an already-disposed DisposableStack".p(),
            MessageTemplate::NotAnAsyncDisposableStack => c"Receiver is not an AsyncDisposableStack".p(),
            MessageTemplate::BigIntDivZero => c"Division by zero".p(),
            MessageTemplate::BigIntTooBig => c"Maximum BigInt size exceeded".p(),
            MessageTemplate::CantSetOptionXWhenYIsUsed => c"Can't set option % when % is used".p(),
            MessageTemplate::DateRange => c"Provided date is not in valid range.".p(),
            MessageTemplate::ExpectedLocation => c"Expected letters optionally connected with underscores or hyphens for a location, got %".p(),
            MessageTemplate::InvalidArrayBufferLength => c"Invalid array buffer length".p(),
            MessageTemplate::InvalidArrayBufferMaxLength => c"Invalid array buffer max length".p(),
            MessageTemplate::InvalidArrayBufferResizeLength => c"%: Invalid length parameter".p(),
            MessageTemplate::ArrayBufferAllocationFailed => c"Array buffer allocation failed".p(),
            MessageTemplate::Invalid => c"Invalid % : %".p(),
            MessageTemplate::InvalidArrayLength => c"Invalid array length".p(),
            MessageTemplate::InvalidAtomicAccessIndex => c"Invalid atomic access index: %".p(),
            MessageTemplate::InvalidCalendar => c"Invalid calendar specified: %".p(),
            MessageTemplate::InvalidCodePoint => c"Invalid code point %".p(),
            MessageTemplate::InvalidCountValue => c"Invalid count value: %".p(),
            MessageTemplate::InvalidDataViewAccessorOffset => c"Offset is outside the bounds of the DataView".p(),
            MessageTemplate::InvalidDataViewLength => c"Invalid DataView length %".p(),
            MessageTemplate::InvalidOffset => c"Start offset % is outside the bounds of the buffer".p(),
            MessageTemplate::InvalidHint => c"Invalid hint: %".p(),
            MessageTemplate::InvalidIndex => c"Invalid value %: not (convertible to) a safe integer".p(),
            MessageTemplate::InvalidLanguageTag => c"Invalid language tag: %".p(),
            MessageTemplate::InvalidWeakMapKey => c"Invalid value used as weak map key".p(),
            MessageTemplate::InvalidWeakSetValue => c"Invalid value used in weak set".p(),
            MessageTemplate::InvalidShadowRealmEvaluateSourceText => c"Invalid value used as source text".p(),
            MessageTemplate::InvalidStringLength => c"Invalid string length".p(),
            MessageTemplate::InvalidTimeValue => c"Invalid time value".p(),
            MessageTemplate::InvalidTimeZone => c"Invalid time zone specified: %".p(),
            MessageTemplate::InvalidTypedArrayAlignment => c"% of % should be a multiple of %".p(),
            MessageTemplate::InvalidTypedArrayIndex => c"Invalid typed array index".p(),
            MessageTemplate::InvalidTypedArrayLength => c"Invalid typed array length: %".p(),
            MessageTemplate::LetInLexicalBinding => c"let is disallowed as a lexically bound name".p(),
            MessageTemplate::LocaleMatcher => c"Illegal value for localeMatcher:%".p(),
            MessageTemplate::MaximumFractionDigitsNotEqualMinimumFractionDigits => c"maximumFractionDigits not equal to minimumFractionDigits".p(),
            MessageTemplate::NormalizationForm => c"The normalization form should be one of %.".p(),
            MessageTemplate::OutOfMemory => c"%: Out of memory".p(),
            MessageTemplate::ZeroDigitNumericSeparator => c"Numeric separator can not be used after leading 0.".p(),
            MessageTemplate::NumberFormatRange => c"% argument must be between 0 and 100".p(),
            MessageTemplate::TrailingNumericSeparator => c"Numeric separators are not allowed at the end of numeric literals".p(),
            MessageTemplate::ContinuousNumericSeparator => c"Only one underscore is allowed as numeric separator".p(),
            MessageTemplate::PropertyValueOutOfRange => c"% value is out of range.".p(),
            MessageTemplate::StackOverflow => c"Maximum call stack size exceeded".p(),
            MessageTemplate::ToPrecisionFormatRange => c"toPrecision() argument must be between 1 and 100".p(),
            MessageTemplate::ToRadixFormatRange => c"toString() radix argument must be between 2 and 36".p(),
            MessageTemplate::TypedArraySetOffsetOutOfBounds => c"offset is out of bounds".p(),
            MessageTemplate::TypedArraySetSourceTooLarge => c"Source is too large".p(),
            MessageTemplate::TypedArrayTooLargeToSort => c"Custom comparefn not supported for huge TypedArrays".p(),
            MessageTemplate::IterableTooLargeToSum => c"Math.sumPrecise not supported for huge iterables".p(),
            MessageTemplate::ValueOutOfRange => c"Value % out of range for % options property %".p(),
            MessageTemplate::CollectionGrowFailed => c"% maximum size exceeded".p(),
            MessageTemplate::MustBePositive => c"% must be positive".p(),
            MessageTemplate::ArgumentIsNotUndefinedOrInteger => c"% argument must be undefined or an integer".p(),
            MessageTemplate::AmbiguousExport => c"The requested module '%' contains conflicting star exports for name '%'".p(),
            MessageTemplate::BadGetterArity => c"Getter must not have any formal parameters.".p(),
            MessageTemplate::BadSetterArity => c"Setter must have exactly one formal parameter.".p(),
            MessageTemplate::Base64ExtraBits => c"The base64 input terminates with non-zero padding bits.".p(),
            MessageTemplate::Base64InputRemainder => c"The base64 input terminates with a single character, excluding padding (=).".p(),
            MessageTemplate::BigIntInvalidString => c"Invalid BigInt string".p(),
            MessageTemplate::ConstructorIsAccessor => c"Class constructor may not be an accessor".p(),
            MessageTemplate::ConstructorIsGenerator => c"Class constructor may not be a generator".p(),
            MessageTemplate::ConstructorIsAsync => c"Class constructor may not be an async method".p(),
            MessageTemplate::ConstructorIsPrivate => c"Class constructor may not be a private method".p(),
            MessageTemplate::DerivedConstructorReturnedNonObject => c"Derived constructors may only return object or undefined".p(),
            MessageTemplate::DuplicateConstructor => c"A class may only have one constructor".p(),
            MessageTemplate::DuplicateExport => c"Duplicate export of '%'".p(),
            MessageTemplate::DuplicateProto => c"Duplicate __proto__ fields are not allowed in object literals".p(),
            MessageTemplate::ForInOfLoopInitializer => c"% loop variable declaration may not have an initializer.".p(),
            MessageTemplate::ForOfLet => c"The left-hand side of a for-of loop may not start with 'let'.".p(),
            MessageTemplate::ForOfAsync => c"The left-hand side of a for-of loop may not be 'async'.".p(),
            MessageTemplate::ForInOfLoopMultiBindings => c"Invalid left-hand side in % loop: Must have a single binding.".p(),
            MessageTemplate::GeneratorInSingleStatementContext => c"Generators can only be declared at the top level or inside a block.".p(),
            MessageTemplate::AsyncFunctionInSingleStatementContext => c"Async functions can only be declared at the top level or inside a block.".p(),
            MessageTemplate::IllegalBreak => c"Illegal break statement".p(),
            MessageTemplate::ModuleExportNameWithoutFromClause => c"String literal module export names must be followed by a 'from' clause".p(),
            MessageTemplate::NoIterationStatement => c"Illegal continue statement: no surrounding iteration statement".p(),
            MessageTemplate::IllegalContinue => c"Illegal continue statement: '%' does not denote an iteration statement".p(),
            MessageTemplate::IllegalLanguageModeDirective => c"Illegal '%' directive in function with non-simple parameter list".p(),
            MessageTemplate::IllegalReturn => c"Illegal return statement".p(),
            MessageTemplate::IntrinsicWithSpread => c"Intrinsic calls do not support spread arguments".p(),
            MessageTemplate::InvalidBase64Character => c"Found a character that cannot be part of a valid base64 string.".p(),
            MessageTemplate::InvalidRestBindingPattern => c"`...` must be followed by an identifier in declaration contexts".p(),
            MessageTemplate::InvalidPropertyBindingPattern => c"Illegal property in declaration context".p(),
            MessageTemplate::InvalidRestAssignmentPattern => c"`...` must be followed by an assignable reference in assignment contexts".p(),
            MessageTemplate::InvalidEscapedReservedWord => c"Keyword must not contain escaped characters".p(),
            MessageTemplate::InvalidEscapedMetaProperty => c"'%' must not contain escaped characters".p(),
            MessageTemplate::InvalidLhsInAssignment => c"Invalid left-hand side in assignment".p(),
            MessageTemplate::InvalidCoverInitializedName => c"Invalid shorthand property initializer".p(),
            MessageTemplate::InvalidDestructuringTarget => c"Invalid destructuring assignment target".p(),
            MessageTemplate::InvalidLhsInFor => c"Invalid left-hand side in for-loop".p(),
            MessageTemplate::InvalidLhsInPostfixOp => c"Invalid left-hand side expression in postfix operation".p(),
            MessageTemplate::InvalidLhsInPrefixOp => c"Invalid left-hand side expression in prefix operation".p(),
            MessageTemplate::InvalidHexString => c"Input string must contain hex characters in even length".p(),
            MessageTemplate::InvalidModuleExportName => c"Invalid module export name: contains unpaired surrogate".p(),
            MessageTemplate::InvalidRegExpFlags => c"Invalid flags supplied to RegExp constructor '%'".p(),
            MessageTemplate::InvalidOrUnexpectedToken => c"Invalid or unexpected token".p(),
            MessageTemplate::InvalidPrivateBrandInstance => c"Receiver must be an instance of class %".p(),
            MessageTemplate::InvalidPrivateBrandStatic => c"Receiver must be class %".p(),
            MessageTemplate::InvalidPrivateBrandReinitialization => c"Cannot initialize private methods of class % twice on the same object".p(),
            MessageTemplate::InvalidPrivateFieldReinitialization => c"Cannot initialize % twice on the same object".p(),
            MessageTemplate::InvalidPrivateFieldResolution => c"Private field '%' must be declared in an enclosing class".p(),
            MessageTemplate::InvalidPrivateMemberRead => c"Cannot read private member % from an object whose class did not declare it".p(),
            MessageTemplate::InvalidPrivateMemberWrite => c"Cannot write private member % to an object whose class did not declare it".p(),
            MessageTemplate::InvalidPrivateMethodWrite => c"Private method '%' is not writable".p(),
            MessageTemplate::InvalidPrivateGetterAccess => c"'%' was defined without a getter".p(),
            MessageTemplate::InvalidPrivateSetterAccess => c"'%' was defined without a setter".p(),
            MessageTemplate::InvalidSizeValue => c"'%' is an invalid size".p(),
            MessageTemplate::InvalidUnusedPrivateStaticMethodAccessedByDebugger => c"Unused static private method '%' cannot be accessed at debug time".p(),
            MessageTemplate::InvalidUsingInForInLoop => c"Invalid 'using' in for-in loop".p(),
            MessageTemplate::JsonParseUnexpectedEOS => c"Unexpected end of JSON input".p(),
            MessageTemplate::JsonParseUnexpectedTokenNumber => c"Unexpected number in JSON at position % (line % column %)".p(),
            MessageTemplate::JsonParseUnexpectedTokenString => c"Unexpected string in JSON at position % (line % column %)".p(),
            MessageTemplate::JsonParseUnterminatedString => c"Unterminated string in JSON at position % (line % column %)".p(),
            MessageTemplate::JsonParseExpectedPropNameOrRBrace => c"Expected property name or '}' in JSON at position % (line % column %)".p(),
            MessageTemplate::JsonParseExpectedCommaOrRBrack => c"Expected ',' or ']' after array element in JSON at position % (line % column %)".p(),
            MessageTemplate::JsonParseExpectedCommaOrRBrace => c"Expected ',' or '}' after property value in JSON at position % (line % column %)".p(),
            MessageTemplate::JsonParseExpectedDoubleQuotedPropertyName => c"Expected double-quoted property name in JSON at position % (line % column %)".p(),
            MessageTemplate::JsonParseExponentPartMissingNumber => c"Exponent part is missing a number in JSON at position % (line % column %)".p(),
            MessageTemplate::JsonParseExpectedColonAfterPropertyName => c"Expected ':' after property name in JSON at position % (line % column %)".p(),
            MessageTemplate::JsonParseUnterminatedFractionalNumber => c"Unterminated fractional number in JSON at position % (line % column %)".p(),
            MessageTemplate::JsonParseUnexpectedNonWhiteSpaceCharacter => c"Unexpected non-whitespace character after JSON at position % (line % column %)".p(),
            MessageTemplate::JsonParseBadEscapedCharacter => c"Bad escaped character in JSON at position % (line % column %)".p(),
            MessageTemplate::JsonParseBadControlCharacter => c"Bad control character in string literal in JSON at position % (line % column %)".p(),
            MessageTemplate::JsonParseBadUnicodeEscape => c"Bad Unicode escape in JSON at position % (line % column %)".p(),
            MessageTemplate::JsonParseNoNumberAfterMinusSign => c"No number after minus sign in JSON at position % (line % column %)".p(),
            MessageTemplate::JsonParseShortString => c"\"%\" is not valid JSON".p(),
            MessageTemplate::JsonParseUnexpectedTokenShortString => c"Unexpected token '%', \"%\" is not valid JSON".p(),
            MessageTemplate::JsonParseUnexpectedTokenSurroundStringWithContext => c"Unexpected token '%', ...\"%\"... is not valid JSON".p(),
            MessageTemplate::JsonParseUnexpectedTokenEndStringWithContext => c"Unexpected token '%', ...\"%\" is not valid JSON".p(),
            MessageTemplate::JsonParseUnexpectedTokenStartStringWithContext => c"Unexpected token '%', \"%\"... is not valid JSON".p(),
            MessageTemplate::LabelRedeclaration => c"Label '%' has already been declared".p(),
            MessageTemplate::LabelledFunctionDeclaration => c"Labelled function declaration not allowed as the body of a control flow structure".p(),
            MessageTemplate::MalformedArrowFunParamList => c"Malformed arrow function parameter list".p(),
            MessageTemplate::MalformedRegExp => c"Invalid regular expression: /%/%: %".p(),
            MessageTemplate::MalformedRegExpFlags => c"Invalid regular expression flags".p(),
            MessageTemplate::ModuleExportUndefined => c"Export '%' is not defined in module".p(),
            MessageTemplate::MissingFunctionName => c"Function statements require a function name".p(),
            MessageTemplate::MismatchedCalendars => c"Mismatched calendars.".p(),
            MessageTemplate::HtmlCommentInModule => c"HTML comments are not allowed in modules".p(),
            MessageTemplate::MultipleDefaultsInSwitch => c"More than one default clause in switch statement".p(),
            MessageTemplate::NewlineAfterThrow => c"Illegal newline after throw".p(),
            MessageTemplate::NoCatchOrFinally => c"Missing catch or finally after try".p(),
            MessageTemplate::ParamAfterRest => c"Rest parameter must be last formal parameter".p(),
            MessageTemplate::FlattenPastSafeLength => c"Flattening % elements on an array-like of length % is disallowed, as the total surpasses 2**53-1".p(),
            MessageTemplate::PushPastSafeLength => c"Pushing % elements on an array-like of length % is disallowed, as the total surpasses 2**53-1".p(),
            MessageTemplate::ElementAfterRest => c"Rest element must be last element".p(),
            MessageTemplate::BadSetterRestParameter => c"Setter function argument must not be a rest parameter".p(),
            MessageTemplate::ParamDupe => c"Duplicate parameter name not allowed in this context".p(),
            MessageTemplate::ArgStringTerminatesParametersEarly => c"Arg string terminates parameters early".p(),
            MessageTemplate::UnexpectedEndOfArgString => c"Unexpected end of arg string".p(),
            MessageTemplate::RestDefaultInitializer => c"Rest parameter may not have a default initializer".p(),
            MessageTemplate::RuntimeWrongNumArgs => c"Runtime function given wrong number of arguments".p(),
            MessageTemplate::SuperNotCalled => c"Must call super constructor in derived class before accessing 'this' or returning from derived constructor".p(),
            MessageTemplate::SingleFunctionLiteral => c"Single function literal required".p(),
            MessageTemplate::SloppyFunction => c"In non-strict mode code, functions can only be declared at top level, inside a block, or as the body of an if statement.".p(),
            MessageTemplate::SpeciesNotConstructor => c"object.constructor[Symbol.species] is not a constructor".p(),
            MessageTemplate::StrictDelete => c"Delete of an unqualified identifier in strict mode.".p(),
            MessageTemplate::StrictEvalArguments => c"Unexpected eval or arguments in strict mode".p(),
            MessageTemplate::StrictFunction => c"In strict mode code, functions can only be declared at top level or inside a block.".p(),
            MessageTemplate::StrictOctalLiteral => c"Octal literals are not allowed in strict mode.".p(),
            MessageTemplate::StrictDecimalWithLeadingZero => c"Decimals with leading zeros are not allowed in strict mode.".p(),
            MessageTemplate::StrictOctalEscape => c"Octal escape sequences are not allowed in strict mode.".p(),
            MessageTemplate::Strict8Or9Escape => c"\\8 and \\9 are not allowed in strict mode.".p(),
            MessageTemplate::StrictWith => c"Strict mode code may not include a with statement".p(),
            MessageTemplate::TemplateOctalLiteral => c"Octal escape sequences are not allowed in template strings.".p(),
            MessageTemplate::Template8Or9Escape => c"\\8 and \\9 are not allowed in template strings.".p(),
            MessageTemplate::ThisFormalParameter => c"'this' is not a valid formal parameter name".p(),
            MessageTemplate::AwaitBindingIdentifier => c"'await' is not a valid identifier name in an async function".p(),
            MessageTemplate::AwaitExpressionFormalParameter => c"Illegal await-expression in formal parameters of async function".p(),
            MessageTemplate::TooManyArguments => c"Too many arguments in function call (only 65525 allowed)".p(),
            MessageTemplate::TooManyParameters => c"Too many parameters in function definition (only 65534 allowed)".p(),
            MessageTemplate::TooManyProperties => c"Too many properties to enumerate".p(),
            MessageTemplate::TooManySpreads => c"Literal containing too many nested spreads (up to 65534 allowed)".p(),
            MessageTemplate::TooManyVariables => c"Too many variables declared (only 4194303 allowed)".p(),
            MessageTemplate::TooManyEvals => c"Too many eval calls in script".p(),
            MessageTemplate::TooManyElementsInPromiseCombinator => c"Too many elements passed to Promise.%".p(),
            MessageTemplate::TypedArrayTooShort => c"Derived TypedArray constructor created an array which was too small".p(),
            MessageTemplate::UnexpectedEOS => c"Unexpected end of input".p(),
            MessageTemplate::UnexpectedPrivateField => c"Unexpected private field".p(),
            MessageTemplate::UnexpectedReserved => c"Unexpected reserved word".p(),
            MessageTemplate::UnexpectedStrictReserved => c"Unexpected strict mode reserved word".p(),
            MessageTemplate::UnexpectedSuper => c"'super' keyword unexpected here".p(),
            MessageTemplate::UnexpectedNewTarget => c"new.target expression is not allowed here".p(),
            MessageTemplate::UnexpectedTemplateString => c"Unexpected template string".p(),
            MessageTemplate::UnexpectedToken => c"Unexpected token '%'".p(),
            MessageTemplate::UnexpectedTokenUnaryExponentiation => c"Unary operator used immediately before exponentiation expression. Parenthesis must be used to disambiguate operator precedence".p(),
            MessageTemplate::UnexpectedTokenIdentifier => c"Unexpected identifier '%'".p(),
            MessageTemplate::UnexpectedTokenNumber => c"Unexpected number".p(),
            MessageTemplate::UnexpectedTokenString => c"Unexpected string".p(),
            MessageTemplate::UnexpectedTokenRegExp => c"Unexpected regular expression".p(),
            MessageTemplate::UnexpectedLexicalDeclaration => c"Lexical declaration cannot appear in a single-statement context".p(),
            MessageTemplate::UnknownLabel => c"Undefined label '%'".p(),
            MessageTemplate::UnresolvableExport => c"The requested module '%' does not provide an export named '%'".p(),
            MessageTemplate::UnterminatedArgList => c"missing ) after argument list".p(),
            MessageTemplate::UnterminatedRegExp => c"Invalid regular expression: missing /".p(),
            MessageTemplate::UnterminatedTemplate => c"Unterminated template literal".p(),
            MessageTemplate::UnterminatedTemplateExpr => c"Missing } in template expression".p(),
            MessageTemplate::FoundNonCallableHasInstance => c"Found non-callable @@hasInstance".p(),
            MessageTemplate::InvalidHexEscapeSequence => c"Invalid hexadecimal escape sequence".p(),
            MessageTemplate::InvalidUnicodeEscapeSequence => c"Invalid Unicode escape sequence".p(),
            MessageTemplate::UndefinedUnicodeCodePoint => c"Undefined Unicode code-point".p(),
            MessageTemplate::YieldInParameter => c"Yield expression not allowed in formal parameter".p(),
            MessageTemplate::CodeGenFromStrings => c"%".p(),
            MessageTemplate::NoSideEffectDebugEvaluate => c"Possible side-effect in debug-evaluate".p(),
            MessageTemplate::URIMalformed => c"URI malformed".p(),
            MessageTemplate::WasmTrapUnreachable => c"unreachable".p(),
            MessageTemplate::WasmTrapMemOutOfBounds => c"memory access out of bounds".p(),
            MessageTemplate::WasmTrapUnalignedAccess => c"operation does not support unaligned accesses".p(),
            MessageTemplate::WasmTrapDivByZero => c"divide by zero".p(),
            MessageTemplate::WasmTrapDivUnrepresentable => c"divide result unrepresentable".p(),
            MessageTemplate::WasmTrapRemByZero => c"remainder by zero".p(),
            MessageTemplate::WasmTrapFloatUnrepresentable => c"float unrepresentable in integer range".p(),
            MessageTemplate::WasmTrapTableOutOfBounds => c"table index is out of bounds".p(),
            MessageTemplate::WasmTrapNullFunc => c"null function".p(),
            MessageTemplate::WasmTrapFuncSigMismatch => c"function signature mismatch".p(),
            MessageTemplate::WasmTrapMultiReturnLengthMismatch => c"multi-return length mismatch".p(),
            MessageTemplate::WasmTrapJSTypeError => c"type incompatibility when transforming from/to JS".p(),
            MessageTemplate::WasmTrapDataSegmentOutOfBounds => c"data segment out of bounds".p(),
            MessageTemplate::WasmTrapElementSegmentOutOfBounds => c"element segment out of bounds".p(),
            MessageTemplate::WasmTrapRethrowNull => c"rethrowing null value".p(),
            MessageTemplate::WasmTrapNullDereference => c"dereferencing a null pointer".p(),
            MessageTemplate::WasmTrapIllegalCast => c"illegal cast".p(),
            MessageTemplate::WasmTrapArrayOutOfBounds => c"array element access out of bounds".p(),
            MessageTemplate::WasmTrapArrayTooLarge => c"requested new array is too large".p(),
            MessageTemplate::WasmTrapStringInvalidUtf8 => c"invalid UTF-8 string".p(),
            MessageTemplate::WasmTrapStringInvalidWtf8 => c"invalid WTF-8 string".p(),
            MessageTemplate::WasmTrapStringOffsetOutOfBounds => c"string offset out of bounds".p(),
            MessageTemplate::WasmTrapResume => c"WasmFX: resuming an invalid continuation".p(),
            MessageTemplate::WasmTrapSuspend => c"WasmFX: unhandled suspend".p(),
            MessageTemplate::WasmTrapSwitch => c"WasmFX: switching from central stack".p(),
            MessageTemplate::WasmSuspendError => c"trying to suspend without WebAssembly.promising".p(),
            MessageTemplate::WasmFXSuspendError => c"WasmFX: unhandled suspend".p(),
            MessageTemplate::WasmTrapStringIsolatedSurrogate => c"Failed to encode string as UTF-8: contains unpaired surrogate".p(),
            MessageTemplate::WasmSuspendJSFrames => c"trying to suspend JS frames".p(),
            MessageTemplate::WasmExceptionError => c"wasm exception".p(),
            MessageTemplate::WasmObjectsAreOpaque => c"WebAssembly objects are opaque".p(),
            MessageTemplate::DataCloneError => c"% could not be cloned.".p(),
            MessageTemplate::DataCloneErrorOutOfMemory => c"Data cannot be cloned, out of memory.".p(),
            MessageTemplate::DataCloneErrorDetachedArrayBuffer => c"An ArrayBuffer is detached and could not be cloned.".p(),
            MessageTemplate::DataCloneErrorNonDetachableArrayBuffer => c"ArrayBuffer is not detachable and could not be cloned.".p(),
            MessageTemplate::DataCloneErrorSharedArrayBufferTransferred => c"A SharedArrayBuffer could not be cloned. SharedArrayBuffer must not be transferred.".p(),
            MessageTemplate::DataCloneDeserializationError => c"Unable to deserialize cloned data.".p(),
            MessageTemplate::DataCloneDeserializationVersionError => c"Unable to deserialize cloned data due to invalid or unsupported version.".p(),
            MessageTemplate::TraceEventCategoryError => c"Trace event category must be a string.".p(),
            MessageTemplate::TraceEventNameError => c"Trace event name must be a string.".p(),
            MessageTemplate::TraceEventNameLengthError => c"Trace event name must not be an empty string.".p(),
            MessageTemplate::TraceEventPhaseError => c"Trace event phase must be a number.".p(),
            MessageTemplate::TraceEventIDError => c"Trace event id must be a number.".p(),
            MessageTemplate::InvalidWeakRefsUnregisterToken => c"Invalid unregisterToken ('%')".p(),
            MessageTemplate::WeakRefsCleanupMustBeCallable => c"FinalizationRegistry: cleanup must be callable".p(),
            MessageTemplate::InvalidWeakRefsRegisterTarget => c"FinalizationRegistry.prototype.register: invalid target".p(),
            MessageTemplate::WeakRefsRegisterTargetAndHoldingsMustNotBeSame => c"FinalizationRegistry.prototype.register: target and holdings must not be same".p(),
            MessageTemplate::InvalidWeakRefsWeakRefConstructorTarget => c"WeakRef: invalid target".p(),
            MessageTemplate::OptionalChainingNoNew => c"Invalid optional chain from new expression".p(),
            MessageTemplate::OptionalChainingNoSuper => c"Invalid optional chain from super property".p(),
            MessageTemplate::OptionalChainingNoTemplate => c"Invalid tagged template on optional chain".p(),
            MessageTemplate::AllPromisesRejected => c"All promises were rejected".p(),
            MessageTemplate::CannotDeepFreezeObject => c"Cannot DeepFreeze object of type %".p(),
            MessageTemplate::CannotDeepFreezeValue => c"Cannot DeepFreeze non-const value %".p(),
            MessageTemplate::SuppressedErrorDuringDisposal => c"An error was suppressed during disposal".p(),
            MessageTemplate::ExpectAnObjectWithUsing => c"An object is expected with `using` declarations".p(),
            MessageTemplate::DefineDisallowedPrivateMethod => c"Cannot add private methods of class %, object is not extensible".p(),
            MessageTemplate::MessageCount => unreachable!(),
        }
    }

    pub unsafe fn try_format(
        isolate: Ptr<Isolate>,
        index: MessageTemplate,
        args: Vector<DirectHandle<String>>,
    ) -> MaybeHandle<String> {
        let template_string = Self::template_string(index);
        rt::local!(builder = IncrementalStringBuilder::construct(isolate));
        let remaining_args = args;
        let mut c = template_string;
        while *c != 0 {
            if *c as u8 == b'%' {
                // %% results in verbatim %.
                if *c.add(1) as u8 == b'%' {
                    c = c.add(1);
                    builder.append_character(b'%');
                } else if remaining_args.empty() {
                    v8_fatal(c"Missing argument to template (got %zu): %s".p(), rt::va!(args.size(), template_string));
                } else {
                    let arg = *remaining_args.index(0);
                    remaining_args.add_assign(1);
                    builder.append_string_string(arg);
                }
            } else {
                builder.append_character(*c as u8);
            }
            c = c.add(1);
        }
        if !remaining_args.empty() {
            v8_fatal(
                c"Too many arguments to template (expected %zu, got %zu): %s".p(),
                rt::va!(args.size().wrapping_sub(remaining_args.size()), args.size(), template_string),
            );
        }
        indirect_handle(builder.finish(ShouldThrow::ThrowOnError), isolate)
    }
}

impl ErrorUtils {
    pub unsafe fn construct(
        isolate: Ptr<Isolate>,
        target: DirectHandle<JSFunction>,
        new_target: DirectHandle<Object, Handle<Object>>,
        message: DirectHandle<Object, Handle<Object>>,
        options: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<JSObject> {
        let mut mode = FrameSkipMode::SKIP_FIRST;
        let mut caller = DirectHandle::<Object, Handle<Object>>::new();
        // When we're passed a JSFunction as new target, we can skip frames until that
        // specific function is seen instead of unconditionally skipping the first
        // frame.
        if is_js_function(new_target.deref_object()) {
            mode = FrameSkipMode::SKIP_UNTIL_SEEN;
            caller = new_target;
        }
        MaybeDirectHandle::from_maybe_handle(Self::construct_with_mode(
            isolate,
            target,
            new_target,
            message,
            options,
            mode,
            caller,
            StackTraceCollection::Enabled,
        ))
    }

    pub unsafe fn construct_with_mode(
        isolate: Ptr<Isolate>,
        target: DirectHandle<JSFunction>,
        new_target: DirectHandle<Object, Handle<Object>>,
        mut message: DirectHandle<Object, Handle<Object>>,
        options: DirectHandle<Object, Handle<Object>>,
        mode: FrameSkipMode,
        caller: DirectHandle<Object, Handle<Object>>,
        stack_trace_collection: StackTraceCollection,
    ) -> MaybeHandle<JSObject> {
        if V8_FLAGS.correctness_fuzzer_suppressions.to_value() {
            // Abort range errors in correctness fuzzing, as their causes differ
            // across correctness-fuzzing scenarios.
            if target.is_identical_to(isolate.range_error_function()) {
                fatal_no_security_impact(c"Aborting on range error".p(), rt::va!());
            }
            // Ignore error messages in correctness fuzzing, because the spec leaves
            // room for undefined behavior.
            message =
                DirectHandle::<Object, Handle<Object>>::from_handle_string(isolate.factory().internalize_utf8_string(
                    string_view::of(c"Message suppressed for fuzzers (--correctness-fuzzer-suppressions)"),
                ));
        }
        // 1. If NewTarget is undefined, let newTarget be the active function object,
        // else let newTarget be new_target.
        let new_target_recv: DirectHandle<JSReceiver> = if is_js_receiver(new_target.deref_object()) {
            cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(new_target)
        } else {
            cast::<JSReceiver, JSFunction, _, DirectHandle<JSReceiver>>(target)
        };
        // 2. Let O be ? OrdinaryCreateFromConstructor(newTarget, "%ErrorPrototype%",
        //    « [[ErrorData]] »).
        let mut err = Handle_2::<JSObject>::new();
        // DCHECK((isolate)->has_exception());
        assign_return_on_exception_3!(
            err.p(),
            JSObject::make(
                target,
                new_target_recv,
                DirectHandle::new(),
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper
            )
        );
        // 3. If message is not undefined, then
        //  a. Let msg be ? ToString(message).
        //  b. Let msgDesc be the PropertyDescriptor{[[Value]]: msg, [[Writable]]:
        //     true, [[Enumerable]]: false, [[Configurable]]: true}.
        //  c. Perform ! DefinePropertyOrThrow(O, "message", msgDesc).
        // 4. Return O.
        if !is_undefined_object(message.deref_object()) {
            let mut msg_string = <DirectHandle<String>>::new();
            // DCHECK((isolate)->has_exception());
            assign_return_on_exception_3!(msg_string.p(), Object::to_string_object_direct_handle(isolate, message));
            return_on_exception_2!(JSObject::set_own_property_ignore_attributes(
                DirectHandle::from_handle(err),
                DirectHandle::from_handle_internalized_string(isolate.factory().message_string()),
                DirectHandle::from_direct_handle(msg_string),
                DONT_ENUM
            ));
            if V8_FLAGS.use_original_message_for_stack_trace.to_value() {
                return_on_exception_2!(JSObject::set_own_property_ignore_attributes(
                    DirectHandle::from_handle(err),
                    DirectHandle::from_handle_symbol(isolate.factory().error_message_symbol()),
                    DirectHandle::from_direct_handle(msg_string),
                    DONT_ENUM
                ));
            }
        }
        if !is_undefined_object(options.deref_object()) {
            // If Type(options) is Object and ? HasProperty(options, "cause") then
            //   a. Let cause be ? Get(options, "cause").
            //   b. Perform ! CreateNonEnumerableDataPropertyOrThrow(O, "cause", cause).
            let cause_string = <DirectHandle<Name>>::from_handle_internalized_string(isolate.factory().cause_string());
            if is_js_receiver(options.deref_object()) {
                let js_options = cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(options);
                let has_cause = JSReceiver::has_property_isolate(isolate, js_options, cause_string);
                if has_cause.is_nothing() {
                    rt::dcheck!(isolate.has_exception());
                    return MaybeHandle::new();
                }
                if has_cause.to_checked() {
                    let mut cause = DirectHandle::<Object, Handle<Object>>::new();
                    if !JSReceiver::get_property(isolate, js_options, cause_string).to_direct_handle(cause.p()) {
                        rt::dcheck!(isolate.has_exception());
                        return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
                    }
                    return_on_exception_2!(JSObject::set_own_property_ignore_attributes(
                        DirectHandle::from_handle(err),
                        cause_string,
                        cause,
                        DONT_ENUM
                    ));
                }
            }
        }
        match stack_trace_collection {
            StackTraceCollection::Enabled => {
                return_on_exception_2!(isolate.capture_and_set_error_stack(
                    DirectHandle::from_handle(err),
                    mode,
                    indirect_handle_with_isolate(caller, isolate)
                ));
            }
            StackTraceCollection::Disabled => {}
        }
        MaybeHandle::from_handle(err)
    }
}

pub unsafe fn get_string_property_or_default(
    isolate: Ptr<Isolate>,
    recv: DirectHandle<JSReceiver>,
    key: DirectHandle<String>,
    default_str: Handle_2<String>,
) -> MaybeHandle<String> {
    let mut obj = Handle::<Object>::new();
    if !JSReceiver::get_property(isolate, recv, DirectHandle::from_direct_handle(key)).to_2(obj.p()) {
        rt::dcheck!(isolate.has_exception());
        return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
    }
    let mut str_ = Handle_2::<String>::new();
    if is_undefined_object(obj.deref_object()) {
        str_ = default_str;
    } else if !Object::to_string_object_handle(isolate, obj).to(str_.p()) {
        rt::dcheck!(isolate.has_exception());
        return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
    }
    MaybeHandle::from_handle(str_)
}

impl ErrorUtils {
    /// ES6 section 19.5.3.4 Error.prototype.toString ( )
    pub unsafe fn to_string(
        isolate: Ptr<Isolate>,
        receiver: DirectHandle<Object, Handle<Object>>,
        message_source: ToStringMessageSource,
    ) -> MaybeHandle<String> {
        // 1. Let O be the this value.
        // 2. If Type(O) is not Object, throw a TypeError exception.
        let mut recv = <DirectHandle<JSReceiver>>::new();
        if !try_cast_direct_handle::<
            _,
            _,
            _,
            _,
            TaggedObject,
            CastTraitsImpl<JSReceiver>,
            CastTraitsJSReceiver,
            CastTraitsJSReceiver,
            (),
            _,
            _,
        >(receiver, recv.p())
        {
            isolate.throw(
                TaggedObject::from_tagged_impl(
                    isolate
                        .factory()
                        .new_type_error_with_2_args_object_direct_handle_string_handle(
                            MessageTemplate::IncompatibleMethodReceiver,
                            isolate
                                .factory()
                                .new_string_from_ascii_checked(c"Error.prototype.toString".p(), AllocationType::Young),
                            receiver,
                        )
                        .deref()
                        .base
                        .base,
                ),
                Ptr::null(),
                false,
            );
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 3. Let name be ? Get(O, "name").
        // 4. If name is undefined, let name be "Error"; otherwise let name be
        // ? ToString(name).
        let name_key = <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().name_string());
        let name_default = Handle_2::<String>::from_handle(isolate.factory().error_string());
        let mut name = Handle_2::<String>::new();
        // DCHECK((isolate)->has_exception());
        assign_return_on_exception_3!(name.p(), get_string_property_or_default(isolate, recv, name_key, name_default));
        // 5. Let msg be ? Get(O, "message").
        // 6. If msg is undefined, let msg be the empty String; otherwise let msg be
        // ? ToString(msg).
        let mut msg = Handle_2::<String>::new();
        let msg_default = Handle_2::<String>::from_handle(isolate.factory().empty_string());
        if matches!(message_source, ToStringMessageSource::PreferOriginalMessage) {
            // V8-specific extension for Error.stack: Use the original message with
            // which the Error constructor was called. This keeps Error.stack consistent
            // w.r.t. "message" property changes regardless of the time when Error.stack
            // is accessed the first time.
            //
            // If |recv| was not constructed with %Error%, use the "message" property.
            rt::local!(
                it = LookupIterator::construct(
                    isolate,
                    DirectHandle::from_direct_handle_js_receiver(recv),
                    DirectHandle::from_handle_symbol(isolate.factory().error_message_symbol()),
                    LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
                )
            );
            let mut result = JSReceiver::get_data_property(it, AllowAllocation::new(true));
            if it.is_found() && is_undefined_object(result.deref_object()) {
                msg = msg_default;
            } else if it.is_found() {
                // DCHECK((isolate)->has_exception());
                assign_return_on_exception_3!(msg.p(), Object::to_string_object_handle(isolate, result));
            }
        }
        if msg.base.is_null() {
            let msg_key = <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().message_string());
            // DCHECK((isolate)->has_exception());
            assign_return_on_exception_3!(msg.p(), get_string_property_or_default(isolate, recv, msg_key, msg_default));
        }
        // 7. If name is the empty String, return msg.
        // 8. If msg is the empty String, return name.
        if name.length() == 0 {
            return MaybeHandle::from_handle(msg);
        }
        if msg.length() == 0 {
            return MaybeHandle::from_handle(name);
        }
        // 9. Return the result of concatenating name, the code unit 0x003A (COLON),
        // the code unit 0x0020 (SPACE), and msg.
        rt::local!(builder = IncrementalStringBuilder::construct(isolate));
        builder.append_string_string(DirectHandle::from_handle(name));
        builder.append_c_string_literal::<3, 3>(Ptr::new(rt::literal(b": \0")));
        builder.append_string_string(DirectHandle::from_handle(msg));
        let mut result = Handle_2::<String>::new();
        // DCHECK((isolate)->has_exception());
        assign_return_on_exception_3!(result.p(), indirect_handle(builder.finish(ShouldThrow::ThrowOnError), isolate));
        MaybeHandle::from_handle(result)
    }

    pub unsafe fn make_generic_error(
        isolate: Ptr<Isolate>,
        constructor: DirectHandle<JSFunction>,
        index: MessageTemplate,
        args: Vector<DirectHandle<Object, Handle<Object>>>,
        mode: FrameSkipMode,
    ) -> Handle_2<JSObject> {
        // No JS execution may happen here as the message is already a string, and
        // callers rely on this for sandbox guarantees.
        rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(isolate));
        if V8_FLAGS.clear_exceptions_on_js_entry.to_value() {
            // This function used to be implemented in JavaScript, and js_entry
            // clears any exceptions - so whenever we'd call this from C++,
            // exceptions would be cleared. Preserve this behavior.
            isolate.clear_exception();
            isolate.clear_pending_message();
        }
        let msg = MessageFormatter::format(isolate, index, args);
        let options =
            DirectHandle::<Object, Handle<Object>>::from_handle_undefined(isolate.factory().undefined_value());
        rt::dcheck!(!matches!(mode, FrameSkipMode::SKIP_UNTIL_SEEN));
        let no_caller = DirectHandle::<Object, Handle<Object>>::new();
        // The call below can't fail because constructor is a builtin.
        // DCHECK(constructor->shared()->has_builtin_id());
        Self::construct_with_mode(
            isolate,
            constructor,
            DirectHandle::from_direct_handle_js_function(constructor),
            DirectHandle::from_direct_handle(msg),
            options,
            mode,
            no_caller,
            StackTraceCollection::Enabled,
        )
        .to_handle_checked()
    }

    pub unsafe fn shadow_realm_construct_type_error_copy(
        isolate: Ptr<Isolate>,
        original: DirectHandle<Object, Handle<Object>>,
        index: MessageTemplate,
        args: Vector<DirectHandle<Object, Handle<Object>>>,
    ) -> DirectHandle<JSObject> {
        if V8_FLAGS.clear_exceptions_on_js_entry.to_value() {
            // This function used to be implemented in JavaScript, and js_entry
            // clears any exceptions - so whenever we'd call this from C++,
            // exceptions would be cleared. Preserve this behavior.
            isolate.clear_exception();
            isolate.clear_pending_message();
        }
        let msg = MessageFormatter::format(isolate, index, args);
        let options =
            DirectHandle::<Object, Handle<Object>>::from_handle_undefined(isolate.factory().undefined_value());
        let mut maybe_error_object = <DirectHandle<JSObject>>::new();
        let mut error_stack = DirectHandle::<Object, Handle<Object>>::new();
        let mut collection = StackTraceCollection::Enabled;
        if is_js_object(original.deref_object()) {
            maybe_error_object = cast::<JSObject, Object, _, DirectHandle<JSObject>>(original);
            if !Self::get_formatted_stack(isolate, maybe_error_object).to_handle_direct_handle_ptr(error_stack.p()) {
                rt::dcheck!(isolate.has_exception());
                let exception = direct_handle_tagged::<Object, _, Handle<Object>>(isolate.exception(), isolate);
                isolate.clear_exception();
                // Return a new side-effect-free type_error to be loud about inner error.
                let string = Object::no_side_effects_to_string(isolate, exception);
                return DirectHandle::from_handle(isolate.factory().new_type_error_with_args_string_direct_handle(
                    MessageTemplate::ShadowRealmErrorStackThrows,
                    string,
                ));
            } else if is_null_or_undefined(error_stack.deref_object()) {
                // If the error stack property is null or undefined, create a new error.
                collection = StackTraceCollection::Enabled;
            } else if is_primitive(error_stack.deref_object()) {
                // If the error stack property is found (must be a formatted string, not
                // an unformatted FixedArray), set collection to disabled and reuse the
                // existing stack. If the `Error.prepareStackTrace` returned a primitive,
                // use it as the stack as well.
                collection = StackTraceCollection::Disabled;
            } else {
                // The error stack property is an arbitrary value. Return a new type_error
                // about the non-string value.
                let string = Object::no_side_effects_to_string(isolate, error_stack);
                return DirectHandle::from_handle(isolate.factory().new_type_error_with_args_string_direct_handle(
                    MessageTemplate::ShadowRealmErrorStackNonString,
                    string,
                ));
            }
        }
        let no_caller = DirectHandle::<Object, Handle<Object>>::new();
        let constructor = <DirectHandle<JSFunction>>::from_handle(isolate.type_error_function());
        let new_error = <DirectHandle<JSObject>>::from_handle(
            Self::construct_with_mode(
                isolate,
                constructor,
                DirectHandle::from_direct_handle_js_function(constructor),
                DirectHandle::from_direct_handle(msg),
                options,
                FrameSkipMode::SKIP_NONE,
                no_caller,
                collection,
            )
            .to_handle_checked(),
        );
        // If collection is disabled, reuse the existing stack string from the
        // original error object.
        if matches!(collection, StackTraceCollection::Disabled) {
            // Error stack symbol is a private symbol and set it on an error object
            // created from built-in error constructor should not throw.
            Object::set_property_isolate(
                isolate,
                DirectHandle::from_direct_handle_js_object(new_error),
                DirectHandle::from_handle_symbol(isolate.factory().error_stack_symbol()),
                error_stack,
                StoreOrigin::MaybeKeyed,
                just(ShouldThrow::ThrowOnError),
            )
            .check();
        }
        new_error
    }
}

pub unsafe fn compute_location(isolate: Ptr<Isolate>, target: Ptr<MessageLocation>) -> bool {
    rt::local!(it = JavaScriptStackFrameIterator::construct(isolate));
    if !it.done() {
        // Compute the location from the function and the relocation info of the
        // baseline code. For optimized code this will use the deoptimization
        // information to get canonical location information.
        rt::local!(summaries, FrameSummaries);
        it.frame().dyn_summarize(summaries, AllowAllocation::new(true));
        let _summaries = rt::guard(summaries);
        if summaries.size() == 0 {
            // DCHECK_EQ(it.frame()->function()->shared()->builtin_id(), Builtin::kWasmMethodWrapper);
            return false;
        }
        let summary = summaries.frames.back_mut().as_java_script();
        let shared = Handle_2::with_object(summary.function().shared(), isolate);
        let script =
            Handle::<Object>::with_object_object(TaggedObject::from_tagged_impl(shared.script().base), isolate);
        SharedFunctionInfo::ensure_source_positions_available(isolate, DirectHandle::from_handle(shared));
        let pos = summary.abstract_code().source_position(isolate, summary.code_offset());
        if is_script(script.deref_object())
            && !is_undefined(cast::<Script, Object, _, Handle_2<Script>>(script).source().base)
        {
            let casted_script = cast::<Script, Object, _, Handle_2<Script>>(script);
            {
                rt::local!(
                    t = MessageLocation::construct_with_script_and_shared_and_start_pos(
                        casted_script,
                        pos,
                        pos.wrapping_add(1),
                        shared
                    )
                );
                *target.m() = *t;
            }
            return true;
        }
    }
    false
}

pub unsafe fn build_default_call_site(
    isolate: Ptr<Isolate>,
    object: DirectHandle<Object, Handle<Object>>,
) -> DirectHandle<String> {
    rt::local!(builder = IncrementalStringBuilder::construct(isolate));
    builder.append_string_string(DirectHandle::from_handle(Object::type_of(isolate, object)));
    if is_string(object.deref_object()) {
        builder.append_c_string_literal::<3, 3>(Ptr::new(rt::literal(b" \"\0")));
        let string = cast::<String, Object, _, DirectHandle<String>>(object);
        // This threshold must be sufficiently far below String::MAX_LENGTH that
        // the {builder}'s result can never exceed that limit.
        let max_printed_string_length: i32 = 100;
        builder.append_string_capped(string, max_printed_string_length as u32);
        builder.append_c_string_literal::<2, 2>(Ptr::new(rt::literal(b"\"\0")));
    } else if is_null_object(object.deref_object()) {
        builder.append_c_string_literal::<6, 6>(Ptr::new(rt::literal(b" null\0")));
    } else if is_true_object(object.deref_object()) {
        builder.append_c_string_literal::<6, 6>(Ptr::new(rt::literal(b" true\0")));
    } else if is_false_object(object.deref_object()) {
        builder.append_c_string_literal::<7, 7>(Ptr::new(rt::literal(b" false\0")));
    } else if is_number(object.deref_object()) {
        builder.append_character(b' ');
        builder.append_string_string(DirectHandle::from_handle(
            isolate.factory().number_to_string_with_number(object, NumberCacheMode::Both),
        ));
    }
    builder.finish(ShouldThrow::ThrowOnError).to_handle_checked()
}

pub unsafe fn render_call_site(
    isolate: Ptr<Isolate>,
    object: DirectHandle<Object, Handle<Object>>,
    location: Ptr<MessageLocation>,
    hint: Ptr<ErrorHint>,
) -> DirectHandle<String> {
    if compute_location(isolate, location) {
        let flags = UnoptimizedCompileFlags::for_function_compile(isolate, location.shared().deref());
        flags.set_is_reparse(true);
        rt::scoped!(UnoptimizedCompileState, compile_state = UnoptimizedCompileState::new());
        rt::object!(reusable_state = ReusableUnoptimizedCompileState::construct(isolate));
        rt::object!(info = ParseInfo::construct(isolate, flags, compile_state.p(), reusable_state));
        if parse_any(info, DirectHandle::from_handle(location.shared()), isolate, ReportStatisticsMode::new(false)) {
            info.ast_value_factory().internalize(isolate);
            rt::object!(
                printer = CallPrinter::construct(
                    isolate,
                    location.shared().is_user_java_script(),
                    SpreadErrorInArgsHint::NoErrorInArgs
                )
            );
            let str_ = printer.print_function_literal(info.literal(), location.start_pos());
            *hint.m() = printer.get_error_hint();
            if str_.length() > 0 {
                return str_;
            }
        }
    }
    build_default_call_site(isolate, object)
}

pub unsafe fn update_error_template(hint: ErrorHint, default_id: MessageTemplate) -> MessageTemplate {
    match hint {
        ErrorHint::NormalIterator => MessageTemplate::NotIterable,
        ErrorHint::CallAndNormalIterator => MessageTemplate::NotCallableOrIterable,
        ErrorHint::AsyncIterator => MessageTemplate::NotAsyncIterable,
        ErrorHint::CallAndAsyncIterator => MessageTemplate::NotCallableOrAsyncIterable,
        ErrorHint::None => default_id,
    }
}

impl ErrorUtils {
    pub unsafe fn new_iterator_error(
        isolate: Ptr<Isolate>,
        source: DirectHandle<Object, Handle<Object>>,
    ) -> DirectHandle<JSObject> {
        rt::local!(location = MessageLocation::construct());
        let mut hint = ErrorHint::None;
        let callsite = render_call_site(isolate, source, location, hint.p());
        let mut id = MessageTemplate::NotIterableNoSymbolLoad;
        if matches!(hint, ErrorHint::None) {
            let iterator_symbol = <DirectHandle<Symbol>>::from_handle(isolate.factory().iterator_symbol());
            return DirectHandle::from_handle(isolate.factory().new_type_error_with_2_args_symbol(
                id,
                callsite,
                iterator_symbol,
            ));
        }
        id = update_error_template(hint, id);
        DirectHandle::from_handle(isolate.factory().new_type_error_with_args_string_direct_handle(id, callsite))
    }

    /// Returns the Exception sentinel.
    pub unsafe fn throw_spread_arg_error(
        isolate: Ptr<Isolate>,
        id: MessageTemplate,
        object: DirectHandle<Object, Handle<Object>>,
    ) -> TaggedObject {
        rt::local!(location = MessageLocation::construct());
        let mut callsite = <DirectHandle<String>>::new();
        if compute_location(isolate, location) {
            let flags = UnoptimizedCompileFlags::for_function_compile(isolate, location.shared().deref());
            flags.set_is_reparse(true);
            rt::scoped!(UnoptimizedCompileState, compile_state = UnoptimizedCompileState::new());
            rt::object!(reusable_state = ReusableUnoptimizedCompileState::construct(isolate));
            rt::object!(info = ParseInfo::construct(isolate, flags, compile_state.p(), reusable_state));
            if parse_any(info, DirectHandle::from_handle(location.shared()), isolate, ReportStatisticsMode::new(false))
            {
                info.ast_value_factory().internalize(isolate);
                rt::object!(
                    printer = CallPrinter::construct(
                        isolate,
                        location.shared().is_user_java_script(),
                        SpreadErrorInArgsHint::ErrorInArgs
                    )
                );
                let str_ = printer.print_function_literal(info.literal(), location.start_pos());
                callsite = if str_.length() > 0 { str_ } else { build_default_call_site(isolate, object) };
                if !printer.spread_arg().is_null() {
                    // Change the message location to point at the property name.
                    let pos = printer.spread_arg().position();
                    rt::local!(
                        t = MessageLocation::construct_with_script_and_shared_and_start_pos(
                            location.script(),
                            pos,
                            pos.wrapping_add(1),
                            location.shared()
                        )
                    );
                    *location.m() = *t;
                }
            } else {
                callsite = build_default_call_site(isolate, object);
            }
        }
        if matches!(id, MessageTemplate::SpreadIteratorSymbolNonCallable) {
            isolate.throw_at(DirectHandle::from_handle(isolate.factory().new_type_error(id)), location);
        } else {
            isolate.throw_at(
                DirectHandle::from_handle(
                    isolate
                        .factory()
                        .new_type_error_with_2_args_object_direct_handle_string_direct_handle(id, callsite, object),
                ),
                location,
            );
        }
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    }

    pub unsafe fn new_called_non_callable_error(
        isolate: Ptr<Isolate>,
        source: DirectHandle<Object, Handle<Object>>,
    ) -> DirectHandle<JSObject> {
        rt::local!(location = MessageLocation::construct());
        let mut hint = ErrorHint::None;
        let callsite = render_call_site(isolate, source, location, hint.p());
        let mut id = MessageTemplate::CalledNonCallable;
        id = update_error_template(hint, id);
        DirectHandle::from_handle(isolate.factory().new_type_error_with_args_string_direct_handle(id, callsite))
    }

    pub unsafe fn new_constructed_non_constructable(
        isolate: Ptr<Isolate>,
        source: DirectHandle<Object, Handle<Object>>,
    ) -> DirectHandle<JSObject> {
        rt::local!(location = MessageLocation::construct());
        let mut hint = ErrorHint::None;
        let callsite = render_call_site(isolate, source, location, hint.p());
        let id = MessageTemplate::NotConstructor;
        DirectHandle::from_handle(isolate.factory().new_type_error_with_args_string_direct_handle(id, callsite))
    }

    /// Returns the Exception sentinel.
    pub unsafe fn throw_load_from_null_or_undefined(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Object, Handle<Object>>,
        key: MaybeDirectHandle<Object>,
    ) -> TaggedObject {
        rt::dcheck!(is_null_or_undefined(object.deref_object()));
        let mut maybe_property_name = MaybeDirectHandle::<String>::new();
        // Try to extract the property name from the given key, if any.
        let mut key_handle = DirectHandle::<Object, Handle<Object>>::new();
        if key.to_handle_direct_handle_ptr(key_handle.p()) {
            if is_string(key_handle.deref_object()) {
                maybe_property_name =
                    MaybeDirectHandle::from_direct_handle(cast::<String, Object, _, DirectHandle<String>>(key_handle));
            } else {
                maybe_property_name = Object::no_side_effects_to_maybe_string(isolate, key_handle);
            }
        }
        let mut callsite = <DirectHandle<String>>::new();
        // Inline the render_call_site logic here so that we can additionally access the
        // destructuring property.
        let mut location_computed = false;
        let mut is_destructuring = false;
        rt::local!(location = MessageLocation::construct());
        if compute_location(isolate, location) {
            location_computed = true;
            let flags = UnoptimizedCompileFlags::for_function_compile(isolate, location.shared().deref());
            flags.set_is_reparse(true);
            rt::scoped!(UnoptimizedCompileState, compile_state = UnoptimizedCompileState::new());
            rt::object!(reusable_state = ReusableUnoptimizedCompileState::construct(isolate));
            rt::object!(info = ParseInfo::construct(isolate, flags, compile_state.p(), reusable_state));
            if parse_any(info, DirectHandle::from_handle(location.shared()), isolate, ReportStatisticsMode::new(false))
            {
                info.ast_value_factory().internalize(isolate);
                rt::object!(
                    printer = CallPrinter::construct(
                        isolate,
                        location.shared().is_user_java_script(),
                        SpreadErrorInArgsHint::NoErrorInArgs
                    )
                );
                let str_ = printer.print_function_literal(info.literal(), location.start_pos());
                let mut pos: i32 = -1;
                is_destructuring = !printer.destructuring_assignment().is_null();
                if is_destructuring {
                    // If we don't have one yet, try to extract the property name from the
                    // destructuring property in the AST.
                    let destructuring_prop = printer.destructuring_prop();
                    if maybe_property_name.is_null()
                        && !destructuring_prop.is_null()
                        && destructuring_prop.key().is_property_name()
                    {
                        maybe_property_name = MaybeDirectHandle::<String>::from_handle::<InternalizedString, _>(
                            destructuring_prop.key().as_literal_mut().as_raw_property_name().string(),
                        );
                        // Change the message location to point at the property name.
                        pos = destructuring_prop.key().position();
                    }
                    if maybe_property_name.is_null() {
                        // Change the message location to point at the destructured value.
                        pos = printer.destructuring_assignment().value().position();
                    }
                    // If we updated the pos to a valid pos, rewrite the location.
                    if pos != -1 {
                        rt::local!(
                            t = MessageLocation::construct_with_script_and_shared_and_start_pos(
                                location.script(),
                                pos,
                                pos.wrapping_add(1),
                                location.shared()
                            )
                        );
                        *location.m() = *t;
                    }
                }
                if str_.length() > 0 {
                    callsite = str_;
                }
            }
        }
        if callsite.is_null() {
            callsite = build_default_call_site(isolate, object);
        }
        let mut property_name = <DirectHandle<String>>::new();
        let error: DirectHandle<JSObject> = if is_destructuring {
            if maybe_property_name.to_handle(property_name.p()) {
                <DirectHandle<JSObject>>::from_handle(
                    isolate.factory().new_type_error_with_3_args_string_direct_handle(
                        MessageTemplate::NonCoercibleWithProperty,
                        property_name,
                        callsite,
                        object,
                    ),
                )
            } else {
                <DirectHandle<JSObject>>::from_handle(
                    isolate.factory().new_type_error_with_2_args_object_direct_handle_string_direct_handle(
                        MessageTemplate::NonCoercible,
                        callsite,
                        object,
                    ),
                )
            }
        } else if !key.to_handle_direct_handle_ptr(key_handle.p()) || !maybe_property_name.to_handle(property_name.p())
        {
            <DirectHandle<JSObject>>::from_handle(
                isolate
                    .factory()
                    .new_type_error_with_args_object_direct_handle(MessageTemplate::NonObjectPropertyLoad, object),
            )
        } else if key_handle.deref_object().eq(ReadOnlyRoots::from_isolate(isolate).iterator_symbol().base.base.base) {
            Self::new_iterator_error(isolate, object)
        } else {
            <DirectHandle<JSObject>>::from_handle(
                isolate.factory().new_type_error_with_2_args_string_direct_handle_object(
                    MessageTemplate::NonObjectPropertyLoadWithProperty,
                    object,
                    property_name,
                ),
            )
        };
        if location_computed {
            isolate.throw_at(error, location);
        } else {
            isolate.throw(TaggedObject::from_tagged_impl(error.deref().base.base), Ptr::null(), false);
        }
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    }

    /// Returns true if given object has own |error_stack_symbol| property.
    pub unsafe fn has_error_stack_symbol_own_property(isolate: Ptr<Isolate>, object: DirectHandle<JSObject>) -> bool {
        // TODO(v8:5962): consider adding object->is_wasm_exception_package() here
        // once it's guaranteed that WasmExceptionPackage has |error_stack_symbol|
        // property.
        let name = <DirectHandle<Name>>::from_handle_symbol(isolate.factory().error_stack_symbol());
        if is_js_error_heap_object(object.deref().base) {
            // DCHECK(JSReceiver::has_own_property(isolate, object, name).from_maybe(false));
            return true;
        }
        JSReceiver::has_own_property_name(isolate, DirectHandle::from_direct_handle_js_object(object), name)
            .from_maybe(Ptr::to(&mut false))
    }

    /// Gets |error_stack_symbol| property value by looking up the prototype chain.
    pub unsafe fn get_error_stack_property(
        isolate: Ptr<Isolate>,
        maybe_error_object: DirectHandle<JSReceiver>,
    ) -> StackPropertyLookupResult {
        rt::local!(
            it = LookupIterator::construct(
                isolate,
                DirectHandle::from_direct_handle_js_receiver(maybe_error_object),
                DirectHandle::from_handle_symbol(isolate.factory().error_stack_symbol()),
                LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
            )
        );
        let result = JSReceiver::get_data_property(it, AllowAllocation::new(true));
        if !it.is_found() {
            return StackPropertyLookupResult {
                error_stack_symbol_holder: MaybeDirectHandle::new(),
                error_stack: Handle::from_handle(isolate.factory().undefined_value()),
            };
        }
        StackPropertyLookupResult {
            error_stack_symbol_holder: MaybeDirectHandle::from_direct_handle(
                it.get_holder::<JSObject, Handle_2<JSObject>>(),
            ),
            error_stack: result,
        }
    }

    pub unsafe fn get_formatted_stack(
        isolate: Ptr<Isolate>,
        maybe_error_object: DirectHandle<JSObject>,
    ) -> MaybeDirectHandle<Object> {
        if is_access_check_needed_heap_object(maybe_error_object.deref().base)
            && !isolate.may_access(DirectHandle::from_handle(isolate.native_context()), maybe_error_object)
        {
            return_on_exception!(isolate.report_failed_access_check(maybe_error_object));
            unreachable!();
        }
        let lookup =
            Self::get_error_stack_property(isolate, DirectHandle::from_direct_handle_js_object(maybe_error_object));
        if is_error_stack_data(lookup.error_stack.deref_object()) {
            let error_stack_data = cast::<ErrorStackData, Object, _, Handle_2<ErrorStackData>>(lookup.error_stack);
            if error_stack_data.has_formatted_stack() {
                return MaybeDirectHandle::<Object>::from_direct_handle_js_any(direct_handle_tagged(
                    error_stack_data.formatted_stack(),
                    isolate,
                ));
            }
            let error_object = lookup.error_stack_symbol_holder.to_handle_checked();
            let expanded = CallSiteInfo::expand_deferred_frames(
                isolate,
                handle(error_stack_data.raw_data_for_call_site_infos(), isolate),
            );
            let mut formatted_stack = DirectHandle::<Object, Handle<Object>>::new();
            if !Self::format_stack_trace(isolate, error_object, DirectHandle::from_handle_fixed_array(expanded))
                .to_js_any(formatted_stack.p())
            {
                rt::dcheck!(isolate.has_exception());
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            error_stack_data.set_formatted_stack(
                cast::<JSAny, Object, _, _>(formatted_stack.deref_object()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            return MaybeDirectHandle::from_direct_handle_2(formatted_stack);
        }
        if is_fixed_array(lookup.error_stack.deref_object()) {
            let error_object = lookup.error_stack_symbol_holder.to_handle_checked();
            let expanded = CallSiteInfo::expand_deferred_frames(
                isolate,
                handle(cast::<FixedArray, Object, _, Tagged<FixedArray>>(lookup.error_stack.deref_object()), isolate),
            );
            let mut formatted_stack = DirectHandle::<Object, Handle<Object>>::new();
            if !Self::format_stack_trace(isolate, error_object, DirectHandle::from_handle_fixed_array(expanded))
                .to_js_any(formatted_stack.p())
            {
                rt::dcheck!(isolate.has_exception());
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            return_on_exception!(Object::set_property_isolate(
                isolate,
                DirectHandle::from_direct_handle_js_object(error_object),
                DirectHandle::from_handle_symbol(isolate.factory().error_stack_symbol()),
                formatted_stack,
                StoreOrigin::MaybeKeyed,
                just(ShouldThrow::ThrowOnError)
            ));
            return MaybeDirectHandle::from_direct_handle_2(formatted_stack);
        }
        MaybeDirectHandle::from_handle::<Object, _>(lookup.error_stack)
    }

    pub unsafe fn set_formatted_stack(
        isolate: Ptr<Isolate>,
        maybe_error_object: DirectHandle<JSObject>,
        formatted_stack: DirectHandle<JSAny, Handle<JSAny>>,
    ) {
        if is_access_check_needed_heap_object(maybe_error_object.deref().base)
            && !isolate.may_access(DirectHandle::from_handle(isolate.native_context()), maybe_error_object)
        {
            use_2!(Use::new(Ptr::to(&mut isolate.report_failed_access_check(maybe_error_object))));
            return;
        }
        let lookup =
            Self::get_error_stack_property(isolate, DirectHandle::from_direct_handle_js_object(maybe_error_object));
        let mut error_object = <DirectHandle<JSObject>>::new();
        // Do nothing in case |maybe_error_object| is not an Error, i.e. its
        // prototype doesn't contain objects with |error_stack_symbol| property.
        if !lookup.error_stack_symbol_holder.to_handle(error_object.p()) {
            return;
        }
        if is_error_stack_data(lookup.error_stack.deref_object()) {
            let error_stack_data = cast::<ErrorStackData, Object, _, Handle_2<ErrorStackData>>(lookup.error_stack);
            error_stack_data.set_formatted_stack(formatted_stack.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        } else {
            Object::set_property_isolate(
                isolate,
                DirectHandle::from_direct_handle_js_object(error_object),
                DirectHandle::from_handle_symbol(isolate.factory().error_stack_symbol()),
                DirectHandle::from_direct_handle_js_any(formatted_stack),
                StoreOrigin::MaybeKeyed,
                just(ShouldThrow::ThrowOnError),
            )
            .check();
        }
    }

    /// Collects the stack trace and installs the stack property accessors.
    pub unsafe fn capture_stack_trace(
        isolate: Ptr<Isolate>,
        object: DirectHandle<JSObject>,
        mode: FrameSkipMode,
        caller: Handle<Object>,
    ) -> MaybeHandle<Object> {
        let factory = isolate.factory();
        let name = Handle_2::<Name>::from_handle(factory.stack_string());
        // Explicitly check for frozen objects to simplify things since we need to
        // add both "stack" and "error_stack_symbol" properties in one go.
        if !JSObject::is_extensible(isolate, object) {
            throw_new_error_4!(isolate, new_type_error_with_args_name_handle(MessageTemplate::DefineDisallowed, name));
        }
        // Add the stack accessors.
        let mut desc = PropertyDescriptor::new();
        desc.set_enumerable(false);
        desc.set_configurable(true);
        desc.set_get(DirectHandle::<UnionStringFunctionTemplateInfo, Handle<UnionStringFunctionTemplateInfo>>::from_handle_function_template_info(factory.error_stack_getter_fun_template()));
        desc.set_set(DirectHandle::<UnionStringFunctionTemplateInfo, Handle<UnionStringFunctionTemplateInfo>>::from_handle_function_template_info(factory.error_stack_setter_fun_template()));
        let success = JSReceiver::define_own_property(
            isolate,
            DirectHandle::from_direct_handle_js_object(object),
            DirectHandle::<Object, Handle<Object>>::from_handle_name(name),
            desc.p(),
            just(ShouldThrow::ThrowOnError),
        );
        maybe_return!(success, MaybeHandle::<Object>::new());
        // Collect the stack trace and store it in |object|'s private
        // "error_stack_symbol" property.
        return_on_exception_2!(isolate.capture_and_set_error_stack(object, mode, caller));
        MaybeHandle::from_handle(isolate.factory().undefined_value())
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/execution/messages.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
