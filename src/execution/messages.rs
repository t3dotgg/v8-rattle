// Copyright 2006-2008 the V8 project authors. All rights reserved.
// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/messages.cc, src/execution/messages.h

use crate::include::v8_exception::TryCatch;
use crate::include::v8_local_handle::{Local_Message, Local_Value};
use crate::include::v8_maybe::{Just_ShouldThrow_148, Maybe_bool, kNullMaybe};
use crate::include::v8_message::Message;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::unique_ptr::unique_ptr_i8_array;
use crate::lib::string_view::string_view;
use crate::src::api::api::{ToCData_fn_85, Utils};
use crate::src::ast::ast::{Assignment, AstNode, Expression, Literal};
use crate::src::ast::ast_value_factory::{AstRawString, AstValueFactory};
use crate::src::ast::prettyprinter::{
    CallPrinter, CallPrinter_ErrorHint, call_printer_error_hint, call_printer_spread_error_in_args_hint,
};
use crate::src::base::logging::{FatalNoSecurityImpact, V8_Fatal};
use crate::src::base::macros::Use;
use crate::src::base::small_vector::SmallVector_FrameSummary_3;
use crate::src::base::strong_alias::{AllowAllocation, ReportStatisticsMode, SafeHeapObjectSize};
use crate::src::base::vector::{
    VectorOf_DirectHandle_Object, VectorOf_DirectHandle_String_, VectorOf_array_DirectHandle_Object_2_ref,
    Vector_const_DirectHandle_Object, Vector_const_DirectHandle_String_,
};
use crate::src::common::assert_scope::DisallowJavascriptExecution;
use crate::src::common::globals::{AllocationHint, allocation_type, kThrowOnError, new_js_object_type, store_origin};
use crate::src::common::message_template::{MessageTemplate, message_template};
use crate::src::copies::lib::array::array_DirectHandle_Object_2;
use crate::src::copies::lib::initializer_list::initializer_list_DirectHandle_Object;
use crate::src::execution::execution::Execution;
use crate::src::execution::frames::{
    CommonFrameWithJSLinkage, CommonFrameWithJSLinkage_vtable, FrameSummaries, FrameSummary,
    FrameSummary_JavaScriptFrameSummary, JavaScriptStackFrameIterator,
};
use crate::src::execution::isolate::{Isolate, Isolate_ExceptionScope, StackLimitCheck};
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle_AllocationSite, DirectHandle_ArrayList, DirectHandle_FixedArray, DirectHandle_FixedArrayBase,
    DirectHandle_JSAny, DirectHandle_JSArray, DirectHandle_JSFunction, DirectHandle_JSMessageObject,
    DirectHandle_JSObject, DirectHandle_JSReceiver, DirectHandle_Name, DirectHandle_NativeContext, DirectHandle_Object,
    DirectHandle_Script, DirectHandle_SharedFunctionInfo, DirectHandle_StackTraceInfo, DirectHandle_String_,
    DirectHandle_Symbol, DirectHandle_e0a8, HandleScope, Handle_AllocationSite, Handle_JSMessageObject,
    Handle_JSObject, Handle_Name, Handle_Object, Handle_Script, Handle_SharedFunctionInfo, Handle_String_,
    direct_handle_JSAny, direct_handle_JSGlobalProxy, direct_handle_Object, handle_FixedArray,
    indirect_handle_Object_Isolate_ptr,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle_JSAny, MaybeDirectHandle_JSArray, MaybeDirectHandle_JSObject, MaybeDirectHandle_Object,
    MaybeDirectHandle_String_, MaybeHandle_JSObject, MaybeHandle_Object, MaybeHandle_String_, indirect_handle_String_,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::{FactoryBase_Factory, number_cache_mode};
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::call_site_info::{CallSiteInfo, SerializeCallSiteInfo_IncrementalStringBuilder_ptr};
use crate::src::objects::casting::{
    Cast_ErrorStackData_Object_Handle, Cast_FixedArray_Object_DirectHandle, Cast_FixedArray_Object_Tagged,
    Cast_Foreign_Object_Tagged, Cast_JSAny_Object_DirectHandle, Cast_JSAny_Object_Tagged,
    Cast_JSGlobalObject_JSObject_Tagged, Cast_JSMessageObject_673a, Cast_JSObject_Object_DirectHandle,
    Cast_JSReceiver_6bbe, Cast_JSReceiver_Object_DirectHandle, Cast_Object_Object_DirectHandle,
    Cast_Script_Object_Handle, Cast_String__Object_DirectHandle, TryCast_JSReceiver_Object_DirectHandle,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::debug_objects::ErrorStackData;
use crate::src::objects::elements_kind::TERMINAL_FAST_ELEMENTS_KIND;
use crate::src::objects::fixed_array::{
    ArrayList, TaggedArrayBase_ArrayList_Object_HeapObject, TaggedArrayBase_FixedArray_Object,
};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{
    IsErrorStackData, IsFixedArray, IsJSError, IsJSError_Tagged_HeapObject, IsJSFunction,
    IsJSGlobalObject_Tagged_HeapObject, IsJSObject, IsJSReceiver, IsScript, IsString,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSGlobalObject, JSMessageObject, JSObject, JSReceiver};
use crate::src::objects::lookup::LookupIterator;
use crate::src::objects::map::IsPrimitive;
use crate::src::objects::object_predicates::IsNumber;
use crate::src::objects::objects::{IsAccessCheckNeeded_Tagged_HeapObject, Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball_predicates::{
    IsFalse, IsNull, IsNullOrUndefined, IsTheHole, IsTrue, IsUndefined, IsUndefined_Tagged_HeapObject,
};
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::property_details::DONT_ENUM;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::parsing::parse_info::{
    ParseInfo, ReusableUnoptimizedCompileState, UnoptimizedCompileFlags, UnoptimizedCompileState,
};
use crate::src::parsing::parsing::ParseAny;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::strings::string_builder::IncrementalStringBuilder;
use crate::src::utils::utils::PrintF;

impl MessageLocation {
    pub unsafe fn ctor_Handle_Script_i32_i32(this: *mut Self, script: Handle_Script, start_pos: i32, end_pos: i32) {
        (*this).script_ = script;
        (*this).start_pos_ = start_pos;
        (*this).end_pos_ = end_pos;
        (*this).bytecode_offset_ = -1;
        (*this).shared_ = Handle_SharedFunctionInfo::new();
    }

    pub unsafe fn ctor_Handle_Script_i32_i32_Handle_SharedFunctionInfo(
        this: *mut Self,
        script: Handle_Script,
        start_pos: i32,
        end_pos: i32,
        shared: Handle_SharedFunctionInfo,
    ) {
        (*this).script_ = script;
        (*this).start_pos_ = start_pos;
        (*this).end_pos_ = end_pos;
        (*this).bytecode_offset_ = -1;
        (*this).shared_ = shared;
    }

    pub unsafe fn ctor_Handle_Script_Handle_SharedFunctionInfo_i32(
        this: *mut Self,
        script: Handle_Script,
        shared: Handle_SharedFunctionInfo,
        bytecode_offset: i32,
    ) {
        (*this).script_ = script;
        (*this).start_pos_ = -1;
        (*this).end_pos_ = -1;
        (*this).bytecode_offset_ = bytecode_offset;
        (*this).shared_ = shared;
    }

    pub unsafe fn ctor(this: *mut Self) {
        (*this).script_ = Handle_Script::new();
        (*this).start_pos_ = -1;
        (*this).end_pos_ = -1;
        (*this).bytecode_offset_ = -1;
        (*this).shared_ = Handle_SharedFunctionInfo::new();
    }
}

impl MessageHandler {
    // If no message listeners have been registered this one is called
    // by default.
    pub unsafe fn DefaultMessageReport(
        isolate: *mut Isolate,
        loc: *const MessageLocation,
        message_obj: DirectHandle_Object,
    ) {
        let mut str_ = Self::GetLocalizedMessage(isolate, message_obj);
        let _str = rt::guard(&raw mut str_);
        if loc.is_null() {
            PrintF(c"%s\n".as_ptr(), rt::va!(str_.get()));
        } else {
            let _scope = rt::scoped(HandleScope::new(isolate));
            let data = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                Script::name(MessageLocation::script(loc).op_arrow().op_arrow()),
                isolate,
            );
            let mut data_str = unique_ptr_i8_array::new_default_delete_i8_array_0();
            let _data_str = rt::guard(&raw mut data_str);
            if IsString(data.op_deref()) {
                unique_ptr_i8_array::op_assign_unique_ptr_i8_array_ref(
                    &raw mut data_str,
                    &mut rt::scoped(String_::ToCString(
                        Cast_String__Object_DirectHandle(data, SourceLocation::CurrentIfDebug())
                            .op_arrow()
                            .op_arrow()
                            .op_arrow(),
                        std::ptr::null_mut::<usize>(),
                    ))
                    .0,
                );
            }
            PrintF(
                c"%s:%i: %s\n".as_ptr(),
                rt::va!(
                    if data_str.to_bool() { data_str.get() as *const i8 } else { c"<unknown>".as_ptr() },
                    MessageLocation::start_pos(loc),
                    str_.get()
                ),
            );
        }
    }

    pub unsafe fn MakeMessageObject(
        isolate: *mut Isolate,
        message: MessageTemplate,
        location: *const MessageLocation,
        argument: DirectHandle_Object,
        stack_trace: DirectHandle_StackTraceInfo,
    ) -> Handle_JSMessageObject {
        let mut start: i32 = -1;
        let mut end: i32 = -1;
        let mut bytecode_offset: i32 = -1;
        let mut script_handle = DirectHandle_Script::new_Script(Factory::empty_script(Isolate::factory(isolate)));
        let mut shared_info = DirectHandle_SharedFunctionInfo::new();
        if !location.is_null() && !(*v8_flags.p()).correctness_fuzzer_suppressions.to_bool() {
            start = MessageLocation::start_pos(location);
            end = MessageLocation::end_pos(location);
            script_handle = DirectHandle_Script::new_Script(MessageLocation::script(location));
            bytecode_offset = MessageLocation::bytecode_offset(location);
            shared_info = DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(MessageLocation::shared(location));
        }
        Factory::NewJSMessageObject(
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

    pub unsafe fn ReportMessage(
        isolate: *mut Isolate,
        loc: *const MessageLocation,
        message: DirectHandle_JSMessageObject,
    ) {
        let api_message_obj = Utils::MessageToLocal(DirectHandle_Object::new_JSMessageObject(message));
        if Message::ErrorLevel(Local_Message::op_arrow(&raw const api_message_obj))
            != crate::include::v8_isolate::Isolate::kMessageError as i32
        {
            Self::ReportMessageNoExceptions(
                isolate,
                loc,
                DirectHandle_Object::new_JSMessageObject(message),
                Local_Value::new(),
            );
            return;
        }
        // We pass the exception object into the message handler callback though.
        let mut exception = DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(Isolate::factory(
            isolate,
        )
            as *mut FactoryBase_Factory));
        if Isolate::has_exception(isolate) {
            exception = direct_handle_Object(Isolate::exception(isolate), isolate);
        }
        let _exception_scope = rt::scoped(Isolate_ExceptionScope::new(isolate));
        Isolate::clear_pending_message(isolate);
        // Turn the exception on the message into a string if it is an object.
        if IsJSObject(JSMessageObject::argument(message.op_arrow().op_arrow().op_arrow())) {
            let _scope = rt::scoped(HandleScope::new(isolate));
            let argument = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                JSMessageObject::argument(message.op_arrow().op_arrow().op_arrow()),
                isolate,
            );
            let mut maybe_stringified = MaybeDirectHandle_Object::new();
            let mut stringified = DirectHandle_Object::new();
            // Make sure we don't leak uncaught internally generated Error objects.
            if IsJSError(argument.op_deref()) {
                maybe_stringified = MaybeDirectHandle_Object::new_String__DirectHandle_String_(
                    Object::NoSideEffectsToString(isolate, argument),
                );
            } else {
                let mut catcher = rt::room!(TryCatch);
                TryCatch::ctor(&raw mut catcher, isolate as *mut crate::include::v8_isolate::Isolate);
                let _catcher = rt::guard(&raw mut catcher);
                TryCatch::SetVerbose(&raw mut catcher, false);
                TryCatch::SetCaptureMessage(&raw mut catcher, false);
                maybe_stringified = MaybeDirectHandle_Object::new_String__MaybeDirectHandle_String_(
                    Object::ToString_Object_DirectHandle(isolate, argument),
                );
            }
            if !maybe_stringified.ToHandle_Object(&raw mut stringified) {
                Isolate::clear_pending_message(isolate);
                stringified = DirectHandle_Object::new_InternalizedString(FactoryBase_Factory::exception_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                ));
            }
            JSMessageObject::set_argument(
                message.op_arrow().op_arrow().op_arrow(),
                stringified.op_deref(),
                UPDATE_WRITE_BARRIER,
            );
        }
        let api_exception_obj = Utils::ToLocal_DirectHandle_Object(exception);
        Self::ReportMessageNoExceptions(
            isolate,
            loc,
            DirectHandle_Object::new_JSMessageObject(message),
            api_exception_obj,
        );
    }

    pub unsafe fn ReportMessageNoExceptions(
        isolate: *mut Isolate,
        loc: *const MessageLocation,
        message: DirectHandle_Object,
        api_exception_obj: Local_Value,
    ) {
        let api_message_obj = Utils::MessageToLocal(message);
        let error_level = Message::ErrorLevel(Local_Message::op_arrow(&raw const api_message_obj));
        let global_listeners =
            DirectHandle_ArrayList::new_ArrayList(Factory::message_listeners(Isolate::factory(isolate)));
        let global_length = *SafeHeapObjectSize::base_value_a903e(&mut ArrayList::ulength(
            global_listeners.op_arrow().op_arrow().op_arrow(),
        ));
        if global_length == 0 {
            Self::DefaultMessageReport(isolate, loc, message);
        } else {
            for i in 0..global_length {
                let _scope = rt::scoped(HandleScope::new(isolate));
                if IsUndefined(TaggedArrayBase_ArrayList_Object_HeapObject::get(
                    global_listeners.op_arrow().op_arrow().op_arrow()
                        as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                    i,
                )) {
                    continue;
                }
                let listener = Cast_FixedArray_Object_Tagged(
                    TaggedArrayBase_ArrayList_Object_HeapObject::get(
                        global_listeners.op_arrow().op_arrow().op_arrow()
                            as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                );
                let callback_obj = Cast_Foreign_Object_Tagged(
                    TaggedArrayBase_FixedArray_Object::get(
                        listener.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        0,
                    ),
                    SourceLocation::CurrentIfDebug(),
                );
                let message_levels = Smi::ToInt(TaggedArrayBase_FixedArray_Object::get(
                    listener.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    2,
                ));
                if (message_levels & error_level) == 0 {
                    continue;
                }
                let callback = ToCData_fn_85(isolate, Tagged_Object::new_TaggedImpl_1_usize(callback_obj.base.base));
                let callback_data = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                    TaggedArrayBase_FixedArray_Object::get(
                        listener.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        1,
                    ),
                    isolate,
                );
                {
                    // Do not allow exceptions to propagate.
                    let mut try_catch = rt::room!(TryCatch);
                    TryCatch::ctor(&raw mut try_catch, isolate as *mut crate::include::v8_isolate::Isolate);
                    let _try_catch = rt::guard(&raw mut try_catch);
                    rt::known(callback)(
                        rt::same_bytes(api_message_obj),
                        rt::same_bytes::<Local_Value, usize>(if IsUndefined(callback_data.op_deref()) {
                            api_exception_obj
                        } else {
                            Utils::ToLocal_DirectHandle_Object(callback_data)
                        }),
                    );
                }
            }
        }
    }

    pub unsafe fn GetMessage(isolate: *mut Isolate, data: DirectHandle_Object) -> DirectHandle_String_ {
        let message = Cast_JSMessageObject_673a(data, SourceLocation::CurrentIfDebug());
        let arg = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            JSMessageObject::argument(message.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        {
            let mut t_1 = rt::room!([DirectHandle_Object; 1]);
            MessageFormatter::Format(
                isolate,
                JSMessageObject::type_(message.op_arrow().op_arrow().op_arrow()),
                if IsTheHole(arg.op_deref()) {
                    Vector_const_DirectHandle_Object::new()
                } else {
                    t_1 = [arg];
                    VectorOf_DirectHandle_Object(initializer_list_DirectHandle_Object {
                        __begin_: &raw const t_1 as *const DirectHandle_Object,
                        __size_: 1,
                    })
                },
            )
        }
    }

    pub unsafe fn GetLocalizedMessage(isolate: *mut Isolate, data: DirectHandle_Object) -> unique_ptr_i8_array {
        let _scope = rt::scoped(HandleScope::new(isolate));
        String_::ToCString(
            Self::GetMessage(isolate, data).op_arrow().op_arrow().op_arrow(),
            std::ptr::null_mut::<usize>(),
        )
    }
}

// Convert the raw frames as written by Isolate::CaptureSimpleStackTrace into
// a JSArray of JSCallSite objects.
pub unsafe fn GetStackFrames(
    isolate: *mut Isolate,
    raw_data_for_call_site_infos: DirectHandle_FixedArray,
) -> MaybeDirectHandle_JSArray {
    let frame_count: u32 = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
        &raw const (*raw_data_for_call_site_infos.op_arrow().op_arrow().op_arrow()).base.base,
    )) / CallSiteInfo::kCount;
    let constructor = DirectHandle_JSFunction::new_JSFunction(Isolate::callsite_function(isolate));
    let sites = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        frame_count,
        allocation_type::kYoung,
        AllocationHint::new(),
    ));
    for i in 0..frame_count {
        let frame = CallSiteInfo::ConstructFromRawData(isolate, raw_data_for_call_site_infos, i as i32);
        let mut site = DirectHandle_JSObject::new();
        if !JSObject::New(
            constructor,
            DirectHandle_JSReceiver::new_JSFunction_DirectHandle_JSFunction(constructor),
            DirectHandle_AllocationSite::new_AllocationSite(Handle_AllocationSite::null()),
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        )
        .To_JSObject_DirectHandle_JSObject_ptr(&raw mut site)
        {
            return MaybeDirectHandle_JSArray::new_NullMaybeType(kNullMaybe);
        }
        if JSObject::SetOwnPropertyIgnoreAttributes(
            site,
            DirectHandle_Name::new_Symbol(FactoryBase_Factory::call_site_info_symbol(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
            DirectHandle_Object::new_CallSiteInfo(frame),
            DONT_ENUM,
        )
        .IsEmpty()
        {
            return MaybeDirectHandle_JSArray::new_NullMaybeType(kNullMaybe);
        }
        TaggedArrayBase_FixedArray_Object::set(
            sites.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            i,
            Tagged_Object::new_TaggedImpl_1_usize(site.op_deref().base.base),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
    }
    MaybeDirectHandle_JSArray::new_JSArray(Factory::NewJSArrayWithElements(
        Isolate::factory(isolate),
        DirectHandle_FixedArrayBase::new_FixedArray_DirectHandle_FixedArray(sites),
        TERMINAL_FAST_ELEMENTS_KIND,
        allocation_type::kYoung,
    ))
}

pub unsafe fn AppendErrorString(
    isolate: *mut Isolate,
    error: DirectHandle_Object,
    builder: *mut IncrementalStringBuilder,
) -> MaybeDirectHandle_Object {
    let mut try_catch = rt::room!(TryCatch);
    TryCatch::ctor(&raw mut try_catch, isolate as *mut crate::include::v8_isolate::Isolate);
    let _try_catch = rt::guard(&raw mut try_catch);
    TryCatch::SetVerbose(&raw mut try_catch, false);
    TryCatch::SetCaptureMessage(&raw mut try_catch, false);
    let mut err_str = MaybeDirectHandle_String_::new_String__MaybeHandle_String_(ErrorUtils::ToString(
        isolate,
        Cast_Object_Object_DirectHandle(error, SourceLocation::CurrentIfDebug()),
        error_utils_to_string_message_source::kPreferOriginalMessage,
    ));
    if err_str.is_null() {
        if Isolate::is_execution_terminating(isolate) {
            return MaybeDirectHandle_Object::new();
        }
        let exception = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(Isolate::exception(isolate), isolate);
        TryCatch::Reset(&raw mut try_catch);
        err_str = MaybeDirectHandle_String_::new_String__MaybeHandle_String_(ErrorUtils::ToString(
            isolate,
            exception,
            error_utils_to_string_message_source::kPreferOriginalMessage,
        ));
        if err_str.is_null() {
            if Isolate::is_execution_terminating(isolate) {
                return MaybeDirectHandle_Object::new();
            }
            IncrementalStringBuilder::AppendCStringLiteral_8(builder, c"<error>".as_ptr() as *const [i8; 8]);
        } else {
            // Formatted thrown exception successfully, append it.
            IncrementalStringBuilder::AppendCStringLiteral_9(builder, c"<error: ".as_ptr() as *const [i8; 9]);
            IncrementalStringBuilder::AppendString_DirectHandle_String_(builder, err_str.ToHandleChecked());
            IncrementalStringBuilder::AppendCharacter(builder, b'>');
        }
    } else {
        IncrementalStringBuilder::AppendString_DirectHandle_String_(builder, err_str.ToHandleChecked());
    }
    MaybeDirectHandle_Object::new_Object_DirectHandle_Object(error)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrepareStackTraceScope {
    pub isolate_: *mut Isolate,
}

impl rt::Destroy for PrepareStackTraceScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut PrepareStackTraceScope) { PrepareStackTraceScope::dtor(this) }
}

impl PrepareStackTraceScope {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let this = Self { isolate_: isolate };
        Isolate::set_formatting_stack_trace(this.isolate_, true);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Isolate::set_formatting_stack_trace((*this).isolate_, false); }
}

