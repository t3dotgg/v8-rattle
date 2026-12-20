// Copyright 2006-2008 the V8 project authors. All rights reserved.
// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/messages.cc, src/execution/messages.h

use crate::include::v8_isolate;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_internal::MESSAGE_LISTENER_TAG;
use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::{Maybe, NULL_MAYBE, just_move};
use crate::include::v8_message::Message;
use crate::include::v8_value::Value;
use crate::lib::array::ArrayObjectDirectHandle2;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::UniquePtrI8Array;
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::opaque::{AllowAllocationTag, HeapObjectSizeTag, ReportStatisticsModeTag};
use crate::src::api::api::{Utils, to_c_data};
use crate::src::ast::ast::{Assignment, AstNode, Expression, Literal};
use crate::src::ast::ast_value_factory::{AstRawString, AstValueFactory};
use crate::src::ast::prettyprinter::{CallPrinter, ErrorHint, SpreadErrorInArgsHint};
use crate::src::base::logging::{fatal, fatal_no_security_impact, unreachable, v8_fatal};
use crate::src::base::macros::{Use, use_};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{
    ConstVector, Vector, vector_of_array_ref_2, vector_of_initializer_list, vector_of_with_size,
};
use crate::src::common::assert_scope::DisallowJavascriptExecution;
use crate::src::common::globals::{AllocationHint, AllocationType, NewJSObjectType, ShouldThrow, StoreOrigin};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::execution::Execution;
use crate::src::execution::frames::{
    CommonFrameWithJSLinkage, CommonFrameWithJSLinkageVtable, FrameSummaries, FrameSummary, JavaScriptFrameSummary,
    JavaScriptStackFrameIterator,
};
use crate::src::execution::isolate::{ExceptionScope, Isolate, StackLimitCheck, maybe_return, return_on_exception};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{
    DirectHandle, Handle, HandleScope, direct_handle_tagged, handle, indirect_handle_with_isolate,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle, indirect_handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::{FactoryBase, NumberCacheMode};
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::call_site_info::{CallSiteInfo, CallSiteInfoFields, serialize_call_site_info};
use crate::src::objects::casting::{cast, try_cast_object_direct_handle};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::debug_objects::{ErrorStackData, StackTraceInfo};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_array::{ArrayList, DEFAULT_MODE, FixedArray, TaggedArrayBase, TaggedArrayBaseArrayList};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::foreign::Foreign;
use crate::src::objects::heap_object::{
    is_error_stack_data, is_fixed_array, is_js_error, is_js_error_heap_object, is_js_function,
    is_js_global_object_heap_object, is_js_object, is_js_receiver, is_script, is_string,
};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSGlobalObject, JSGlobalProxy, JSMessageObject, JSObject, JSReceiver};
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration};
use crate::src::objects::map::is_primitive;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::object_predicates::is_number;
use crate::src::objects::objects::{Object, WriteBarrierMode, is_access_check_needed_heap_object};
use crate::src::objects::oddball::Undefined;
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
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion};
use crate::src::objects::union::{UnionHeapNumberBigInt, UnionHeapNumberFunctionTemplateInfo};
use crate::src::parsing::parse_info::{
    ParseInfo, ReusableUnoptimizedCompileState, UnoptimizedCompileFlags, UnoptimizedCompileState,
};
use crate::src::parsing::parsing::parse_any;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::strings::string_builder::IncrementalStringBuilder;
use crate::src::utils::utils::print_f;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MessageLocation {
    pub script: Handle<Script>,
    pub start_pos: i32,
    pub end_pos: i32,
    pub bytecode_offset: i32,
    pub shared: Handle<SharedFunctionInfo>,
}

impl MessageLocation {
    #[inline]
    pub unsafe fn script(this: *const Self) -> Handle<Script> { (*this).script }

    #[inline]
    pub unsafe fn start_pos(this: *const Self) -> i32 { (*this).start_pos }

    #[inline]
    pub unsafe fn end_pos(this: *const Self) -> i32 { (*this).end_pos }

    #[inline]
    pub unsafe fn bytecode_offset(this: *const Self) -> i32 { (*this).bytecode_offset }

    #[inline]
    pub unsafe fn shared(this: *const Self) -> Handle<SharedFunctionInfo> { (*this).shared }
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
    pub unsafe fn construct_with_script(this: *mut Self, script: Handle<Script>, start_pos: i32, end_pos: i32) {
        (*this).script = script;
        (*this).start_pos = start_pos;
        (*this).end_pos = end_pos;
        (*this).bytecode_offset = -1;
        (*this).shared = Handle::<SharedFunctionInfo>::new();
    }

    pub unsafe fn construct_with_script_and_shared_and_start_pos(
        this: *mut Self,
        script: Handle<Script>,
        start_pos: i32,
        end_pos: i32,
        shared: Handle<SharedFunctionInfo>,
    ) {
        (*this).script = script;
        (*this).start_pos = start_pos;
        (*this).end_pos = end_pos;
        (*this).bytecode_offset = -1;
        (*this).shared = shared;
    }

    /// Constructor for when source positions were not collected but which can be
    /// reconstructed from the SharedFunctionInfo and bytecode offset.
    pub unsafe fn construct_with_script_and_shared(
        this: *mut Self,
        script: Handle<Script>,
        shared: Handle<SharedFunctionInfo>,
        bytecode_offset: i32,
    ) {
        (*this).script = script;
        (*this).start_pos = -1;
        (*this).end_pos = -1;
        (*this).bytecode_offset = bytecode_offset;
        (*this).shared = shared;
    }

    pub unsafe fn construct(this: *mut Self) {
        (*this).script = Handle::<Script>::new();
        (*this).start_pos = -1;
        (*this).end_pos = -1;
        (*this).bytecode_offset = -1;
        (*this).shared = Handle::<SharedFunctionInfo>::new();
    }
}

impl MessageHandler {
    /// If no message listeners have been registered this one is called
    /// by default.
    pub unsafe fn default_message_report(
        isolate: *mut Isolate,
        loc: *const MessageLocation,
        message_obj: DirectHandle<Object>,
    ) {
        rt::scoped!(UniquePtrI8Array, str_ = Self::get_localized_message(isolate, message_obj));
        if loc.is_null() {
            print_f(c"%s\n".as_ptr(), rt::va!(str_.get()));
        } else {
            let _scope = rt::scoped(HandleScope::new(isolate));
            let data = DirectHandle::<Object>::with_object_object(
                Script::name(MessageLocation::script(loc).arrow().arrow()),
                isolate,
            );
            rt::scoped!(UniquePtrI8Array, data_str = UniquePtrI8Array::new());
            if is_string(data.deref_object()) {
                UniquePtrI8Array::assign_move(
                    &raw mut data_str,
                    &mut rt::scoped(String::to_c_string(
                        cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(data)
                            .arrow()
                            .arrow()
                            .arrow(),
                        std::ptr::null_mut::<usize>(),
                    ))
                    .0,
                );
            }
            print_f(
                c"%s:%i: %s\n".as_ptr(),
                rt::va!(
                    if data_str.to_bool() { data_str.get() as *const i8 } else { c"<unknown>".as_ptr() },
                    MessageLocation::start_pos(loc),
                    str_.get()
                ),
            );
        }
    }

    pub unsafe fn make_message_object(
        isolate: *mut Isolate,
        message: MessageTemplate,
        location: *const MessageLocation,
        argument: DirectHandle<Object>,
        stack_trace: DirectHandle<StackTraceInfo>,
    ) -> Handle<JSMessageObject> {
        let mut start: i32 = -1;
        let mut end: i32 = -1;
        let mut bytecode_offset: i32 = -1;
        let mut script_handle = DirectHandle::<Script>::from_handle(Factory::empty_script(Isolate::factory(isolate)));
        let mut shared_info = DirectHandle::<SharedFunctionInfo>::new();
        if !location.is_null() && !(*V8_FLAGS.p()).correctness_fuzzer_suppressions.to_bool() {
            start = MessageLocation::start_pos(location);
            end = MessageLocation::end_pos(location);
            script_handle = DirectHandle::<Script>::from_handle(MessageLocation::script(location));
            bytecode_offset = MessageLocation::bytecode_offset(location);
            shared_info = DirectHandle::<SharedFunctionInfo>::from_handle(MessageLocation::shared(location));
        }
        Factory::new_js_message_object(
            Isolate::factory(isolate),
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
        isolate: *mut Isolate,
        loc: *const MessageLocation,
        message: DirectHandle<JSMessageObject>,
    ) {
        let api_message_obj =
            Utils::message_to_local_object(DirectHandle::<Object>::from_direct_handle_js_message_object(message));
        if Message::error_level(Local::<Message>::arrow(&raw const api_message_obj))
            != v8_isolate::Isolate::MESSAGE_ERROR as i32
        {
            Self::report_message_no_exceptions(
                isolate,
                loc,
                DirectHandle::<Object>::from_direct_handle_js_message_object(message),
                Local::<Value>::new(),
            );
            return;
        }
        // We are calling into embedder's code which can throw exceptions.
        // Thus we need to save current exception state, reset it to the clean one
        // and ignore scheduled exceptions callbacks can throw.

        // We pass the exception object into the message handler callback though.
        let mut exception = DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ));
        if Isolate::has_exception(isolate) {
            exception = direct_handle_tagged::<TaggedObject, Object>(Isolate::exception(isolate), isolate);
        }
        let _exception_scope = rt::scoped(ExceptionScope::new(isolate));
        Isolate::clear_pending_message(isolate);
        // Turn the exception on the message into a string if it is an object.
        if is_js_object(JSMessageObject::argument(message.arrow().arrow().arrow())) {
            let _scope = rt::scoped(HandleScope::new(isolate));
            let argument = DirectHandle::<Object>::with_object_object(
                JSMessageObject::argument(message.arrow().arrow().arrow()),
                isolate,
            );
            let mut stringified = DirectHandle::<Object>::new();
            // Make sure we don't leak uncaught internally generated Error objects.
            let maybe_stringified: MaybeDirectHandle<Object> = if is_js_error(argument.deref_object()) {
                MaybeDirectHandle::<Object>::from_direct_handle_string(Object::no_side_effects_to_string(
                    isolate, argument,
                ))
            } else {
                rt::object!(catcher = TryCatch::construct(isolate as *mut v8_isolate::Isolate));
                TryCatch::set_verbose(catcher, false);
                TryCatch::set_capture_message(catcher, false);
                MaybeDirectHandle::<Object>::from_maybe_direct_handle::<String>(Object::to_string_object_direct_handle(
                    isolate, argument,
                ))
            };
            if !maybe_stringified.to_handle(&raw mut stringified) {
                Isolate::clear_pending_message(isolate);
                stringified = DirectHandle::<Object>::from_handle_internalized_string(
                    FactoryBase::<Factory>::exception_string::<Isolate>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
            JSMessageObject::set_argument(
                message.arrow().arrow().arrow(),
                stringified.deref_object(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        let api_exception_obj = Utils::to_local_object(exception);
        Self::report_message_no_exceptions(
            isolate,
            loc,
            DirectHandle::<Object>::from_direct_handle_js_message_object(message),
            api_exception_obj,
        );
    }

    pub unsafe fn report_message_no_exceptions(
        isolate: *mut Isolate,
        loc: *const MessageLocation,
        message: DirectHandle<Object>,
        api_exception_obj: Local<Value>,
    ) {
        let api_message_obj = Utils::message_to_local_object(message);
        let error_level = Message::error_level(Local::<Message>::arrow(&raw const api_message_obj));
        let global_listeners =
            DirectHandle::<ArrayList>::from_handle(Factory::message_listeners(Isolate::factory(isolate)));
        let global_length = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut ArrayList::ulength(
            global_listeners.arrow().arrow().arrow(),
        ));
        if global_length == 0 {
            Self::default_message_report(isolate, loc, message);
        } else {
            for i in 0..global_length {
                let _scope = rt::scoped(HandleScope::new(isolate));
                if is_undefined_object(TaggedArrayBaseArrayList::get(
                    global_listeners.arrow().arrow().arrow() as *const TaggedArrayBaseArrayList,
                    i,
                )) {
                    continue;
                }
                let listener =
                    cast::<TaggedObject, Tagged<FixedArray>, FixedArray, Object>(TaggedArrayBaseArrayList::get(
                        global_listeners.arrow().arrow().arrow() as *const TaggedArrayBaseArrayList,
                        i,
                    ));
                let callback_obj =
                    cast::<TaggedObject, Tagged<Foreign>, Foreign, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                        listener.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        0,
                    ));
                let message_levels = Smi::to_int(<TaggedArrayBase<FixedArray, Object>>::get(
                    listener.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    2,
                ));
                if (message_levels & error_level) == 0 {
                    continue;
                }
                let callback = to_c_data::<usize, { MESSAGE_LISTENER_TAG }>(
                    isolate,
                    TaggedObject::from_tagged_impl(callback_obj.base.base),
                );
                let callback_data = DirectHandle::<Object>::with_object_object(
                    <TaggedArrayBase<FixedArray, Object>>::get(
                        listener.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        1,
                    ),
                    isolate,
                );
                {
                    // Do not allow exceptions to propagate.
                    rt::object!(try_catch = TryCatch::construct(isolate as *mut v8_isolate::Isolate));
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
    }

    pub unsafe fn get_message(isolate: *mut Isolate, data: DirectHandle<Object>) -> DirectHandle<String> {
        let message = cast::<DirectHandle<Object>, DirectHandle<JSMessageObject>, JSMessageObject, Object>(data);
        let arg = DirectHandle::<Object>::with_object_object(
            JSMessageObject::argument(message.arrow().arrow().arrow()),
            isolate,
        );
        {
            let mut t = rt::room!([DirectHandle<Object>; 1]);
            MessageFormatter::format(
                isolate,
                JSMessageObject::type_(message.arrow().arrow().arrow()),
                if is_the_hole_object(arg.deref_object()) {
                    ConstVector::<DirectHandle<Object>>::new()
                } else {
                    t = [arg];
                    vector_of_initializer_list::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                        __begin: &raw const t as *const DirectHandle<Object>,
                        __size: 1,
                    })
                },
            )
        }
    }

    pub unsafe fn get_localized_message(isolate: *mut Isolate, data: DirectHandle<Object>) -> UniquePtrI8Array {
        let _scope = rt::scoped(HandleScope::new(isolate));
        String::to_c_string(Self::get_message(isolate, data).arrow().arrow().arrow(), std::ptr::null_mut::<usize>())
    }
}

/// Convert the raw frames as written by Isolate::capture_simple_stack_trace into
/// a JSArray of JSCallSite objects.
pub unsafe fn get_stack_frames(
    isolate: *mut Isolate,
    raw_data_for_call_site_infos: DirectHandle<FixedArray>,
) -> MaybeDirectHandle<JSArray> {
    let frame_count = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
        raw_data_for_call_site_infos.arrow().arrow().arrow() as *const FixedArrayBase,
    )) / CallSiteInfoFields::Count as u32;
    let constructor = DirectHandle::<JSFunction>::from_handle(Isolate::callsite_function(isolate));
    let sites = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        frame_count,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    for i in 0..frame_count {
        let frame = CallSiteInfo::construct_from_raw_data(isolate, raw_data_for_call_site_infos, i as i32);
        let mut site = DirectHandle::<JSObject>::new();
        if !JSObject::make(
            constructor,
            DirectHandle::<JSReceiver>::from_direct_handle_js_function(constructor),
            DirectHandle::<AllocationSite>::from_handle(Handle::<AllocationSite>::null()),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        )
        .to_direct_handle(&raw mut site)
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        if JSObject::set_own_property_ignore_attributes(
            site,
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::call_site_info_symbol(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase<Factory>)),
            DirectHandle::<Object>::from_direct_handle_call_site_info(frame),
            DONT_ENUM,
        )
        .is_empty()
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            sites.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            i,
            TaggedObject::from_tagged_impl(site.deref().base.base),
            DEFAULT_MODE,
        );
    }
    MaybeDirectHandle::from_handle::<JSArray>(Factory::new_js_array_with_elements(
        Isolate::factory(isolate),
        DirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(sites),
        ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
        AllocationType::Young,
    ))
}