impl ErrorUtils {
    // static
    pub unsafe fn FormatStackTrace(
        isolate: *mut Isolate,
        error: DirectHandle_JSObject,
        raw_stack: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSAny {
        if (*v8_flags.p()).correctness_fuzzer_suppressions.to_bool() {
            return MaybeDirectHandle_JSAny::new_InternalizedString(FactoryBase_Factory::empty_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            ));
        }
        let raw_data_for_call_site_infos =
            Cast_FixedArray_Object_DirectHandle(raw_stack, SourceLocation::CurrentIfDebug());
        let in_recursion = Isolate::formatting_stack_trace(isolate);
        let has_overflowed: bool = StackLimitCheck::new(isolate).HasOverflowed();
        let mut error_context = DirectHandle_NativeContext::new();
        if !in_recursion
            && !has_overflowed
            && JSReceiver::GetCreationContext_Isolate_ptr(
                error.op_arrow().op_arrow().op_arrow() as *const JSReceiver,
                isolate,
            )
            .ToHandle_NativeContext(&raw mut error_context)
        {
            if Isolate::HasPrepareStackTraceCallback(isolate) {
                let _scope = rt::scoped(PrepareStackTraceScope::new(isolate));
                let mut sites = DirectHandle_JSArray::new();
                if !GetStackFrames(isolate, raw_data_for_call_site_infos).To_JSArray(&raw mut sites) {
                    return MaybeDirectHandle_JSAny::new_NullMaybeType(kNullMaybe);
                }
                let mut result = DirectHandle_Object::new();
                if !Isolate::RunPrepareStackTraceCallback(isolate, error_context, error, sites)
                    .To_Object(&raw mut result)
                {
                    return MaybeDirectHandle_JSAny::new_NullMaybeType(kNullMaybe);
                }
                return MaybeDirectHandle_JSAny::new_JSAny_DirectHandle_JSAny(Cast_JSAny_Object_DirectHandle(
                    result,
                    SourceLocation::CurrentIfDebug(),
                ));
            } else {
                let global_error = DirectHandle_JSFunction::new_Tagged_JSFunction(
                    Context::error_function(error_context.op_arrow().op_arrow().op_arrow() as *const Context),
                    isolate,
                );
                let mut prepare_stack_trace = DirectHandle_Object::new();
                if !JSReceiver::GetProperty(
                    isolate,
                    DirectHandle_JSReceiver::new_JSFunction_DirectHandle_JSFunction(global_error),
                    c"prepareStackTrace".as_ptr(),
                )
                .To_Object_DirectHandle_Object_ptr(&raw mut prepare_stack_trace)
                {
                    return MaybeDirectHandle_JSAny::new_NullMaybeType(kNullMaybe);
                }
                if IsJSFunction(prepare_stack_trace.op_deref()) {
                    let _scope_2 = rt::scoped(PrepareStackTraceScope::new(isolate));
                    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kErrorPrepareStackTrace);
                    let mut sites = DirectHandle_JSArray::new();
                    if !GetStackFrames(isolate, raw_data_for_call_site_infos).To_JSArray(&raw mut sites) {
                        return MaybeDirectHandle_JSAny::new_NullMaybeType(kNullMaybe);
                    }
                    let mut args = array_DirectHandle_Object_2::new();
                    if IsJSGlobalObject_Tagged_HeapObject(error.op_deref().base) {
                        // Pass global proxy instead of global object.
                        *array_DirectHandle_Object_2::op_index(&raw mut args, 0) =
                            DirectHandle_Object::new_JSGlobalProxy_DirectHandle_JSGlobalProxy(
                                direct_handle_JSGlobalProxy(
                                    JSGlobalObject::global_proxy(
                                        Cast_JSGlobalObject_JSObject_Tagged(
                                            error.op_deref(),
                                            SourceLocation::CurrentIfDebug(),
                                        )
                                        .op_arrow(),
                                    ),
                                    isolate,
                                ),
                            );
                    } else {
                        *array_DirectHandle_Object_2::op_index(&raw mut args, 0) =
                            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(error);
                    }
                    *array_DirectHandle_Object_2::op_index(&raw mut args, 1) =
                        DirectHandle_Object::new_JSArray_DirectHandle_JSArray(sites);
                    let mut result = DirectHandle_Object::new();
                    if !Execution::Call(
                        isolate,
                        prepare_stack_trace,
                        DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(global_error),
                        VectorOf_array_DirectHandle_Object_2_ref(&raw mut args)
                            .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
                    )
                    .To_Object_DirectHandle_Object_ptr(&raw mut result)
                    {
                        return MaybeDirectHandle_JSAny::new_NullMaybeType(kNullMaybe);
                    }
                    return MaybeDirectHandle_JSAny::new_JSAny_DirectHandle_JSAny(Cast_JSAny_Object_DirectHandle(
                        result,
                        SourceLocation::CurrentIfDebug(),
                    ));
                }
            }
        }
        // Otherwise, run our internal formatting logic.
        let mut builder = rt::room!(IncrementalStringBuilder);
        IncrementalStringBuilder::ctor(&raw mut builder, isolate);
        if AppendErrorString(isolate, DirectHandle_Object::new_JSObject_DirectHandle_JSObject(error), &raw mut builder)
            .IsEmpty()
        {
            return MaybeDirectHandle_JSAny::new_NullMaybeType(kNullMaybe);
        }
        let elems_len: u32 = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*raw_data_for_call_site_infos.op_arrow().op_arrow().op_arrow()).base.base,
        )) / CallSiteInfo::kCount;
        for i in 0..elems_len {
            IncrementalStringBuilder::AppendCStringLiteral_9(&raw mut builder, c"\n    at ".as_ptr() as *const [i8; 9]);
            let frame = CallSiteInfo::ConstructFromRawData(isolate, raw_data_for_call_site_infos, i as i32);
            // TODO(marja): Avoid CallSiteInfo creation since we serialize it right
            // away.
            let mut try_catch = rt::room!(TryCatch);
            TryCatch::ctor(&raw mut try_catch, isolate as *mut crate::include::v8_isolate::Isolate);
            let _try_catch = rt::guard(&raw mut try_catch);
            SerializeCallSiteInfo_IncrementalStringBuilder_ptr(isolate, frame, &raw mut builder);
            if Isolate::has_exception(isolate) {
                let exception =
                    DirectHandle_Object::new_Tagged_Object_Isolate_ptr(Isolate::exception(isolate), isolate);
                TryCatch::Reset(&raw mut try_catch);
                let exception_string = MaybeDirectHandle_String_::new_String__MaybeHandle_String_(Self::ToString(
                    isolate,
                    exception,
                    error_utils_to_string_message_source::kCurrentMessageProperty,
                ));
                if exception_string.is_null() {
                    IncrementalStringBuilder::AppendCStringLiteral_8(
                        &raw mut builder,
                        c"<error>".as_ptr() as *const [i8; 8],
                    );
                } else {
                    // Formatted thrown exception successfully, append it.
                    IncrementalStringBuilder::AppendCStringLiteral_9(
                        &raw mut builder,
                        c"<error: ".as_ptr() as *const [i8; 9],
                    );
                    IncrementalStringBuilder::AppendString_DirectHandle_String_(
                        &raw mut builder,
                        exception_string.ToHandleChecked(),
                    );
                    IncrementalStringBuilder::AppendCStringLiteral_8(
                        &raw mut builder,
                        c"<error>".as_ptr() as *const [i8; 8],
                    );
                }
            }
        }
        MaybeDirectHandle_JSAny::new_String_(IncrementalStringBuilder::Finish(&raw mut builder, kThrowOnError))
    }
}

impl MessageFormatter {
    pub unsafe fn Format(
        isolate: *mut Isolate,
        index: MessageTemplate,
        args: Vector_const_DirectHandle_Object,
    ) -> DirectHandle_String_ {
        let mut arg_strings: [DirectHandle_String_; 3] = {
            let mut v_1 = rt::room!([DirectHandle_String_; 3]);
            rt::construct_array(&raw mut v_1 as *mut DirectHandle_String_, 3usize, |e_2| {
                *e_2 = DirectHandle_String_::new()
            });
            v_1
        };
        for i in 0..args.size() {
            *(&raw mut arg_strings as *mut DirectHandle_String_).add(i) =
                Object::NoSideEffectsToString(isolate, *args.op_index(i));
        }
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, isolate as *mut crate::include::v8_isolate::Isolate);
        let _try_catch = rt::guard(&raw mut try_catch);
        TryCatch::SetVerbose(&raw mut try_catch, false);
        TryCatch::SetCaptureMessage(&raw mut try_catch, false);
        let maybe_result_string = Self::TryFormat(
            isolate,
            index,
            VectorOf_DirectHandle_String_(&raw mut arg_strings as *mut DirectHandle_String_, args.size())
                .to_Vector_const_DirectHandle_String__DirectHandle_String_(),
        );
        let mut result_string = Handle_String_::new();
        if !maybe_result_string.ToHandle_String_(&raw mut result_string) {
            return DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::InternalizeString(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                string_view { __data_: c"<error>".as_ptr(), __size_: 7 },
            ));
        }
        // A string that has been obtained from JS code in this way is
        // likely to be a complicated ConsString of some sort.  We flatten it
        // here to improve the efficiency of converting it to a C string and
        // other operations that are likely to take place (see GetLocalizedMessage
        // for example).
        DirectHandle_String_::new_String_(String_::Flatten_String__Handle(
            isolate,
            result_string,
            allocation_type::kYoung,
        ))
    }

    pub unsafe fn TemplateString(index: MessageTemplate) -> *const i8 {
        match index {
            message_template::kNone => return rt::EMPTY.as_ptr(),
            message_template::kConflictingPrivateName => return c"Operation is ambiguous because there are more than one private name'%' on the object".as_ptr(),
            message_template::kCyclicProto => return c"Cyclic __proto__ value".as_ptr(),
            message_template::kDebugger => return c"Debugger: %".as_ptr(),
            message_template::kDebuggerLoading => return c"Error loading debugger".as_ptr(),
            message_template::kDefaultOptionsMissing => return c"Internal % error. Default options are missing.".as_ptr(),
            message_template::kDeletePrivateField => return c"Private fields can not be deleted".as_ptr(),
            message_template::kPlaceholderOnly => return c"%".as_ptr(),
            message_template::kUncaughtException => return c"Uncaught %".as_ptr(),
            message_template::kUnsupported => return c"Not supported".as_ptr(),
            message_template::kWrongServiceType => return c"Internal error, wrong service type: %".as_ptr(),
            message_template::kWrongValueType => return c"Internal error. Wrong value type.".as_ptr(),
            message_template::kIcuError => return c"Internal error. Icu error.".as_ptr(),
            message_template::kTargetNonFunction => return c"% was called on %, which is % and not a function".as_ptr(),
            message_template::kArgumentsDisallowedInInitializerAndStaticBlock => return c"'arguments' is not allowed in class field initializer or static initialization block".as_ptr(),
            message_template::kArgumentIsNonObject => return c"% argument must be an object".as_ptr(),
            message_template::kArgumentIsNonString => return c"% argument must be a string".as_ptr(),
            message_template::kArrayBufferDetachKeyDoesntMatch => return c"Provided key doesn't match [[ArrayBufferDetachKey]]".as_ptr(),
            message_template::kArrayBufferTooShort => return c"Derived ArrayBuffer constructor created a buffer which was too small".as_ptr(),
            message_template::kArrayBufferSpeciesThis => return c"ArrayBuffer subclass returned this from species constructor".as_ptr(),
            message_template::kAwaitNotInAsyncContext => return c"await is only valid in async functions and the top level bodies of modules".as_ptr(),
            message_template::kAwaitNotInDebugEvaluate => return c"await can not be used when evaluating code while paused in the debugger".as_ptr(),
            message_template::kAtomicsOperationNotAllowed => return c"% cannot be called in this context".as_ptr(),
            message_template::kBadRoundingType => return c"RoundingType is not fractionDigits".as_ptr(),
            message_template::kBadSortComparisonFunction => return c"The comparison function must be either a function or undefined: %".as_ptr(),
            message_template::kBigIntFromNumber => return c"The number % cannot be converted to a BigInt because it is not an integer".as_ptr(),
            message_template::kBigIntFromObject => return c"Cannot convert % to a BigInt".as_ptr(),
            message_template::kBigIntMixedTypes => return c"Cannot mix BigInt and other types, use explicit conversions".as_ptr(),
            message_template::kBigIntSerializeJSON => return c"Do not know how to serialize a BigInt".as_ptr(),
            message_template::kBigIntShr => return c"BigInts have no unsigned right shift, use >> instead".as_ptr(),
            message_template::kBigIntToNumber => return c"Cannot convert a BigInt value to a number".as_ptr(),
            message_template::kCalledNonCallable => return c"% is not a function".as_ptr(),
            message_template::kCalledOnNonObject => return c"% called on non-object".as_ptr(),
            message_template::kCalledOnNullOrUndefined => return c"% called on null or undefined".as_ptr(),
            message_template::kCallShadowRealmEvaluateThrew => return c"ShadowRealm evaluate threw (%)".as_ptr(),
            message_template::kCallSiteExpectsFunction => return c"CallSite expects wasm object as first or function as second argument, got <%, %>".as_ptr(),
            message_template::kCallSiteMethod => return c"CallSite method % expects CallSite as receiver".as_ptr(),
            message_template::kCallSiteMethodCrossedShadowRealmBoundary => return c"CallSite method % cannot access objects across ShadowRealm boundary".as_ptr(),
            message_template::kCallWrappedFunctionThrew => return c"WrappedFunction threw (%)".as_ptr(),
            message_template::kCannotBeShared => return c"% cannot be shared".as_ptr(),
            message_template::kCannotConvertToPrimitive => return c"Cannot convert object to primitive value".as_ptr(),
            message_template::kCannotPreventExt => return c"Cannot prevent extensions".as_ptr(),
            message_template::kCannotFreeze => return c"Cannot freeze".as_ptr(),
            message_template::kCannotFreezeArrayBufferView => return c"Cannot freeze array buffer views with elements".as_ptr(),
            message_template::kCannotSeal => return c"Cannot seal".as_ptr(),
            message_template::kCannotSealArrayBufferView => return c"Cannot seal array buffer views with elements".as_ptr(),
            message_template::kCannotWrap => return c"Cannot wrap target callable (%)".as_ptr(),
            message_template::kCircularStructure => return c"Converting circular structure to JSON%".as_ptr(),
            message_template::kConstructAbstractClass => return c"Abstract class % not directly constructable".as_ptr(),
            message_template::kConstAssign => return c"Assignment to constant variable.".as_ptr(),
            message_template::kConstructorClassField => return c"Classes may not have a field named 'constructor'".as_ptr(),
            message_template::kConstructorNonCallable => return c"Class constructor % cannot be invoked without 'new'".as_ptr(),
            message_template::kAnonymousConstructorNonCallable => return c"Class constructors cannot be invoked without 'new'".as_ptr(),
            message_template::kConstructorNotFunction => return c"Constructor % requires 'new'".as_ptr(),
            message_template::kConstructorNotReceiver => return c"The .constructor property is not an object".as_ptr(),
            message_template::kCurrencyCode => return c"Currency code is required with currency style.".as_ptr(),
            message_template::kCyclicModuleDependency => return c"Detected cycle while resolving name '%' in '%'".as_ptr(),
            message_template::kDataViewNotArrayBuffer => return c"First argument to DataView constructor must be an ArrayBuffer".as_ptr(),
            message_template::kDateType => return c"this is not a Date object.".as_ptr(),
            message_template::kDebuggerFrame => return c"Debugger: Invalid frame index.".as_ptr(),
            message_template::kDebuggerType => return c"Debugger: Parameters have wrong types.".as_ptr(),
            message_template::kDeclarationMissingInitializer => return c"Missing initializer in % declaration".as_ptr(),
            message_template::kDefineDisallowed => return c"Cannot define property %, object is not extensible".as_ptr(),
            message_template::kTypedArrayDetachedErrorOperation => return c"Cannot perform % on a detached ArrayBuffer".as_ptr(),
            message_template::kTypedArrayOOBErrorOperation => return c"Cannot perform % out-of-bounds of the ArrayBuffer".as_ptr(),
            message_template::kTypedArrayValidateErrorOperation => return c"Cannot perform % on a detached or out-of-bounds ArrayBuffer".as_ptr(),
            message_template::kTypedArrayValidateWriteErrorOperation => return if (*v8_flags.p()).js_immutable_arraybuffer.to_bool() { c"Cannot perform % on a detached or out-of-bounds or immutable ArrayBuffer".as_ptr() } else { c"Cannot perform % on a detached or out-of-bounds ArrayBuffer".as_ptr() },
            message_template::kTypedArrayImmutableBufferErrorOperation => return c"Cannot perform % on an immutable ArrayBuffer".as_ptr(),
            message_template::kDoNotUse => return c"Do not use %; %".as_ptr(),
            message_template::kDuplicateTemplateProperty => return c"Object template has duplicate property '%'".as_ptr(),
            message_template::kExtendsValueNotConstructor => return c"Class extends value % is not a constructor or null".as_ptr(),
            message_template::kFirstArgumentNotRegExp => return c"First argument to % must not be a regular expression".as_ptr(),
            message_template::kFunctionBind => return c"Bind must be called on a function".as_ptr(),
            message_template::kGeneratorRunning => return c"Generator is already running".as_ptr(),
            message_template::kIllegalInvocation => return c"Illegal invocation".as_ptr(),
            message_template::kImmutablePrototypeSet => return c"Immutable prototype object '%' cannot have their prototype set".as_ptr(),
            message_template::kImportAttributesDuplicateKey => return c"Import attribute has duplicate key '%'".as_ptr(),
            message_template::kImportCallNotNewExpression => return c"Cannot use new with import".as_ptr(),
            message_template::kImportOutsideModule => return c"Cannot use import statement outside a module".as_ptr(),
            message_template::kImportMetaOutsideModule => return c"Cannot use 'import.meta' outside a module".as_ptr(),
            message_template::kImportMissingSpecifier => return c"import() requires a specifier".as_ptr(),
            message_template::kImportShadowRealmRejected => return c"Cannot import in ShadowRealm (%)".as_ptr(),
            message_template::kIncompatibleMethodReceiver => return c"Method % called on incompatible receiver %".as_ptr(),
            message_template::kInstanceofNonobjectProto => return c"Function has non-object prototype '%' in instanceof check".as_ptr(),
            message_template::kInvalidArgument => return c"invalid_argument".as_ptr(),
            message_template::kInvalidArgumentForTemporal => return c"Invalid argument for Temporal %".as_ptr(),
            message_template::kInvalidOption => return c"invalid option %".as_ptr(),
            message_template::kInvalidInOperatorUse => return c"Cannot use 'in' operator to search for '%' in %".as_ptr(),
            message_template::kInvalidRawJsonValue => return c"Invalid value for JSON.rawJSON".as_ptr(),
            message_template::kInvalidRegExpExecResult => return c"RegExp exec method returned something other than an Object or null".as_ptr(),
            message_template::kInvalidUnit => return c"Invalid unit argument for %() '%'".as_ptr(),
            message_template::kIsNotNumber => return c"Type of '%' must be 'number', found '%'".as_ptr(),
            message_template::kIterableYieldedNonString => return c"Iterable yielded % which is not a string".as_ptr(),
            message_template::kIteratorReduceNoInitial => return c"Reduce of a done iterator with no initial value".as_ptr(),
            message_template::kIteratorResultNotAnObject => return c"Iterator result % is not an object".as_ptr(),
            message_template::kInvalidIteratorZipMode => return c"% mode must be 'shortest', 'longest', or 'strict'".as_ptr(),
            message_template::kIteratorZipStrictMismatch => return c"Iterators passed to % in 'strict' mode must have the same length".as_ptr(),
            message_template::kSpreadIteratorSymbolNonCallable => return c"Spread syntax requires ...iterable[Symbol.iterator] to be a function".as_ptr(),
            message_template::kFirstArgumentIteratorSymbolNonCallable => return c"% requires that the property of the first argument, items[Symbol.iterator], when exists, be a function".as_ptr(),
            message_template::kFirstArgumentAsyncIteratorSymbolNonCallable => return c"% requires that the property of the first argument, items[Symbol.asyncIterator], when exists, be a function".as_ptr(),
            message_template::kIteratorValueNotAnObject => return c"Iterator value % is not an entry object".as_ptr(),
            message_template::kKeysMethodInvalid => return c"Result of the keys method is not an object".as_ptr(),
            message_template::kLanguageID => return c"Language ID should be string or object.".as_ptr(),
            message_template::kLocaleNotEmpty => return c"First argument to Intl.Locale constructor can't be empty or missing".as_ptr(),
            message_template::kLocaleBadParameters => return c"Incorrect locale information provided".as_ptr(),
            message_template::kListFormatBadParameters => return c"Incorrect ListFormat information provided".as_ptr(),
            message_template::kMapperFunctionNonCallable => return c"flatMap mapper function is not callable".as_ptr(),
            message_template::kMethodInvokedOnWrongType => return c"Method invoked on an object that is not %.".as_ptr(),
            message_template::kNoAccess => return c"no access".as_ptr(),
            message_template::kNonCallableInInstanceOfCheck => return c"Right-hand side of 'instanceof' is not callable".as_ptr(),
            message_template::kNonCoercible => return c"Cannot destructure '%' as it is %.".as_ptr(),
            message_template::kNonCoercibleWithProperty => return c"Cannot destructure property '%' of '%' as it is %.".as_ptr(),
            message_template::kNonExtensibleProto => return c"% is not extensible".as_ptr(),
            message_template::kNonObjectAttributesOption => return c"The 'with' option must be an object".as_ptr(),
            message_template::kNonObjectInInstanceOfCheck => return c"Right-hand side of 'instanceof' is not an object".as_ptr(),
            message_template::kNonObjectPrivateNameAccess => return c"Cannot access private name % from %".as_ptr(),
            message_template::kNonObjectPropertyLoad => return c"Cannot read properties of %".as_ptr(),
            message_template::kNonObjectPropertyLoadWithProperty => return c"Cannot read properties of % (reading '%')".as_ptr(),
            message_template::kNonObjectPropertyStore => return c"Cannot set properties of %".as_ptr(),
            message_template::kNonObjectPropertyStoreWithProperty => return c"Cannot set properties of % (setting '%')".as_ptr(),
            message_template::kNonObjectImportArgument => return c"The second argument to import() must be an object".as_ptr(),
            message_template::kNonStringImportAttributeValue => return c"Import attribute value must be a string".as_ptr(),
            message_template::kNoSetterInCallback => return c"Cannot set property % of % which has only a getter".as_ptr(),
            message_template::kNotAnIterator => return c"% is not an iterator".as_ptr(),
            message_template::kNotReadyForSyncExec => return c"Deferred module is not ready for sync execution".as_ptr(),
            message_template::kPromiseNewTargetUndefined => return c"Promise constructor cannot be invoked without 'new'".as_ptr(),
            message_template::kNotConstructor => return c"% is not a constructor".as_ptr(),
            message_template::kNotDateObject => return c"this is not a Date object.".as_ptr(),
            message_template::kNotGeneric => return c"% requires that 'this' be a %".as_ptr(),
            message_template::kNotCallable => return c"% is not a function".as_ptr(),
            message_template::kNotCallableOrIterable => return c"% is not a function or its return value is not iterable".as_ptr(),
            message_template::kNotCallableOrAsyncIterable => return c"% is not a function or its return value is not async iterable".as_ptr(),
            message_template::kNotFiniteNumber => return c"Value need to be finite number for %()".as_ptr(),
            message_template::kNotIterable => return c"% is not iterable".as_ptr(),
            message_template::kNotIterableNoSymbolLoad => return c"% is not iterable (cannot read property %)".as_ptr(),
            message_template::kNotAsyncIterable => return c"% is not async iterable".as_ptr(),
            message_template::kNotPropertyName => return c"% is not a valid property name".as_ptr(),
            message_template::kNotTypedArray => return c"this is not a typed array.".as_ptr(),
            message_template::kNotSuperConstructor => return c"Super constructor % of % is not a constructor".as_ptr(),
            message_template::kNotSuperConstructorAnonymousClass => return c"Super constructor % of anonymous class is not a constructor".as_ptr(),
            message_template::kNotIntegerTypedArray => return c"% is not an integer typed array.".as_ptr(),
            message_template::kNotInt32OrBigInt64TypedArray => return c"% is not an int32 or BigInt64 typed array.".as_ptr(),
            message_template::kNotSharedTypedArray => return c"% is not a shared typed array.".as_ptr(),
            message_template::kObjectGetterExpectingFunction => return c"Object.prototype.__defineGetter__: Expecting function".as_ptr(),
            message_template::kObjectGetterCallable => return c"Getter must be a function: %".as_ptr(),
            message_template::kObjectNotExtensible => return c"Cannot add property %, object is not extensible".as_ptr(),
            message_template::kObjectSetterExpectingFunction => return c"Object.prototype.__defineSetter__: Expecting function".as_ptr(),
            message_template::kObjectSetterCallable => return c"Setter must be a function: %".as_ptr(),
            message_template::kOrdinaryFunctionCalledAsConstructor => return c"Function object that's not a constructor was created with new".as_ptr(),
            message_template::kPromiseCyclic => return c"Chaining cycle detected for promise %".as_ptr(),
            message_template::kPromiseExecutorAlreadyInvoked => return c"Promise executor has already been invoked with non-undefined arguments".as_ptr(),
            message_template::kPromiseNonCallable => return c"Promise resolve or reject function is not callable".as_ptr(),
            message_template::kPropertyDescObject => return c"Property description must be an object: %".as_ptr(),
            message_template::kPropertyNotFunction => return c"'%' returned for property '%' of object '%' is not a function".as_ptr(),
            message_template::kProtoObjectOrNull => return c"Object prototype may only be an Object or null: %".as_ptr(),
            message_template::kPrototypeParentNotAnObject => return c"Class extends value does not have valid prototype property %".as_ptr(),
            message_template::kProxyConstructNonObject => return c"'construct' on proxy: trap returned non-object ('%')".as_ptr(),
            message_template::kProxyDefinePropertyNonConfigurable => return c"'defineProperty' on proxy: trap returned truish for defining non-configurable property '%' which is either non-existent or configurable in the proxy target".as_ptr(),
            message_template::kProxyDefinePropertyNonConfigurableWritable => return c"'defineProperty' on proxy: trap returned truish for defining non-configurable property '%' which cannot be non-writable, unless there exists a corresponding non-configurable, non-writable own property of the target object.".as_ptr(),
            message_template::kProxyDefinePropertyNonExtensible => return c"'defineProperty' on proxy: trap returned truish for adding property '%'  to the non-extensible proxy target".as_ptr(),
            message_template::kProxyDefinePropertyIncompatible => return c"'defineProperty' on proxy: trap returned truish for adding property '%'  that is incompatible with the existing property in the proxy target".as_ptr(),
            message_template::kProxyDeletePropertyNonConfigurable => return c"'deleteProperty' on proxy: trap returned truish for property '%' which is non-configurable in the proxy target".as_ptr(),
            message_template::kProxyDeletePropertyNonExtensible => return c"'deleteProperty' on proxy: trap returned truish for property '%' but the proxy target is non-extensible".as_ptr(),
            message_template::kProxyGetNonConfigurableData => return c"'get' on proxy: property '%' is a read-only and non-configurable data property on the proxy target but the proxy did not return its actual value (expected '%' but got '%')".as_ptr(),
            message_template::kProxyGetNonConfigurableAccessor => return c"'get' on proxy: property '%' is a non-configurable accessor property on the proxy target and does not have a getter function, but the trap did not return 'undefined' (got '%')".as_ptr(),
            message_template::kProxyGetOwnPropertyDescriptorIncompatible => return c"'getOwnPropertyDescriptor' on proxy: trap returned descriptor for property '%' that is incompatible with the existing property in the proxy target".as_ptr(),
            message_template::kProxyGetOwnPropertyDescriptorInvalid => return c"'getOwnPropertyDescriptor' on proxy: trap returned neither object nor undefined for property '%'".as_ptr(),
            message_template::kProxyGetOwnPropertyDescriptorNonConfigurable => return c"'getOwnPropertyDescriptor' on proxy: trap reported non-configurability for property '%' which is either non-existent or configurable in the proxy target".as_ptr(),
            message_template::kProxyGetOwnPropertyDescriptorNonConfigurableWritable => return c"'getOwnPropertyDescriptor' on proxy: trap reported non-configurable and non-writable for property '%' which is non-configurable, writable in the proxy target".as_ptr(),
            message_template::kProxyGetOwnPropertyDescriptorNonExtensible => return c"'getOwnPropertyDescriptor' on proxy: trap returned undefined for property '%' which exists in the non-extensible proxy target".as_ptr(),
            message_template::kProxyGetOwnPropertyDescriptorUndefined => return c"'getOwnPropertyDescriptor' on proxy: trap returned undefined for property '%' which is non-configurable in the proxy target".as_ptr(),
            message_template::kProxyGetPrototypeOfInvalid => return c"'getPrototypeOf' on proxy: trap returned neither object nor null".as_ptr(),
            message_template::kProxyGetPrototypeOfNonExtensible => return c"'getPrototypeOf' on proxy: proxy target is non-extensible but the trap did not return its actual prototype".as_ptr(),
            message_template::kProxyHasNonConfigurable => return c"'has' on proxy: trap returned falsish for property '%' which exists in the proxy target as non-configurable".as_ptr(),
            message_template::kProxyHasNonExtensible => return c"'has' on proxy: trap returned falsish for property '%' but the proxy target is not extensible".as_ptr(),
            message_template::kProxyIsExtensibleInconsistent => return c"'isExtensible' on proxy: trap result does not reflect extensibility of proxy target (which is '%')".as_ptr(),
            message_template::kProxyNonObject => return c"Cannot create proxy with a non-object as target or handler".as_ptr(),
            message_template::kProxyOwnKeysMissing => return c"'ownKeys' on proxy: trap result did not include '%'".as_ptr(),
            message_template::kProxyOwnKeysNonExtensible => return c"'ownKeys' on proxy: trap returned extra keys but proxy target is non-extensible".as_ptr(),
            message_template::kProxyOwnKeysDuplicateEntries => return c"'ownKeys' on proxy: trap returned duplicate entries".as_ptr(),
            message_template::kProxyPreventExtensionsExtensible => return c"'preventExtensions' on proxy: trap returned truish but the proxy target is extensible".as_ptr(),
            message_template::kProxyPrivate => return c"Cannot pass private property name to proxy trap".as_ptr(),
            message_template::kProxyRevoked => return c"Cannot perform '%' on a proxy that has been revoked".as_ptr(),
            message_template::kProxySetFrozenData => return c"'set' on proxy: trap returned truish for property '%' which exists in the proxy target as a non-configurable and non-writable data property with a different value".as_ptr(),
            message_template::kProxySetFrozenAccessor => return c"'set' on proxy: trap returned truish for property '%' which exists in the proxy target as a non-configurable and non-writable accessor property without a setter".as_ptr(),
            message_template::kProxySetPrototypeOfNonExtensible => return c"'setPrototypeOf' on proxy: trap returned truish for setting a new prototype on the non-extensible proxy target".as_ptr(),
            message_template::kProxyTrapReturnedFalsish => return c"'%' on proxy: trap returned falsish".as_ptr(),
            message_template::kProxyTrapReturnedFalsishFor => return c"'%' on proxy: trap returned falsish for property '%'".as_ptr(),
            message_template::kRedefineDisallowed => return c"Cannot redefine property: %".as_ptr(),
            message_template::kRedefineExternalArray => return c"Cannot redefine a property of an object with external array elements".as_ptr(),
            message_template::kReduceNoInitial => return c"Reduce of empty array with no initial value".as_ptr(),
            message_template::kRegExpFlags => return c"Cannot supply flags when constructing one RegExp from another".as_ptr(),
            message_template::kRegExpNonObject => return c"% getter called on non-object %".as_ptr(),
            message_template::kRegExpNonRegExp => return c"% getter called on non-RegExp object".as_ptr(),
            message_template::kRegExpGlobalInvokedOnNonGlobal => return c"% called with a non-global RegExp argument".as_ptr(),
            message_template::kRelativeDateTimeFormatterBadParameters => return c"Incorrect RelativeDateTimeFormatter provided".as_ptr(),
            message_template::kResolverNotAFunction => return c"Promise resolver % is not a function".as_ptr(),
            message_template::kReturnMethodNotCallable => return c"The iterator's 'return' method is not callable".as_ptr(),
            message_template::kSizeIsNaN => return c"The .size property is NaN".as_ptr(),
            message_template::kShadowRealmErrorStackNonString => return c"Error stack is not a string in ShadowRealm (%)".as_ptr(),
            message_template::kShadowRealmErrorStackThrows => return c"Error stack getter threw in ShadowRealm (%)".as_ptr(),
            message_template::kSharedArrayBufferTooShort => return c"Derived SharedArrayBuffer constructor created a buffer which was too small".as_ptr(),
            message_template::kSharedArrayBufferSpeciesThis => return c"SharedArrayBuffer subclass returned this from species constructor".as_ptr(),
            message_template::kStaticPrototype => return c"Classes may not have a static property named 'prototype'".as_ptr(),
            message_template::kStrictCannotCreateProperty => return c"Cannot create property '%' on % '%'".as_ptr(),
            message_template::kStrictCannotDeleteProperty => return c"Cannot delete property '%' of %".as_ptr(),
            message_template::kStrictCannotSetProperty => return c"Cannot assign to property '%' of %".as_ptr(),
            message_template::kStrictPoisonPill => return c"'caller', 'callee', and 'arguments' properties may not be accessed on strict mode functions or the arguments objects for calls to them".as_ptr(),
            message_template::kStrictReadOnlyProperty => return c"Cannot assign to read only property '%' of % '%'".as_ptr(),
            message_template::kStringMatchAllNullOrUndefinedFlags => return c"The .flags property of the argument to String.prototype.matchAll cannot be null or undefined".as_ptr(),
            message_template::kSymbolIteratorInvalid => return c"Result of the Symbol.iterator method is not an object".as_ptr(),
            message_template::kSymbolAsyncIteratorInvalid => return c"Result of the Symbol.asyncIterator method is not an object".as_ptr(),
            message_template::kSymbolKeyFor => return c"% is not a symbol".as_ptr(),
            message_template::kSymbolToNumber => return c"Cannot convert a Symbol value to a number".as_ptr(),
            message_template::kSymbolToString => return c"Cannot convert a Symbol value to a string".as_ptr(),
            message_template::kTemporal => return c"Temporal error: %".as_ptr(),
            message_template::kTemporalWithArg => return c"Temporal error: % %.".as_ptr(),
            message_template::kThrowMethodMissing => return c"The iterator does not provide a 'throw' method.".as_ptr(),
            message_template::kTopLevelAwaitStalled => return c"Top-level await promise never resolved".as_ptr(),
            message_template::kUndefinedOrNullToObject => return c"Cannot convert undefined or null to object".as_ptr(),
            message_template::kAwaitUsingAssign => return c"Assignment to await using variable.".as_ptr(),
            message_template::kUsingAssign => return c"Assignment to using variable.".as_ptr(),
            message_template::kValueAndAccessor => return c"Invalid property descriptor. Cannot both specify accessors and a value or writable attribute, %".as_ptr(),
            message_template::kVarRedeclaration => return c"Identifier '%' has already been declared".as_ptr(),
            message_template::kVarNotAllowedInEvalScope => return c"Identifier '%' cannot be declared with 'var' in current evaluation scope, consider trying 'let' instead".as_ptr(),
            message_template::kWrongArgs => return c"%: Arguments list has wrong type".as_ptr(),
            message_template::kNotDefined => return c"% is not defined".as_ptr(),
            message_template::kSuperAlreadyCalled => return c"Super constructor may only be called once".as_ptr(),
            message_template::kAccessedUninitializedVariable => return c"Cannot access '%' before initialization".as_ptr(),
            message_template::kUnsupportedSuper => return c"Unsupported reference to 'super'".as_ptr(),
            message_template::kAccessedUnavailableVariable => return c"Cannot access '%' from debugger".as_ptr(),
            message_template::kDisposableStackIsDisposed => return c"Cannot call % on an already-disposed DisposableStack".as_ptr(),
            message_template::kNotAnAsyncDisposableStack => return c"Receiver is not an AsyncDisposableStack".as_ptr(),
            message_template::kBigIntDivZero => return c"Division by zero".as_ptr(),
            message_template::kBigIntTooBig => return c"Maximum BigInt size exceeded".as_ptr(),
            message_template::kCantSetOptionXWhenYIsUsed => return c"Can't set option % when % is used".as_ptr(),
            message_template::kDateRange => return c"Provided date is not in valid range.".as_ptr(),
            message_template::kExpectedLocation => return c"Expected letters optionally connected with underscores or hyphens for a location, got %".as_ptr(),
            message_template::kInvalidArrayBufferLength => return c"Invalid array buffer length".as_ptr(),
            message_template::kInvalidArrayBufferMaxLength => return c"Invalid array buffer max length".as_ptr(),
            message_template::kInvalidArrayBufferResizeLength => return c"%: Invalid length parameter".as_ptr(),
            message_template::kArrayBufferAllocationFailed => return c"Array buffer allocation failed".as_ptr(),
            message_template::kInvalid => return c"Invalid % : %".as_ptr(),
            message_template::kInvalidArrayLength => return c"Invalid array length".as_ptr(),
            message_template::kInvalidAtomicAccessIndex => return c"Invalid atomic access index: %".as_ptr(),
            message_template::kInvalidCalendar => return c"Invalid calendar specified: %".as_ptr(),
            message_template::kInvalidCodePoint => return c"Invalid code point %".as_ptr(),
            message_template::kInvalidCountValue => return c"Invalid count value: %".as_ptr(),
            message_template::kInvalidDataViewAccessorOffset => return c"Offset is outside the bounds of the DataView".as_ptr(),
            message_template::kInvalidDataViewLength => return c"Invalid DataView length %".as_ptr(),
            message_template::kInvalidOffset => return c"Start offset % is outside the bounds of the buffer".as_ptr(),
            message_template::kInvalidHint => return c"Invalid hint: %".as_ptr(),
            message_template::kInvalidIndex => return c"Invalid value %: not (convertible to) a safe integer".as_ptr(),
            message_template::kInvalidLanguageTag => return c"Invalid language tag: %".as_ptr(),
            message_template::kInvalidWeakMapKey => return c"Invalid value used as weak map key".as_ptr(),
            message_template::kInvalidWeakSetValue => return c"Invalid value used in weak set".as_ptr(),
            message_template::kInvalidShadowRealmEvaluateSourceText => return c"Invalid value used as source text".as_ptr(),
            message_template::kInvalidStringLength => return c"Invalid string length".as_ptr(),
            message_template::kInvalidTimeValue => return c"Invalid time value".as_ptr(),
            message_template::kInvalidTimeZone => return c"Invalid time zone specified: %".as_ptr(),
            message_template::kInvalidTypedArrayAlignment => return c"% of % should be a multiple of %".as_ptr(),
            message_template::kInvalidTypedArrayIndex => return c"Invalid typed array index".as_ptr(),
            message_template::kInvalidTypedArrayLength => return c"Invalid typed array length: %".as_ptr(),
            message_template::kLetInLexicalBinding => return c"let is disallowed as a lexically bound name".as_ptr(),
            message_template::kLocaleMatcher => return c"Illegal value for localeMatcher:%".as_ptr(),
            message_template::kMaximumFractionDigitsNotEqualMinimumFractionDigits => return c"maximumFractionDigits not equal to minimumFractionDigits".as_ptr(),
            message_template::kNormalizationForm => return c"The normalization form should be one of %.".as_ptr(),
            message_template::kOutOfMemory => return c"%: Out of memory".as_ptr(),
            message_template::kZeroDigitNumericSeparator => return c"Numeric separator can not be used after leading 0.".as_ptr(),
            message_template::kNumberFormatRange => return c"% argument must be between 0 and 100".as_ptr(),
            message_template::kTrailingNumericSeparator => return c"Numeric separators are not allowed at the end of numeric literals".as_ptr(),
            message_template::kContinuousNumericSeparator => return c"Only one underscore is allowed as numeric separator".as_ptr(),
            message_template::kPropertyValueOutOfRange => return c"% value is out of range.".as_ptr(),
            message_template::kStackOverflow => return c"Maximum call stack size exceeded".as_ptr(),
            message_template::kToPrecisionFormatRange => return c"toPrecision() argument must be between 1 and 100".as_ptr(),
            message_template::kToRadixFormatRange => return c"toString() radix argument must be between 2 and 36".as_ptr(),
            message_template::kTypedArraySetOffsetOutOfBounds => return c"offset is out of bounds".as_ptr(),
            message_template::kTypedArraySetSourceTooLarge => return c"Source is too large".as_ptr(),
            message_template::kTypedArrayTooLargeToSort => return c"Custom comparefn not supported for huge TypedArrays".as_ptr(),
            message_template::kIterableTooLargeToSum => return c"Math.sumPrecise not supported for huge iterables".as_ptr(),
            message_template::kValueOutOfRange => return c"Value % out of range for % options property %".as_ptr(),
            message_template::kCollectionGrowFailed => return c"% maximum size exceeded".as_ptr(),
            message_template::kMustBePositive => return c"% must be positive".as_ptr(),
            message_template::kArgumentIsNotUndefinedOrInteger => return c"% argument must be undefined or an integer".as_ptr(),
            message_template::kAmbiguousExport => return c"The requested module '%' contains conflicting star exports for name '%'".as_ptr(),
            message_template::kBadGetterArity => return c"Getter must not have any formal parameters.".as_ptr(),
            message_template::kBadSetterArity => return c"Setter must have exactly one formal parameter.".as_ptr(),
            message_template::kBase64ExtraBits => return c"The base64 input terminates with non-zero padding bits.".as_ptr(),
            message_template::kBase64InputRemainder => return c"The base64 input terminates with a single character, excluding padding (=).".as_ptr(),
            message_template::kBigIntInvalidString => return c"Invalid BigInt string".as_ptr(),
            message_template::kConstructorIsAccessor => return c"Class constructor may not be an accessor".as_ptr(),
            message_template::kConstructorIsGenerator => return c"Class constructor may not be a generator".as_ptr(),
            message_template::kConstructorIsAsync => return c"Class constructor may not be an async method".as_ptr(),
            message_template::kConstructorIsPrivate => return c"Class constructor may not be a private method".as_ptr(),
            message_template::kDerivedConstructorReturnedNonObject => return c"Derived constructors may only return object or undefined".as_ptr(),
            message_template::kDuplicateConstructor => return c"A class may only have one constructor".as_ptr(),
            message_template::kDuplicateExport => return c"Duplicate export of '%'".as_ptr(),
            message_template::kDuplicateProto => return c"Duplicate __proto__ fields are not allowed in object literals".as_ptr(),
            message_template::kForInOfLoopInitializer => return c"% loop variable declaration may not have an initializer.".as_ptr(),
            message_template::kForOfLet => return c"The left-hand side of a for-of loop may not start with 'let'.".as_ptr(),
            message_template::kForOfAsync => return c"The left-hand side of a for-of loop may not be 'async'.".as_ptr(),
            message_template::kForInOfLoopMultiBindings => return c"Invalid left-hand side in % loop: Must have a single binding.".as_ptr(),
            message_template::kGeneratorInSingleStatementContext => return c"Generators can only be declared at the top level or inside a block.".as_ptr(),
            message_template::kAsyncFunctionInSingleStatementContext => return c"Async functions can only be declared at the top level or inside a block.".as_ptr(),
            message_template::kIllegalBreak => return c"Illegal break statement".as_ptr(),
            message_template::kModuleExportNameWithoutFromClause => return c"String literal module export names must be followed by a 'from' clause".as_ptr(),
            message_template::kNoIterationStatement => return c"Illegal continue statement: no surrounding iteration statement".as_ptr(),
            message_template::kIllegalContinue => return c"Illegal continue statement: '%' does not denote an iteration statement".as_ptr(),
            message_template::kIllegalLanguageModeDirective => return c"Illegal '%' directive in function with non-simple parameter list".as_ptr(),
            message_template::kIllegalReturn => return c"Illegal return statement".as_ptr(),
            message_template::kIntrinsicWithSpread => return c"Intrinsic calls do not support spread arguments".as_ptr(),
            message_template::kInvalidBase64Character => return c"Found a character that cannot be part of a valid base64 string.".as_ptr(),
            message_template::kInvalidRestBindingPattern => return c"`...` must be followed by an identifier in declaration contexts".as_ptr(),
            message_template::kInvalidPropertyBindingPattern => return c"Illegal property in declaration context".as_ptr(),
            message_template::kInvalidRestAssignmentPattern => return c"`...` must be followed by an assignable reference in assignment contexts".as_ptr(),
            message_template::kInvalidEscapedReservedWord => return c"Keyword must not contain escaped characters".as_ptr(),
            message_template::kInvalidEscapedMetaProperty => return c"'%' must not contain escaped characters".as_ptr(),
            message_template::kInvalidLhsInAssignment => return c"Invalid left-hand side in assignment".as_ptr(),
            message_template::kInvalidCoverInitializedName => return c"Invalid shorthand property initializer".as_ptr(),
            message_template::kInvalidDestructuringTarget => return c"Invalid destructuring assignment target".as_ptr(),
            message_template::kInvalidLhsInFor => return c"Invalid left-hand side in for-loop".as_ptr(),
            message_template::kInvalidLhsInPostfixOp => return c"Invalid left-hand side expression in postfix operation".as_ptr(),
            message_template::kInvalidLhsInPrefixOp => return c"Invalid left-hand side expression in prefix operation".as_ptr(),
            message_template::kInvalidHexString => return c"Input string must contain hex characters in even length".as_ptr(),
            message_template::kInvalidModuleExportName => return c"Invalid module export name: contains unpaired surrogate".as_ptr(),
            message_template::kInvalidRegExpFlags => return c"Invalid flags supplied to RegExp constructor '%'".as_ptr(),
            message_template::kInvalidOrUnexpectedToken => return c"Invalid or unexpected token".as_ptr(),
            message_template::kInvalidPrivateBrandInstance => return c"Receiver must be an instance of class %".as_ptr(),
            message_template::kInvalidPrivateBrandStatic => return c"Receiver must be class %".as_ptr(),
            message_template::kInvalidPrivateBrandReinitialization => return c"Cannot initialize private methods of class % twice on the same object".as_ptr(),
            message_template::kInvalidPrivateFieldReinitialization => return c"Cannot initialize % twice on the same object".as_ptr(),
            message_template::kInvalidPrivateFieldResolution => return c"Private field '%' must be declared in an enclosing class".as_ptr(),
            message_template::kInvalidPrivateMemberRead => return c"Cannot read private member % from an object whose class did not declare it".as_ptr(),
            message_template::kInvalidPrivateMemberWrite => return c"Cannot write private member % to an object whose class did not declare it".as_ptr(),
            message_template::kInvalidPrivateMethodWrite => return c"Private method '%' is not writable".as_ptr(),
            message_template::kInvalidPrivateGetterAccess => return c"'%' was defined without a getter".as_ptr(),
            message_template::kInvalidPrivateSetterAccess => return c"'%' was defined without a setter".as_ptr(),
            message_template::kInvalidSizeValue => return c"'%' is an invalid size".as_ptr(),
            message_template::kInvalidUnusedPrivateStaticMethodAccessedByDebugger => return c"Unused static private method '%' cannot be accessed at debug time".as_ptr(),
            message_template::kInvalidUsingInForInLoop => return c"Invalid 'using' in for-in loop".as_ptr(),
            message_template::kJsonParseUnexpectedEOS => return c"Unexpected end of JSON input".as_ptr(),
            message_template::kJsonParseUnexpectedTokenNumber => return c"Unexpected number in JSON at position % (line % column %)".as_ptr(),
            message_template::kJsonParseUnexpectedTokenString => return c"Unexpected string in JSON at position % (line % column %)".as_ptr(),
            message_template::kJsonParseUnterminatedString => return c"Unterminated string in JSON at position % (line % column %)".as_ptr(),
            message_template::kJsonParseExpectedPropNameOrRBrace => return c"Expected property name or '}' in JSON at position % (line % column %)".as_ptr(),
            message_template::kJsonParseExpectedCommaOrRBrack => return c"Expected ',' or ']' after array element in JSON at position % (line % column %)".as_ptr(),
            message_template::kJsonParseExpectedCommaOrRBrace => return c"Expected ',' or '}' after property value in JSON at position % (line % column %)".as_ptr(),
            message_template::kJsonParseExpectedDoubleQuotedPropertyName => return c"Expected double-quoted property name in JSON at position % (line % column %)".as_ptr(),
            message_template::kJsonParseExponentPartMissingNumber => return c"Exponent part is missing a number in JSON at position % (line % column %)".as_ptr(),
            message_template::kJsonParseExpectedColonAfterPropertyName => return c"Expected ':' after property name in JSON at position % (line % column %)".as_ptr(),
            message_template::kJsonParseUnterminatedFractionalNumber => return c"Unterminated fractional number in JSON at position % (line % column %)".as_ptr(),
            message_template::kJsonParseUnexpectedNonWhiteSpaceCharacter => return c"Unexpected non-whitespace character after JSON at position % (line % column %)".as_ptr(),
            message_template::kJsonParseBadEscapedCharacter => return c"Bad escaped character in JSON at position % (line % column %)".as_ptr(),
            message_template::kJsonParseBadControlCharacter => return c"Bad control character in string literal in JSON at position % (line % column %)".as_ptr(),
            message_template::kJsonParseBadUnicodeEscape => return c"Bad Unicode escape in JSON at position % (line % column %)".as_ptr(),
            message_template::kJsonParseNoNumberAfterMinusSign => return c"No number after minus sign in JSON at position % (line % column %)".as_ptr(),
            message_template::kJsonParseShortString => return c"\"%\" is not valid JSON".as_ptr(),
            message_template::kJsonParseUnexpectedTokenShortString => return c"Unexpected token '%', \"%\" is not valid JSON".as_ptr(),
            message_template::kJsonParseUnexpectedTokenSurroundStringWithContext => return c"Unexpected token '%', ...\"%\"... is not valid JSON".as_ptr(),
            message_template::kJsonParseUnexpectedTokenEndStringWithContext => return c"Unexpected token '%', ...\"%\" is not valid JSON".as_ptr(),
            message_template::kJsonParseUnexpectedTokenStartStringWithContext => return c"Unexpected token '%', \"%\"... is not valid JSON".as_ptr(),
            message_template::kLabelRedeclaration => return c"Label '%' has already been declared".as_ptr(),
            message_template::kLabelledFunctionDeclaration => return c"Labelled function declaration not allowed as the body of a control flow structure".as_ptr(),
            message_template::kMalformedArrowFunParamList => return c"Malformed arrow function parameter list".as_ptr(),
            message_template::kMalformedRegExp => return c"Invalid regular expression: /%/%: %".as_ptr(),
            message_template::kMalformedRegExpFlags => return c"Invalid regular expression flags".as_ptr(),
            message_template::kModuleExportUndefined => return c"Export '%' is not defined in module".as_ptr(),
            message_template::kMissingFunctionName => return c"Function statements require a function name".as_ptr(),
            message_template::kMismatchedCalendars => return c"Mismatched calendars.".as_ptr(),
            message_template::kHtmlCommentInModule => return c"HTML comments are not allowed in modules".as_ptr(),
            message_template::kMultipleDefaultsInSwitch => return c"More than one default clause in switch statement".as_ptr(),
            message_template::kNewlineAfterThrow => return c"Illegal newline after throw".as_ptr(),
            message_template::kNoCatchOrFinally => return c"Missing catch or finally after try".as_ptr(),
            message_template::kParamAfterRest => return c"Rest parameter must be last formal parameter".as_ptr(),
            message_template::kFlattenPastSafeLength => return c"Flattening % elements on an array-like of length % is disallowed, as the total surpasses 2**53-1".as_ptr(),
            message_template::kPushPastSafeLength => return c"Pushing % elements on an array-like of length % is disallowed, as the total surpasses 2**53-1".as_ptr(),
            message_template::kElementAfterRest => return c"Rest element must be last element".as_ptr(),
            message_template::kBadSetterRestParameter => return c"Setter function argument must not be a rest parameter".as_ptr(),
            message_template::kParamDupe => return c"Duplicate parameter name not allowed in this context".as_ptr(),
            message_template::kArgStringTerminatesParametersEarly => return c"Arg string terminates parameters early".as_ptr(),
            message_template::kUnexpectedEndOfArgString => return c"Unexpected end of arg string".as_ptr(),
            message_template::kRestDefaultInitializer => return c"Rest parameter may not have a default initializer".as_ptr(),
            message_template::kRuntimeWrongNumArgs => return c"Runtime function given wrong number of arguments".as_ptr(),
            message_template::kSuperNotCalled => return c"Must call super constructor in derived class before accessing 'this' or returning from derived constructor".as_ptr(),
            message_template::kSingleFunctionLiteral => return c"Single function literal required".as_ptr(),
            message_template::kSloppyFunction => return c"In non-strict mode code, functions can only be declared at top level, inside a block, or as the body of an if statement.".as_ptr(),
            message_template::kSpeciesNotConstructor => return c"object.constructor[Symbol.species] is not a constructor".as_ptr(),
            message_template::kStrictDelete => return c"Delete of an unqualified identifier in strict mode.".as_ptr(),
            message_template::kStrictEvalArguments => return c"Unexpected eval or arguments in strict mode".as_ptr(),
            message_template::kStrictFunction => return c"In strict mode code, functions can only be declared at top level or inside a block.".as_ptr(),
            message_template::kStrictOctalLiteral => return c"Octal literals are not allowed in strict mode.".as_ptr(),
            message_template::kStrictDecimalWithLeadingZero => return c"Decimals with leading zeros are not allowed in strict mode.".as_ptr(),
            message_template::kStrictOctalEscape => return c"Octal escape sequences are not allowed in strict mode.".as_ptr(),
            message_template::kStrict8Or9Escape => return c"\\8 and \\9 are not allowed in strict mode.".as_ptr(),
            message_template::kStrictWith => return c"Strict mode code may not include a with statement".as_ptr(),
            message_template::kTemplateOctalLiteral => return c"Octal escape sequences are not allowed in template strings.".as_ptr(),
            message_template::kTemplate8Or9Escape => return c"\\8 and \\9 are not allowed in template strings.".as_ptr(),
            message_template::kThisFormalParameter => return c"'this' is not a valid formal parameter name".as_ptr(),
            message_template::kAwaitBindingIdentifier => return c"'await' is not a valid identifier name in an async function".as_ptr(),
            message_template::kAwaitExpressionFormalParameter => return c"Illegal await-expression in formal parameters of async function".as_ptr(),
            message_template::kTooManyArguments => return c"Too many arguments in function call (only 65525 allowed)".as_ptr(),
            message_template::kTooManyParameters => return c"Too many parameters in function definition (only 65534 allowed)".as_ptr(),
            message_template::kTooManyProperties => return c"Too many properties to enumerate".as_ptr(),
            message_template::kTooManySpreads => return c"Literal containing too many nested spreads (up to 65534 allowed)".as_ptr(),
            message_template::kTooManyVariables => return c"Too many variables declared (only 4194303 allowed)".as_ptr(),
            message_template::kTooManyEvals => return c"Too many eval calls in script".as_ptr(),
            message_template::kTooManyElementsInPromiseCombinator => return c"Too many elements passed to Promise.%".as_ptr(),
            message_template::kTypedArrayTooShort => return c"Derived TypedArray constructor created an array which was too small".as_ptr(),
            message_template::kUnexpectedEOS => return c"Unexpected end of input".as_ptr(),
            message_template::kUnexpectedPrivateField => return c"Unexpected private field".as_ptr(),
            message_template::kUnexpectedReserved => return c"Unexpected reserved word".as_ptr(),
            message_template::kUnexpectedStrictReserved => return c"Unexpected strict mode reserved word".as_ptr(),
            message_template::kUnexpectedSuper => return c"'super' keyword unexpected here".as_ptr(),
            message_template::kUnexpectedNewTarget => return c"new.target expression is not allowed here".as_ptr(),
            message_template::kUnexpectedTemplateString => return c"Unexpected template string".as_ptr(),
            message_template::kUnexpectedToken => return c"Unexpected token '%'".as_ptr(),
            message_template::kUnexpectedTokenUnaryExponentiation => return c"Unary operator used immediately before exponentiation expression. Parenthesis must be used to disambiguate operator precedence".as_ptr(),
            message_template::kUnexpectedTokenIdentifier => return c"Unexpected identifier '%'".as_ptr(),
            message_template::kUnexpectedTokenNumber => return c"Unexpected number".as_ptr(),
            message_template::kUnexpectedTokenString => return c"Unexpected string".as_ptr(),
            message_template::kUnexpectedTokenRegExp => return c"Unexpected regular expression".as_ptr(),
            message_template::kUnexpectedLexicalDeclaration => return c"Lexical declaration cannot appear in a single-statement context".as_ptr(),
            message_template::kUnknownLabel => return c"Undefined label '%'".as_ptr(),
            message_template::kUnresolvableExport => return c"The requested module '%' does not provide an export named '%'".as_ptr(),
            message_template::kUnterminatedArgList => return c"missing ) after argument list".as_ptr(),
            message_template::kUnterminatedRegExp => return c"Invalid regular expression: missing /".as_ptr(),
            message_template::kUnterminatedTemplate => return c"Unterminated template literal".as_ptr(),
            message_template::kUnterminatedTemplateExpr => return c"Missing } in template expression".as_ptr(),
            message_template::kFoundNonCallableHasInstance => return c"Found non-callable @@hasInstance".as_ptr(),
            message_template::kInvalidHexEscapeSequence => return c"Invalid hexadecimal escape sequence".as_ptr(),
            message_template::kInvalidUnicodeEscapeSequence => return c"Invalid Unicode escape sequence".as_ptr(),
            message_template::kUndefinedUnicodeCodePoint => return c"Undefined Unicode code-point".as_ptr(),
            message_template::kYieldInParameter => return c"Yield expression not allowed in formal parameter".as_ptr(),
            message_template::kCodeGenFromStrings => return c"%".as_ptr(),
            message_template::kNoSideEffectDebugEvaluate => return c"Possible side-effect in debug-evaluate".as_ptr(),
            message_template::kURIMalformed => return c"URI malformed".as_ptr(),
            message_template::kWasmTrapUnreachable => return c"unreachable".as_ptr(),
            message_template::kWasmTrapMemOutOfBounds => return c"memory access out of bounds".as_ptr(),
            message_template::kWasmTrapUnalignedAccess => return c"operation does not support unaligned accesses".as_ptr(),
            message_template::kWasmTrapDivByZero => return c"divide by zero".as_ptr(),
            message_template::kWasmTrapDivUnrepresentable => return c"divide result unrepresentable".as_ptr(),
            message_template::kWasmTrapRemByZero => return c"remainder by zero".as_ptr(),
            message_template::kWasmTrapFloatUnrepresentable => return c"float unrepresentable in integer range".as_ptr(),
            message_template::kWasmTrapTableOutOfBounds => return c"table index is out of bounds".as_ptr(),
            message_template::kWasmTrapNullFunc => return c"null function".as_ptr(),
            message_template::kWasmTrapFuncSigMismatch => return c"function signature mismatch".as_ptr(),
            message_template::kWasmTrapMultiReturnLengthMismatch => return c"multi-return length mismatch".as_ptr(),
            message_template::kWasmTrapJSTypeError => return c"type incompatibility when transforming from/to JS".as_ptr(),
            message_template::kWasmTrapDataSegmentOutOfBounds => return c"data segment out of bounds".as_ptr(),
            message_template::kWasmTrapElementSegmentOutOfBounds => return c"element segment out of bounds".as_ptr(),
            message_template::kWasmTrapRethrowNull => return c"rethrowing null value".as_ptr(),
            message_template::kWasmTrapNullDereference => return c"dereferencing a null pointer".as_ptr(),
            message_template::kWasmTrapIllegalCast => return c"illegal cast".as_ptr(),
            message_template::kWasmTrapArrayOutOfBounds => return c"array element access out of bounds".as_ptr(),
            message_template::kWasmTrapArrayTooLarge => return c"requested new array is too large".as_ptr(),
            message_template::kWasmTrapStringInvalidUtf8 => return c"invalid UTF-8 string".as_ptr(),
            message_template::kWasmTrapStringInvalidWtf8 => return c"invalid WTF-8 string".as_ptr(),
            message_template::kWasmTrapStringOffsetOutOfBounds => return c"string offset out of bounds".as_ptr(),
            message_template::kWasmTrapResume => return c"WasmFX: resuming an invalid continuation".as_ptr(),
            message_template::kWasmTrapSuspend => return c"WasmFX: unhandled suspend".as_ptr(),
            message_template::kWasmTrapSwitch => return c"WasmFX: switching from central stack".as_ptr(),
            message_template::kWasmSuspendError => return c"trying to suspend without WebAssembly.promising".as_ptr(),
            message_template::kWasmFXSuspendError => return c"WasmFX: unhandled suspend".as_ptr(),
            message_template::kWasmTrapStringIsolatedSurrogate => return c"Failed to encode string as UTF-8: contains unpaired surrogate".as_ptr(),
            message_template::kWasmSuspendJSFrames => return c"trying to suspend JS frames".as_ptr(),
            message_template::kWasmExceptionError => return c"wasm exception".as_ptr(),
            message_template::kWasmObjectsAreOpaque => return c"WebAssembly objects are opaque".as_ptr(),
            message_template::kDataCloneError => return c"% could not be cloned.".as_ptr(),
            message_template::kDataCloneErrorOutOfMemory => return c"Data cannot be cloned, out of memory.".as_ptr(),
            message_template::kDataCloneErrorDetachedArrayBuffer => return c"An ArrayBuffer is detached and could not be cloned.".as_ptr(),
            message_template::kDataCloneErrorNonDetachableArrayBuffer => return c"ArrayBuffer is not detachable and could not be cloned.".as_ptr(),
            message_template::kDataCloneErrorSharedArrayBufferTransferred => return c"A SharedArrayBuffer could not be cloned. SharedArrayBuffer must not be transferred.".as_ptr(),
            message_template::kDataCloneDeserializationError => return c"Unable to deserialize cloned data.".as_ptr(),
            message_template::kDataCloneDeserializationVersionError => return c"Unable to deserialize cloned data due to invalid or unsupported version.".as_ptr(),
            message_template::kTraceEventCategoryError => return c"Trace event category must be a string.".as_ptr(),
            message_template::kTraceEventNameError => return c"Trace event name must be a string.".as_ptr(),
            message_template::kTraceEventNameLengthError => return c"Trace event name must not be an empty string.".as_ptr(),
            message_template::kTraceEventPhaseError => return c"Trace event phase must be a number.".as_ptr(),
            message_template::kTraceEventIDError => return c"Trace event id must be a number.".as_ptr(),
            message_template::kInvalidWeakRefsUnregisterToken => return c"Invalid unregisterToken ('%')".as_ptr(),
            message_template::kWeakRefsCleanupMustBeCallable => return c"FinalizationRegistry: cleanup must be callable".as_ptr(),
            message_template::kInvalidWeakRefsRegisterTarget => return c"FinalizationRegistry.prototype.register: invalid target".as_ptr(),
            message_template::kWeakRefsRegisterTargetAndHoldingsMustNotBeSame => return c"FinalizationRegistry.prototype.register: target and holdings must not be same".as_ptr(),
            message_template::kInvalidWeakRefsWeakRefConstructorTarget => return c"WeakRef: invalid target".as_ptr(),
            message_template::kOptionalChainingNoNew => return c"Invalid optional chain from new expression".as_ptr(),
            message_template::kOptionalChainingNoSuper => return c"Invalid optional chain from super property".as_ptr(),
            message_template::kOptionalChainingNoTemplate => return c"Invalid tagged template on optional chain".as_ptr(),
            message_template::kAllPromisesRejected => return c"All promises were rejected".as_ptr(),
            message_template::kCannotDeepFreezeObject => return c"Cannot DeepFreeze object of type %".as_ptr(),
            message_template::kCannotDeepFreezeValue => return c"Cannot DeepFreeze non-const value %".as_ptr(),
            message_template::kSuppressedErrorDuringDisposal => return c"An error was suppressed during disposal".as_ptr(),
            message_template::kExpectAnObjectWithUsing => return c"An object is expected with `using` declarations".as_ptr(),
            message_template::kDefineDisallowedPrivateMethod => return c"Cannot add private methods of class %, object is not extensible".as_ptr(),
            message_template::kMessageCount => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn TryFormat(
        isolate: *mut Isolate,
        index: MessageTemplate,
        args: Vector_const_DirectHandle_String_,
    ) -> MaybeHandle_String_ {
        let template_string = Self::TemplateString(index);
        let mut builder = rt::room!(IncrementalStringBuilder);
        IncrementalStringBuilder::ctor(&raw mut builder, isolate);
        let mut remaining_args = args;
        let mut c = template_string;
        while *c != 0 {
            if *c as u8 == b'%' {
                // %% results in verbatim %.
                if *c.add(1) as u8 == b'%' {
                    c = c.add(1);
                    IncrementalStringBuilder::AppendCharacter(&raw mut builder, b'%');
                } else if remaining_args.empty() {
                    V8_Fatal(
                        c"Missing argument to template (got %zu): %s".as_ptr(),
                        rt::va!(args.size(), template_string),
                    );
                } else {
                    let arg = *remaining_args.op_index(0);
                    Vector_const_DirectHandle_String_::op_add_assign(&raw mut remaining_args, 1);
                    IncrementalStringBuilder::AppendString_DirectHandle_String_(&raw mut builder, arg);
                }
            } else {
                IncrementalStringBuilder::AppendCharacter(&raw mut builder, *c as u8);
            }
            c = c.add(1);
        }
        if !remaining_args.empty() {
            V8_Fatal(
                c"Too many arguments to template (expected %zu, got %zu): %s".as_ptr(),
                rt::va!(args.size().wrapping_sub(remaining_args.size()), args.size(), template_string),
            );
        }
        indirect_handle_String_(IncrementalStringBuilder::Finish(&raw mut builder, kThrowOnError), isolate)
    }
}

impl ErrorUtils {
    pub unsafe fn Construct(
        isolate: *mut Isolate,
        target: DirectHandle_JSFunction,
        new_target: DirectHandle_Object,
        message: DirectHandle_Object,
        options: DirectHandle_Object,
    ) -> MaybeDirectHandle_JSObject {
        let mut mode: FrameSkipMode = SKIP_FIRST;
        let mut caller = DirectHandle_Object::new();
        // When we're passed a JSFunction as new target, we can skip frames until that
        // specific function is seen instead of unconditionally skipping the first
        // frame.
        if IsJSFunction(new_target.op_deref()) {
            mode = SKIP_UNTIL_SEEN;
            caller = new_target;
        }
        MaybeDirectHandle_JSObject::new_JSObject_MaybeHandle_JSObject(Self::Construct_FrameSkipMode(
            isolate,
            target,
            new_target,
            message,
            options,
            mode,
            caller,
            error_utils_stack_trace_collection::kEnabled,
        ))
    }

    pub unsafe fn Construct_FrameSkipMode(
        isolate: *mut Isolate,
        target: DirectHandle_JSFunction,
        new_target: DirectHandle_Object,
        mut message: DirectHandle_Object,
        options: DirectHandle_Object,
        mode: FrameSkipMode,
        caller: DirectHandle_Object,
        stack_trace_collection: ErrorUtils_StackTraceCollection,
    ) -> MaybeHandle_JSObject {
        if (*v8_flags.p()).correctness_fuzzer_suppressions.to_bool() {
            // Abort range errors in correctness fuzzing, as their causes differ
            // across correctness-fuzzing scenarios.
            if target.is_identical_to_JSFunction(Isolate::range_error_function(isolate)) {
                FatalNoSecurityImpact(c"Aborting on range error".as_ptr(), rt::va!());
            }
            // Ignore error messages in correctness fuzzing, because the spec leaves
            // room for undefined behavior.
            message = DirectHandle_Object::new_String_(Factory::InternalizeUtf8String(
                Isolate::factory(isolate),
                string_view {
                    __data_: c"Message suppressed for fuzzers (--correctness-fuzzer-suppressions)".as_ptr(),
                    __size_: 66,
                },
            ));
        }
        // 1. If NewTarget is undefined, let newTarget be the active function object,
        // else let newTarget be NewTarget.
        let new_target_recv: DirectHandle_JSReceiver = if IsJSReceiver(new_target.op_deref()) {
            Cast_JSReceiver_Object_DirectHandle(new_target, SourceLocation::CurrentIfDebug())
        } else {
            Cast_JSReceiver_6bbe(target, SourceLocation::CurrentIfDebug())
        };
        // 2. Let O be ? OrdinaryCreateFromConstructor(newTarget, "%ErrorPrototype%",
        //    « [[ErrorData]] »).
        let mut err = Handle_JSObject::new();
        if !JSObject::New(
            target,
            new_target_recv,
            DirectHandle_AllocationSite::new(),
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        )
        .To_JSObject(&raw mut err)
        {
            return MaybeHandle_JSObject::new_NullMaybeType(kNullMaybe);
        }
        // 3. If message is not undefined, then
        //  a. Let msg be ? ToString(message).
        //  b. Let msgDesc be the PropertyDescriptor{[[Value]]: msg, [[Writable]]:
        //     true, [[Enumerable]]: false, [[Configurable]]: true}.
        //  c. Perform ! DefinePropertyOrThrow(O, "message", msgDesc).
        // 4. Return O.
        if !IsUndefined(message.op_deref()) {
            let mut msg_string = DirectHandle_String_::new();
            if !Object::ToString_Object_DirectHandle(isolate, message).To_String_(&raw mut msg_string) {
                return MaybeHandle_JSObject::new_NullMaybeType(kNullMaybe);
            }
            if JSObject::SetOwnPropertyIgnoreAttributes(
                DirectHandle_JSObject::new_JSObject(err),
                DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::message_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                )),
                DirectHandle_Object::new_String__DirectHandle_String_(msg_string),
                DONT_ENUM,
            )
            .IsEmpty()
            {
                return MaybeHandle_JSObject::new_NullMaybeType(kNullMaybe);
            }
            if (*v8_flags.p()).use_original_message_for_stack_trace.to_bool() {
                if JSObject::SetOwnPropertyIgnoreAttributes(
                    DirectHandle_JSObject::new_JSObject(err),
                    DirectHandle_Name::new_Symbol(FactoryBase_Factory::error_message_symbol(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory
                    )),
                    DirectHandle_Object::new_String__DirectHandle_String_(msg_string),
                    DONT_ENUM,
                )
                .IsEmpty()
                {
                    return MaybeHandle_JSObject::new_NullMaybeType(kNullMaybe);
                }
            }
        }
        if !IsUndefined(options.op_deref()) {
            // If Type(options) is Object and ? HasProperty(options, "cause") then
            //   a. Let cause be ? Get(options, "cause").
            //   b. Perform ! CreateNonEnumerableDataPropertyOrThrow(O, "cause", cause).
            let cause_string = DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::cause_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            ));
            if IsJSReceiver(options.op_deref()) {
                let js_options = Cast_JSReceiver_Object_DirectHandle(options, SourceLocation::CurrentIfDebug());
                let has_cause = JSReceiver::HasProperty_Isolate_ptr(isolate, js_options, cause_string);
                if has_cause.IsNothing() {
                    return MaybeHandle_JSObject::new();
                }
                if Maybe_bool::ToChecked(&raw const has_cause) {
                    let mut cause = DirectHandle_Object::new();
                    if !JSReceiver::GetProperty_DirectHandle_Name(isolate, js_options, cause_string)
                        .To_Object_DirectHandle_Object_ptr(&raw mut cause)
                    {
                        return MaybeHandle_JSObject::new_NullMaybeType(kNullMaybe);
                    }
                    if JSObject::SetOwnPropertyIgnoreAttributes(
                        DirectHandle_JSObject::new_JSObject(err),
                        cause_string,
                        cause,
                        DONT_ENUM,
                    )
                    .IsEmpty()
                    {
                        return MaybeHandle_JSObject::new_NullMaybeType(kNullMaybe);
                    }
                }
            }
        }
        match stack_trace_collection {
            error_utils_stack_trace_collection::kEnabled => {
                if Isolate::CaptureAndSetErrorStack(
                    isolate,
                    DirectHandle_JSObject::new_JSObject(err),
                    mode,
                    indirect_handle_Object_Isolate_ptr(caller, isolate),
                )
                .IsEmpty()
                {
                    return MaybeHandle_JSObject::new_NullMaybeType(kNullMaybe);
                }
            }
            error_utils_stack_trace_collection::kDisabled => {}
            _ => {}
        }
        MaybeHandle_JSObject::new_JSObject(err)
    }
}