pub unsafe fn append_error_string(
    isolate: *mut Isolate,
    error: DirectHandle<Object>,
    builder: *mut IncrementalStringBuilder,
) -> MaybeDirectHandle<Object> {
    rt::object!(try_catch = TryCatch::construct(isolate as *mut v8_isolate::Isolate));
    TryCatch::set_verbose(try_catch, false);
    TryCatch::set_capture_message(try_catch, false);
    let mut err_str = MaybeDirectHandle::<String>::from_maybe_handle(ErrorUtils::to_string(
        isolate,
        cast::<DirectHandle<Object>, DirectHandle<Object>, Object, Object>(error),
        ToStringMessageSource::PreferOriginalMessage,
    ));
    if err_str.is_null() {
        // Error.toString threw. Try to return a string representation of the thrown
        // exception instead.

        if Isolate::is_execution_terminating(isolate) {
            return MaybeDirectHandle::new();
        }
        let exception = DirectHandle::<Object>::with_object_object(Isolate::exception(isolate), isolate);
        TryCatch::reset(try_catch);
        err_str = MaybeDirectHandle::<String>::from_maybe_handle(ErrorUtils::to_string(
            isolate,
            exception,
            ToStringMessageSource::PreferOriginalMessage,
        ));
        if err_str.is_null() {
            // Formatting the thrown exception threw again, give up.
            if Isolate::is_execution_terminating(isolate) {
                return MaybeDirectHandle::new();
            }
            IncrementalStringBuilder::append_c_string_literal::<8, 8>(builder, rt::literal(b"<error>\0"));
        } else {
            // Formatted thrown exception successfully, append it.
            IncrementalStringBuilder::append_c_string_literal::<9, 9>(builder, rt::literal(b"<error: \0"));
            IncrementalStringBuilder::append_string_string(builder, err_str.to_handle_checked());
            IncrementalStringBuilder::append_character(builder, b'>');
        }
    } else {
        IncrementalStringBuilder::append_string_string(builder, err_str.to_handle_checked());
    }
    MaybeDirectHandle::from_direct_handle(error)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrepareStackTraceScope {
    pub isolate: *mut Isolate,
}

impl PrepareStackTraceScope {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let this = Self { isolate };
        Isolate::set_formatting_stack_trace(this.isolate, true);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Isolate::set_formatting_stack_trace((*this).isolate, false); }
}

impl rt::Destroy for PrepareStackTraceScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut PrepareStackTraceScope) { PrepareStackTraceScope::destroy(this) }
}

impl ErrorUtils {
    /// Formats a textual stack trace from the given structured stack trace.
    /// Note that this can call arbitrary JS code through Error.prepareStackTrace.
    pub unsafe fn format_stack_trace(
        isolate: *mut Isolate,
        error: DirectHandle<JSObject>,
        raw_stack: DirectHandle<Object>,
    ) -> MaybeDirectHandle<UnionHeapNumberBigInt> {
        if (*V8_FLAGS.p()).correctness_fuzzer_suppressions.to_bool() {
            return MaybeDirectHandle::from_handle::<InternalizedString>(FactoryBase::<Factory>::empty_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ));
        }
        let raw_data_for_call_site_infos =
            cast::<DirectHandle<Object>, DirectHandle<FixedArray>, FixedArray, Object>(raw_stack);
        let in_recursion = Isolate::formatting_stack_trace(isolate);
        let has_overflowed = StackLimitCheck::new(isolate).has_overflowed();
        let mut error_context = DirectHandle::<NativeContext>::new();
        if !in_recursion
            && !has_overflowed
            && JSReceiver::get_creation_context_with_isolate(
                error.arrow().arrow().arrow() as *const JSReceiver,
                isolate,
            )
            .to_handle(&raw mut error_context)
        {
            if Isolate::has_prepare_stack_trace_callback(isolate) {
                let _scope = rt::scoped(PrepareStackTraceScope::new(isolate));
                let mut sites = DirectHandle::<JSArray>::new();
                if !get_stack_frames(isolate, raw_data_for_call_site_infos).to(&raw mut sites) {
                    return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
                }
                let mut result = DirectHandle::<Object>::new();
                if !Isolate::run_prepare_stack_trace_callback(isolate, error_context, error, sites).to(&raw mut result)
                {
                    return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
                }
                return MaybeDirectHandle::from_direct_handle(cast::<
                    DirectHandle<Object>,
                    DirectHandle<UnionHeapNumberBigInt>,
                    UnionHeapNumberBigInt,
                    Object,
                >(result));
            } else {
                let global_error = DirectHandle::<JSFunction>::with_object(
                    Context::error_function(error_context.arrow().arrow().arrow() as *const Context),
                    isolate,
                );
                // If there's a user-specified "prepareStackTrace" function, call it on
                // the frames and use its result.

                let mut prepare_stack_trace = DirectHandle::<Object>::new();
                if !JSReceiver::get_property_str(
                    isolate,
                    DirectHandle::<JSReceiver>::from_direct_handle_js_function(global_error),
                    c"prepareStackTrace".as_ptr(),
                )
                .to_direct_handle(&raw mut prepare_stack_trace)
                {
                    return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
                }
                if is_js_function(prepare_stack_trace.deref_object()) {
                    let _scope = rt::scoped(PrepareStackTraceScope::new(isolate));
                    Isolate::count_usage(isolate, UseCounterFeature::ErrorPrepareStackTrace);
                    let mut sites = DirectHandle::<JSArray>::new();
                    if !get_stack_frames(isolate, raw_data_for_call_site_infos).to(&raw mut sites) {
                        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
                    }
                    let mut args = ArrayObjectDirectHandle2::new();
                    if is_js_global_object_heap_object(error.deref().base) {
                        // Pass global proxy instead of global object.
                        *ArrayObjectDirectHandle2::index(&raw mut args, 0) =
                            DirectHandle::<Object>::from_direct_handle_js_global_proxy(direct_handle_tagged::<
                                Tagged<JSGlobalProxy>,
                                JSGlobalProxy,
                            >(
                                JSGlobalObject::global_proxy(
                                    cast::<Tagged<JSObject>, Tagged<JSGlobalObject>, JSGlobalObject, JSObject>(
                                        error.deref(),
                                    )
                                    .arrow(),
                                ),
                                isolate,
                            ));
                    } else {
                        *ArrayObjectDirectHandle2::index(&raw mut args, 0) =
                            DirectHandle::<Object>::from_direct_handle_js_object(error);
                    }
                    *ArrayObjectDirectHandle2::index(&raw mut args, 1) =
                        DirectHandle::<Object>::from_direct_handle_js_array(sites);
                    let mut result = DirectHandle::<Object>::new();
                    if !Execution::call(
                        isolate,
                        prepare_stack_trace,
                        DirectHandle::<Object>::from_direct_handle_js_function(global_error),
                        vector_of_array_ref_2::<ArrayObjectDirectHandle2, DirectHandle<Object>>(&raw mut args)
                            .to_object_direct_handle_vector(),
                    )
                    .to_direct_handle(&raw mut result)
                    {
                        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
                    }
                    return MaybeDirectHandle::from_direct_handle(cast::<
                        DirectHandle<Object>,
                        DirectHandle<UnionHeapNumberBigInt>,
                        UnionHeapNumberBigInt,
                        Object,
                    >(result));
                }
            }
        }
        // Otherwise, run our internal formatting logic.
        rt::local!(builder = IncrementalStringBuilder::construct(isolate));
        if append_error_string(isolate, DirectHandle::<Object>::from_direct_handle_js_object(error), builder).is_empty()
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let elems_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            raw_data_for_call_site_infos.arrow().arrow().arrow() as *const FixedArrayBase,
        )) / CallSiteInfoFields::Count as u32;
        for i in 0..elems_len {
            IncrementalStringBuilder::append_c_string_literal::<9, 9>(builder, rt::literal(b"\n    at \0"));
            let frame = CallSiteInfo::construct_from_raw_data(isolate, raw_data_for_call_site_infos, i as i32);
            // TODO(marja): Avoid CallSiteInfo creation since we serialize it right
            // away.
            rt::object!(try_catch = TryCatch::construct(isolate as *mut v8_isolate::Isolate));
            serialize_call_site_info(isolate, frame, builder);
            if Isolate::has_exception(isolate) {
                // CallSite.toString threw. Parts of the current frame might have been
                // stringified already regardless. Still, try to append a string
                // representation of the thrown exception.

                let exception = DirectHandle::<Object>::with_object_object(Isolate::exception(isolate), isolate);
                TryCatch::reset(try_catch);
                let exception_string = MaybeDirectHandle::<String>::from_maybe_handle(Self::to_string(
                    isolate,
                    exception,
                    ToStringMessageSource::CurrentMessageProperty,
                ));
                if exception_string.is_null() {
                    // Formatting the thrown exception threw again, give up.

                    IncrementalStringBuilder::append_c_string_literal::<8, 8>(builder, rt::literal(b"<error>\0"));
                } else {
                    // Formatted thrown exception successfully, append it.
                    IncrementalStringBuilder::append_c_string_literal::<9, 9>(builder, rt::literal(b"<error: \0"));
                    IncrementalStringBuilder::append_string_string(builder, exception_string.to_handle_checked());
                    IncrementalStringBuilder::append_c_string_literal::<8, 8>(builder, rt::literal(b"<error>\0"));
                }
            }
        }
        MaybeDirectHandle::from_maybe_direct_handle::<String>(IncrementalStringBuilder::finish(
            builder,
            ShouldThrow::ThrowOnError,
        ))
    }
}

impl MessageFormatter {
    pub unsafe fn format(
        isolate: *mut Isolate,
        index: MessageTemplate,
        args: ConstVector<DirectHandle<Object>>,
    ) -> DirectHandle<String> {
        let mut arg_strings = rt::room!([DirectHandle<String>; 3]);
        rt::construct_array(
            &raw mut arg_strings as *mut DirectHandle<String>,
            rt::len(&raw const arg_strings),
            |e_1| *e_1 = DirectHandle::<String>::new(),
        );
        for i in 0..args.size() {
            *(&raw mut arg_strings as *mut DirectHandle<String>).add(i) =
                Object::no_side_effects_to_string(isolate, *args.index(i));
        }
        rt::object!(try_catch = TryCatch::construct(isolate as *mut v8_isolate::Isolate));
        TryCatch::set_verbose(try_catch, false);
        TryCatch::set_capture_message(try_catch, false);
        let maybe_result_string = Self::try_format(
            isolate,
            index,
            vector_of_with_size::<*mut DirectHandle<String>, Vector<DirectHandle<String>>>(
                &raw mut arg_strings as *mut DirectHandle<String>,
                args.size(),
            )
            .to_string_direct_handle_vector(),
        );
        let mut result_string = Handle::<String>::new();
        if !maybe_result_string.to_handle(&raw mut result_string) {
            return DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::internalize_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"<error>".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
            ));
        }
        // A string that has been obtained from JS code in this way is
        // likely to be a complicated ConsString of some sort.  We flatten it
        // here to improve the efficiency of converting it to a C string and
        // other operations that are likely to take place (see get_localized_message
        // for example).
        DirectHandle::from_handle(String::flatten_isolate_string_handle(isolate, result_string, AllocationType::Young))
    }

    pub unsafe fn template_string(index: MessageTemplate) -> *const i8 {
        match index {
            MessageTemplate::None => rt::EMPTY.as_ptr(),
            MessageTemplate::ConflictingPrivateName => c"Operation is ambiguous because there are more than one private name'%' on the object".as_ptr(),
            MessageTemplate::CyclicProto => c"Cyclic __proto__ value".as_ptr(),
            MessageTemplate::Debugger => c"Debugger: %".as_ptr(),
            MessageTemplate::DebuggerLoading => c"Error loading debugger".as_ptr(),
            MessageTemplate::DefaultOptionsMissing => c"Internal % error. Default options are missing.".as_ptr(),
            MessageTemplate::DeletePrivateField => c"Private fields can not be deleted".as_ptr(),
            MessageTemplate::PlaceholderOnly => c"%".as_ptr(),
            MessageTemplate::UncaughtException => c"Uncaught %".as_ptr(),
            MessageTemplate::Unsupported => c"Not supported".as_ptr(),
            MessageTemplate::WrongServiceType => c"Internal error, wrong service type: %".as_ptr(),
            MessageTemplate::WrongValueType => c"Internal error. Wrong value type.".as_ptr(),
            MessageTemplate::IcuError => c"Internal error. Icu error.".as_ptr(),
            MessageTemplate::TargetNonFunction => c"% was called on %, which is % and not a function".as_ptr(),
            MessageTemplate::ArgumentsDisallowedInInitializerAndStaticBlock => c"'arguments' is not allowed in class field initializer or static initialization block".as_ptr(),
            MessageTemplate::ArgumentIsNonObject => c"% argument must be an object".as_ptr(),
            MessageTemplate::ArgumentIsNonString => c"% argument must be a string".as_ptr(),
            MessageTemplate::ArrayBufferDetachKeyDoesntMatch => c"Provided key doesn't match [[ArrayBufferDetachKey]]".as_ptr(),
            MessageTemplate::ArrayBufferTooShort => c"Derived ArrayBuffer constructor created a buffer which was too small".as_ptr(),
            MessageTemplate::ArrayBufferSpeciesThis => c"ArrayBuffer subclass returned this from species constructor".as_ptr(),
            MessageTemplate::AwaitNotInAsyncContext => c"await is only valid in async functions and the top level bodies of modules".as_ptr(),
            MessageTemplate::AwaitNotInDebugEvaluate => c"await can not be used when evaluating code while paused in the debugger".as_ptr(),
            MessageTemplate::AtomicsOperationNotAllowed => c"% cannot be called in this context".as_ptr(),
            MessageTemplate::BadRoundingType => c"RoundingType is not fractionDigits".as_ptr(),
            MessageTemplate::BadSortComparisonFunction => c"The comparison function must be either a function or undefined: %".as_ptr(),
            MessageTemplate::BigIntFromNumber => c"The number % cannot be converted to a BigInt because it is not an integer".as_ptr(),
            MessageTemplate::BigIntFromObject => c"Cannot convert % to a BigInt".as_ptr(),
            MessageTemplate::BigIntMixedTypes => c"Cannot mix BigInt and other types, use explicit conversions".as_ptr(),
            MessageTemplate::BigIntSerializeJSON => c"Do not know how to serialize a BigInt".as_ptr(),
            MessageTemplate::BigIntShr => c"BigInts have no unsigned right shift, use >> instead".as_ptr(),
            MessageTemplate::BigIntToNumber => c"Cannot convert a BigInt value to a number".as_ptr(),
            MessageTemplate::CalledNonCallable => c"% is not a function".as_ptr(),
            MessageTemplate::CalledOnNonObject => c"% called on non-object".as_ptr(),
            MessageTemplate::CalledOnNullOrUndefined => c"% called on null or undefined".as_ptr(),
            MessageTemplate::CallShadowRealmEvaluateThrew => c"ShadowRealm evaluate threw (%)".as_ptr(),
            MessageTemplate::CallSiteExpectsFunction => c"CallSite expects wasm object as first or function as second argument, got <%, %>".as_ptr(),
            MessageTemplate::CallSiteMethod => c"CallSite method % expects CallSite as receiver".as_ptr(),
            MessageTemplate::CallSiteMethodCrossedShadowRealmBoundary => c"CallSite method % cannot access objects across ShadowRealm boundary".as_ptr(),
            MessageTemplate::CallWrappedFunctionThrew => c"WrappedFunction threw (%)".as_ptr(),
            MessageTemplate::CannotBeShared => c"% cannot be shared".as_ptr(),
            MessageTemplate::CannotConvertToPrimitive => c"Cannot convert object to primitive value".as_ptr(),
            MessageTemplate::CannotPreventExt => c"Cannot prevent extensions".as_ptr(),
            MessageTemplate::CannotFreeze => c"Cannot freeze".as_ptr(),
            MessageTemplate::CannotFreezeArrayBufferView => c"Cannot freeze array buffer views with elements".as_ptr(),
            MessageTemplate::CannotSeal => c"Cannot seal".as_ptr(),
            MessageTemplate::CannotSealArrayBufferView => c"Cannot seal array buffer views with elements".as_ptr(),
            MessageTemplate::CannotWrap => c"Cannot wrap target callable (%)".as_ptr(),
            MessageTemplate::CircularStructure => c"Converting circular structure to JSON%".as_ptr(),
            MessageTemplate::ConstructAbstractClass => c"Abstract class % not directly constructable".as_ptr(),
            MessageTemplate::ConstAssign => c"Assignment to constant variable.".as_ptr(),
            MessageTemplate::ConstructorClassField => c"Classes may not have a field named 'constructor'".as_ptr(),
            MessageTemplate::ConstructorNonCallable => c"Class constructor % cannot be invoked without 'new'".as_ptr(),
            MessageTemplate::AnonymousConstructorNonCallable => c"Class constructors cannot be invoked without 'new'".as_ptr(),
            MessageTemplate::ConstructorNotFunction => c"Constructor % requires 'new'".as_ptr(),
            MessageTemplate::ConstructorNotReceiver => c"The .constructor property is not an object".as_ptr(),
            MessageTemplate::CurrencyCode => c"Currency code is required with currency style.".as_ptr(),
            MessageTemplate::CyclicModuleDependency => c"Detected cycle while resolving name '%' in '%'".as_ptr(),
            MessageTemplate::DataViewNotArrayBuffer => c"First argument to DataView constructor must be an ArrayBuffer".as_ptr(),
            MessageTemplate::DateType => c"this is not a Date object.".as_ptr(),
            MessageTemplate::DebuggerFrame => c"Debugger: Invalid frame index.".as_ptr(),
            MessageTemplate::DebuggerType => c"Debugger: Parameters have wrong types.".as_ptr(),
            MessageTemplate::DeclarationMissingInitializer => c"Missing initializer in % declaration".as_ptr(),
            MessageTemplate::DefineDisallowed => c"Cannot define property %, object is not extensible".as_ptr(),
            MessageTemplate::TypedArrayDetachedErrorOperation => c"Cannot perform % on a detached ArrayBuffer".as_ptr(),
            MessageTemplate::TypedArrayOOBErrorOperation => c"Cannot perform % out-of-bounds of the ArrayBuffer".as_ptr(),
            MessageTemplate::TypedArrayValidateErrorOperation => c"Cannot perform % on a detached or out-of-bounds ArrayBuffer".as_ptr(),
            MessageTemplate::TypedArrayValidateWriteErrorOperation => if (*V8_FLAGS.p()).js_immutable_arraybuffer.to_bool() { c"Cannot perform % on a detached or out-of-bounds or immutable ArrayBuffer".as_ptr() } else { c"Cannot perform % on a detached or out-of-bounds ArrayBuffer".as_ptr() }
            MessageTemplate::TypedArrayImmutableBufferErrorOperation => c"Cannot perform % on an immutable ArrayBuffer".as_ptr(),
            MessageTemplate::DoNotUse => c"Do not use %; %".as_ptr(),
            MessageTemplate::DuplicateTemplateProperty => c"Object template has duplicate property '%'".as_ptr(),
            MessageTemplate::ExtendsValueNotConstructor => c"Class extends value % is not a constructor or null".as_ptr(),
            MessageTemplate::FirstArgumentNotRegExp => c"First argument to % must not be a regular expression".as_ptr(),
            MessageTemplate::FunctionBind => c"Bind must be called on a function".as_ptr(),
            MessageTemplate::GeneratorRunning => c"Generator is already running".as_ptr(),
            MessageTemplate::IllegalInvocation => c"Illegal invocation".as_ptr(),
            MessageTemplate::ImmutablePrototypeSet => c"Immutable prototype object '%' cannot have their prototype set".as_ptr(),
            MessageTemplate::ImportAttributesDuplicateKey => c"Import attribute has duplicate key '%'".as_ptr(),
            MessageTemplate::ImportCallNotNewExpression => c"Cannot use new with import".as_ptr(),
            MessageTemplate::ImportOutsideModule => c"Cannot use import statement outside a module".as_ptr(),
            MessageTemplate::ImportMetaOutsideModule => c"Cannot use 'import.meta' outside a module".as_ptr(),
            MessageTemplate::ImportMissingSpecifier => c"import() requires a specifier".as_ptr(),
            MessageTemplate::ImportShadowRealmRejected => c"Cannot import in ShadowRealm (%)".as_ptr(),
            MessageTemplate::IncompatibleMethodReceiver => c"Method % called on incompatible receiver %".as_ptr(),
            MessageTemplate::InstanceofNonobjectProto => c"Function has non-object prototype '%' in instanceof check".as_ptr(),
            MessageTemplate::InvalidArgument => c"invalid_argument".as_ptr(),
            MessageTemplate::InvalidArgumentForTemporal => c"Invalid argument for Temporal %".as_ptr(),
            MessageTemplate::InvalidOption => c"invalid option %".as_ptr(),
            MessageTemplate::InvalidInOperatorUse => c"Cannot use 'in' operator to search for '%' in %".as_ptr(),
            MessageTemplate::InvalidRawJsonValue => c"Invalid value for JSON.rawJSON".as_ptr(),
            MessageTemplate::InvalidRegExpExecResult => c"RegExp exec method returned something other than an Object or null".as_ptr(),
            MessageTemplate::InvalidUnit => c"Invalid unit argument for %() '%'".as_ptr(),
            MessageTemplate::IsNotNumber => c"Type of '%' must be 'number', found '%'".as_ptr(),
            MessageTemplate::IterableYieldedNonString => c"Iterable yielded % which is not a string".as_ptr(),
            MessageTemplate::IteratorReduceNoInitial => c"Reduce of a done iterator with no initial value".as_ptr(),
            MessageTemplate::IteratorResultNotAnObject => c"Iterator result % is not an object".as_ptr(),
            MessageTemplate::InvalidIteratorZipMode => c"% mode must be 'shortest', 'longest', or 'strict'".as_ptr(),
            MessageTemplate::IteratorZipStrictMismatch => c"Iterators passed to % in 'strict' mode must have the same length".as_ptr(),
            MessageTemplate::SpreadIteratorSymbolNonCallable => c"Spread syntax requires ...iterable[Symbol.iterator] to be a function".as_ptr(),
            MessageTemplate::FirstArgumentIteratorSymbolNonCallable => c"% requires that the property of the first argument, items[Symbol.iterator], when exists, be a function".as_ptr(),
            MessageTemplate::FirstArgumentAsyncIteratorSymbolNonCallable => c"% requires that the property of the first argument, items[Symbol.asyncIterator], when exists, be a function".as_ptr(),
            MessageTemplate::IteratorValueNotAnObject => c"Iterator value % is not an entry object".as_ptr(),
            MessageTemplate::KeysMethodInvalid => c"Result of the keys method is not an object".as_ptr(),
            MessageTemplate::LanguageID => c"Language ID should be string or object.".as_ptr(),
            MessageTemplate::LocaleNotEmpty => c"First argument to Intl.Locale constructor can't be empty or missing".as_ptr(),
            MessageTemplate::LocaleBadParameters => c"Incorrect locale information provided".as_ptr(),
            MessageTemplate::ListFormatBadParameters => c"Incorrect ListFormat information provided".as_ptr(),
            MessageTemplate::MapperFunctionNonCallable => c"flatMap mapper function is not callable".as_ptr(),
            MessageTemplate::MethodInvokedOnWrongType => c"Method invoked on an object that is not %.".as_ptr(),
            MessageTemplate::NoAccess => c"no access".as_ptr(),
            MessageTemplate::NonCallableInInstanceOfCheck => c"Right-hand side of 'instanceof' is not callable".as_ptr(),
            MessageTemplate::NonCoercible => c"Cannot destructure '%' as it is %.".as_ptr(),
            MessageTemplate::NonCoercibleWithProperty => c"Cannot destructure property '%' of '%' as it is %.".as_ptr(),
            MessageTemplate::NonExtensibleProto => c"% is not extensible".as_ptr(),
            MessageTemplate::NonObjectAttributesOption => c"The 'with' option must be an object".as_ptr(),
            MessageTemplate::NonObjectInInstanceOfCheck => c"Right-hand side of 'instanceof' is not an object".as_ptr(),
            MessageTemplate::NonObjectPrivateNameAccess => c"Cannot access private name % from %".as_ptr(),
            MessageTemplate::NonObjectPropertyLoad => c"Cannot read properties of %".as_ptr(),
            MessageTemplate::NonObjectPropertyLoadWithProperty => c"Cannot read properties of % (reading '%')".as_ptr(),
            MessageTemplate::NonObjectPropertyStore => c"Cannot set properties of %".as_ptr(),
            MessageTemplate::NonObjectPropertyStoreWithProperty => c"Cannot set properties of % (setting '%')".as_ptr(),
            MessageTemplate::NonObjectImportArgument => c"The second argument to import() must be an object".as_ptr(),
            MessageTemplate::NonStringImportAttributeValue => c"Import attribute value must be a string".as_ptr(),
            MessageTemplate::NoSetterInCallback => c"Cannot set property % of % which has only a getter".as_ptr(),
            MessageTemplate::NotAnIterator => c"% is not an iterator".as_ptr(),
            MessageTemplate::NotReadyForSyncExec => c"Deferred module is not ready for sync execution".as_ptr(),
            MessageTemplate::PromiseNewTargetUndefined => c"Promise constructor cannot be invoked without 'new'".as_ptr(),
            MessageTemplate::NotConstructor => c"% is not a constructor".as_ptr(),
            MessageTemplate::NotDateObject => c"this is not a Date object.".as_ptr(),
            MessageTemplate::NotGeneric => c"% requires that 'this' be a %".as_ptr(),
            MessageTemplate::NotCallable => c"% is not a function".as_ptr(),
            MessageTemplate::NotCallableOrIterable => c"% is not a function or its return value is not iterable".as_ptr(),
            MessageTemplate::NotCallableOrAsyncIterable => c"% is not a function or its return value is not async iterable".as_ptr(),
            MessageTemplate::NotFiniteNumber => c"Value need to be finite number for %()".as_ptr(),
            MessageTemplate::NotIterable => c"% is not iterable".as_ptr(),
            MessageTemplate::NotIterableNoSymbolLoad => c"% is not iterable (cannot read property %)".as_ptr(),
            MessageTemplate::NotAsyncIterable => c"% is not async iterable".as_ptr(),
            MessageTemplate::NotPropertyName => c"% is not a valid property name".as_ptr(),
            MessageTemplate::NotTypedArray => c"this is not a typed array.".as_ptr(),
            MessageTemplate::NotSuperConstructor => c"Super constructor % of % is not a constructor".as_ptr(),
            MessageTemplate::NotSuperConstructorAnonymousClass => c"Super constructor % of anonymous class is not a constructor".as_ptr(),
            MessageTemplate::NotIntegerTypedArray => c"% is not an integer typed array.".as_ptr(),
            MessageTemplate::NotInt32OrBigInt64TypedArray => c"% is not an int32 or BigInt64 typed array.".as_ptr(),
            MessageTemplate::NotSharedTypedArray => c"% is not a shared typed array.".as_ptr(),
            MessageTemplate::ObjectGetterExpectingFunction => c"Object.prototype.__defineGetter__: Expecting function".as_ptr(),
            MessageTemplate::ObjectGetterCallable => c"Getter must be a function: %".as_ptr(),
            MessageTemplate::ObjectNotExtensible => c"Cannot add property %, object is not extensible".as_ptr(),
            MessageTemplate::ObjectSetterExpectingFunction => c"Object.prototype.__defineSetter__: Expecting function".as_ptr(),
            MessageTemplate::ObjectSetterCallable => c"Setter must be a function: %".as_ptr(),
            MessageTemplate::OrdinaryFunctionCalledAsConstructor => c"Function object that's not a constructor was created with new".as_ptr(),
            MessageTemplate::PromiseCyclic => c"Chaining cycle detected for promise %".as_ptr(),
            MessageTemplate::PromiseExecutorAlreadyInvoked => c"Promise executor has already been invoked with non-undefined arguments".as_ptr(),
            MessageTemplate::PromiseNonCallable => c"Promise resolve or reject function is not callable".as_ptr(),
            MessageTemplate::PropertyDescObject => c"Property description must be an object: %".as_ptr(),
            MessageTemplate::PropertyNotFunction => c"'%' returned for property '%' of object '%' is not a function".as_ptr(),
            MessageTemplate::ProtoObjectOrNull => c"Object prototype may only be an Object or null: %".as_ptr(),
            MessageTemplate::PrototypeParentNotAnObject => c"Class extends value does not have valid prototype property %".as_ptr(),
            MessageTemplate::ProxyConstructNonObject => c"'construct' on proxy: trap returned non-object ('%')".as_ptr(),
            MessageTemplate::ProxyDefinePropertyNonConfigurable => c"'defineProperty' on proxy: trap returned truish for defining non-configurable property '%' which is either non-existent or configurable in the proxy target".as_ptr(),
            MessageTemplate::ProxyDefinePropertyNonConfigurableWritable => c"'defineProperty' on proxy: trap returned truish for defining non-configurable property '%' which cannot be non-writable, unless there exists a corresponding non-configurable, non-writable own property of the target object.".as_ptr(),
            MessageTemplate::ProxyDefinePropertyNonExtensible => c"'defineProperty' on proxy: trap returned truish for adding property '%'  to the non-extensible proxy target".as_ptr(),
            MessageTemplate::ProxyDefinePropertyIncompatible => c"'defineProperty' on proxy: trap returned truish for adding property '%'  that is incompatible with the existing property in the proxy target".as_ptr(),
            MessageTemplate::ProxyDeletePropertyNonConfigurable => c"'deleteProperty' on proxy: trap returned truish for property '%' which is non-configurable in the proxy target".as_ptr(),
            MessageTemplate::ProxyDeletePropertyNonExtensible => c"'deleteProperty' on proxy: trap returned truish for property '%' but the proxy target is non-extensible".as_ptr(),
            MessageTemplate::ProxyGetNonConfigurableData => c"'get' on proxy: property '%' is a read-only and non-configurable data property on the proxy target but the proxy did not return its actual value (expected '%' but got '%')".as_ptr(),
            MessageTemplate::ProxyGetNonConfigurableAccessor => c"'get' on proxy: property '%' is a non-configurable accessor property on the proxy target and does not have a getter function, but the trap did not return 'undefined' (got '%')".as_ptr(),
            MessageTemplate::ProxyGetOwnPropertyDescriptorIncompatible => c"'getOwnPropertyDescriptor' on proxy: trap returned descriptor for property '%' that is incompatible with the existing property in the proxy target".as_ptr(),
            MessageTemplate::ProxyGetOwnPropertyDescriptorInvalid => c"'getOwnPropertyDescriptor' on proxy: trap returned neither object nor undefined for property '%'".as_ptr(),
            MessageTemplate::ProxyGetOwnPropertyDescriptorNonConfigurable => c"'getOwnPropertyDescriptor' on proxy: trap reported non-configurability for property '%' which is either non-existent or configurable in the proxy target".as_ptr(),
            MessageTemplate::ProxyGetOwnPropertyDescriptorNonConfigurableWritable => c"'getOwnPropertyDescriptor' on proxy: trap reported non-configurable and non-writable for property '%' which is non-configurable, writable in the proxy target".as_ptr(),
            MessageTemplate::ProxyGetOwnPropertyDescriptorNonExtensible => c"'getOwnPropertyDescriptor' on proxy: trap returned undefined for property '%' which exists in the non-extensible proxy target".as_ptr(),
            MessageTemplate::ProxyGetOwnPropertyDescriptorUndefined => c"'getOwnPropertyDescriptor' on proxy: trap returned undefined for property '%' which is non-configurable in the proxy target".as_ptr(),
            MessageTemplate::ProxyGetPrototypeOfInvalid => c"'getPrototypeOf' on proxy: trap returned neither object nor null".as_ptr(),
            MessageTemplate::ProxyGetPrototypeOfNonExtensible => c"'getPrototypeOf' on proxy: proxy target is non-extensible but the trap did not return its actual prototype".as_ptr(),
            MessageTemplate::ProxyHasNonConfigurable => c"'has' on proxy: trap returned falsish for property '%' which exists in the proxy target as non-configurable".as_ptr(),
            MessageTemplate::ProxyHasNonExtensible => c"'has' on proxy: trap returned falsish for property '%' but the proxy target is not extensible".as_ptr(),
            MessageTemplate::ProxyIsExtensibleInconsistent => c"'isExtensible' on proxy: trap result does not reflect extensibility of proxy target (which is '%')".as_ptr(),
            MessageTemplate::ProxyNonObject => c"Cannot create proxy with a non-object as target or handler".as_ptr(),
            MessageTemplate::ProxyOwnKeysMissing => c"'ownKeys' on proxy: trap result did not include '%'".as_ptr(),
            MessageTemplate::ProxyOwnKeysNonExtensible => c"'ownKeys' on proxy: trap returned extra keys but proxy target is non-extensible".as_ptr(),
            MessageTemplate::ProxyOwnKeysDuplicateEntries => c"'ownKeys' on proxy: trap returned duplicate entries".as_ptr(),
            MessageTemplate::ProxyPreventExtensionsExtensible => c"'preventExtensions' on proxy: trap returned truish but the proxy target is extensible".as_ptr(),
            MessageTemplate::ProxyPrivate => c"Cannot pass private property name to proxy trap".as_ptr(),
            MessageTemplate::ProxyRevoked => c"Cannot perform '%' on a proxy that has been revoked".as_ptr(),
            MessageTemplate::ProxySetFrozenData => c"'set' on proxy: trap returned truish for property '%' which exists in the proxy target as a non-configurable and non-writable data property with a different value".as_ptr(),
            MessageTemplate::ProxySetFrozenAccessor => c"'set' on proxy: trap returned truish for property '%' which exists in the proxy target as a non-configurable and non-writable accessor property without a setter".as_ptr(),
            MessageTemplate::ProxySetPrototypeOfNonExtensible => c"'setPrototypeOf' on proxy: trap returned truish for setting a new prototype on the non-extensible proxy target".as_ptr(),
            MessageTemplate::ProxyTrapReturnedFalsish => c"'%' on proxy: trap returned falsish".as_ptr(),
            MessageTemplate::ProxyTrapReturnedFalsishFor => c"'%' on proxy: trap returned falsish for property '%'".as_ptr(),
            MessageTemplate::RedefineDisallowed => c"Cannot redefine property: %".as_ptr(),
            MessageTemplate::RedefineExternalArray => c"Cannot redefine a property of an object with external array elements".as_ptr(),
            MessageTemplate::ReduceNoInitial => c"Reduce of empty array with no initial value".as_ptr(),
            MessageTemplate::RegExpFlags => c"Cannot supply flags when constructing one RegExp from another".as_ptr(),
            MessageTemplate::RegExpNonObject => c"% getter called on non-object %".as_ptr(),
            MessageTemplate::RegExpNonRegExp => c"% getter called on non-RegExp object".as_ptr(),
            MessageTemplate::RegExpGlobalInvokedOnNonGlobal => c"% called with a non-global RegExp argument".as_ptr(),
            MessageTemplate::RelativeDateTimeFormatterBadParameters => c"Incorrect RelativeDateTimeFormatter provided".as_ptr(),
            MessageTemplate::ResolverNotAFunction => c"Promise resolver % is not a function".as_ptr(),
            MessageTemplate::ReturnMethodNotCallable => c"The iterator's 'return' method is not callable".as_ptr(),
            MessageTemplate::SizeIsNaN => c"The .size property is NaN".as_ptr(),
            MessageTemplate::ShadowRealmErrorStackNonString => c"Error stack is not a string in ShadowRealm (%)".as_ptr(),
            MessageTemplate::ShadowRealmErrorStackThrows => c"Error stack getter threw in ShadowRealm (%)".as_ptr(),
            MessageTemplate::SharedArrayBufferTooShort => c"Derived SharedArrayBuffer constructor created a buffer which was too small".as_ptr(),
            MessageTemplate::SharedArrayBufferSpeciesThis => c"SharedArrayBuffer subclass returned this from species constructor".as_ptr(),
            MessageTemplate::StaticPrototype => c"Classes may not have a static property named 'prototype'".as_ptr(),
            MessageTemplate::StrictCannotCreateProperty => c"Cannot create property '%' on % '%'".as_ptr(),
            MessageTemplate::StrictCannotDeleteProperty => c"Cannot delete property '%' of %".as_ptr(),
            MessageTemplate::StrictCannotSetProperty => c"Cannot assign to property '%' of %".as_ptr(),
            MessageTemplate::StrictPoisonPill => c"'caller', 'callee', and 'arguments' properties may not be accessed on strict mode functions or the arguments objects for calls to them".as_ptr(),
            MessageTemplate::StrictReadOnlyProperty => c"Cannot assign to read only property '%' of % '%'".as_ptr(),
            MessageTemplate::StringMatchAllNullOrUndefinedFlags => c"The .flags property of the argument to String.prototype.matchAll cannot be null or undefined".as_ptr(),
            MessageTemplate::SymbolIteratorInvalid => c"Result of the Symbol.iterator method is not an object".as_ptr(),
            MessageTemplate::SymbolAsyncIteratorInvalid => c"Result of the Symbol.asyncIterator method is not an object".as_ptr(),
            MessageTemplate::SymbolKeyFor => c"% is not a symbol".as_ptr(),
            MessageTemplate::SymbolToNumber => c"Cannot convert a Symbol value to a number".as_ptr(),
            MessageTemplate::SymbolToString => c"Cannot convert a Symbol value to a string".as_ptr(),
            MessageTemplate::Temporal => c"Temporal error: %".as_ptr(),
            MessageTemplate::TemporalWithArg => c"Temporal error: % %.".as_ptr(),
            MessageTemplate::ThrowMethodMissing => c"The iterator does not provide a 'throw' method.".as_ptr(),
            MessageTemplate::TopLevelAwaitStalled => c"Top-level await promise never resolved".as_ptr(),
            MessageTemplate::UndefinedOrNullToObject => c"Cannot convert undefined or null to object".as_ptr(),
            MessageTemplate::AwaitUsingAssign => c"Assignment to await using variable.".as_ptr(),
            MessageTemplate::UsingAssign => c"Assignment to using variable.".as_ptr(),
            MessageTemplate::ValueAndAccessor => c"Invalid property descriptor. Cannot both specify accessors and a value or writable attribute, %".as_ptr(),
            MessageTemplate::VarRedeclaration => c"Identifier '%' has already been declared".as_ptr(),
            MessageTemplate::VarNotAllowedInEvalScope => c"Identifier '%' cannot be declared with 'var' in current evaluation scope, consider trying 'let' instead".as_ptr(),
            MessageTemplate::WrongArgs => c"%: Arguments list has wrong type".as_ptr(),
            MessageTemplate::NotDefined => c"% is not defined".as_ptr(),
            MessageTemplate::SuperAlreadyCalled => c"Super constructor may only be called once".as_ptr(),
            MessageTemplate::AccessedUninitializedVariable => c"Cannot access '%' before initialization".as_ptr(),
            MessageTemplate::UnsupportedSuper => c"Unsupported reference to 'super'".as_ptr(),
            MessageTemplate::AccessedUnavailableVariable => c"Cannot access '%' from debugger".as_ptr(),
            MessageTemplate::DisposableStackIsDisposed => c"Cannot call % on an already-disposed DisposableStack".as_ptr(),
            MessageTemplate::NotAnAsyncDisposableStack => c"Receiver is not an AsyncDisposableStack".as_ptr(),
            MessageTemplate::BigIntDivZero => c"Division by zero".as_ptr(),
            MessageTemplate::BigIntTooBig => c"Maximum BigInt size exceeded".as_ptr(),
            MessageTemplate::CantSetOptionXWhenYIsUsed => c"Can't set option % when % is used".as_ptr(),
            MessageTemplate::DateRange => c"Provided date is not in valid range.".as_ptr(),
            MessageTemplate::ExpectedLocation => c"Expected letters optionally connected with underscores or hyphens for a location, got %".as_ptr(),
            MessageTemplate::InvalidArrayBufferLength => c"Invalid array buffer length".as_ptr(),
            MessageTemplate::InvalidArrayBufferMaxLength => c"Invalid array buffer max length".as_ptr(),
            MessageTemplate::InvalidArrayBufferResizeLength => c"%: Invalid length parameter".as_ptr(),
            MessageTemplate::ArrayBufferAllocationFailed => c"Array buffer allocation failed".as_ptr(),
            MessageTemplate::Invalid => c"Invalid % : %".as_ptr(),
            MessageTemplate::InvalidArrayLength => c"Invalid array length".as_ptr(),
            MessageTemplate::InvalidAtomicAccessIndex => c"Invalid atomic access index: %".as_ptr(),
            MessageTemplate::InvalidCalendar => c"Invalid calendar specified: %".as_ptr(),
            MessageTemplate::InvalidCodePoint => c"Invalid code point %".as_ptr(),
            MessageTemplate::InvalidCountValue => c"Invalid count value: %".as_ptr(),
            MessageTemplate::InvalidDataViewAccessorOffset => c"Offset is outside the bounds of the DataView".as_ptr(),
            MessageTemplate::InvalidDataViewLength => c"Invalid DataView length %".as_ptr(),
            MessageTemplate::InvalidOffset => c"Start offset % is outside the bounds of the buffer".as_ptr(),
            MessageTemplate::InvalidHint => c"Invalid hint: %".as_ptr(),
            MessageTemplate::InvalidIndex => c"Invalid value %: not (convertible to) a safe integer".as_ptr(),
            MessageTemplate::InvalidLanguageTag => c"Invalid language tag: %".as_ptr(),
            MessageTemplate::InvalidWeakMapKey => c"Invalid value used as weak map key".as_ptr(),
            MessageTemplate::InvalidWeakSetValue => c"Invalid value used in weak set".as_ptr(),
            MessageTemplate::InvalidShadowRealmEvaluateSourceText => c"Invalid value used as source text".as_ptr(),
            MessageTemplate::InvalidStringLength => c"Invalid string length".as_ptr(),
            MessageTemplate::InvalidTimeValue => c"Invalid time value".as_ptr(),
            MessageTemplate::InvalidTimeZone => c"Invalid time zone specified: %".as_ptr(),
            MessageTemplate::InvalidTypedArrayAlignment => c"% of % should be a multiple of %".as_ptr(),
            MessageTemplate::InvalidTypedArrayIndex => c"Invalid typed array index".as_ptr(),
            MessageTemplate::InvalidTypedArrayLength => c"Invalid typed array length: %".as_ptr(),
            MessageTemplate::LetInLexicalBinding => c"let is disallowed as a lexically bound name".as_ptr(),
            MessageTemplate::LocaleMatcher => c"Illegal value for localeMatcher:%".as_ptr(),
            MessageTemplate::MaximumFractionDigitsNotEqualMinimumFractionDigits => c"maximumFractionDigits not equal to minimumFractionDigits".as_ptr(),
            MessageTemplate::NormalizationForm => c"The normalization form should be one of %.".as_ptr(),
            MessageTemplate::OutOfMemory => c"%: Out of memory".as_ptr(),
            MessageTemplate::ZeroDigitNumericSeparator => c"Numeric separator can not be used after leading 0.".as_ptr(),
            MessageTemplate::NumberFormatRange => c"% argument must be between 0 and 100".as_ptr(),
            MessageTemplate::TrailingNumericSeparator => c"Numeric separators are not allowed at the end of numeric literals".as_ptr(),
            MessageTemplate::ContinuousNumericSeparator => c"Only one underscore is allowed as numeric separator".as_ptr(),
            MessageTemplate::PropertyValueOutOfRange => c"% value is out of range.".as_ptr(),
            MessageTemplate::StackOverflow => c"Maximum call stack size exceeded".as_ptr(),
            MessageTemplate::ToPrecisionFormatRange => c"toPrecision() argument must be between 1 and 100".as_ptr(),
            MessageTemplate::ToRadixFormatRange => c"toString() radix argument must be between 2 and 36".as_ptr(),
            MessageTemplate::TypedArraySetOffsetOutOfBounds => c"offset is out of bounds".as_ptr(),
            MessageTemplate::TypedArraySetSourceTooLarge => c"Source is too large".as_ptr(),
            MessageTemplate::TypedArrayTooLargeToSort => c"Custom comparefn not supported for huge TypedArrays".as_ptr(),
            MessageTemplate::IterableTooLargeToSum => c"Math.sumPrecise not supported for huge iterables".as_ptr(),
            MessageTemplate::ValueOutOfRange => c"Value % out of range for % options property %".as_ptr(),
            MessageTemplate::CollectionGrowFailed => c"% maximum size exceeded".as_ptr(),
            MessageTemplate::MustBePositive => c"% must be positive".as_ptr(),
            MessageTemplate::ArgumentIsNotUndefinedOrInteger => c"% argument must be undefined or an integer".as_ptr(),
            MessageTemplate::AmbiguousExport => c"The requested module '%' contains conflicting star exports for name '%'".as_ptr(),
            MessageTemplate::BadGetterArity => c"Getter must not have any formal parameters.".as_ptr(),
            MessageTemplate::BadSetterArity => c"Setter must have exactly one formal parameter.".as_ptr(),
            MessageTemplate::Base64ExtraBits => c"The base64 input terminates with non-zero padding bits.".as_ptr(),
            MessageTemplate::Base64InputRemainder => c"The base64 input terminates with a single character, excluding padding (=).".as_ptr(),
            MessageTemplate::BigIntInvalidString => c"Invalid BigInt string".as_ptr(),
            MessageTemplate::ConstructorIsAccessor => c"Class constructor may not be an accessor".as_ptr(),
            MessageTemplate::ConstructorIsGenerator => c"Class constructor may not be a generator".as_ptr(),
            MessageTemplate::ConstructorIsAsync => c"Class constructor may not be an async method".as_ptr(),
            MessageTemplate::ConstructorIsPrivate => c"Class constructor may not be a private method".as_ptr(),
            MessageTemplate::DerivedConstructorReturnedNonObject => c"Derived constructors may only return object or undefined".as_ptr(),
            MessageTemplate::DuplicateConstructor => c"A class may only have one constructor".as_ptr(),
            MessageTemplate::DuplicateExport => c"Duplicate export of '%'".as_ptr(),
            MessageTemplate::DuplicateProto => c"Duplicate __proto__ fields are not allowed in object literals".as_ptr(),
            MessageTemplate::ForInOfLoopInitializer => c"% loop variable declaration may not have an initializer.".as_ptr(),
            MessageTemplate::ForOfLet => c"The left-hand side of a for-of loop may not start with 'let'.".as_ptr(),
            MessageTemplate::ForOfAsync => c"The left-hand side of a for-of loop may not be 'async'.".as_ptr(),
            MessageTemplate::ForInOfLoopMultiBindings => c"Invalid left-hand side in % loop: Must have a single binding.".as_ptr(),
            MessageTemplate::GeneratorInSingleStatementContext => c"Generators can only be declared at the top level or inside a block.".as_ptr(),
            MessageTemplate::AsyncFunctionInSingleStatementContext => c"Async functions can only be declared at the top level or inside a block.".as_ptr(),
            MessageTemplate::IllegalBreak => c"Illegal break statement".as_ptr(),
            MessageTemplate::ModuleExportNameWithoutFromClause => c"String literal module export names must be followed by a 'from' clause".as_ptr(),
            MessageTemplate::NoIterationStatement => c"Illegal continue statement: no surrounding iteration statement".as_ptr(),
            MessageTemplate::IllegalContinue => c"Illegal continue statement: '%' does not denote an iteration statement".as_ptr(),
            MessageTemplate::IllegalLanguageModeDirective => c"Illegal '%' directive in function with non-simple parameter list".as_ptr(),
            MessageTemplate::IllegalReturn => c"Illegal return statement".as_ptr(),
            MessageTemplate::IntrinsicWithSpread => c"Intrinsic calls do not support spread arguments".as_ptr(),
            MessageTemplate::InvalidBase64Character => c"Found a character that cannot be part of a valid base64 string.".as_ptr(),
            MessageTemplate::InvalidRestBindingPattern => c"`...` must be followed by an identifier in declaration contexts".as_ptr(),
            MessageTemplate::InvalidPropertyBindingPattern => c"Illegal property in declaration context".as_ptr(),
            MessageTemplate::InvalidRestAssignmentPattern => c"`...` must be followed by an assignable reference in assignment contexts".as_ptr(),
            MessageTemplate::InvalidEscapedReservedWord => c"Keyword must not contain escaped characters".as_ptr(),
            MessageTemplate::InvalidEscapedMetaProperty => c"'%' must not contain escaped characters".as_ptr(),
            MessageTemplate::InvalidLhsInAssignment => c"Invalid left-hand side in assignment".as_ptr(),
            MessageTemplate::InvalidCoverInitializedName => c"Invalid shorthand property initializer".as_ptr(),
            MessageTemplate::InvalidDestructuringTarget => c"Invalid destructuring assignment target".as_ptr(),
            MessageTemplate::InvalidLhsInFor => c"Invalid left-hand side in for-loop".as_ptr(),
            MessageTemplate::InvalidLhsInPostfixOp => c"Invalid left-hand side expression in postfix operation".as_ptr(),
            MessageTemplate::InvalidLhsInPrefixOp => c"Invalid left-hand side expression in prefix operation".as_ptr(),
            MessageTemplate::InvalidHexString => c"Input string must contain hex characters in even length".as_ptr(),
            MessageTemplate::InvalidModuleExportName => c"Invalid module export name: contains unpaired surrogate".as_ptr(),
            MessageTemplate::InvalidRegExpFlags => c"Invalid flags supplied to RegExp constructor '%'".as_ptr(),
            MessageTemplate::InvalidOrUnexpectedToken => c"Invalid or unexpected token".as_ptr(),
            MessageTemplate::InvalidPrivateBrandInstance => c"Receiver must be an instance of class %".as_ptr(),
            MessageTemplate::InvalidPrivateBrandStatic => c"Receiver must be class %".as_ptr(),
            MessageTemplate::InvalidPrivateBrandReinitialization => c"Cannot initialize private methods of class % twice on the same object".as_ptr(),
            MessageTemplate::InvalidPrivateFieldReinitialization => c"Cannot initialize % twice on the same object".as_ptr(),
            MessageTemplate::InvalidPrivateFieldResolution => c"Private field '%' must be declared in an enclosing class".as_ptr(),
            MessageTemplate::InvalidPrivateMemberRead => c"Cannot read private member % from an object whose class did not declare it".as_ptr(),
            MessageTemplate::InvalidPrivateMemberWrite => c"Cannot write private member % to an object whose class did not declare it".as_ptr(),
            MessageTemplate::InvalidPrivateMethodWrite => c"Private method '%' is not writable".as_ptr(),
            MessageTemplate::InvalidPrivateGetterAccess => c"'%' was defined without a getter".as_ptr(),
            MessageTemplate::InvalidPrivateSetterAccess => c"'%' was defined without a setter".as_ptr(),
            MessageTemplate::InvalidSizeValue => c"'%' is an invalid size".as_ptr(),
            MessageTemplate::InvalidUnusedPrivateStaticMethodAccessedByDebugger => c"Unused static private method '%' cannot be accessed at debug time".as_ptr(),
            MessageTemplate::InvalidUsingInForInLoop => c"Invalid 'using' in for-in loop".as_ptr(),
            MessageTemplate::JsonParseUnexpectedEOS => c"Unexpected end of JSON input".as_ptr(),
            MessageTemplate::JsonParseUnexpectedTokenNumber => c"Unexpected number in JSON at position % (line % column %)".as_ptr(),
            MessageTemplate::JsonParseUnexpectedTokenString => c"Unexpected string in JSON at position % (line % column %)".as_ptr(),
            MessageTemplate::JsonParseUnterminatedString => c"Unterminated string in JSON at position % (line % column %)".as_ptr(),
            MessageTemplate::JsonParseExpectedPropNameOrRBrace => c"Expected property name or '}' in JSON at position % (line % column %)".as_ptr(),
            MessageTemplate::JsonParseExpectedCommaOrRBrack => c"Expected ',' or ']' after array element in JSON at position % (line % column %)".as_ptr(),
            MessageTemplate::JsonParseExpectedCommaOrRBrace => c"Expected ',' or '}' after property value in JSON at position % (line % column %)".as_ptr(),
            MessageTemplate::JsonParseExpectedDoubleQuotedPropertyName => c"Expected double-quoted property name in JSON at position % (line % column %)".as_ptr(),
            MessageTemplate::JsonParseExponentPartMissingNumber => c"Exponent part is missing a number in JSON at position % (line % column %)".as_ptr(),
            MessageTemplate::JsonParseExpectedColonAfterPropertyName => c"Expected ':' after property name in JSON at position % (line % column %)".as_ptr(),
            MessageTemplate::JsonParseUnterminatedFractionalNumber => c"Unterminated fractional number in JSON at position % (line % column %)".as_ptr(),
            MessageTemplate::JsonParseUnexpectedNonWhiteSpaceCharacter => c"Unexpected non-whitespace character after JSON at position % (line % column %)".as_ptr(),
            MessageTemplate::JsonParseBadEscapedCharacter => c"Bad escaped character in JSON at position % (line % column %)".as_ptr(),
            MessageTemplate::JsonParseBadControlCharacter => c"Bad control character in string literal in JSON at position % (line % column %)".as_ptr(),
            MessageTemplate::JsonParseBadUnicodeEscape => c"Bad Unicode escape in JSON at position % (line % column %)".as_ptr(),
            MessageTemplate::JsonParseNoNumberAfterMinusSign => c"No number after minus sign in JSON at position % (line % column %)".as_ptr(),
            MessageTemplate::JsonParseShortString => c"\"%\" is not valid JSON".as_ptr(),
            MessageTemplate::JsonParseUnexpectedTokenShortString => c"Unexpected token '%', \"%\" is not valid JSON".as_ptr(),
            MessageTemplate::JsonParseUnexpectedTokenSurroundStringWithContext => c"Unexpected token '%', ...\"%\"... is not valid JSON".as_ptr(),
            MessageTemplate::JsonParseUnexpectedTokenEndStringWithContext => c"Unexpected token '%', ...\"%\" is not valid JSON".as_ptr(),
            MessageTemplate::JsonParseUnexpectedTokenStartStringWithContext => c"Unexpected token '%', \"%\"... is not valid JSON".as_ptr(),
            MessageTemplate::LabelRedeclaration => c"Label '%' has already been declared".as_ptr(),
            MessageTemplate::LabelledFunctionDeclaration => c"Labelled function declaration not allowed as the body of a control flow structure".as_ptr(),
            MessageTemplate::MalformedArrowFunParamList => c"Malformed arrow function parameter list".as_ptr(),
            MessageTemplate::MalformedRegExp => c"Invalid regular expression: /%/%: %".as_ptr(),
            MessageTemplate::MalformedRegExpFlags => c"Invalid regular expression flags".as_ptr(),
            MessageTemplate::ModuleExportUndefined => c"Export '%' is not defined in module".as_ptr(),
            MessageTemplate::MissingFunctionName => c"Function statements require a function name".as_ptr(),
            MessageTemplate::MismatchedCalendars => c"Mismatched calendars.".as_ptr(),
            MessageTemplate::HtmlCommentInModule => c"HTML comments are not allowed in modules".as_ptr(),
            MessageTemplate::MultipleDefaultsInSwitch => c"More than one default clause in switch statement".as_ptr(),
            MessageTemplate::NewlineAfterThrow => c"Illegal newline after throw".as_ptr(),
            MessageTemplate::NoCatchOrFinally => c"Missing catch or finally after try".as_ptr(),
            MessageTemplate::ParamAfterRest => c"Rest parameter must be last formal parameter".as_ptr(),
            MessageTemplate::FlattenPastSafeLength => c"Flattening % elements on an array-like of length % is disallowed, as the total surpasses 2**53-1".as_ptr(),
            MessageTemplate::PushPastSafeLength => c"Pushing % elements on an array-like of length % is disallowed, as the total surpasses 2**53-1".as_ptr(),
            MessageTemplate::ElementAfterRest => c"Rest element must be last element".as_ptr(),
            MessageTemplate::BadSetterRestParameter => c"Setter function argument must not be a rest parameter".as_ptr(),
            MessageTemplate::ParamDupe => c"Duplicate parameter name not allowed in this context".as_ptr(),
            MessageTemplate::ArgStringTerminatesParametersEarly => c"Arg string terminates parameters early".as_ptr(),
            MessageTemplate::UnexpectedEndOfArgString => c"Unexpected end of arg string".as_ptr(),
            MessageTemplate::RestDefaultInitializer => c"Rest parameter may not have a default initializer".as_ptr(),
            MessageTemplate::RuntimeWrongNumArgs => c"Runtime function given wrong number of arguments".as_ptr(),
            MessageTemplate::SuperNotCalled => c"Must call super constructor in derived class before accessing 'this' or returning from derived constructor".as_ptr(),
            MessageTemplate::SingleFunctionLiteral => c"Single function literal required".as_ptr(),
            MessageTemplate::SloppyFunction => c"In non-strict mode code, functions can only be declared at top level, inside a block, or as the body of an if statement.".as_ptr(),
            MessageTemplate::SpeciesNotConstructor => c"object.constructor[Symbol.species] is not a constructor".as_ptr(),
            MessageTemplate::StrictDelete => c"Delete of an unqualified identifier in strict mode.".as_ptr(),
            MessageTemplate::StrictEvalArguments => c"Unexpected eval or arguments in strict mode".as_ptr(),
            MessageTemplate::StrictFunction => c"In strict mode code, functions can only be declared at top level or inside a block.".as_ptr(),
            MessageTemplate::StrictOctalLiteral => c"Octal literals are not allowed in strict mode.".as_ptr(),
            MessageTemplate::StrictDecimalWithLeadingZero => c"Decimals with leading zeros are not allowed in strict mode.".as_ptr(),
            MessageTemplate::StrictOctalEscape => c"Octal escape sequences are not allowed in strict mode.".as_ptr(),
            MessageTemplate::Strict8Or9Escape => c"\\8 and \\9 are not allowed in strict mode.".as_ptr(),
            MessageTemplate::StrictWith => c"Strict mode code may not include a with statement".as_ptr(),
            MessageTemplate::TemplateOctalLiteral => c"Octal escape sequences are not allowed in template strings.".as_ptr(),
            MessageTemplate::Template8Or9Escape => c"\\8 and \\9 are not allowed in template strings.".as_ptr(),
            MessageTemplate::ThisFormalParameter => c"'this' is not a valid formal parameter name".as_ptr(),
            MessageTemplate::AwaitBindingIdentifier => c"'await' is not a valid identifier name in an async function".as_ptr(),
            MessageTemplate::AwaitExpressionFormalParameter => c"Illegal await-expression in formal parameters of async function".as_ptr(),
            MessageTemplate::TooManyArguments => c"Too many arguments in function call (only 65525 allowed)".as_ptr(),
            MessageTemplate::TooManyParameters => c"Too many parameters in function definition (only 65534 allowed)".as_ptr(),
            MessageTemplate::TooManyProperties => c"Too many properties to enumerate".as_ptr(),
            MessageTemplate::TooManySpreads => c"Literal containing too many nested spreads (up to 65534 allowed)".as_ptr(),
            MessageTemplate::TooManyVariables => c"Too many variables declared (only 4194303 allowed)".as_ptr(),
            MessageTemplate::TooManyEvals => c"Too many eval calls in script".as_ptr(),
            MessageTemplate::TooManyElementsInPromiseCombinator => c"Too many elements passed to Promise.%".as_ptr(),
            MessageTemplate::TypedArrayTooShort => c"Derived TypedArray constructor created an array which was too small".as_ptr(),
            MessageTemplate::UnexpectedEOS => c"Unexpected end of input".as_ptr(),
            MessageTemplate::UnexpectedPrivateField => c"Unexpected private field".as_ptr(),
            MessageTemplate::UnexpectedReserved => c"Unexpected reserved word".as_ptr(),
            MessageTemplate::UnexpectedStrictReserved => c"Unexpected strict mode reserved word".as_ptr(),
            MessageTemplate::UnexpectedSuper => c"'super' keyword unexpected here".as_ptr(),
            MessageTemplate::UnexpectedNewTarget => c"new.target expression is not allowed here".as_ptr(),
            MessageTemplate::UnexpectedTemplateString => c"Unexpected template string".as_ptr(),
            MessageTemplate::UnexpectedToken => c"Unexpected token '%'".as_ptr(),
            MessageTemplate::UnexpectedTokenUnaryExponentiation => c"Unary operator used immediately before exponentiation expression. Parenthesis must be used to disambiguate operator precedence".as_ptr(),
            MessageTemplate::UnexpectedTokenIdentifier => c"Unexpected identifier '%'".as_ptr(),
            MessageTemplate::UnexpectedTokenNumber => c"Unexpected number".as_ptr(),
            MessageTemplate::UnexpectedTokenString => c"Unexpected string".as_ptr(),
            MessageTemplate::UnexpectedTokenRegExp => c"Unexpected regular expression".as_ptr(),
            MessageTemplate::UnexpectedLexicalDeclaration => c"Lexical declaration cannot appear in a single-statement context".as_ptr(),
            MessageTemplate::UnknownLabel => c"Undefined label '%'".as_ptr(),
            MessageTemplate::UnresolvableExport => c"The requested module '%' does not provide an export named '%'".as_ptr(),
            MessageTemplate::UnterminatedArgList => c"missing ) after argument list".as_ptr(),
            MessageTemplate::UnterminatedRegExp => c"Invalid regular expression: missing /".as_ptr(),
            MessageTemplate::UnterminatedTemplate => c"Unterminated template literal".as_ptr(),
            MessageTemplate::UnterminatedTemplateExpr => c"Missing } in template expression".as_ptr(),
            MessageTemplate::FoundNonCallableHasInstance => c"Found non-callable @@hasInstance".as_ptr(),
            MessageTemplate::InvalidHexEscapeSequence => c"Invalid hexadecimal escape sequence".as_ptr(),
            MessageTemplate::InvalidUnicodeEscapeSequence => c"Invalid Unicode escape sequence".as_ptr(),
            MessageTemplate::UndefinedUnicodeCodePoint => c"Undefined Unicode code-point".as_ptr(),
            MessageTemplate::YieldInParameter => c"Yield expression not allowed in formal parameter".as_ptr(),
            MessageTemplate::CodeGenFromStrings => c"%".as_ptr(),
            MessageTemplate::NoSideEffectDebugEvaluate => c"Possible side-effect in debug-evaluate".as_ptr(),
            MessageTemplate::URIMalformed => c"URI malformed".as_ptr(),
            MessageTemplate::WasmTrapUnreachable => c"unreachable".as_ptr(),
            MessageTemplate::WasmTrapMemOutOfBounds => c"memory access out of bounds".as_ptr(),
            MessageTemplate::WasmTrapUnalignedAccess => c"operation does not support unaligned accesses".as_ptr(),
            MessageTemplate::WasmTrapDivByZero => c"divide by zero".as_ptr(),
            MessageTemplate::WasmTrapDivUnrepresentable => c"divide result unrepresentable".as_ptr(),
            MessageTemplate::WasmTrapRemByZero => c"remainder by zero".as_ptr(),
            MessageTemplate::WasmTrapFloatUnrepresentable => c"float unrepresentable in integer range".as_ptr(),
            MessageTemplate::WasmTrapTableOutOfBounds => c"table index is out of bounds".as_ptr(),
            MessageTemplate::WasmTrapNullFunc => c"null function".as_ptr(),
            MessageTemplate::WasmTrapFuncSigMismatch => c"function signature mismatch".as_ptr(),
            MessageTemplate::WasmTrapMultiReturnLengthMismatch => c"multi-return length mismatch".as_ptr(),
            MessageTemplate::WasmTrapJSTypeError => c"type incompatibility when transforming from/to JS".as_ptr(),
            MessageTemplate::WasmTrapDataSegmentOutOfBounds => c"data segment out of bounds".as_ptr(),
            MessageTemplate::WasmTrapElementSegmentOutOfBounds => c"element segment out of bounds".as_ptr(),
            MessageTemplate::WasmTrapRethrowNull => c"rethrowing null value".as_ptr(),
            MessageTemplate::WasmTrapNullDereference => c"dereferencing a null pointer".as_ptr(),
            MessageTemplate::WasmTrapIllegalCast => c"illegal cast".as_ptr(),
            MessageTemplate::WasmTrapArrayOutOfBounds => c"array element access out of bounds".as_ptr(),
            MessageTemplate::WasmTrapArrayTooLarge => c"requested new array is too large".as_ptr(),
            MessageTemplate::WasmTrapStringInvalidUtf8 => c"invalid UTF-8 string".as_ptr(),
            MessageTemplate::WasmTrapStringInvalidWtf8 => c"invalid WTF-8 string".as_ptr(),
            MessageTemplate::WasmTrapStringOffsetOutOfBounds => c"string offset out of bounds".as_ptr(),
            MessageTemplate::WasmTrapResume => c"WasmFX: resuming an invalid continuation".as_ptr(),
            MessageTemplate::WasmTrapSuspend => c"WasmFX: unhandled suspend".as_ptr(),
            MessageTemplate::WasmTrapSwitch => c"WasmFX: switching from central stack".as_ptr(),
            MessageTemplate::WasmSuspendError => c"trying to suspend without WebAssembly.promising".as_ptr(),
            MessageTemplate::WasmFXSuspendError => c"WasmFX: unhandled suspend".as_ptr(),
            MessageTemplate::WasmTrapStringIsolatedSurrogate => c"Failed to encode string as UTF-8: contains unpaired surrogate".as_ptr(),
            MessageTemplate::WasmSuspendJSFrames => c"trying to suspend JS frames".as_ptr(),
            MessageTemplate::WasmExceptionError => c"wasm exception".as_ptr(),
            MessageTemplate::WasmObjectsAreOpaque => c"WebAssembly objects are opaque".as_ptr(),
            MessageTemplate::DataCloneError => c"% could not be cloned.".as_ptr(),
            MessageTemplate::DataCloneErrorOutOfMemory => c"Data cannot be cloned, out of memory.".as_ptr(),
            MessageTemplate::DataCloneErrorDetachedArrayBuffer => c"An ArrayBuffer is detached and could not be cloned.".as_ptr(),
            MessageTemplate::DataCloneErrorNonDetachableArrayBuffer => c"ArrayBuffer is not detachable and could not be cloned.".as_ptr(),
            MessageTemplate::DataCloneErrorSharedArrayBufferTransferred => c"A SharedArrayBuffer could not be cloned. SharedArrayBuffer must not be transferred.".as_ptr(),
            MessageTemplate::DataCloneDeserializationError => c"Unable to deserialize cloned data.".as_ptr(),
            MessageTemplate::DataCloneDeserializationVersionError => c"Unable to deserialize cloned data due to invalid or unsupported version.".as_ptr(),
            MessageTemplate::TraceEventCategoryError => c"Trace event category must be a string.".as_ptr(),
            MessageTemplate::TraceEventNameError => c"Trace event name must be a string.".as_ptr(),
            MessageTemplate::TraceEventNameLengthError => c"Trace event name must not be an empty string.".as_ptr(),
            MessageTemplate::TraceEventPhaseError => c"Trace event phase must be a number.".as_ptr(),
            MessageTemplate::TraceEventIDError => c"Trace event id must be a number.".as_ptr(),
            MessageTemplate::InvalidWeakRefsUnregisterToken => c"Invalid unregisterToken ('%')".as_ptr(),
            MessageTemplate::WeakRefsCleanupMustBeCallable => c"FinalizationRegistry: cleanup must be callable".as_ptr(),
            MessageTemplate::InvalidWeakRefsRegisterTarget => c"FinalizationRegistry.prototype.register: invalid target".as_ptr(),
            MessageTemplate::WeakRefsRegisterTargetAndHoldingsMustNotBeSame => c"FinalizationRegistry.prototype.register: target and holdings must not be same".as_ptr(),
            MessageTemplate::InvalidWeakRefsWeakRefConstructorTarget => c"WeakRef: invalid target".as_ptr(),
            MessageTemplate::OptionalChainingNoNew => c"Invalid optional chain from new expression".as_ptr(),
            MessageTemplate::OptionalChainingNoSuper => c"Invalid optional chain from super property".as_ptr(),
            MessageTemplate::OptionalChainingNoTemplate => c"Invalid tagged template on optional chain".as_ptr(),
            MessageTemplate::AllPromisesRejected => c"All promises were rejected".as_ptr(),
            MessageTemplate::CannotDeepFreezeObject => c"Cannot DeepFreeze object of type %".as_ptr(),
            MessageTemplate::CannotDeepFreezeValue => c"Cannot DeepFreeze non-const value %".as_ptr(),
            MessageTemplate::SuppressedErrorDuringDisposal => c"An error was suppressed during disposal".as_ptr(),
            MessageTemplate::ExpectAnObjectWithUsing => c"An object is expected with `using` declarations".as_ptr(),
            MessageTemplate::DefineDisallowedPrivateMethod => c"Cannot add private methods of class %, object is not extensible".as_ptr(),
            MessageTemplate::MessageCount => unreachable!(),
        }
    }

    pub unsafe fn try_format(
        isolate: *mut Isolate,
        index: MessageTemplate,
        args: ConstVector<DirectHandle<String>>,
    ) -> MaybeHandle<String> {
        let template_string = Self::template_string(index);
        rt::local!(builder = IncrementalStringBuilder::construct(isolate));
        let mut remaining_args = args;
        let mut c = template_string;
        while *c != 0 {
            if *c as u8 == b'%' {
                // %% results in verbatim %.
                if *c.add(1) as u8 == b'%' {
                    c = c.add(1);
                    IncrementalStringBuilder::append_character(builder, b'%');
                } else if remaining_args.empty() {
                    fatal!(c"Missing argument to template (got %zu): %s".as_ptr(), args.size(), template_string);
                } else {
                    let arg = *remaining_args.index(0);
                    ConstVector::<DirectHandle<String>>::add_assign(&raw mut remaining_args, 1);
                    IncrementalStringBuilder::append_string_string(builder, arg);
                }
            } else {
                IncrementalStringBuilder::append_character(builder, *c as u8);
            }
            c = c.add(1);
        }
        if !remaining_args.empty() {
            v8_fatal(
                c"Too many arguments to template (expected %zu, got %zu): %s".as_ptr(),
                rt::va!(args.size().wrapping_sub(remaining_args.size()), args.size(), template_string),
            );
        }
        indirect_handle(IncrementalStringBuilder::finish(builder, ShouldThrow::ThrowOnError), isolate)
    }
}