pub unsafe fn GetStringPropertyOrDefault(
    isolate: *mut Isolate,
    recv: DirectHandle_JSReceiver,
    key: DirectHandle_String_,
    default_str: Handle_String_,
) -> MaybeHandle_String_ {
    let mut obj = Handle_Object::new();
    if !JSReceiver::GetProperty_DirectHandle_Name(
        isolate,
        recv,
        DirectHandle_Name::new_String__DirectHandle_String_(key),
    )
    .To_Object(&raw mut obj)
    {
        return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
    }
    let mut str_ = Handle_String_::new();
    if IsUndefined(obj.op_deref()) {
        str_ = default_str;
    } else if !Object::ToString_Object_Handle(isolate, obj).To_String_(&raw mut str_) {
        return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
    }
    MaybeHandle_String_::new_String_(str_)
}

impl ErrorUtils {
    // ES6 section 19.5.3.4 Error.prototype.toString ( )
    pub unsafe fn ToString(
        isolate: *mut Isolate,
        receiver: DirectHandle_Object,
        message_source: ErrorUtils_ToStringMessageSource,
    ) -> MaybeHandle_String_ {
        // 1. Let O be the this value.
        // 2. If Type(O) is not Object, throw a TypeError exception.
        let mut recv = DirectHandle_JSReceiver::new();
        if !TryCast_JSReceiver_Object_DirectHandle(receiver, &raw mut recv) {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_String__a25e(
                        Isolate::factory(isolate__),
                        message_template::kIncompatibleMethodReceiver,
                        FactoryBase_Factory::NewStringFromAsciiChecked(
                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                            c"Error.prototype.toString".as_ptr(),
                            allocation_type::kYoung,
                        ),
                        receiver,
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        // 3. Let name be ? Get(O, "name").
        // 4. If name is undefined, let name be "Error"; otherwise let name be
        // ? ToString(name).
        let name_key = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::name_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
        let name_default = Handle_String_::new_InternalizedString(FactoryBase_Factory::Error_string(Isolate::factory(
            isolate,
        )
            as *mut FactoryBase_Factory));
        let mut name = Handle_String_::new();
        if !GetStringPropertyOrDefault(isolate, recv, name_key, name_default).To_String_(&raw mut name) {
            return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        // 5. Let msg be ? Get(O, "message").
        // 6. If msg is undefined, let msg be the empty String; otherwise let msg be
        // ? ToString(msg).
        let mut msg = Handle_String_::new();
        let msg_default = Handle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(Isolate::factory(
            isolate,
        )
            as *mut FactoryBase_Factory));
        if message_source == error_utils_to_string_message_source::kPreferOriginalMessage {
            // V8-specific extension for Error.stack: Use the original message with
            // which the Error constructor was called. This keeps Error.stack consistent
            // w.r.t. "message" property changes regardless of the time when Error.stack
            // is accessed the first time.
            //
            // If |recv| was not constructed with %Error%, use the "message" property.
            let mut it = rt::room!(LookupIterator);
            LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
                &raw mut it,
                isolate,
                DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(recv),
                DirectHandle_Name::new_Symbol(FactoryBase_Factory::error_message_symbol(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory
                )),
                LookupIterator::OWN_SKIP_INTERCEPTOR,
            );
            let mut result = JSReceiver::GetDataProperty(&raw mut it, AllowAllocation::new(true));
            if LookupIterator::IsFound(&raw const it) && IsUndefined(result.op_deref()) {
                msg = msg_default;
            } else if LookupIterator::IsFound(&raw const it) {
                if !Object::ToString_Object_Handle(isolate, result).To_String_(&raw mut msg) {
                    return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
                }
            }
        }
        if msg.base.is_null() {
            let msg_key = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::message_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            ));
            if !GetStringPropertyOrDefault(isolate, recv, msg_key, msg_default).To_String_(&raw mut msg) {
                return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
            }
        }
        // 7. If name is the empty String, return msg.
        // 8. If msg is the empty String, return name.
        if String_::length(name.op_arrow().op_arrow()) == 0 {
            return MaybeHandle_String_::new_String_(msg);
        }
        if String_::length(msg.op_arrow().op_arrow()) == 0 {
            return MaybeHandle_String_::new_String_(name);
        }
        // 9. Return the result of concatenating name, the code unit 0x003A (COLON),
        // the code unit 0x0020 (SPACE), and msg.
        let mut builder = rt::room!(IncrementalStringBuilder);
        IncrementalStringBuilder::ctor(&raw mut builder, isolate);
        IncrementalStringBuilder::AppendString_DirectHandle_String_(
            &raw mut builder,
            DirectHandle_String_::new_String_(name),
        );
        IncrementalStringBuilder::AppendCStringLiteral_3(&raw mut builder, c": ".as_ptr() as *const [i8; 3]);
        IncrementalStringBuilder::AppendString_DirectHandle_String_(
            &raw mut builder,
            DirectHandle_String_::new_String_(msg),
        );
        let mut result = Handle_String_::new();
        if !indirect_handle_String_(IncrementalStringBuilder::Finish(&raw mut builder, kThrowOnError), isolate)
            .To_String_(&raw mut result)
        {
            return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        MaybeHandle_String_::new_String_(result)
    }