impl ErrorUtils {
    pub unsafe fn construct(
        isolate: *mut Isolate,
        target: DirectHandle<JSFunction>,
        new_target: DirectHandle<Object>,
        message: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<JSObject> {
        let mut mode = FrameSkipMode::SKIP_FIRST;
        let mut caller = DirectHandle::<Object>::new();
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
        isolate: *mut Isolate,
        target: DirectHandle<JSFunction>,
        new_target: DirectHandle<Object>,
        mut message: DirectHandle<Object>,
        options: DirectHandle<Object>,
        mode: FrameSkipMode,
        caller: DirectHandle<Object>,
        stack_trace_collection: StackTraceCollection,
    ) -> MaybeHandle<JSObject> {
        if (*V8_FLAGS.p()).correctness_fuzzer_suppressions.to_bool() {
            // Abort range errors in correctness fuzzing, as their causes differ
            // across correctness-fuzzing scenarios.
            if target.is_identical_to::<JSFunction>(Isolate::range_error_function(isolate)) {
                fatal_no_security_impact(c"Aborting on range error".as_ptr(), rt::va!());
            }
            // Ignore error messages in correctness fuzzing, because the spec leaves
            // room for undefined behavior.
            message = DirectHandle::<Object>::from_handle_string(Factory::internalize_utf8_string(
                Isolate::factory(isolate),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Message suppressed for fuzzers (--correctness-fuzzer-suppressions)".as_ptr(),
                    __size: 66,
                    _of: std::marker::PhantomData,
                },
            ));
        }
        // 1. If NewTarget is undefined, let newTarget be the active function object,
        // else let newTarget be new_target.
        let new_target_recv: DirectHandle<JSReceiver> = if is_js_receiver(new_target.deref_object()) {
            cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(new_target)
        } else {
            cast::<DirectHandle<JSFunction>, DirectHandle<JSReceiver>, JSReceiver, JSFunction>(target)
        };
        // 2. Let O be ? OrdinaryCreateFromConstructor(newTarget, "%ErrorPrototype%",
        //    « [[ErrorData]] »).
        let mut err = Handle::<JSObject>::new();
        if !JSObject::make(
            target,
            new_target_recv,
            DirectHandle::<AllocationSite>::new(),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        )
        .to(&raw mut err)
        {
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 3. If message is not undefined, then
        //  a. Let msg be ? ToString(message).
        //  b. Let msgDesc be the PropertyDescriptor{[[Value]]: msg, [[Writable]]:
        //     true, [[Enumerable]]: false, [[Configurable]]: true}.
        //  c. Perform ! DefinePropertyOrThrow(O, "message", msgDesc).
        // 4. Return O.
        if !is_undefined_object(message.deref_object()) {
            let mut msg_string = DirectHandle::<String>::new();
            if !Object::to_string_object_direct_handle(isolate, message).to(&raw mut msg_string) {
                return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
            }
            return_on_exception!(JSObject::set_own_property_ignore_attributes(
                DirectHandle::<JSObject>::from_handle(err),
                DirectHandle::<Name>::from_handle_internalized_string(
                    FactoryBase::<Factory>::message_string::<Isolate>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    )
                ),
                DirectHandle::<Object>::from_direct_handle(msg_string),
                DONT_ENUM
            ));
            if (*V8_FLAGS.p()).use_original_message_for_stack_trace.to_bool() {
                return_on_exception!(JSObject::set_own_property_ignore_attributes(
                    DirectHandle::<JSObject>::from_handle(err),
                    DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::error_message_symbol::<Isolate>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    )),
                    DirectHandle::<Object>::from_direct_handle(msg_string),
                    DONT_ENUM
                ));
            }
        }
        if !is_undefined_object(options.deref_object()) {
            // If Type(options) is Object and ? HasProperty(options, "cause") then
            //   a. Let cause be ? Get(options, "cause").
            //   b. Perform ! CreateNonEnumerableDataPropertyOrThrow(O, "cause", cause).
            let cause_string = DirectHandle::<Name>::from_handle_internalized_string(
                FactoryBase::<Factory>::cause_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
            );
            if is_js_receiver(options.deref_object()) {
                let js_options = cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(options);
                let has_cause = JSReceiver::has_property_isolate(isolate, js_options, cause_string);
                if has_cause.is_nothing() {
                    return MaybeHandle::new();
                }
                if Maybe::<bool>::to_checked(&raw const has_cause) {
                    let mut cause = DirectHandle::<Object>::new();
                    if !JSReceiver::get_property(isolate, js_options, cause_string).to_direct_handle(&raw mut cause) {
                        return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
                    }
                    return_on_exception!(JSObject::set_own_property_ignore_attributes(
                        DirectHandle::<JSObject>::from_handle(err),
                        cause_string,
                        cause,
                        DONT_ENUM
                    ));
                }
            }
        }
        match stack_trace_collection {
            StackTraceCollection::Enabled => {
                return_on_exception!(Isolate::capture_and_set_error_stack(
                    isolate,
                    DirectHandle::<JSObject>::from_handle(err),
                    mode,
                    indirect_handle_with_isolate::<Object>(caller, isolate)
                ));
            }
            StackTraceCollection::Disabled => {}
        }
        MaybeHandle::from_handle::<JSObject>(err)
    }
}

pub unsafe fn get_string_property_or_default(
    isolate: *mut Isolate,
    recv: DirectHandle<JSReceiver>,
    key: DirectHandle<String>,
    default_str: Handle<String>,
) -> MaybeHandle<String> {
    let mut obj = Handle::<Object>::new();
    if !JSReceiver::get_property(isolate, recv, DirectHandle::<Name>::from_direct_handle(key)).to(&raw mut obj) {
        return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
    }
    let mut str_ = Handle::<String>::new();
    if is_undefined_object(obj.deref_object()) {
        str_ = default_str;
    } else if !Object::to_string_object_handle(isolate, obj).to(&raw mut str_) {
        return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
    }
    MaybeHandle::from_handle::<String>(str_)
}

impl ErrorUtils {
    /// ES6 section 19.5.3.4 Error.prototype.toString ( )
    pub unsafe fn to_string(
        isolate: *mut Isolate,
        receiver: DirectHandle<Object>,
        message_source: ToStringMessageSource,
    ) -> MaybeHandle<String> {
        // 1. Let O be the this value.
        // 2. If Type(O) is not Object, throw a TypeError exception.
        let mut recv = DirectHandle::<JSReceiver>::new();
        if !try_cast_object_direct_handle::<JSReceiver, (), (), (), ()>(receiver, &raw mut recv) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args_and_args_object_string(
                        Isolate::factory(isolate),
                        MessageTemplate::IncompatibleMethodReceiver,
                        FactoryBase::<Factory>::new_string_from_ascii_checked(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            c"Error.prototype.toString".as_ptr(),
                            AllocationType::Young,
                        ),
                        receiver,
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 3. Let name be ? Get(O, "name").
        // 4. If name is undefined, let name be "Error"; otherwise let name be
        // ? ToString(name).
        let name_key = DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::name_string(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ));
        let name_default =
            Handle::<String>::from_handle::<InternalizedString>(FactoryBase::<Factory>::error_string::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ));
        let mut name = Handle::<String>::new();
        if !get_string_property_or_default(isolate, recv, name_key, name_default).to(&raw mut name) {
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 5. Let msg be ? Get(O, "message").
        // 6. If msg is undefined, let msg be the empty String; otherwise let msg be
        // ? ToString(msg).
        let mut msg = Handle::<String>::new();
        let msg_default = Handle::<String>::from_handle::<InternalizedString>(FactoryBase::<Factory>::empty_string(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ));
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
                    DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(recv),
                    DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::error_message_symbol::<Isolate>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    )),
                    LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
                )
            );
            let mut result =
                JSReceiver::get_data_property(it, StrongAlias::<AllowAllocationTag, bool>::from_move(true));
            if LookupIterator::is_found(it) && is_undefined_object(result.deref_object()) {
                msg = msg_default;
            } else if LookupIterator::is_found(it) {
                if !Object::to_string_object_handle(isolate, result).to(&raw mut msg) {
                    return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
                }
            }
        }
        if msg.base.is_null() {
            let msg_key =
                DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::message_string::<
                    Isolate,
                >(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ));
            if !get_string_property_or_default(isolate, recv, msg_key, msg_default).to(&raw mut msg) {
                return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
            }
        }
        // 7. If name is the empty String, return msg.
        // 8. If msg is the empty String, return name.
        if String::length(name.arrow().arrow()) == 0 {
            return MaybeHandle::from_handle::<String>(msg);
        }
        if String::length(msg.arrow().arrow()) == 0 {
            return MaybeHandle::from_handle::<String>(name);
        }
        // 9. Return the result of concatenating name, the code unit 0x003A (COLON),
        // the code unit 0x0020 (SPACE), and msg.
        rt::local!(builder = IncrementalStringBuilder::construct(isolate));
        IncrementalStringBuilder::append_string_string(builder, DirectHandle::<String>::from_handle(name));
        IncrementalStringBuilder::append_c_string_literal::<3, 3>(builder, rt::literal(b": \0"));
        IncrementalStringBuilder::append_string_string(builder, DirectHandle::<String>::from_handle(msg));
        let mut result = Handle::<String>::new();
        if !indirect_handle(IncrementalStringBuilder::finish(builder, ShouldThrow::ThrowOnError), isolate)
            .to(&raw mut result)
        {
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        MaybeHandle::from_handle::<String>(result)
    }

    pub unsafe fn make_generic_error(
        isolate: *mut Isolate,
        constructor: DirectHandle<JSFunction>,
        index: MessageTemplate,
        args: ConstVector<DirectHandle<Object>>,
        mode: FrameSkipMode,
    ) -> Handle<JSObject> {
        // No JS execution may happen here as the message is already a string, and
        // callers rely on this for sandbox guarantees.
        rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(isolate));
        if (*V8_FLAGS.p()).clear_exceptions_on_js_entry.to_bool() {
            // This function used to be implemented in JavaScript, and js_entry
            // clears any exceptions - so whenever we'd call this from C++,
            // exceptions would be cleared. Preserve this behavior.
            Isolate::clear_exception(isolate);
            Isolate::clear_pending_message(isolate);
        }
        let msg = MessageFormatter::format(isolate, index, args);
        let options = DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ));
        let no_caller = DirectHandle::<Object>::new();
        // The call below can't fail because constructor is a builtin.
        Self::construct_with_mode(
            isolate,
            constructor,
            DirectHandle::<Object>::from_direct_handle_js_function(constructor),
            DirectHandle::<Object>::from_direct_handle(msg),
            options,
            mode,
            no_caller,
            StackTraceCollection::Enabled,
        )
        .to_handle_checked()
    }

    pub unsafe fn shadow_realm_construct_type_error_copy(
        isolate: *mut Isolate,
        original: DirectHandle<Object>,
        index: MessageTemplate,
        args: ConstVector<DirectHandle<Object>>,
    ) -> DirectHandle<JSObject> {
        if (*V8_FLAGS.p()).clear_exceptions_on_js_entry.to_bool() {
            // This function used to be implemented in JavaScript, and js_entry
            // clears any exceptions - so whenever we'd call this from C++,
            // exceptions would be cleared. Preserve this behavior.
            Isolate::clear_exception(isolate);
            Isolate::clear_pending_message(isolate);
        }
        let msg = MessageFormatter::format(isolate, index, args);
        let options = DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ));
        let mut maybe_error_object = DirectHandle::<JSObject>::new();
        let mut error_stack = DirectHandle::<Object>::new();
        let mut collection = StackTraceCollection::Enabled;
        if is_js_object(original.deref_object()) {
            maybe_error_object = cast::<DirectHandle<Object>, DirectHandle<JSObject>, JSObject, Object>(original);
            if !Self::get_formatted_stack(isolate, maybe_error_object).to_handle(&raw mut error_stack) {
                let exception = direct_handle_tagged::<TaggedObject, Object>(Isolate::exception(isolate), isolate);
                Isolate::clear_exception(isolate);
                // Return a new side-effect-free type_error to be loud about inner error.
                let string = Object::no_side_effects_to_string(isolate, exception);
                return DirectHandle::from_handle(Factory::new_type_error_with_args::<DirectHandle<String>, String>(
                    Isolate::factory(isolate),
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
                return DirectHandle::from_handle(Factory::new_type_error_with_args::<DirectHandle<String>, String>(
                    Isolate::factory(isolate),
                    MessageTemplate::ShadowRealmErrorStackNonString,
                    string,
                ));
            }
        }
        let no_caller = DirectHandle::<Object>::new();
        let constructor = DirectHandle::<JSFunction>::from_handle(Isolate::type_error_function(isolate));
        let new_error = DirectHandle::<JSObject>::from_handle(
            Self::construct_with_mode(
                isolate,
                constructor,
                DirectHandle::<Object>::from_direct_handle_js_function(constructor),
                DirectHandle::<Object>::from_direct_handle(msg),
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
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(new_error),
                DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::error_stack_symbol::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                )),
                error_stack,
                StoreOrigin::MaybeKeyed,
                just_move::<ShouldThrow>(ShouldThrow::ThrowOnError),
            )
            .check();
        }
        new_error
    }
}