    // static
    pub unsafe fn MakeGenericError(
        isolate: *mut Isolate,
        constructor: DirectHandle_JSFunction,
        index: MessageTemplate,
        args: Vector_const_DirectHandle_Object,
        mode: FrameSkipMode,
    ) -> Handle_JSObject {
        // No JS execution may happen here as the message is already a string, and
        // callers rely on this for sandbox guarantees.
        let mut no_js = rt::room!(DisallowJavascriptExecution);
        DisallowJavascriptExecution::ctor_Isolate_ptr(&raw mut no_js, isolate);
        let _no_js = rt::guard(&raw mut no_js);
        if (*v8_flags.p()).clear_exceptions_on_js_entry.to_bool() {
            // This function used to be implemented in JavaScript, and JSEntry
            // clears any exceptions - so whenever we'd call this from C++,
            // exceptions would be cleared. Preserve this behavior.
            Isolate::clear_exception(isolate);
            Isolate::clear_pending_message(isolate);
        }
        let msg = MessageFormatter::Format(isolate, index, args);
        let options = DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
        let no_caller = DirectHandle_Object::new();
        Self::Construct_FrameSkipMode(
            isolate,
            constructor,
            DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(constructor),
            DirectHandle_Object::new_String__DirectHandle_String_(msg),
            options,
            mode,
            no_caller,
            error_utils_stack_trace_collection::kEnabled,
        )
        .ToHandleChecked()
    }

    // static
    pub unsafe fn ShadowRealmConstructTypeErrorCopy(
        isolate: *mut Isolate,
        original: DirectHandle_Object,
        index: MessageTemplate,
        args: Vector_const_DirectHandle_Object,
    ) -> DirectHandle_JSObject {
        if (*v8_flags.p()).clear_exceptions_on_js_entry.to_bool() {
            // This function used to be implemented in JavaScript, and JSEntry
            // clears any exceptions - so whenever we'd call this from C++,
            // exceptions would be cleared. Preserve this behavior.
            Isolate::clear_exception(isolate);
            Isolate::clear_pending_message(isolate);
        }
        let msg = MessageFormatter::Format(isolate, index, args);
        let options = DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
        let mut maybe_error_object = DirectHandle_JSObject::new();
        let mut error_stack = DirectHandle_Object::new();
        let mut collection: ErrorUtils_StackTraceCollection = error_utils_stack_trace_collection::kEnabled;
        if IsJSObject(original.op_deref()) {
            maybe_error_object = Cast_JSObject_Object_DirectHandle(original, SourceLocation::CurrentIfDebug());
            if !Self::GetFormattedStack(isolate, maybe_error_object).ToHandle_Object(&raw mut error_stack) {
                let exception = direct_handle_Object(Isolate::exception(isolate), isolate);
                Isolate::clear_exception(isolate);
                // Return a new side-effect-free TypeError to be loud about inner error.
                let string = Object::NoSideEffectsToString(isolate, exception);
                return DirectHandle_JSObject::new_JSObject(Factory::NewTypeError_DirectHandle_String_(
                    Isolate::factory(isolate),
                    message_template::kShadowRealmErrorStackThrows,
                    string,
                ));
            } else if IsNullOrUndefined(error_stack.op_deref()) {
                // If the error stack property is null or undefined, create a new error.
                collection = error_utils_stack_trace_collection::kEnabled;
            } else if IsPrimitive(error_stack.op_deref()) {
                // If the error stack property is found (must be a formatted string, not
                // an unformatted FixedArray), set collection to disabled and reuse the
                // existing stack. If the `Error.prepareStackTrace` returned a primitive,
                // use it as the stack as well.
                collection = error_utils_stack_trace_collection::kDisabled;
            } else {
                // The error stack property is an arbitrary value. Return a new TypeError
                // about the non-string value.
                let string = Object::NoSideEffectsToString(isolate, error_stack);
                return DirectHandle_JSObject::new_JSObject(Factory::NewTypeError_DirectHandle_String_(
                    Isolate::factory(isolate),
                    message_template::kShadowRealmErrorStackNonString,
                    string,
                ));
            }
        }
        let no_caller = DirectHandle_Object::new();
        let constructor = DirectHandle_JSFunction::new_JSFunction(Isolate::type_error_function(isolate));
        let new_error = DirectHandle_JSObject::new_JSObject(
            Self::Construct_FrameSkipMode(
                isolate,
                constructor,
                DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(constructor),
                DirectHandle_Object::new_String__DirectHandle_String_(msg),
                options,
                SKIP_NONE,
                no_caller,
                collection,
            )
            .ToHandleChecked(),
        );
        // If collection is disabled, reuse the existing stack string from the
        // original error object.
        if collection == error_utils_stack_trace_collection::kDisabled {
            // Error stack symbol is a private symbol and set it on an error object
            // created from built-in error constructor should not throw.
            Object::SetProperty_Isolate_ptr(
                isolate,
                DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(new_error),
                DirectHandle_Name::new_Symbol(FactoryBase_Factory::error_stack_symbol(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory
                )),
                error_stack,
                store_origin::kMaybeKeyed,
                Just_ShouldThrow_148(kThrowOnError),
            )
            .Check();
        }
        new_error
    }
}