pub unsafe fn compute_location(isolate: *mut Isolate, target: *mut MessageLocation) -> bool {
    rt::local!(it = JavaScriptStackFrameIterator::construct(isolate));
    if !JavaScriptStackFrameIterator::done(it) {
        // Compute the location from the function and the relocation info of the
        // baseline code. For optimized code this will use the deoptimization
        // information to get canonical location information.
        rt::local!(summaries, FrameSummaries);
        let object = JavaScriptStackFrameIterator::frame(it) as *const CommonFrameWithJSLinkage;
        ((**(object as *const *const CommonFrameWithJSLinkageVtable)).summarize)(
            summaries,
            object,
            rt::same_bytes(StrongAlias::<AllowAllocationTag, bool>::from_move(true)),
        );
        let _summaries = rt::guard(summaries);
        if FrameSummaries::size(summaries) == 0 {
            return false;
        }
        let summary = FrameSummary::as_java_script(<SmallVector<FrameSummary, 3>>::back(&raw mut (*summaries).frames));
        let shared = Handle::<SharedFunctionInfo>::with_object(
            JSFunction::shared(JavaScriptFrameSummary::function(summary).arrow().arrow()),
            isolate,
        );
        let script = Handle::<Object>::with_object_object(
            TaggedObject::from_tagged_impl(SharedFunctionInfo::script(shared.arrow().arrow()).base),
            isolate,
        );
        SharedFunctionInfo::ensure_source_positions_available(
            isolate,
            DirectHandle::<SharedFunctionInfo>::from_handle(shared),
        );
        let pos = AbstractCode::source_position(
            JavaScriptFrameSummary::abstract_code(summary).arrow().arrow(),
            isolate,
            JavaScriptFrameSummary::code_offset(summary),
        );
        if is_script(script.deref_object())
            && !is_undefined(
                Script::source(cast::<Handle<Object>, Handle<Script>, Script, Object>(script).arrow().arrow()).base,
            )
        {
            let casted_script = cast::<Handle<Object>, Handle<Script>, Script, Object>(script);
            {
                rt::local!(
                    t = MessageLocation::construct_with_script_and_shared_and_start_pos(
                        casted_script,
                        pos,
                        pos.wrapping_add(1),
                        shared
                    )
                );
                *target = *t;
            }
            return true;
        }
    }
    false
}