pub unsafe fn ComputeLocation(isolate: *mut Isolate, target: *mut MessageLocation) -> bool {
    let mut it = rt::room!(JavaScriptStackFrameIterator);
    JavaScriptStackFrameIterator::ctor(&raw mut it, isolate);
    if !JavaScriptStackFrameIterator::done(&raw const it) {
        // Compute the location from the function and the relocation info of the
        // baseline code. For optimized code this will use the deoptimization
        // information to get canonical location information.
        rt::large!(summaries, FrameSummaries);
        let this_1 = JavaScriptStackFrameIterator::frame(&raw const it) as *const CommonFrameWithJSLinkage;
        ((**(this_1 as *const *const CommonFrameWithJSLinkage_vtable)).Summarize)(
            summaries,
            this_1,
            rt::same_bytes(AllowAllocation::new(true)),
        );
        let _summaries = rt::guard(summaries);
        if FrameSummaries::size(summaries) == 0 {
            return false;
        }
        let summary: *const FrameSummary_JavaScriptFrameSummary =
            FrameSummary::AsJavaScript(SmallVector_FrameSummary_3::back(&raw mut (*summaries).frames));
        let shared = Handle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(
            JSFunction::shared(FrameSummary_JavaScriptFrameSummary::function(summary).op_arrow().op_arrow()),
            isolate,
        );
        let script = Handle_Object::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(SharedFunctionInfo::script(shared.op_arrow().op_arrow()).base),
            isolate,
        );
        SharedFunctionInfo::EnsureSourcePositionsAvailable(
            isolate,
            DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(shared),
        );
        let pos = AbstractCode::SourcePosition(
            FrameSummary_JavaScriptFrameSummary::abstract_code(summary).op_arrow().op_arrow(),
            isolate,
            FrameSummary_JavaScriptFrameSummary::code_offset(summary),
        );
        if IsScript(script.op_deref())
            && !IsUndefined_Tagged_HeapObject(
                Script::source(
                    Cast_Script_Object_Handle(script, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow(),
                )
                .base,
            )
        {
            let casted_script = Cast_Script_Object_Handle(script, SourceLocation::CurrentIfDebug());
            {
                let mut t_2 = rt::room!(MessageLocation);
                MessageLocation::ctor_Handle_Script_i32_i32_Handle_SharedFunctionInfo(
                    &raw mut t_2,
                    casted_script,
                    pos,
                    pos.wrapping_add(1),
                    shared,
                );
                *target = t_2;
            }
            return true;
        }
    }
    false
}

pub unsafe fn BuildDefaultCallSite(isolate: *mut Isolate, object: DirectHandle_Object) -> DirectHandle_String_ {
    let mut builder = rt::room!(IncrementalStringBuilder);
    IncrementalStringBuilder::ctor(&raw mut builder, isolate);
    IncrementalStringBuilder::AppendString_DirectHandle_String_(
        &raw mut builder,
        DirectHandle_String_::new_String_(Object::TypeOf(isolate, object)),
    );
    if IsString(object.op_deref()) {
        IncrementalStringBuilder::AppendCStringLiteral_3(&raw mut builder, c" \"".as_ptr() as *const [i8; 3]);
        let string = Cast_String__Object_DirectHandle(object, SourceLocation::CurrentIfDebug());
        // This threshold must be sufficiently far below String::kMaxLength that
        // the {builder}'s result can never exceed that limit.
        let kMaxPrintedStringLength: i32 = 100;
        IncrementalStringBuilder::AppendStringCapped(&raw mut builder, string, kMaxPrintedStringLength as u32);
        IncrementalStringBuilder::AppendCStringLiteral_2(&raw mut builder, c"\"".as_ptr() as *const [i8; 2]);
    } else if IsNull(object.op_deref()) {
        IncrementalStringBuilder::AppendCStringLiteral_6(&raw mut builder, c" null".as_ptr() as *const [i8; 6]);
    } else if IsTrue(object.op_deref()) {
        IncrementalStringBuilder::AppendCStringLiteral_6(&raw mut builder, c" true".as_ptr() as *const [i8; 6]);
    } else if IsFalse(object.op_deref()) {
        IncrementalStringBuilder::AppendCStringLiteral_7(&raw mut builder, c" false".as_ptr() as *const [i8; 7]);
    } else if IsNumber(object.op_deref()) {
        IncrementalStringBuilder::AppendCharacter(&raw mut builder, b' ');
        IncrementalStringBuilder::AppendString_DirectHandle_String_(
            &raw mut builder,
            DirectHandle_String_::new_String_(FactoryBase_Factory::NumberToString(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                object,
                number_cache_mode::kBoth,
            )),
        );
    }
    IncrementalStringBuilder::Finish(&raw mut builder, kThrowOnError).ToHandleChecked()
}

pub unsafe fn RenderCallSite(
    isolate: *mut Isolate,
    object: DirectHandle_Object,
    location: *mut MessageLocation,
    hint: *mut CallPrinter_ErrorHint,
) -> DirectHandle_String_ {
    if ComputeLocation(isolate, location) {
        let mut flags =
            UnoptimizedCompileFlags::ForFunctionCompile(isolate, MessageLocation::shared(location).op_deref());
        UnoptimizedCompileFlags::set_is_reparse(&raw mut flags, true);
        let mut compile_state = UnoptimizedCompileState::new();
        let _compile_state = rt::guard(&raw mut compile_state);
        rt::large!(reusable_state, ReusableUnoptimizedCompileState);
        ReusableUnoptimizedCompileState::ctor(reusable_state, isolate);
        let _reusable_state = rt::guard(reusable_state);
        rt::large!(info, ParseInfo);
        ParseInfo::ctor(info, isolate, flags, &raw mut compile_state, reusable_state);
        let _info = rt::guard(info);
        if ParseAny(
            info,
            DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(MessageLocation::shared(location)),
            isolate,
            ReportStatisticsMode::new(false),
        ) {
            AstValueFactory::Internalize_Isolate(ParseInfo::ast_value_factory(info), isolate);
            let mut printer = rt::room!(CallPrinter);
            CallPrinter::ctor(
                &raw mut printer,
                isolate,
                SharedFunctionInfo::IsUserJavaScript(MessageLocation::shared(location).op_arrow().op_arrow()),
                call_printer_spread_error_in_args_hint::kNoErrorInArgs,
            );
            let _printer = rt::guard(&raw mut printer);
            let str_ = CallPrinter::Print_FunctionLiteral_ptr(
                &raw mut printer,
                ParseInfo::literal(info),
                MessageLocation::start_pos(location),
            );
            *hint = CallPrinter::GetErrorHint(&raw const printer);
            if String_::length(str_.op_arrow().op_arrow().op_arrow()) > 0 {
                return str_;
            }
        }
    }
    BuildDefaultCallSite(isolate, object)
}

pub unsafe fn UpdateErrorTemplate(hint: CallPrinter_ErrorHint, default_id: MessageTemplate) -> MessageTemplate {
    match hint {
        call_printer_error_hint::kNormalIterator => return message_template::kNotIterable,
        call_printer_error_hint::kCallAndNormalIterator => return message_template::kNotCallableOrIterable,
        call_printer_error_hint::kAsyncIterator => return message_template::kNotAsyncIterable,
        call_printer_error_hint::kCallAndAsyncIterator => return message_template::kNotCallableOrAsyncIterable,
        call_printer_error_hint::kNone => return default_id,
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl ErrorUtils {
    pub unsafe fn NewIteratorError(isolate: *mut Isolate, source: DirectHandle_Object) -> DirectHandle_JSObject {
        let mut location = rt::room!(MessageLocation);
        MessageLocation::ctor(&raw mut location);
        let mut hint: CallPrinter_ErrorHint = call_printer_error_hint::kNone;
        let callsite = RenderCallSite(isolate, source, &raw mut location, &raw mut hint);
        let mut id: MessageTemplate = message_template::kNotIterableNoSymbolLoad;
        if hint == call_printer_error_hint::kNone {
            let iterator_symbol = DirectHandle_Symbol::new_Symbol(FactoryBase_Factory::iterator_symbol(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            ));
            return DirectHandle_JSObject::new_JSObject(Factory::NewTypeError_5731(
                Isolate::factory(isolate),
                id,
                callsite,
                iterator_symbol,
            ));
        }
        id = UpdateErrorTemplate(hint, id);
        DirectHandle_JSObject::new_JSObject(Factory::NewTypeError_DirectHandle_String_(
            Isolate::factory(isolate),
            id,
            callsite,
        ))
    }

    pub unsafe fn ThrowSpreadArgError(
        isolate: *mut Isolate,
        id: MessageTemplate,
        object: DirectHandle_Object,
    ) -> Tagged_Object {
        let mut location = rt::room!(MessageLocation);
        MessageLocation::ctor(&raw mut location);
        let mut callsite = DirectHandle_String_::new();
        if ComputeLocation(isolate, &raw mut location) {
            let mut flags = UnoptimizedCompileFlags::ForFunctionCompile(
                isolate,
                MessageLocation::shared(&raw const location).op_deref(),
            );
            UnoptimizedCompileFlags::set_is_reparse(&raw mut flags, true);
            let mut compile_state = UnoptimizedCompileState::new();
            let _compile_state = rt::guard(&raw mut compile_state);
            rt::large!(reusable_state, ReusableUnoptimizedCompileState);
            ReusableUnoptimizedCompileState::ctor(reusable_state, isolate);
            let _reusable_state = rt::guard(reusable_state);
            rt::large!(info, ParseInfo);
            ParseInfo::ctor(info, isolate, flags, &raw mut compile_state, reusable_state);
            let _info = rt::guard(info);
            if ParseAny(
                info,
                DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(MessageLocation::shared(&raw const location)),
                isolate,
                ReportStatisticsMode::new(false),
            ) {
                AstValueFactory::Internalize_Isolate(ParseInfo::ast_value_factory(info), isolate);
                let mut printer = rt::room!(CallPrinter);
                CallPrinter::ctor(
                    &raw mut printer,
                    isolate,
                    SharedFunctionInfo::IsUserJavaScript(
                        MessageLocation::shared(&raw const location).op_arrow().op_arrow(),
                    ),
                    call_printer_spread_error_in_args_hint::kErrorInArgs,
                );
                let _printer = rt::guard(&raw mut printer);
                let str_ = CallPrinter::Print_FunctionLiteral_ptr(
                    &raw mut printer,
                    ParseInfo::literal(info),
                    MessageLocation::start_pos(&raw const location),
                );
                callsite = if String_::length(str_.op_arrow().op_arrow().op_arrow()) > 0 {
                    str_
                } else {
                    BuildDefaultCallSite(isolate, object)
                };
                if !CallPrinter::spread_arg(&raw const printer).is_null() {
                    // Change the message location to point at the property name.
                    let pos: i32 = (*CallPrinter::spread_arg(&raw const printer)).base.position();
                    {
                        let mut t_1 = rt::room!(MessageLocation);
                        MessageLocation::ctor_Handle_Script_i32_i32_Handle_SharedFunctionInfo(
                            &raw mut t_1,
                            MessageLocation::script(&raw const location),
                            pos,
                            pos.wrapping_add(1),
                            MessageLocation::shared(&raw const location),
                        );
                        location = t_1;
                    }
                }
            } else {
                callsite = BuildDefaultCallSite(isolate, object);
            }
        }
        if id == message_template::kSpreadIteratorSymbolNonCallable {
            Isolate::ThrowAt(
                isolate,
                DirectHandle_JSObject::new_JSObject(Factory::NewTypeError(Isolate::factory(isolate), id)),
                &raw mut location,
            );
        } else {
            Isolate::ThrowAt(
                isolate,
                DirectHandle_JSObject::new_JSObject(Factory::NewTypeError_30a7(
                    Isolate::factory(isolate),
                    id,
                    callsite,
                    object,
                )),
                &raw mut location,
            );
        }
        Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base)
    }

    pub unsafe fn NewCalledNonCallableError(
        isolate: *mut Isolate,
        source: DirectHandle_Object,
    ) -> DirectHandle_JSObject {
        let mut location = rt::room!(MessageLocation);
        MessageLocation::ctor(&raw mut location);
        let mut hint: CallPrinter_ErrorHint = call_printer_error_hint::kNone;
        let callsite = RenderCallSite(isolate, source, &raw mut location, &raw mut hint);
        let mut id: MessageTemplate = message_template::kCalledNonCallable;
        id = UpdateErrorTemplate(hint, id);
        DirectHandle_JSObject::new_JSObject(Factory::NewTypeError_DirectHandle_String_(
            Isolate::factory(isolate),
            id,
            callsite,
        ))
    }

    pub unsafe fn NewConstructedNonConstructable(
        isolate: *mut Isolate,
        source: DirectHandle_Object,
    ) -> DirectHandle_JSObject {
        let mut location = rt::room!(MessageLocation);
        MessageLocation::ctor(&raw mut location);
        let mut hint: CallPrinter_ErrorHint = call_printer_error_hint::kNone;
        let callsite = RenderCallSite(isolate, source, &raw mut location, &raw mut hint);
        let id: MessageTemplate = message_template::kNotConstructor;
        DirectHandle_JSObject::new_JSObject(Factory::NewTypeError_DirectHandle_String_(
            Isolate::factory(isolate),
            id,
            callsite,
        ))
    }

    pub unsafe fn ThrowLoadFromNullOrUndefined(
        isolate: *mut Isolate,
        object: DirectHandle_Object,
        key: MaybeDirectHandle_Object,
    ) -> Tagged_Object {
        let mut maybe_property_name = MaybeDirectHandle_String_::new();
        // Try to extract the property name from the given key, if any.
        let mut key_handle = DirectHandle_Object::new();
        if key.ToHandle_Object(&raw mut key_handle) {
            if IsString(key_handle.op_deref()) {
                maybe_property_name = MaybeDirectHandle_String_::new_String__DirectHandle_String_(
                    Cast_String__Object_DirectHandle(key_handle, SourceLocation::CurrentIfDebug()),
                );
            } else {
                maybe_property_name = Object::NoSideEffectsToMaybeString(isolate, key_handle);
            }
        }
        let mut callsite = DirectHandle_String_::new();
        // Inline the RenderCallSite logic here so that we can additionally access the
        // destructuring property.
        let mut location_computed: bool = false;
        let mut is_destructuring: bool = false;
        let mut location = rt::room!(MessageLocation);
        MessageLocation::ctor(&raw mut location);
        if ComputeLocation(isolate, &raw mut location) {
            location_computed = true;
            let mut flags = UnoptimizedCompileFlags::ForFunctionCompile(
                isolate,
                MessageLocation::shared(&raw const location).op_deref(),
            );
            UnoptimizedCompileFlags::set_is_reparse(&raw mut flags, true);
            let mut compile_state = UnoptimizedCompileState::new();
            let _compile_state = rt::guard(&raw mut compile_state);
            rt::large!(reusable_state, ReusableUnoptimizedCompileState);
            ReusableUnoptimizedCompileState::ctor(reusable_state, isolate);
            let _reusable_state = rt::guard(reusable_state);
            rt::large!(info, ParseInfo);
            ParseInfo::ctor(info, isolate, flags, &raw mut compile_state, reusable_state);
            let _info = rt::guard(info);
            if ParseAny(
                info,
                DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(MessageLocation::shared(&raw const location)),
                isolate,
                ReportStatisticsMode::new(false),
            ) {
                AstValueFactory::Internalize_Isolate(ParseInfo::ast_value_factory(info), isolate);
                let mut printer = rt::room!(CallPrinter);
                CallPrinter::ctor(
                    &raw mut printer,
                    isolate,
                    SharedFunctionInfo::IsUserJavaScript(
                        MessageLocation::shared(&raw const location).op_arrow().op_arrow(),
                    ),
                    call_printer_spread_error_in_args_hint::kNoErrorInArgs,
                );
                let _printer = rt::guard(&raw mut printer);
                let str_ = CallPrinter::Print_FunctionLiteral_ptr(
                    &raw mut printer,
                    ParseInfo::literal(info),
                    MessageLocation::start_pos(&raw const location),
                );
                let mut pos: i32 = -1;
                is_destructuring = !CallPrinter::destructuring_assignment(&raw const printer).is_null();
                if is_destructuring {
                    // If we don't have one yet, try to extract the property name from the
                    // destructuring property in the AST.
                    let destructuring_prop = CallPrinter::destructuring_prop(&raw const printer);
                    if maybe_property_name.is_null()
                        && !destructuring_prop.is_null()
                        && Expression::IsPropertyName((*destructuring_prop).base.key())
                    {
                        maybe_property_name = MaybeDirectHandle_String_::new_InternalizedString(AstRawString::string(
                            Literal::AsRawPropertyName(AstNode::AsLiteral(
                                (*destructuring_prop).base.key() as *mut AstNode
                            )),
                        ));
                        // Change the message location to point at the property name.
                        pos = (*(*destructuring_prop).base.key()).base.position();
                    }
                    if maybe_property_name.is_null() {
                        // Change the message location to point at the destructured value.
                        pos = (*Assignment::value(CallPrinter::destructuring_assignment(&raw const printer)))
                            .base
                            .position();
                    }
                    // If we updated the pos to a valid pos, rewrite the location.
                    if pos != -1 {
                        {
                            let mut t_1 = rt::room!(MessageLocation);
                            MessageLocation::ctor_Handle_Script_i32_i32_Handle_SharedFunctionInfo(
                                &raw mut t_1,
                                MessageLocation::script(&raw const location),
                                pos,
                                pos.wrapping_add(1),
                                MessageLocation::shared(&raw const location),
                            );
                            location = t_1;
                        }
                    }
                }
                if String_::length(str_.op_arrow().op_arrow().op_arrow()) > 0 {
                    callsite = str_;
                }
            }
        }
        if callsite.is_null() {
            callsite = BuildDefaultCallSite(isolate, object);
        }
        let mut error = DirectHandle_JSObject::new();
        let mut property_name = DirectHandle_String_::new();
        if is_destructuring {
            if maybe_property_name.ToHandle_String_(&raw mut property_name) {
                error = DirectHandle_JSObject::new_JSObject(Factory::NewTypeError_d8f2(
                    Isolate::factory(isolate),
                    message_template::kNonCoercibleWithProperty,
                    property_name,
                    callsite,
                    object,
                ));
            } else {
                error = DirectHandle_JSObject::new_JSObject(Factory::NewTypeError_30a7(
                    Isolate::factory(isolate),
                    message_template::kNonCoercible,
                    callsite,
                    object,
                ));
            }
        } else if !key.ToHandle_Object(&raw mut key_handle)
            || !maybe_property_name.ToHandle_String_(&raw mut property_name)
        {
            error = DirectHandle_JSObject::new_JSObject(Factory::NewTypeError_DirectHandle_Object(
                Isolate::factory(isolate),
                message_template::kNonObjectPropertyLoad,
                object,
            ));
        } else if key_handle
            .op_deref()
            .base
            .op_eq_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).iterator_symbol().base.base.base)
        {
            error = Self::NewIteratorError(isolate, object);
        } else {
            error = DirectHandle_JSObject::new_JSObject(Factory::NewTypeError_71f0(
                Isolate::factory(isolate),
                message_template::kNonObjectPropertyLoadWithProperty,
                object,
                property_name,
            ));
        }
        if location_computed {
            Isolate::ThrowAt(isolate, error, &raw mut location);
        } else {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(error.op_deref().base.base),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base)
    }

    // static
    pub unsafe fn HasErrorStackSymbolOwnProperty(isolate: *mut Isolate, object: DirectHandle_JSObject) -> bool {
        // TODO(v8:5962): consider adding object->IsWasmExceptionPackage() here
        // once it's guaranteed that WasmExceptionPackage has |error_stack_symbol|
        // property.
        let name = DirectHandle_Name::new_Symbol(FactoryBase_Factory::error_stack_symbol(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        ));
        if IsJSError_Tagged_HeapObject(object.op_deref().base) {
            return true;
        }
        JSReceiver::HasOwnProperty_DirectHandle_Name(
            isolate,
            DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(object),
            name,
        )
        .FromMaybe(&false)
    }

    // static
    pub unsafe fn GetErrorStackProperty(
        isolate: *mut Isolate,
        maybe_error_object: DirectHandle_JSReceiver,
    ) -> ErrorUtils_StackPropertyLookupResult {
        let mut it = rt::room!(LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
            &raw mut it,
            isolate,
            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(maybe_error_object),
            DirectHandle_Name::new_Symbol(FactoryBase_Factory::error_stack_symbol(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
            LookupIterator::OWN_SKIP_INTERCEPTOR,
        );
        let result = JSReceiver::GetDataProperty(&raw mut it, AllowAllocation::new(true));
        if !LookupIterator::IsFound(&raw const it) {
            return ErrorUtils_StackPropertyLookupResult {
                error_stack_symbol_holder: MaybeDirectHandle_JSObject::new(),
                error_stack: Handle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                )),
            };
        }
        ErrorUtils_StackPropertyLookupResult {
            error_stack_symbol_holder: MaybeDirectHandle_JSObject::new_JSObject_DirectHandle_JSObject(
                LookupIterator::GetHolder_JSObject(&raw const it),
            ),
            error_stack: result,
        }
    }

    // static
    pub unsafe fn GetFormattedStack(
        isolate: *mut Isolate,
        maybe_error_object: DirectHandle_JSObject,
    ) -> MaybeDirectHandle_Object {
        if IsAccessCheckNeeded_Tagged_HeapObject(maybe_error_object.op_deref().base)
            && !Isolate::MayAccess(
                isolate,
                DirectHandle_NativeContext::new_NativeContext(Isolate::native_context(isolate)),
                maybe_error_object,
            )
        {
            if Isolate::ReportFailedAccessCheck(isolate, maybe_error_object).IsEmpty() {
                return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
            }
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        let lookup = Self::GetErrorStackProperty(
            isolate,
            DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(maybe_error_object),
        );
        if IsErrorStackData(lookup.error_stack.op_deref()) {
            let error_stack_data =
                Cast_ErrorStackData_Object_Handle(lookup.error_stack, SourceLocation::CurrentIfDebug());
            if ErrorStackData::HasFormattedStack(error_stack_data.op_arrow().op_arrow()) {
                return MaybeDirectHandle_Object::new_JSAny_DirectHandle_JSAny(direct_handle_JSAny(
                    ErrorStackData::formatted_stack(error_stack_data.op_arrow().op_arrow()),
                    isolate,
                ));
            }
            let error_object: DirectHandle_JSObject = lookup.error_stack_symbol_holder.ToHandleChecked();
            let expanded = CallSiteInfo::ExpandDeferredFrames(
                isolate,
                handle_FixedArray(
                    ErrorStackData::raw_data_for_call_site_infos(error_stack_data.op_arrow().op_arrow()),
                    isolate,
                ),
            );
            let mut formatted_stack = DirectHandle_Object::new();
            if !Self::FormatStackTrace(isolate, error_object, DirectHandle_Object::new_FixedArray(expanded))
                .To_Object(&raw mut formatted_stack)
            {
                return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
            }
            ErrorStackData::set_formatted_stack(
                error_stack_data.op_arrow().op_arrow(),
                Cast_JSAny_Object_Tagged(formatted_stack.op_deref(), SourceLocation::CurrentIfDebug()),
                UPDATE_WRITE_BARRIER,
            );
            return MaybeDirectHandle_Object::new_Object_DirectHandle_Object(formatted_stack);
        }
        if IsFixedArray(lookup.error_stack.op_deref()) {
            let error_object: DirectHandle_JSObject = lookup.error_stack_symbol_holder.ToHandleChecked();
            let expanded = CallSiteInfo::ExpandDeferredFrames(
                isolate,
                handle_FixedArray(
                    Cast_FixedArray_Object_Tagged(lookup.error_stack.op_deref(), SourceLocation::CurrentIfDebug()),
                    isolate,
                ),
            );
            let mut formatted_stack = DirectHandle_Object::new();
            if !Self::FormatStackTrace(isolate, error_object, DirectHandle_Object::new_FixedArray(expanded))
                .To_Object(&raw mut formatted_stack)
            {
                return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
            }
            if Object::SetProperty_Isolate_ptr(
                isolate,
                DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(error_object),
                DirectHandle_Name::new_Symbol(FactoryBase_Factory::error_stack_symbol(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory
                )),
                formatted_stack,
                store_origin::kMaybeKeyed,
                Just_ShouldThrow_148(kThrowOnError),
            )
            .IsEmpty()
            {
                return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
            }
            return MaybeDirectHandle_Object::new_Object_DirectHandle_Object(formatted_stack);
        }
        MaybeDirectHandle_Object::new_Object(lookup.error_stack)
    }

    // static
    pub unsafe fn SetFormattedStack(
        isolate: *mut Isolate,
        maybe_error_object: DirectHandle_JSObject,
        formatted_stack: DirectHandle_JSAny,
    ) {
        if IsAccessCheckNeeded_Tagged_HeapObject(maybe_error_object.op_deref().base)
            && !Isolate::MayAccess(
                isolate,
                DirectHandle_NativeContext::new_NativeContext(Isolate::native_context(isolate)),
                maybe_error_object,
            )
        {
            {
                let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_MaybeDirectHandle_Object(
                    &mut Isolate::ReportFailedAccessCheck(isolate, maybe_error_object),
                )];
            }
            return;
        }
        let lookup = Self::GetErrorStackProperty(
            isolate,
            DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(maybe_error_object),
        );
        let mut error_object = DirectHandle_JSObject::new();
        // Do nothing in case |maybe_error_object| is not an Error, i.e. its
        // prototype doesn't contain objects with |error_stack_symbol| property.
        if !lookup.error_stack_symbol_holder.ToHandle_JSObject(&raw mut error_object) {
            return;
        }
        if IsErrorStackData(lookup.error_stack.op_deref()) {
            let error_stack_data =
                Cast_ErrorStackData_Object_Handle(lookup.error_stack, SourceLocation::CurrentIfDebug());
            ErrorStackData::set_formatted_stack(
                error_stack_data.op_arrow().op_arrow(),
                formatted_stack.op_deref(),
                UPDATE_WRITE_BARRIER,
            );
        } else {
            Object::SetProperty_Isolate_ptr(
                isolate,
                DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(error_object),
                DirectHandle_Name::new_Symbol(FactoryBase_Factory::error_stack_symbol(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory
                )),
                DirectHandle_Object::new_JSAny_DirectHandle_JSAny(formatted_stack),
                store_origin::kMaybeKeyed,
                Just_ShouldThrow_148(kThrowOnError),
            )
            .Check();
        }
    }

    // static
    pub unsafe fn CaptureStackTrace(
        isolate: *mut Isolate,
        object: DirectHandle_JSObject,
        mode: FrameSkipMode,
        caller: Handle_Object,
    ) -> MaybeHandle_Object {
        let factory = Isolate::factory(isolate);
        let name =
            Handle_Name::new_InternalizedString(FactoryBase_Factory::stack_string(factory as *mut FactoryBase_Factory));
        // Explicitly check for frozen objects to simplify things since we need to
        // add both "stack" and "error_stack_symbol" properties in one go.
        if !JSObject::IsExtensible(isolate, object) {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_Name(
                        Isolate::factory(isolate__),
                        message_template::kDefineDisallowed,
                        name,
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        // Add the stack accessors.
        let mut desc = PropertyDescriptor::new();
        PropertyDescriptor::set_enumerable(&raw mut desc, false);
        PropertyDescriptor::set_configurable(&raw mut desc, true);
        PropertyDescriptor::set_get(
            &raw mut desc,
            DirectHandle_e0a8::new_FunctionTemplateInfo(Factory::error_stack_getter_fun_template(factory)),
        );
        PropertyDescriptor::set_set(
            &raw mut desc,
            DirectHandle_e0a8::new_FunctionTemplateInfo(Factory::error_stack_setter_fun_template(factory)),
        );
        let success = JSReceiver::DefineOwnProperty(
            isolate,
            DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(object),
            DirectHandle_Object::new_Name(name),
            &raw mut desc,
            Just_ShouldThrow_148(kThrowOnError),
        );
        if success.IsEmpty() {
            return MaybeHandle_Object::new();
        }
        if Isolate::CaptureAndSetErrorStack(isolate, object, mode, caller).IsEmpty() {
            return MaybeHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        MaybeHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MessageLocation {
    pub script_: Handle_Script,
    pub start_pos_: i32,
    pub end_pos_: i32,
    pub bytecode_offset_: i32,
    pub shared_: Handle_SharedFunctionInfo,
}

impl MessageLocation {
    #[inline]
    pub unsafe fn script(this: *const Self) -> Handle_Script { (*this).script_ }

    #[inline]
    pub unsafe fn start_pos(this: *const Self) -> i32 { (*this).start_pos_ }

    #[inline]
    pub unsafe fn end_pos(this: *const Self) -> i32 { (*this).end_pos_ }

    #[inline]
    pub unsafe fn bytecode_offset(this: *const Self) -> i32 { (*this).bytecode_offset_ }

    #[inline]
    pub unsafe fn shared(this: *const Self) -> Handle_SharedFunctionInfo { (*this).shared_ }
}

// Determines how stack trace collection skips frames.
pub type FrameSkipMode = u32;
pub const SKIP_FIRST: FrameSkipMode = 0;
pub const SKIP_UNTIL_SEEN: FrameSkipMode = 1;
pub const SKIP_NONE: FrameSkipMode = 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ErrorUtils {
    pub _empty: u8,
}

// |kDisabled| is useful when you don't need the stack information at all, for
// example when creating a deserialized error.
pub type ErrorUtils_StackTraceCollection = i32;
pub mod error_utils_stack_trace_collection {
    pub const kEnabled: i32 = 0;
    pub const kDisabled: i32 = 1;
}

pub type ErrorUtils_ToStringMessageSource = i32;
pub mod error_utils_to_string_message_source {
    pub const kPreferOriginalMessage: i32 = 0;
    pub const kCurrentMessageProperty: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ErrorUtils_StackPropertyLookupResult {
    // The holder of the |error_stack_symbol| or empty handle.
    pub error_stack_symbol_holder: MaybeDirectHandle_JSObject,
    // The value of the |error_stack_symbol| property or |undefined_value|.
    pub error_stack: Handle_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MessageFormatter {
    pub _empty: u8,
}

// A message handler is a convenience interface for accessing the list
// of message listeners registered in an environment
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MessageHandler {
    pub _empty: u8,
}