pub unsafe fn build_default_call_site(isolate: *mut Isolate, object: DirectHandle<Object>) -> DirectHandle<String> {
    rt::local!(builder = IncrementalStringBuilder::construct(isolate));
    IncrementalStringBuilder::append_string_string(
        builder,
        DirectHandle::<String>::from_handle(Object::type_of(isolate, object)),
    );
    if is_string(object.deref_object()) {
        IncrementalStringBuilder::append_c_string_literal::<3, 3>(builder, rt::literal(b" \"\0"));
        let string = cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(object);
        // This threshold must be sufficiently far below String::MAX_LENGTH that
        // the {builder}'s result can never exceed that limit.
        let max_printed_string_length: i32 = 100;
        IncrementalStringBuilder::append_string_capped(builder, string, max_printed_string_length as u32);
        IncrementalStringBuilder::append_c_string_literal::<2, 2>(builder, rt::literal(b"\"\0"));
    } else if is_null_object(object.deref_object()) {
        IncrementalStringBuilder::append_c_string_literal::<6, 6>(builder, rt::literal(b" null\0"));
    } else if is_true_object(object.deref_object()) {
        IncrementalStringBuilder::append_c_string_literal::<6, 6>(builder, rt::literal(b" true\0"));
    } else if is_false_object(object.deref_object()) {
        IncrementalStringBuilder::append_c_string_literal::<7, 7>(builder, rt::literal(b" false\0"));
    } else if is_number(object.deref_object()) {
        IncrementalStringBuilder::append_character(builder, b' ');
        IncrementalStringBuilder::append_string_string(
            builder,
            DirectHandle::<String>::from_handle(FactoryBase::<Factory>::number_to_string_with_number(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                object,
                NumberCacheMode::Both,
            )),
        );
    }
    IncrementalStringBuilder::finish(builder, ShouldThrow::ThrowOnError).to_handle_checked()
}

pub unsafe fn render_call_site(
    isolate: *mut Isolate,
    object: DirectHandle<Object>,
    location: *mut MessageLocation,
    hint: *mut ErrorHint,
) -> DirectHandle<String> {
    if compute_location(isolate, location) {
        let mut flags =
            UnoptimizedCompileFlags::for_function_compile(isolate, MessageLocation::shared(location).deref());
        UnoptimizedCompileFlags::set_is_reparse(&raw mut flags, true);
        rt::scoped!(UnoptimizedCompileState, compile_state = UnoptimizedCompileState::new());
        rt::object!(reusable_state = ReusableUnoptimizedCompileState::construct(isolate));
        rt::object!(info = ParseInfo::construct(isolate, flags, &raw mut compile_state, reusable_state));
        if parse_any(
            info,
            DirectHandle::<SharedFunctionInfo>::from_handle(MessageLocation::shared(location)),
            isolate,
            StrongAlias::<ReportStatisticsModeTag, bool>::from_move(false),
        ) {
            AstValueFactory::internalize::<Isolate, Factory>(ParseInfo::ast_value_factory(info), isolate);
            rt::object!(
                printer = CallPrinter::construct(
                    isolate,
                    SharedFunctionInfo::is_user_java_script(MessageLocation::shared(location).arrow().arrow()),
                    SpreadErrorInArgsHint::NoErrorInArgs
                )
            );
            let str_ = CallPrinter::print_function_literal(
                printer,
                ParseInfo::literal(info),
                MessageLocation::start_pos(location),
            );
            *hint = CallPrinter::get_error_hint(printer);
            if String::length(str_.arrow().arrow().arrow()) > 0 {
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
    pub unsafe fn new_iterator_error(isolate: *mut Isolate, source: DirectHandle<Object>) -> DirectHandle<JSObject> {
        rt::local!(location = MessageLocation::construct());
        let mut hint = ErrorHint::None;
        let callsite = render_call_site(isolate, source, location, &raw mut hint);
        let mut id = MessageTemplate::NotIterableNoSymbolLoad;
        if matches!(hint, ErrorHint::None) {
            let iterator_symbol = DirectHandle::<Symbol>::from_handle(FactoryBase::<Factory>::iterator_symbol(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ));
            return DirectHandle::from_handle(Factory::new_type_error_with_args_and_args::<
                DirectHandle<String>,
                DirectHandle<Symbol>,
                String,
                Symbol,
            >(Isolate::factory(isolate), id, callsite, iterator_symbol));
        }
        id = update_error_template(hint, id);
        DirectHandle::from_handle(Factory::new_type_error_with_args::<DirectHandle<String>, String>(
            Isolate::factory(isolate),
            id,
            callsite,
        ))
    }

    /// Returns the Exception sentinel.
    pub unsafe fn throw_spread_arg_error(
        isolate: *mut Isolate,
        id: MessageTemplate,
        object: DirectHandle<Object>,
    ) -> TaggedObject {
        rt::local!(location = MessageLocation::construct());
        let mut callsite = DirectHandle::<String>::new();
        if compute_location(isolate, location) {
            let mut flags =
                UnoptimizedCompileFlags::for_function_compile(isolate, MessageLocation::shared(location).deref());
            UnoptimizedCompileFlags::set_is_reparse(&raw mut flags, true);
            rt::scoped!(UnoptimizedCompileState, compile_state = UnoptimizedCompileState::new());
            rt::object!(reusable_state = ReusableUnoptimizedCompileState::construct(isolate));
            rt::object!(info = ParseInfo::construct(isolate, flags, &raw mut compile_state, reusable_state));
            if parse_any(
                info,
                DirectHandle::<SharedFunctionInfo>::from_handle(MessageLocation::shared(location)),
                isolate,
                StrongAlias::<ReportStatisticsModeTag, bool>::from_move(false),
            ) {
                AstValueFactory::internalize::<Isolate, Factory>(ParseInfo::ast_value_factory(info), isolate);
                rt::object!(
                    printer = CallPrinter::construct(
                        isolate,
                        SharedFunctionInfo::is_user_java_script(MessageLocation::shared(location).arrow().arrow()),
                        SpreadErrorInArgsHint::ErrorInArgs
                    )
                );
                let str_ = CallPrinter::print_function_literal(
                    printer,
                    ParseInfo::literal(info),
                    MessageLocation::start_pos(location),
                );
                callsite = if String::length(str_.arrow().arrow().arrow()) > 0 {
                    str_
                } else {
                    build_default_call_site(isolate, object)
                };
                if !CallPrinter::spread_arg(printer).is_null() {
                    // Change the message location to point at the property name.
                    let pos = (*CallPrinter::spread_arg(printer)).base.position();
                    {
                        rt::local!(
                            t = MessageLocation::construct_with_script_and_shared_and_start_pos(
                                MessageLocation::script(location),
                                pos,
                                pos.wrapping_add(1),
                                MessageLocation::shared(location)
                            )
                        );
                        *location = *t;
                    }
                }
            } else {
                callsite = build_default_call_site(isolate, object);
            }
        }
        if matches!(id, MessageTemplate::SpreadIteratorSymbolNonCallable) {
            Isolate::throw_at(
                isolate,
                DirectHandle::<JSObject>::from_handle(Factory::new_type_error(Isolate::factory(isolate), id)),
                location,
            );
        } else {
            Isolate::throw_at(
                isolate,
                DirectHandle::<JSObject>::from_handle(
                    Factory::new_type_error_with_args_and_args_object_direct_handle::<String>(
                        Isolate::factory(isolate),
                        id,
                        callsite,
                        object,
                    ),
                ),
                location,
            );
        }
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    }

    pub unsafe fn new_called_non_callable_error(
        isolate: *mut Isolate,
        source: DirectHandle<Object>,
    ) -> DirectHandle<JSObject> {
        rt::local!(location = MessageLocation::construct());
        let mut hint = ErrorHint::None;
        let callsite = render_call_site(isolate, source, location, &raw mut hint);
        let mut id = MessageTemplate::CalledNonCallable;
        id = update_error_template(hint, id);
        DirectHandle::from_handle(Factory::new_type_error_with_args::<DirectHandle<String>, String>(
            Isolate::factory(isolate),
            id,
            callsite,
        ))
    }

    pub unsafe fn new_constructed_non_constructable(
        isolate: *mut Isolate,
        source: DirectHandle<Object>,
    ) -> DirectHandle<JSObject> {
        rt::local!(location = MessageLocation::construct());
        let mut hint = ErrorHint::None;
        let callsite = render_call_site(isolate, source, location, &raw mut hint);
        let id = MessageTemplate::NotConstructor;
        DirectHandle::from_handle(Factory::new_type_error_with_args::<DirectHandle<String>, String>(
            Isolate::factory(isolate),
            id,
            callsite,
        ))
    }

    /// Returns the Exception sentinel.
    pub unsafe fn throw_load_from_null_or_undefined(
        isolate: *mut Isolate,
        object: DirectHandle<Object>,
        key: MaybeDirectHandle<Object>,
    ) -> TaggedObject {
        let mut maybe_property_name = MaybeDirectHandle::<String>::new();
        // Try to extract the property name from the given key, if any.
        let mut key_handle = DirectHandle::<Object>::new();
        if key.to_handle(&raw mut key_handle) {
            if is_string(key_handle.deref_object()) {
                maybe_property_name = MaybeDirectHandle::<String>::from_direct_handle(cast::<
                    DirectHandle<Object>,
                    DirectHandle<String>,
                    String,
                    Object,
                >(key_handle));
            } else {
                maybe_property_name = Object::no_side_effects_to_maybe_string(isolate, key_handle);
            }
        }
        let mut callsite = DirectHandle::<String>::new();
        // Inline the render_call_site logic here so that we can additionally access the
        // destructuring property.
        let mut location_computed = false;
        let mut is_destructuring = false;
        rt::local!(location = MessageLocation::construct());
        if compute_location(isolate, location) {
            location_computed = true;
            let mut flags =
                UnoptimizedCompileFlags::for_function_compile(isolate, MessageLocation::shared(location).deref());
            UnoptimizedCompileFlags::set_is_reparse(&raw mut flags, true);
            rt::scoped!(UnoptimizedCompileState, compile_state = UnoptimizedCompileState::new());
            rt::object!(reusable_state = ReusableUnoptimizedCompileState::construct(isolate));
            rt::object!(info = ParseInfo::construct(isolate, flags, &raw mut compile_state, reusable_state));
            if parse_any(
                info,
                DirectHandle::<SharedFunctionInfo>::from_handle(MessageLocation::shared(location)),
                isolate,
                StrongAlias::<ReportStatisticsModeTag, bool>::from_move(false),
            ) {
                AstValueFactory::internalize::<Isolate, Factory>(ParseInfo::ast_value_factory(info), isolate);
                rt::object!(
                    printer = CallPrinter::construct(
                        isolate,
                        SharedFunctionInfo::is_user_java_script(MessageLocation::shared(location).arrow().arrow()),
                        SpreadErrorInArgsHint::NoErrorInArgs
                    )
                );
                let str_ = CallPrinter::print_function_literal(
                    printer,
                    ParseInfo::literal(info),
                    MessageLocation::start_pos(location),
                );
                let mut pos: i32 = -1;
                is_destructuring = !CallPrinter::destructuring_assignment(printer).is_null();
                if is_destructuring {
                    // If we don't have one yet, try to extract the property name from the
                    // destructuring property in the AST.
                    let destructuring_prop = CallPrinter::destructuring_prop(printer);
                    if maybe_property_name.is_null()
                        && !destructuring_prop.is_null()
                        && Expression::is_property_name((*destructuring_prop).base.key())
                    {
                        maybe_property_name = MaybeDirectHandle::<String>::from_handle::<InternalizedString>(
                            AstRawString::string(Literal::as_raw_property_name(AstNode::as_literal(
                                (*destructuring_prop).base.key() as *mut AstNode,
                            ))),
                        );
                        // Change the message location to point at the property name.
                        pos = (*(*destructuring_prop).base.key()).base.position();
                    }
                    if maybe_property_name.is_null() {
                        // Change the message location to point at the destructured value.
                        pos = (*Assignment::value(CallPrinter::destructuring_assignment(printer))).base.position();
                    }
                    // If we updated the pos to a valid pos, rewrite the location.
                    if pos != -1 {
                        {
                            rt::local!(
                                t = MessageLocation::construct_with_script_and_shared_and_start_pos(
                                    MessageLocation::script(location),
                                    pos,
                                    pos.wrapping_add(1),
                                    MessageLocation::shared(location)
                                )
                            );
                            *location = *t;
                        }
                    }
                }
                if String::length(str_.arrow().arrow().arrow()) > 0 {
                    callsite = str_;
                }
            }
        }
        if callsite.is_null() {
            callsite = build_default_call_site(isolate, object);
        }
        let mut property_name = DirectHandle::<String>::new();
        let error: DirectHandle<JSObject> = if is_destructuring {
            if maybe_property_name.to_handle(&raw mut property_name) {
                DirectHandle::<JSObject>::from_handle(
                    Factory::new_type_error_with_args_and_args_and_args_string_direct_handle(
                        Isolate::factory(isolate),
                        MessageTemplate::NonCoercibleWithProperty,
                        property_name,
                        callsite,
                        object,
                    ),
                )
            } else {
                DirectHandle::<JSObject>::from_handle(
                    Factory::new_type_error_with_args_and_args_object_direct_handle::<String>(
                        Isolate::factory(isolate),
                        MessageTemplate::NonCoercible,
                        callsite,
                        object,
                    ),
                )
            }
        } else if !key.to_handle(&raw mut key_handle) || !maybe_property_name.to_handle(&raw mut property_name) {
            DirectHandle::<JSObject>::from_handle(Factory::new_type_error_with_args_object(
                Isolate::factory(isolate),
                MessageTemplate::NonObjectPropertyLoad,
                object,
            ))
        } else if key_handle.deref_object().base.eq(ReadOnlyRoots::from_isolate(isolate)
            .iterator_symbol()
            .base
            .base
            .base)
        {
            Self::new_iterator_error(isolate, object)
        } else {
            DirectHandle::<JSObject>::from_handle(Factory::new_type_error_with_args_and_args_direct_handle::<String>(
                Isolate::factory(isolate),
                MessageTemplate::NonObjectPropertyLoadWithProperty,
                object,
                property_name,
            ))
        };
        if location_computed {
            Isolate::throw_at(isolate, error, location);
        } else {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(error.deref().base.base),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    }

    /// Returns true if given object has own |error_stack_symbol| property.
    pub unsafe fn has_error_stack_symbol_own_property(isolate: *mut Isolate, object: DirectHandle<JSObject>) -> bool {
        // TODO(v8:5962): consider adding object->is_wasm_exception_package() here
        // once it's guaranteed that WasmExceptionPackage has |error_stack_symbol|
        // property.
        let name = DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::error_stack_symbol::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ));
        if is_js_error_heap_object(object.deref().base) {
            return true;
        }
        JSReceiver::has_own_property_name(
            isolate,
            DirectHandle::<JSReceiver>::from_direct_handle_js_object(object),
            name,
        )
        .from_maybe(&false)
    }

    /// Gets |error_stack_symbol| property value by looking up the prototype chain.
    pub unsafe fn get_error_stack_property(
        isolate: *mut Isolate,
        maybe_error_object: DirectHandle<JSReceiver>,
    ) -> StackPropertyLookupResult {
        rt::local!(
            it = LookupIterator::construct(
                isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(maybe_error_object),
                DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::error_stack_symbol::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )),
                LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
            )
        );
        let result = JSReceiver::get_data_property(it, StrongAlias::<AllowAllocationTag, bool>::from_move(true));
        if !LookupIterator::is_found(it) {
            return StackPropertyLookupResult {
                error_stack_symbol_holder: MaybeDirectHandle::<JSObject>::new(),
                error_stack: Handle::<Object>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                )),
            };
        }
        StackPropertyLookupResult {
            error_stack_symbol_holder: MaybeDirectHandle::<JSObject>::from_direct_handle(LookupIterator::get_holder::<
                JSObject,
            >(it)),
            error_stack: result,
        }
    }

    pub unsafe fn get_formatted_stack(
        isolate: *mut Isolate,
        maybe_error_object: DirectHandle<JSObject>,
    ) -> MaybeDirectHandle<Object> {
        if is_access_check_needed_heap_object(maybe_error_object.deref().base)
            && !Isolate::may_access(
                isolate,
                DirectHandle::<NativeContext>::from_handle(Isolate::native_context(isolate)),
                maybe_error_object,
            )
        {
            if Isolate::report_failed_access_check(isolate, maybe_error_object).is_empty() {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            unreachable!();
        }
        let lookup = Self::get_error_stack_property(
            isolate,
            DirectHandle::<JSReceiver>::from_direct_handle_js_object(maybe_error_object),
        );
        if is_error_stack_data(lookup.error_stack.deref_object()) {
            let error_stack_data =
                cast::<Handle<Object>, Handle<ErrorStackData>, ErrorStackData, Object>(lookup.error_stack);
            if ErrorStackData::has_formatted_stack(error_stack_data.arrow().arrow()) {
                return MaybeDirectHandle::<Object>::from_direct_handle_js_any(direct_handle_tagged::<
                    TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                    UnionHeapNumberBigInt,
                >(
                    ErrorStackData::formatted_stack(error_stack_data.arrow().arrow()),
                    isolate,
                ));
            }
            let error_object = lookup.error_stack_symbol_holder.to_handle_checked();
            let expanded = CallSiteInfo::expand_deferred_frames(
                isolate,
                handle::<Tagged<FixedArray>, FixedArray>(
                    ErrorStackData::raw_data_for_call_site_infos(error_stack_data.arrow().arrow()),
                    isolate,
                ),
            );
            let mut formatted_stack = DirectHandle::<Object>::new();
            if !Self::format_stack_trace(
                isolate,
                error_object,
                DirectHandle::<Object>::from_handle_fixed_array(expanded),
            )
            .to_object(&raw mut formatted_stack)
            {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            ErrorStackData::set_formatted_stack(
                error_stack_data.arrow().arrow(),
                cast::<TaggedObject, TaggedUnion<UnionHeapNumberBigInt, TaggedObject>, UnionHeapNumberBigInt, Object>(
                    formatted_stack.deref_object(),
                ),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            return MaybeDirectHandle::from_direct_handle(formatted_stack);
        }
        if is_fixed_array(lookup.error_stack.deref_object()) {
            let error_object = lookup.error_stack_symbol_holder.to_handle_checked();
            let expanded = CallSiteInfo::expand_deferred_frames(
                isolate,
                handle::<Tagged<FixedArray>, FixedArray>(
                    cast::<TaggedObject, Tagged<FixedArray>, FixedArray, Object>(lookup.error_stack.deref_object()),
                    isolate,
                ),
            );
            let mut formatted_stack = DirectHandle::<Object>::new();
            if !Self::format_stack_trace(
                isolate,
                error_object,
                DirectHandle::<Object>::from_handle_fixed_array(expanded),
            )
            .to_object(&raw mut formatted_stack)
            {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            if Object::set_property_isolate(
                isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(error_object),
                DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::error_stack_symbol::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                )),
                formatted_stack,
                StoreOrigin::MaybeKeyed,
                just_move::<ShouldThrow>(ShouldThrow::ThrowOnError),
            )
            .is_empty()
            {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            return MaybeDirectHandle::from_direct_handle(formatted_stack);
        }
        MaybeDirectHandle::from_handle::<Object>(lookup.error_stack)
    }

    pub unsafe fn set_formatted_stack(
        isolate: *mut Isolate,
        maybe_error_object: DirectHandle<JSObject>,
        formatted_stack: DirectHandle<UnionHeapNumberBigInt>,
    ) {
        if is_access_check_needed_heap_object(maybe_error_object.deref().base)
            && !Isolate::may_access(
                isolate,
                DirectHandle::<NativeContext>::from_handle(Isolate::native_context(isolate)),
                maybe_error_object,
            )
        {
            use_!(Use::new::<MaybeDirectHandle<Object>>(&mut Isolate::report_failed_access_check(
                isolate,
                maybe_error_object
            )));
            return;
        }
        let lookup = Self::get_error_stack_property(
            isolate,
            DirectHandle::<JSReceiver>::from_direct_handle_js_object(maybe_error_object),
        );
        let mut error_object = DirectHandle::<JSObject>::new();
        // Do nothing in case |maybe_error_object| is not an Error, i.e. its
        // prototype doesn't contain objects with |error_stack_symbol| property.
        if !lookup.error_stack_symbol_holder.to_handle(&raw mut error_object) {
            return;
        }
        if is_error_stack_data(lookup.error_stack.deref_object()) {
            let error_stack_data =
                cast::<Handle<Object>, Handle<ErrorStackData>, ErrorStackData, Object>(lookup.error_stack);
            ErrorStackData::set_formatted_stack(
                error_stack_data.arrow().arrow(),
                formatted_stack.deref_3(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else {
            Object::set_property_isolate(
                isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(error_object),
                DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::error_stack_symbol::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                )),
                DirectHandle::<Object>::from_direct_handle_js_any(formatted_stack),
                StoreOrigin::MaybeKeyed,
                just_move::<ShouldThrow>(ShouldThrow::ThrowOnError),
            )
            .check();
        }
    }

    /// Collects the stack trace and installs the stack property accessors.
    pub unsafe fn capture_stack_trace(
        isolate: *mut Isolate,
        object: DirectHandle<JSObject>,
        mode: FrameSkipMode,
        caller: Handle<Object>,
    ) -> MaybeHandle<Object> {
        let factory = Isolate::factory(isolate);
        let name = Handle::<Name>::from_handle::<InternalizedString>(FactoryBase::<Factory>::stack_string::<Isolate>(
            factory as *mut FactoryBase<Factory>,
        ));
        // Explicitly check for frozen objects to simplify things since we need to
        // add both "stack" and "error_stack_symbol" properties in one go.
        if !JSObject::is_extensible(isolate, object) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args_name(
                        Isolate::factory(isolate),
                        MessageTemplate::DefineDisallowed,
                        name,
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // Add the stack accessors.
        let mut desc = PropertyDescriptor::new();
        PropertyDescriptor::set_enumerable(&raw mut desc, false);
        PropertyDescriptor::set_configurable(&raw mut desc, true);
        PropertyDescriptor::set_get(
            &raw mut desc,
            DirectHandle::<UnionHeapNumberFunctionTemplateInfo>::from_handle_function_template_info(
                Factory::error_stack_getter_fun_template(factory),
            ),
        );
        PropertyDescriptor::set_set(
            &raw mut desc,
            DirectHandle::<UnionHeapNumberFunctionTemplateInfo>::from_handle_function_template_info(
                Factory::error_stack_setter_fun_template(factory),
            ),
        );
        let success = JSReceiver::define_own_property(
            isolate,
            DirectHandle::<JSReceiver>::from_direct_handle_js_object(object),
            DirectHandle::<Object>::from_handle_name(name),
            &raw mut desc,
            just_move::<ShouldThrow>(ShouldThrow::ThrowOnError),
        );
        maybe_return!(success, MaybeHandle::<Object>::new());
        // Collect the stack trace and store it in |object|'s private
        // "error_stack_symbol" property.
        if Isolate::capture_and_set_error_stack(isolate, object, mode, caller).is_empty() {
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        MaybeHandle::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        ))
    }
}
